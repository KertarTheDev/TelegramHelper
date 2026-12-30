mod api;
mod app;
mod formatting;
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
    channel_id: i64,
    discussion_id: i64,
    public_enabled: bool,
    decisions_enabled: bool,
    timezone: Tz,
    budget_cents: i64,
    reset_day_utc: u32,
    period_start: i64,
    period_end: i64,
    private_cents: i64,
    private_request_cents: i64,
    public_request_cents: i64,
    public_cents: i64,
    classification_cents: i64,
    private_history_messages: i64,
    intent_model: String,
    context_model: String,
    research_model: String,
    private_model: String,
    vision_model: String,
    image_model: String,
    transcribe_model: String,
    extract_model: String,
    moderation_model: String,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            owner_user_id: 0,
            owner_chat_id: 0,
            channel_id: 0,
            discussion_id: 0,
            public_enabled: false,
            decisions_enabled: true,
            timezone: chrono_tz::UTC,
            budget_cents: 10000,
            reset_day_utc: 1,
            period_start: 0,
            period_end: 0,
            private_cents: 5000,
            private_request_cents: 1000,
            public_request_cents: 50,
            public_cents: 3500,
            classification_cents: 1500,
            private_history_messages: 30,
            intent_model: "gpt-6-luna".into(),
            context_model: "gpt-6-luna".into(),
            research_model: "gpt-6.1-terra".into(),
            private_model: "gpt-6.2-sol".into(),
            vision_model: "gpt-6.1-terra".into(),
            image_model: "gpt-image-2.5-flare".into(),
            transcribe_model: "gpt-transcribe".into(),
            extract_model: "gpt-6-luna".into(),
            moderation_model: "omni-moderation-latest".into(),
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

    fn validate(&self) -> Result<()> {
        if !model::supports_image_model(&self.image_model) {
            return Err("image_model has no local pricing profile".into());
        }
        if !(0..=30).contains(&self.private_history_messages) {
            return Err("private_history_messages must be between 0 and 30".into());
        }
        if !(1..=2500).contains(&self.private_request_cents)
            || !(1..=2500).contains(&self.public_request_cents)
        {
            return Err("invalid per-request budget limits".into());
        }
        let caps = [
            self.private_cents,
            self.public_cents,
            self.classification_cents,
        ];
        if self.owner_user_id <= 0
            || self.owner_chat_id <= 0
            || !(1..=28).contains(&self.reset_day_utc)
            || ((self.period_start, self.period_end) != (0, 0)
                && self.period_end <= self.period_start)
            || !(1..=i64::MAX / 10000).contains(&self.budget_cents)
            || caps.iter().any(|n| !(0..=self.budget_cents).contains(n))
            || caps.iter().sum::<i64>() > self.budget_cents
            || (self.public_enabled
                && (self.channel_id >= 0
                    || self.discussion_id >= 0
                    || self.channel_id == self.discussion_id))
        {
            return Err(
                "invalid owner, public chat, credit period, or budget configuration".into(),
            );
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
    Err("usage: helper [run|doctor|discover owner|discover public]".into())
}
fn load_config() -> Result<Config> {
    let raw = fs::read_to_string(path("HELPER_CONFIG", "/etc/helper/config.toml"))?;
    let cfg: Config = toml::from_str(&raw).map_err(|_| "invalid Helper TOML configuration")?;
    cfg.validate()?;
    Ok(cfg)
}

fn fingerprint(text: &str) -> String {
    use sha2::{Digest, Sha256};
    {
        use base64::Engine;
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(Sha256::digest(text.as_bytes()))
    }
}

#[cfg(test)]
mod budget_tests {
    use super::*;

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
            assert_eq!(cfg.public_cents + cfg.classification_cents, 5000);
            assert!(cfg.private_history_messages >= 25);
        }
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
        c.budget_cents = 9999;
        assert!(c.validate().is_err());
    }
}
