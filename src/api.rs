use crate::{Config, Result};
use base64::{Engine, engine::general_purpose::STANDARD};
use reqwest::{
    Client, RequestBuilder,
    multipart::{Form, Part},
};
use serde_json::{Value, json};
use std::{
    fmt,
    time::{Duration, SystemTime},
};

#[derive(Clone)]
pub struct Api {
    client: Client,
    research_client: Client,
    callback_slots: std::sync::Arc<tokio::sync::Semaphore>,
    telegram: String,
    telegram_base: String,
    openai: String,
    openai_base: String,
}
#[derive(Debug)]
pub struct Failure {
    pub status: u16,
    pub delay: Option<u64>,
    pub code: &'static str,
    request_id: Option<String>,
}
const WEB_TOOL_REJECTED: &str = "web tool definition rejected";
const IMAGE_OUTPUT_LIMIT: usize = 3_000_000;
pub const PHOTO_INPUT_LIMIT: usize = 5_000_000;

pub fn is_jpeg(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0xff, 0xd8, 0xff])
}

pub fn decode_image(encoded: &str) -> Result<Vec<u8>> {
    if encoded.len() > IMAGE_OUTPUT_LIMIT.div_ceil(3) * 4 {
        return Err("generated image exceeds Telegram delivery limit".into());
    }
    let bytes = STANDARD.decode(encoded)?;
    if !is_jpeg(&bytes) || bytes.len() > IMAGE_OUTPUT_LIMIT {
        return Err("invalid generated JPEG".into());
    }
    Ok(bytes)
}
impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.status == 0 {
            f.write_str(self.code)
        } else {
            write!(f, "{} (HTTP {})", self.code, self.status)?;
            if let Some(id) = &self.request_id {
                write!(f, " [request {id}]")?;
            }
            Ok(())
        }
    }
}
impl std::error::Error for Failure {}
impl Failure {
    pub fn definitely_rejected(&self) -> bool {
        matches!(
            self.status,
            400 | 401 | 403 | 404 | 405 | 413 | 415 | 422 | 429
        )
    }
}

impl Api {
    pub fn new(telegram: String, openai: String) -> Result<Self> {
        let client = || {
            Client::builder()
                .connect_timeout(Duration::from_secs(8))
                .redirect(reqwest::redirect::Policy::none())
                .no_proxy()
                .retry(reqwest::retry::never())
        };
        Ok(Self {
            // Keep the connect timeout and TCP keepalives. A non-streamed
            // generation may stay silent until the entire response is ready.
            research_client: client().build()?,
            callback_slots: std::sync::Arc::new(tokio::sync::Semaphore::new(8)),
            client: client().timeout(Duration::from_secs(90)).build()?,
            telegram,
            telegram_base: "https://api.telegram.org".into(),
            openai,
            openai_base: "https://api.openai.com/v1".into(),
        })
    }
    // The spinner acknowledgement is ephemeral. Do not hold the control
    // worker or durable outbox while waiting for its network round trip.
    pub async fn acknowledge_callback(&self, payload: Value) {
        let Ok(permit) = self.callback_slots.clone().acquire_owned().await else {
            return;
        };
        let api = self.clone();
        tokio::spawn(async move {
            let _permit = permit;
            let _ = tokio::time::timeout(
                Duration::from_secs(5),
                api.tg("answerCallbackQuery", payload),
            )
            .await;
        });
    }
    pub async fn tg(&self, method: &str, payload: Value) -> Result<Value> {
        let req = self
            .client
            .post(format!(
                "{}/bot{}/{method}",
                self.telegram_base, self.telegram
            ))
            .json(&payload);
        telegram_result(response(req).await?)
    }
    pub async fn send_media(&self, method: &str, payload: &Value) -> Result<Value> {
        let encoded = payload["image"].as_str().ok_or("missing media")?;
        let (bytes, field, filename, mime) = match method {
            "sendPhoto" => (decode_image(encoded)?, "photo", "helper.jpg", "image/jpeg"),
            "sendVoice" if encoded.len() <= 2_000_000 => (
                STANDARD.decode(encoded)?,
                "voice",
                "reply.mp3",
                "audio/mpeg",
            ),
            "sendDocument" if encoded.len() <= 350_000 => (
                STANDARD.decode(encoded)?,
                "document",
                "transcript.txt",
                "text/plain",
            ),
            _ => return Err("unsupported media delivery".into()),
        };
        let chat = payload["chat_id"]
            .as_i64()
            .ok_or("missing photo destination")?;
        let caption = payload["caption"].as_str().ok_or("missing photo caption")?;
        let mut form = Form::new()
            .text("chat_id", chat.to_string())
            .text("caption", caption.to_owned())
            .part(
                field,
                Part::bytes(bytes).file_name(filename).mime_str(mime)?,
            );
        if let Some(topic) = payload["message_thread_id"].as_i64() {
            form = form.text("message_thread_id", topic.to_string());
        }
        if let Some(markup) = payload.get("reply_markup") {
            form = form.text("reply_markup", markup.to_string());
        }
        let req = self
            .client
            .post(format!(
                "{}/bot{}/{method}",
                self.telegram_base, self.telegram
            ))
            .multipart(form);
        telegram_result(response(req).await?)
    }
    pub async fn image(
        &self,
        model: &str,
        quality: &str,
        prompt: &str,
        source: Option<Vec<u8>>,
    ) -> Result<Value> {
        let mut request = self
            .client
            .post(format!(
                "{}/images/{}",
                self.openai_base,
                if source.is_some() {
                    "edits"
                } else {
                    "generations"
                }
            ))
            .bearer_auth(&self.openai)
            .timeout(Duration::from_secs(150));
        let common = [
            ("model", model),
            ("prompt", prompt),
            ("size", "1024x1024"),
            ("quality", quality),
            ("output_format", "jpeg"),
        ];
        if let Some(source) = source {
            let mut form = Form::new()
                .text("n", "1")
                .text("output_compression", "80")
                .part(
                    "image",
                    Part::bytes(source)
                        .file_name("input.jpg")
                        .mime_str("image/jpeg")?,
                );
            for (key, value) in common {
                form = form.text(key, value.to_owned());
            }
            request = request.multipart(form);
        } else {
            let mut body = json!({"n":1, "output_compression":80});
            for (key, value) in common {
                body[key] = json!(value);
            }
            request = request.json(&body);
        }
        response(request).await
    }
    pub async fn research_response(&self, endpoint: &str, payload: Value) -> Result<Value> {
        response(
            self.research_client
                .post(format!("{}/{endpoint}", self.openai_base))
                .bearer_auth(&self.openai)
                .json(&payload),
        )
        .await
    }
    pub async fn oa(&self, endpoint: &str, payload: Value) -> Result<Value> {
        response(
            self.client
                .post(format!("{}/{endpoint}", self.openai_base))
                .bearer_auth(&self.openai)
                .json(&payload),
        )
        .await
    }
    #[cfg(test)]
    pub fn use_mock_telegram(&mut self, base: String) {
        self.telegram_base = base;
    }
    #[cfg(test)]
    pub fn use_mock_openai(&mut self, base: String) {
        self.openai_base = base;
    }
    pub async fn check_telegram(&self) -> Result<()> {
        self.tg("getMe", json!({})).await?;
        let webhook = self.tg("getWebhookInfo", json!({})).await?;
        if webhook["url"].as_str() != Some("") {
            return Err("remove the configured Telegram webhook before polling".into());
        }
        Ok(())
    }
    pub async fn doctor(&self, c: &Config) -> Result<()> {
        let models = [
            &c.intent_model,
            &c.context_model,
            &c.research_model,
            &c.private_model,
            &c.vision_model,
            &c.image_model,
            &c.transcribe_model,
            &c.extract_model,
        ];
        let mut distinct = std::collections::HashSet::new();
        for model in models {
            if !model
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
                || model.is_empty()
            {
                return Err("invalid model identifier".into());
            }
            if distinct.insert(model) {
                response(
                    self.client
                        .get(format!("https://api.openai.com/v1/models/{model}"))
                        .bearer_auth(&self.openai),
                )
                .await?;
            }
        }
        Ok(())
    }
    pub async fn download(&self, id: &str, cap: usize) -> Result<Vec<u8>> {
        let f = self.tg("getFile", json!({"file_id":id})).await?;
        if f["file_size"].as_u64().is_some_and(|n| n > cap as u64) {
            return Err("media exceeds file limit".into());
        }
        let file = f["file_path"]
            .as_str()
            .filter(|p| {
                !p.is_empty()
                    && p.split('/').all(|part| {
                        !part.is_empty()
                            && part != ".."
                            && part
                                .bytes()
                                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
                    })
            })
            .ok_or("invalid Telegram file path")?;
        let req = self.client.get(format!(
            "{}/file/bot{}/{file}",
            self.telegram_base, self.telegram
        ));
        let resp = transport(req).await?;
        if !resp.status().is_success() {
            return Err("Telegram media download rejected".into());
        }
        bounded(resp, cap).await
    }
    pub async fn transcribe(&self, model: &str, bytes: Vec<u8>, format: &str) -> Result<Value> {
        let audio = Part::bytes(bytes).file_name(format!("recording.{format}"));
        let form = Form::new()
            .text("model", model.to_owned())
            .part("file", audio);
        response(
            self.client
                .post(format!("{}/audio/transcriptions", self.openai_base))
                .bearer_auth(&self.openai)
                .multipart(form),
        )
        .await
    }
}
fn telegram_result(result: Value) -> Result<Value> {
    if result["ok"] != true {
        return Err("invalid Telegram response".into());
    }
    Ok(result["result"].clone())
}
async fn transport(req: RequestBuilder) -> Result<reqwest::Response> {
    req.send().await.map_err(|_| {
        Box::new(Failure {
            status: 0,
            delay: None,
            code: "network outcome unknown",
            request_id: None,
        }) as _
    })
}
async fn bounded(mut resp: reqwest::Response, cap: usize) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    while let Some(chunk) = resp.chunk().await.map_err(|_| "incomplete HTTP response")? {
        if chunk.len() > cap.saturating_sub(bytes.len()) {
            return Err("HTTP body exceeds limit".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}
async fn response(req: RequestBuilder) -> Result<Value> {
    let resp = transport(req).await?;
    let status = resp.status().as_u16();
    let delay = resp
        .headers()
        .get("retry-after")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| {
            v.parse().ok().or_else(|| {
                httpdate::parse_http_date(v).ok().map(|t| {
                    t.duration_since(SystemTime::now())
                        .unwrap_or_default()
                        .as_secs()
                })
            })
        });
    let request_id = if (200..300).contains(&status) {
        None
    } else {
        resp.headers()
            .get("x-request-id")
            .and_then(|v| v.to_str().ok())
            .filter(|id| {
                id.strip_prefix("req_").is_some_and(|suffix| {
                    (16..=64).contains(&suffix.len())
                        && suffix.bytes().all(|b| b.is_ascii_hexdigit())
                })
            })
            .map(str::to_owned)
    };
    let data = bounded(resp, 4 * 1024 * 1024).await?;
    let value: Value = serde_json::from_slice(&data).unwrap_or(Value::Null);
    if !(200..300).contains(&status) {
        let code = if status == 400
            && value["description"]
                .as_str()
                .is_some_and(|message| message.starts_with("Bad Request: message is not modified"))
        {
            "Telegram message is not modified"
        } else {
            safe_rejection(status, &value["error"])
        };
        return Err(Box::new(Failure {
            status,
            delay: value["parameters"]["retry_after"].as_u64().or(delay),
            code,
            request_id,
        }));
    }
    if value.is_null() {
        return Err("invalid API response".into());
    }
    Ok(value)
}

fn safe_rejection(status: u16, error: &Value) -> &'static str {
    match error["code"].as_str() {
        Some(
            "credit_balance_exhausted" | "api_key_spend_limit_exceeded" | "insufficient_quota",
        ) => return "API credit exhausted",
        Some("model_not_found") => return "model unavailable to this project",
        Some("context_length_exceeded") => return "model context limit exceeded",
        Some("invalid_json_schema") => return "structured output schema rejected",
        _ => {}
    }
    match status {
        400 | 422 => match error["param"].as_str() {
            Some("model") => "model parameter rejected",
            Some("input") => "input format rejected",
            Some("reasoning" | "reasoning.effort") => "model reasoning setting rejected",
            Some("text.format" | "text.format.schema") => "structured output setting rejected",
            Some("tools" | "tools[0]" | "tools.0" | "tools[0].type" | "tools.0.type") => {
                WEB_TOOL_REJECTED
            }
            Some("tools[0].external_web_access" | "tools.0.external_web_access") => {
                "web tool live access setting rejected"
            }
            Some("tool_choice" | "tool_choice.type") => "tool_choice rejected",
            Some("max_tool_calls") => "max_tool_calls rejected",
            Some("max_output_tokens") => "output token limit rejected",
            _ => "request parameters rejected",
        },
        401 => "API authentication failed",
        403 => "API permission denied",
        404 => "API endpoint or resource unavailable",
        429 => "API rate limited",
        500..600 => "API server error",
        _ => "API request failed",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Read, Write},
        net::TcpListener,
    };

    #[test]
    fn web_search_rejections_name_the_parameter_without_echoing_provider_text() {
        for (parameter, expected) in [
            ("tools[0].type", "web tool definition rejected"),
            (
                "tools.0.external_web_access",
                "web tool live access setting rejected",
            ),
            ("tool_choice", "tool_choice rejected"),
            ("max_tool_calls", "max_tool_calls rejected"),
            ("private sentinel", "request parameters rejected"),
        ] {
            let body = json!({"param":parameter,"message":"private sentinel"});
            assert_eq!(safe_rejection(400, &body), expected);
        }
    }

    #[tokio::test]
    async fn quota_failure_is_sanitized_and_retry_hint_is_parsed() -> Result<()> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let address = listener.local_addr()?;
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0; 1024];
            let _ = stream.read(&mut request).unwrap();
            let body =
                r#"{"error":{"code":"credit_balance_exhausted","message":"secret sentinel"}} "#;
            write!(stream,"HTTP/1.1 429 Too Many Requests\r\nContent-Length: {}\r\nRetry-After: 7\r\nX-Request-Id: req_abcdef0123456789\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
        });
        let failure = response(Client::new().get(format!("http://{address}/")))
            .await
            .unwrap_err();
        assert!(!failure.to_string().contains("sentinel"));
        assert!(failure.to_string().contains("req_abcdef0123456789"));
        let failure = failure.downcast_ref::<Failure>().unwrap();
        assert_eq!(failure.code, "API credit exhausted");
        assert_eq!(failure.delay, Some(7));
        server.join().unwrap();
        Ok(())
    }
}
