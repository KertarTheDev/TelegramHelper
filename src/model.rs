use crate::{
    Config, Result,
    api::{Api, Failure, decode_image},
    now,
    store::{Store, dm},
};
use rusqlite::params;
use serde_json::{Value, json};
use std::{cell::Cell, time::Duration};

const SEARCH_NANODOLLARS: i64 = 10_000_000;
const TRANSCRIPTION_NANODOLLARS_PER_SECOND: i64 = 75_000;
const IMAGE_GENERATION_RESERVE_MICRODOLLARS: i64 = 100_000;
const IMAGE_EDIT_RESERVE_MICRODOLLARS: i64 = 250_000;

pub fn supports_image_model(model: &str) -> bool {
    matches!(model, "gpt-image-2.5-flare" | "gpt-image-2.5-sunburst")
}

fn image_nanos(usage: &Value) -> Option<i64> {
    let details = &usage["input_tokens_details"];
    let text = details["text_tokens"].as_i64()?;
    let image = details["image_tokens"].as_i64()?;
    let output = usage["output_tokens"].as_i64()?;
    if !(0..=200_000).contains(&text)
        || !(0..=200_000).contains(&image)
        || !(1..=200_000).contains(&output)
    {
        return None;
    }
    // Standard uncached rates for the supported image models.
    Some(text * 5_000 + image * 8_000 + output * 30_000)
}

#[derive(Clone, Copy, Default)]
pub struct CreditEstimate {
    pub nanodollars: i64,
    pub incomplete: bool,
}

#[derive(Clone, Copy)]
pub enum Bucket {
    Private,
    Public,
    Classification,
}
impl Bucket {
    fn name(self) -> &'static str {
        match self {
            Self::Private => "private",
            Self::Public => "public",
            Self::Classification => "classification",
        }
    }
    fn cents(self, c: &Config) -> i64 {
        match self {
            Self::Private => c.private_cents,
            Self::Public => c.public_cents,
            Self::Classification => c.classification_cents,
        }
    }
}

fn remaining_budget(db: &rusqlite::Connection, c: &Config, bucket: Bucket) -> Result<i64> {
    if !(c.period_start..c.period_end).contains(&now()) {
        return Ok(0);
    }
    let blocked: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM notices WHERE key=?1)",
        [format!("credit-{}", c.period_start)],
        |r| r.get(0),
    )?;
    if blocked {
        return Ok(0);
    }
    let used: i64 = db.query_row(
        "SELECT coalesce(sum(micros),0) FROM usage WHERE bucket=?1 AND created>=?2 AND created<?3",
        params![bucket.name(), c.period_start, c.period_end],
        |r| r.get(0),
    )?;
    Ok((bucket.cents(c) * 10_000).saturating_sub(used).max(0))
}

pub fn private_budget_remaining(db: &Store, c: &Config) -> Result<i64> {
    remaining_budget(&db.conn()?, c, Bucket::Private)
}
pub struct Model<'a> {
    pub api: &'a Api,
    pub cfg: &'a Config,
    pub db: &'a Store,
    estimate: Cell<CreditEstimate>,
}

struct Pricing {
    ceiling_input: i64,
    ceiling_output: i64,
    input: i64,
    cached: i64,
    output: i64,
}
fn rates(model: &str) -> Option<Pricing> {
    // Ceilings are in microdollars per token and stay conservative for the ledger.
    // Standard-rate estimates are in nanodollars per token.
    let (ceiling_input, ceiling_output, input, cached, output) = match model {
        "gpt-6-luna" => (1, 2, 100, 10, 500),
        "gpt-6.1-terra" => (2, 6, 1_000, 50, 5_000),
        "gpt-6.2-sol" => (3, 12, 2_000, 100, 10_000),
        "gpt-6.2-astra" => (9, 45, 8_000, 400, 40_000),
        _ => return None,
    };
    Some(Pricing {
        ceiling_input,
        ceiling_output,
        input,
        cached,
        output,
    })
}
fn estimate_responses(p: &Pricing, usage: &Value, search_calls: i64) -> CreditEstimate {
    let search_cost = search_calls * SEARCH_NANODOLLARS;
    match (
        usage["input_tokens"].as_i64(),
        usage["output_tokens"].as_i64(),
    ) {
        (Some(input), Some(output))
            if (0..=2_000_000).contains(&input) && (0..=200_000).contains(&output) =>
        {
            let cached = usage["input_tokens_details"]["cached_tokens"]
                .as_i64()
                .unwrap_or(0)
                .clamp(0, input);
            CreditEstimate {
                nanodollars: search_cost
                    + (input - cached) * p.input
                    + cached * p.cached
                    + output * p.output,
                incomplete: false,
            }
        }
        _ => CreditEstimate {
            nanodollars: search_cost,
            incomplete: true,
        },
    }
}
fn search_calls(response: &Value) -> i64 {
    response["output"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|item| {
            item["type"] == "web_search_call"
                && (item["action"]["type"] == "search"
                    || (item["action"]["type"].is_null() && item["status"] == "completed"))
        })
        .count() as i64
}

impl<'a> Model<'a> {
    pub fn new(api: &'a Api, cfg: &'a Config, db: &'a Store) -> Self {
        Self {
            api,
            cfg,
            db,
            estimate: Cell::default(),
        }
    }
    pub fn take_estimate(&self) -> CreditEstimate {
        self.estimate.take()
    }
    fn add_estimate(&self, usage: CreditEstimate) {
        let prior = self.estimate.get();
        self.estimate.set(CreditEstimate {
            nanodollars: prior.nanodollars.saturating_add(usage.nanodollars),
            incomplete: prior.incomplete || usage.incomplete,
        });
    }
    fn handle_request_failure(
        &self,
        id: i64,
        err: &(dyn std::error::Error + Send + Sync + 'static),
    ) -> Result<()> {
        if err
            .downcast_ref::<Failure>()
            .is_some_and(Failure::definitely_rejected)
        {
            self.charge(id, 0)?;
        } else {
            self.add_estimate(CreditEstimate {
                incomplete: true,
                ..CreditEstimate::default()
            });
        }
        self.provider_error(err)
    }
    fn reserve(&self, bucket: Bucket, micros: i64) -> Result<i64> {
        let c = self.cfg;
        let mut db = self.db.conn()?;
        let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        if remaining_budget(&tx, c, bucket)? < micros {
            let key = format!("budget-{}-{}", bucket.name(), c.period_start);
            if tx.execute(
                "INSERT OR IGNORE INTO notices VALUES(?1,?2)",
                params![key, now()],
            )? == 1
            {
                dm(
                    &tx,
                    c,
                    &key,
                    1,
                    &format!(
                        "Helper paused {} API work. Check the configured allocation and Pro credit period.",
                        bucket.name()
                    ),
                )?;
            }
            tx.commit()?;
            return Err(Box::new(AllocationUnavailable));
        }
        tx.execute(
            "INSERT INTO usage(bucket,micros,created,period_end) VALUES(?1,?2,?3,?4)",
            params![bucket.name(), micros, now(), c.period_end],
        )?;
        let id = tx.last_insert_rowid();
        tx.commit()?;
        Ok(id)
    }
    fn charge(&self, id: i64, micros: i64) -> Result<()> {
        self.db.conn()?.execute(
            "UPDATE usage SET micros=?2 WHERE id=?1",
            params![id, micros],
        )?;
        Ok(())
    }
    fn provider_error(&self, err: &(dyn std::error::Error + Send + Sync + 'static)) -> Result<()> {
        if err
            .downcast_ref::<Failure>()
            .is_some_and(|f| f.code == "API credit exhausted")
        {
            let mut db = self.db.conn()?;
            let tx = db.transaction()?;
            let key = format!("credit-{}", self.cfg.period_start);
            if tx.execute(
                "INSERT OR IGNORE INTO notices VALUES(?1,?2)",
                params![key, now()],
            )? == 1
            {
                dm(
                    &tx,
                    self.cfg,
                    &key,
                    1,
                    "OpenAI rejected requests for credit or spend limits. Confirm the grant and configure the next credit period before resuming paid work.",
                )?;
            }
            tx.commit()?;
        }
        Ok(())
    }
    pub async fn request(
        &self,
        bucket: Bucket,
        model: &str,
        prompt: &str,
        input: Value,
        mode: Mode,
    ) -> Result<Value> {
        let pricing = rates(model).ok_or("model has no local pricing ceiling")?;
        let search = matches!(mode, Mode::Search);
        // Responses accepts plain text or an array of typed input items.
        let input = match mode {
            Mode::Image { .. } if input.is_array() => input,
            Mode::Image { .. } => return Err("image requests require typed input items".into()),
            _ => match input {
                Value::String(_) => input,
                data => Value::String(data.to_string()),
            },
        };
        let max_output = if matches!(mode, Mode::Schema(_)) {
            500
        } else if matches!(bucket, Bucket::Private) {
            1800
        } else {
            1100
        };
        let input_ceiling = if search {
            140000
        } else if let Mode::Image { text_bytes } = mode {
            32000 + text_bytes as i64
        } else {
            (input.to_string().len() + prompt.len() + 4096) as i64
        };
        let tool_ceiling = if search { 50000 } else { 0 };
        let worst = input_ceiling * pricing.ceiling_input
            + max_output * pricing.ceiling_output
            + tool_ceiling;
        let mut body = json!({"model":model,"instructions":prompt,"input":input,"store":false,"reasoning":{"effort":"low"},"max_output_tokens":max_output});
        match mode {
            Mode::Search => {
                // Live internet access is the hosted tool's default. Ask for a
                // search in the prompt and validate its evidence on return.
                body["tools"] = json!([{"type":"web_search"}]);
                body["max_tool_calls"] = json!(1);
                body["instructions"] = json!(format!(
                    "{prompt}\nUse the web search tool for the current request and cite the sources you used."
                ));
            }
            Mode::Schema(schema) => {
                body["text"] = json!({"format":{"type":"json_schema","name":"helper_result","schema":schema,"strict":true}})
            }
            Mode::Text | Mode::Image { .. } => {}
        }
        let mut attempt = 0;
        loop {
            attempt += 1;
            let id = self.reserve(bucket, worst)?;
            match self.api.oa("responses", body.clone()).await {
                Ok(res) => {
                    let usage = &res["usage"];
                    self.add_estimate(estimate_responses(
                        &pricing,
                        usage,
                        if search { search_calls(&res) } else { 0 },
                    ));
                    if let (Some(i), Some(o)) = (
                        usage["input_tokens"].as_i64(),
                        usage["output_tokens"].as_i64(),
                    ) && (0..=2_000_000).contains(&i)
                        && (0..=200_000).contains(&o)
                    {
                        self.charge(
                            id,
                            i * pricing.ceiling_input + o * pricing.ceiling_output + tool_ceiling,
                        )?;
                    }
                    check_response_status(&res)?;
                    return Ok(res);
                }
                Err(err) => {
                    self.handle_request_failure(id, err.as_ref())?;
                    if let Some(failure) = err.downcast_ref::<Failure>() {
                        // Only an explicit tool-definition rejection can
                        // trigger the legacy tool. Reserve again before sending it.
                        if search && attempt == 1 && failure.web_tool_rejected() {
                            body["tools"] = json!([{"type":"web_search_preview"}]);
                            continue;
                        }
                        if !search
                            && failure.status == 429
                            && failure.code != "API credit exhausted"
                            && attempt < 3
                            && failure.delay.unwrap_or(2) <= 10
                        {
                            tokio::time::sleep(Duration::from_secs(
                                failure.delay.unwrap_or(attempt * 2),
                            ))
                            .await;
                            continue;
                        }
                    }
                    return Err(err);
                }
            }
        }
    }
    pub async fn transcription(&self, bytes: Vec<u8>, duration: i64) -> Result<String> {
        if self.cfg.transcribe_model != "gpt-transcribe" {
            return Err("unsupported file transcription model".into());
        }
        let id = self.reserve(
            Bucket::Private,
            (duration.max(1) * 50_000).div_euclid(60) + 1000,
        )?;
        let res = self.api.transcribe(&self.cfg.transcribe_model, bytes).await;
        if let Err(err) = &res {
            self.handle_request_failure(id, err.as_ref())?;
        }
        let value = res?;
        self.add_estimate(CreditEstimate {
            nanodollars: duration.max(1) * TRANSCRIPTION_NANODOLLARS_PER_SECOND,
            incomplete: false,
        });
        Ok(value["text"]
            .as_str()
            .filter(|s| !s.trim().is_empty() && s.len() <= 12_000)
            .ok_or("invalid or oversized transcript")?
            .to_owned())
    }
    pub async fn create_image(&self, prompt: &str, source: Option<Vec<u8>>) -> Result<String> {
        let worst = if source.is_some() {
            IMAGE_EDIT_RESERVE_MICRODOLLARS
        } else {
            IMAGE_GENERATION_RESERVE_MICRODOLLARS
        };
        let id = self.reserve(Bucket::Private, worst)?;
        let result = self.api.image(&self.cfg.image_model, prompt, source).await;
        if let Err(err) = &result {
            self.handle_request_failure(id, err.as_ref())?;
        }
        let result = result?;
        if let Some(cost) = image_nanos(&result["usage"]) {
            self.charge(id, (cost + 999) / 1000)?;
            self.add_estimate(CreditEstimate {
                nanodollars: cost,
                incomplete: false,
            });
        } else {
            self.add_estimate(CreditEstimate {
                incomplete: true,
                ..CreditEstimate::default()
            });
        }
        let images = result["data"].as_array().filter(|images| images.len() == 1);
        let encoded = images
            .and_then(|images| images[0]["b64_json"].as_str())
            .ok_or(ResponseIssue("OpenAI did not return one image"))?;
        decode_image(encoded)
            .map_err(|_| ResponseIssue("OpenAI returned an invalid or oversized JPEG"))?;
        Ok(encoded.to_owned())
    }
    pub async fn moderation(&self, input: &str) -> Result<bool> {
        let value = self
            .api
            .oa(
                "moderations",
                json!({"model":self.cfg.moderation_model,"input":input}),
            )
            .await?;
        value["results"][0]["flagged"]
            .as_bool()
            .ok_or_else(|| "invalid moderation result".into())
    }
}

#[derive(Debug)]
pub struct AllocationUnavailable;
impl std::fmt::Display for AllocationUnavailable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(
            "OpenAI allocation unavailable. Check the credit period or the budget in /status.",
        )
    }
}
impl std::error::Error for AllocationUnavailable {}

#[derive(Debug)]
pub struct ResponseIssue(pub &'static str);
impl std::fmt::Display for ResponseIssue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}
impl std::error::Error for ResponseIssue {}
fn check_response_status(response: &Value) -> Result<()> {
    match response["status"].as_str() {
        Some("completed") => Ok(()),
        Some("incomplete") => {
            let issue = match response["incomplete_details"]["reason"].as_str() {
                Some("max_output_tokens") => "OpenAI reached the output token limit",
                Some("content_filter") => "OpenAI interrupted the response with its content filter",
                _ => "OpenAI returned an incomplete response",
            };
            Err(Box::new(ResponseIssue(issue)))
        }
        _ => Err(Box::new(ResponseIssue(
            "OpenAI did not complete the response",
        ))),
    }
}
pub enum Mode {
    Search,
    Schema(Value),
    Text,
    Image { text_bytes: usize },
}
pub fn output(result: &Value) -> Result<&Value> {
    let parts = result["output"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|item| item["type"] == "message")
        .filter_map(|o| o["content"].as_array())
        .flatten();
    let mut issue = "OpenAI returned no usable text";
    for part in parts {
        if part["type"] == "output_text"
            && part["text"].as_str().is_some_and(|t| !t.trim().is_empty())
        {
            return Ok(part);
        }
        if part["type"] == "refusal" {
            issue = "OpenAI declined the request";
        }
    }
    Err(Box::new(ResponseIssue(issue)))
}
pub fn schema(fields: Value, required: &[&str]) -> Value {
    json!({"type":"object","properties":fields,"required":required,"additionalProperties":false})
}
// Strip links, addresses, handles and likely phone/account numbers before web search.
pub fn search_text(text: &str) -> String {
    text.split_whitespace()
        .map(|word| {
            let lower = word.to_ascii_lowercase();
            if lower.contains("://")
                || lower.contains("t.me/")
                || lower.starts_with("www.")
                || word.contains('@')
                || word.bytes().filter(u8::is_ascii_digit).count() >= 7
            {
                "[redacted]"
            } else {
                word
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(1800)
        .collect()
}
pub fn cited(result: &Value) -> Result<(String, Vec<Value>)> {
    if !result["output"].as_array().is_some_and(|items| {
        items
            .iter()
            .any(|o| o["type"] == "web_search_call" && o["status"] == "completed")
    }) {
        return Err("no completed web search".into());
    }
    let part = output(result)?;
    let text = part["text"].as_str().ok_or("missing answer text")?;
    let offsets: Vec<usize> = std::iter::once(0)
        .chain(text.chars().scan(0, |count, c| {
            *count += c.len_utf16();
            Some(*count)
        }))
        .collect();
    if offsets.last().copied().unwrap_or(0) > 3950 {
        return Err("researched answer exceeds Telegram limit".into());
    }
    let mut entities = Vec::new();
    let mut end = 0;
    let mut annotations: Vec<&Value> = part["annotations"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|a| a["type"] == "url_citation")
        .collect();
    annotations.sort_by_key(|a| a["start_index"].as_u64());
    for a in annotations {
        let Some(start) = a["start_index"]
            .as_u64()
            .and_then(|n| offsets.get(n as usize))
            .copied()
        else {
            continue;
        };
        let Some(stop) = a["end_index"]
            .as_u64()
            .and_then(|n| offsets.get(n as usize))
            .copied()
        else {
            continue;
        };
        let Some(url) = a["url"].as_str().and_then(|u| reqwest::Url::parse(u).ok()) else {
            continue;
        };
        if start < end
            || stop <= start
            || !matches!(url.scheme(), "https" | "http")
            || url.host_str().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
        {
            continue;
        }
        end = stop;
        entities.push(
            json!({"type":"text_link","offset":start,"length":stop-start,"url":url.as_str()}),
        );
    }
    if entities.is_empty() {
        return Err("no usable search citations".into());
    }
    Ok((text.into(), entities))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn citations_are_validated_and_converted_to_utf16() -> Result<()> {
        let response = json!({"output":[{"type":"web_search_call","status":"completed"},{"type":"message","content":[{"type":"output_text","text":"🙂источник","annotations":[{"type":"url_citation","start_index":1,"end_index":9,"url":"https://example.com"},{"type":"url_citation","start_index":0,"end_index":1,"url":"file:///tmp/x"}]}]}]});
        let (_, entities) = cited(&response)?;
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0]["offset"], 2);
        assert_eq!(entities[0]["length"], 8);
        assert!(cited(&json!({"output":[]})).is_err());
        Ok(())
    }
    #[test]
    fn estimate_uses_cached_rates_and_counts_only_billable_search_actions() {
        let pricing = rates("gpt-6.2-sol").unwrap();
        let response = json!({
            "usage":{"input_tokens":100,"input_tokens_details":{"cached_tokens":40},"output_tokens":20},
            "output":[{"type":"web_search_call","action":{"type":"search"}},{"type":"web_search_call","action":{"type":"open_page"}}],
        });
        let estimate = estimate_responses(&pricing, &response["usage"], search_calls(&response));
        assert_eq!(estimate.nanodollars, 10_324_000);
        assert!(!estimate.incomplete);
        let missing = estimate_responses(&pricing, &Value::Null, search_calls(&response));
        assert_eq!(missing.nanodollars, SEARCH_NANODOLLARS);
        assert!(missing.incomplete);
    }
    #[test]
    fn budget_reservations_persist_and_hold_capacity() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("helper-budget-test-{}", crate::nonce()?));
        std::fs::create_dir(&dir)?;
        let result = (|| -> Result<()> {
            let db = Store::new(dir.join("test.sqlite"))?;
            let config = Config {
                private_cents: 1,
                period_start: now() - 5,
                period_end: now() + 100,
                ..Config::default()
            };
            let api = Api::new("dummy".into(), "dummy".into())?;
            let model = Model::new(&api, &config, &db);
            let id = model.reserve(Bucket::Private, 7000)?;
            assert!(model.reserve(Bucket::Private, 4000).is_err());
            model.charge(id, 5000)?;
            assert!(model.reserve(Bucket::Private, 4000).is_ok());
            assert!(model.reserve(Bucket::Private, 1200).is_err());
            Ok(())
        })();
        std::fs::remove_dir_all(dir)?;
        result
    }
}
