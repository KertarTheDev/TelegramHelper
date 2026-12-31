mod api;
mod app;
mod formatting;
mod menu;
mod model;
mod research;
mod store;

use chrono::Utc;
use chrono_tz::Tz;
use fs2::FileExt;
use serde::Deserialize;
use std::{error::Error, fs, path::PathBuf};

type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

#[derive(Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Config {
    owner_user_id: i64,
    owner_chat_id: i64,
    decisions_enabled: bool,
    timezone: Tz,
    budget_cents: i64,
    reset_day_utc: u32,
    period_start: i64,
    period_end: i64,
    private_cents: i64,
    private_request_cents: i64,
    // Older deployments used a message count. Preserve explicit opt-outs.
    private_history_messages: Option<usize>,
    private_history_tokens: usize,
    prompt_cache_ttl: model::CacheTtl,
    reasoning_effort: String,
    routine_effort: String,
    complex_research_effort: String,
    research_parallelism: usize,
    image_quality: String,
    intent_model: String,
    context_model: String,
    research_model: String,
    private_model: String,
    vision_model: String,
    image_model: String,
    transcribe_model: String,
    extract_model: String,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            owner_user_id: 0,
            owner_chat_id: 0,
            decisions_enabled: false,
            timezone: chrono_tz::UTC,
            budget_cents: 10000,
            reset_day_utc: 1,
            period_start: 0,
            period_end: 0,
            private_cents: 5000,
            private_request_cents: 1000,
            private_history_messages: None,
            private_history_tokens: model::CONTEXT_WINDOW,
            prompt_cache_ttl: model::CacheTtl::default(),
            reasoning_effort: "medium".into(),
            routine_effort: "low".into(),
            complex_research_effort: "high".into(),
            research_parallelism: 3,
            image_quality: "high".into(),
            intent_model: "gpt-6-luna".into(),
            context_model: "gpt-6.3-astra".into(),
            research_model: "gpt-6.3-astra".into(),
            private_model: "gpt-6.3-astra".into(),
            vision_model: "gpt-6.3-astra".into(),
            image_model: "gpt-image-2.6-sunburst".into(),
            transcribe_model: "gpt-transcribe".into(),
            extract_model: "gpt-6-luna".into(),
        }
    }
}
impl Config {
    // Explicit timestamps preserve fixed grants for existing deployments.
    fn period(&self, at: i64) -> (i64, i64) {
        use chrono::{Datelike, Months};
        if (self.period_start, self.period_end) != (0, 0) {
            return (self.period_start, self.period_end);
        }
        let date = chrono::DateTime::from_timestamp(at, 0)
            .unwrap()
            .date_naive();
        let mut start = date.with_day(self.reset_day_utc).unwrap();
        if date < start {
            start = start.checked_sub_months(Months::new(1)).unwrap();
        }
        let midnight = |d: chrono::NaiveDate| d.and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp();
        (midnight(start), midnight(start + Months::new(1)))
    }

    fn memory_enabled(&self) -> bool {
        self.private_history_messages != Some(0) && self.private_history_tokens > 0
    }

    fn validate(&self) -> Result<()> {
        if self.research_parallelism == 0 {
            return Err("research_parallelism must be positive".into());
        }
        if !model::supports_image_model(&self.image_model) {
            return Err("image_model has no local pricing profile".into());
        }
        if self.private_history_tokens > model::CONTEXT_WINDOW {
            return Err("private_history_tokens exceeds the model context window".into());
        }
        if ![
            &self.reasoning_effort,
            &self.routine_effort,
            &self.complex_research_effort,
        ]
        .iter()
        .all(|effort| matches!(effort.as_str(), "low" | "medium" | "high" | "xhigh" | "max"))
        {
            return Err("invalid reasoning effort".into());
        }
        if !matches!(
            self.image_quality.as_str(),
            "low" | "medium" | "high" | "xhigh" | "max"
        ) {
            return Err("invalid image_quality".into());
        }
        for name in [
            &self.context_model,
            &self.private_model,
            &self.extract_model,
            &self.vision_model,
            &self.intent_model,
            &self.research_model,
        ] {
            if !model::supports_text_model(name) {
                return Err("model has no local pricing profile".into());
            }
        }
        if !(1..=i64::MAX / 10_000).contains(&self.private_request_cents) {
            return Err("invalid per-request budget limits".into());
        }
        if self.owner_user_id <= 0
            || self.owner_chat_id <= 0
            || !(1..=28).contains(&self.reset_day_utc)
            || ((self.period_start, self.period_end) != (0, 0)
                && self.period_end <= self.period_start)
            || !(1..=i64::MAX / 10000).contains(&self.budget_cents)
            || !(0..=self.budget_cents).contains(&self.private_cents)
        {
            return Err("invalid owner, credit period, or budget configuration".into());
        }
        Ok(())
    }
}

fn now() -> i64 {
    Utc::now().timestamp()
}
fn path(var: &str, default: &str) -> PathBuf {
    std::env::var_os(var)
        .map(PathBuf::from)
        .unwrap_or_else(|| default.into())
}
fn secret(name: &str) -> Result<String> {
    let dir = path("HELPER_SECRETS_DIR", "/run/secrets");
    let value = fs::read_to_string(dir.join(name))
        .map_err(|_| format!("cannot read credential file {name}"))?;
    let value = value.trim();
    if value.is_empty()
        || !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b":_-".contains(&b))
    {
        return Err(format!("invalid credential file {name}").into());
    }
    Ok(value.into())
}
fn nonce() -> Result<String> {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes).map_err(|_| "secure randomness unavailable")?;
    use base64::Engine;
    Ok(base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes))
}

#[tokio::main]
async fn main() {
    if let Err(err) = entry().await {
        eprintln!("helper: {err}");
        std::process::exit(1);
    }
}
async fn entry() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.as_slice() == ["migrate-config"] {
        let raw = fs::read_to_string(path("HELPER_CONFIG", "/etc/helper/config.toml"))?;
        print!("{}", migrate_config(&raw)?);
        return Ok(());
    }
    let discover = args.first().is_some_and(|a| a == "discover");
    let api = api::Api::new(
        secret("telegram_bot_token")?,
        if discover {
            String::new()
        } else {
            secret("openai_api_key")?
        },
    )?;
    api.check_telegram().await?;
    let data = path("HELPER_DATA_DIR", "/var/lib/helper");
    fs::create_dir_all(&data)?;
    if args.first().is_none_or(|s| s == "run" || s == "discover") {
        let lock = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(data.join("poller.lock"))?;
        FileExt::try_lock_exclusive(&lock)
            .map_err(|_| "stop the active poller before running this command")?;
        if discover {
            return app::discover(&api, args.get(1).map(String::as_str)).await;
        }
        let cfg = load_config()?;
        let db = store::Store::new(data.join("helper.sqlite3"))?;
        return app::run(api, cfg, db).await;
    }
    if args.as_slice() == ["doctor"] {
        let cfg = load_config()?;
        api.doctor(&cfg).await?;
        println!("Telegram and OpenAI checks passed");
        return Ok(());
    }
    Err("usage: helper [run|doctor|discover owner|migrate-config]".into())
}
// Produce a candidate file without touching the running installation. Only
// deployment settings carry over. Model choices come from this build.
fn migrate_config(raw: &str) -> Result<String> {
    let old = raw
        .parse::<toml::Table>()
        .map_err(|_| "invalid source config")?;
    let mut next = include_str!("../config.example.toml").parse::<toml::Table>()?;
    for key in [
        "owner_user_id",
        "owner_chat_id",
        "timezone",
        "budget_cents",
        "private_cents",
        "private_request_cents",
        "period_start",
        "period_end",
        "reset_day_utc",
        "private_history_tokens",
        "prompt_cache_ttl",
    ] {
        if let Some(value) = old.get(key) {
            next.insert(key.into(), value.clone());
        }
    }
    if old
        .get("private_history_messages")
        .and_then(toml::Value::as_integer)
        == Some(0)
    {
        next.insert("private_history_tokens".into(), 0.into());
    }
    let candidate = toml::to_string(&next)?;
    toml::from_str::<Config>(&candidate)
        .map_err(|_| "invalid migrated configuration")?
        .validate()?;
    Ok(candidate)
}
fn load_config() -> Result<Config> {
    let raw = fs::read_to_string(path("HELPER_CONFIG", "/etc/helper/config.toml"))?;
    let cfg: Config = toml::from_str(&raw).map_err(|_| "invalid Helper TOML configuration")?;
    cfg.validate()?;
    Ok(cfg)
}

#[cfg(test)]
mod budget_tests {
    use super::*;

    #[test]
    fn upgrade_preserves_operator_settings_and_refreshes_models() -> Result<()> {
        let old = r#"
owner_user_id=45
owner_chat_id=56
timezone="Europe/Moscow"
private_cents=4300
private_request_cents=800
reset_day_utc=26
private_history_messages=30
private_model="gpt-6.2-sol"
research_model="gpt-6.1-terra"
decisions_enabled=true
retired_option=true
"#;
        let next = migrate_config(old)?;
        let c: Config = toml::from_str(&next)?;
        assert_eq!(
            (c.owner_user_id, c.owner_chat_id, c.reset_day_utc),
            (45, 56, 26)
        );
        assert_eq!((c.private_cents, c.private_request_cents), (4300, 800));
        assert_eq!(c.timezone, chrono_tz::Europe::Moscow);
        assert_eq!(c.private_model, "gpt-6.3-astra");
        assert_eq!(c.research_model, c.private_model);
        assert!(!c.decisions_enabled && c.memory_enabled());
        assert!(!next.contains("retired_option"));
        let disabled: Config =
            toml::from_str(&migrate_config(&old.replace("messages=30", "messages=0"))?)?;
        assert!(!disabled.memory_enabled());
        Ok(())
    }

    #[test]
    fn prompt_cache_lifetime_defaults_and_migrates() -> Result<()> {
        assert_eq!(Config::default().prompt_cache_ttl.label(), "30m");
        assert!(toml::from_str::<Config>("prompt_cache_ttl = '1d'").is_err());
        let migrated = migrate_config("owner_chat_id=1\nowner_user_id=1\nprompt_cache_ttl='12h'")?;
        assert_eq!(
            toml::from_str::<Config>(&migrated)?
                .prompt_cache_ttl
                .label(),
            "12h"
        );
        Ok(())
    }

    #[test]
    fn monthly_budget_rolls_over_and_validates_allocations() {
        let mut c = Config {
            owner_chat_id: 1,
            owner_user_id: 1,
            ..Config::default()
        };
        c.validate().unwrap();
        let example: Config = toml::from_str(include_str!("../config.example.toml")).unwrap();
        for cfg in [&c, &example] {
            assert_eq!(cfg.budget_cents, 10000);
            assert_eq!(cfg.private_cents, 5000);
            assert_eq!(cfg.private_history_tokens, 1_050_000);
            assert_eq!(cfg.private_model, "gpt-6.3-astra");
            assert_eq!(cfg.reasoning_effort, "medium");
            assert_eq!(cfg.complex_research_effort, "high");
            assert_eq!(cfg.research_parallelism, 3);
            assert_eq!(cfg.routine_effort, "low");
            assert_eq!(cfg.intent_model, "gpt-6-luna");
            assert_eq!(cfg.extract_model, "gpt-6-luna");
        }
        c.research_parallelism = 0;
        assert!(c.validate().is_err());
        c.research_parallelism = 1;
        c.validate().unwrap();
        let stamp = |date: &str| {
            chrono::DateTime::parse_from_rfc3339(date)
                .unwrap()
                .timestamp()
        };
        let march = stamp("2028-03-01T00:00:00Z");
        assert_eq!(c.period(march - 1), (stamp("2028-02-01T00:00:00Z"), march));
        assert_eq!(c.period(march).0, march);
        c.reset_day_utc = 14;
        assert_eq!(c.period(march).0, stamp("2028-02-14T00:00:00Z"));
        c.budget_cents = 4999;
        assert!(c.validate().is_err());
    }
}
