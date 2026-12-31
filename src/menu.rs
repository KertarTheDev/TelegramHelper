use crate::{
    Config, Result,
    api::{Api, Failure},
    model::Model,
    store::{Job, Store, dm_payload, private_topic, send},
};
use rusqlite::OptionalExtension;
use serde_json::{Value, json};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Prompt {
    Research,
    Analyze,
    Draw,
    Edit,
    Note,
    Transcribe,
    Remind,
}

impl Prompt {
    pub(crate) fn question(self) -> &'static str {
        match self {
            Self::Research => {
                "What should I research? Include any dates, location or budget that matter."
            }
            Self::Analyze => {
                "Send a photo with an optional question, or ask about the latest photo in this topic."
            }
            Self::Draw => "What should I draw? Describe the subject and style.",
            Self::Edit => {
                "What should I change in the latest photo? You can also send a new photo with instructions in the caption."
            }
            Self::Note => "Reply with text or a voice message to turn into a short note.",
            Self::Transcribe => "Reply with a voice message or audio file for a transcript only.",
            Self::Remind => "What should I remind you about, and when?",
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Action {
    Ask(Prompt),
    Help,
    New,
    Reminders,
    Status,
}

// Keep the wire names stable so previously delivered keyboards still work.
use Action::*;
use Prompt::*;
const SHORTCUTS: &[(&str, &str, Action)] = &[
    ("research", "🔎 Research", Ask(Research)),
    ("photo", "📷 Analyze photo", Ask(Analyze)),
    ("draw", "🎨 Create image", Ask(Draw)),
    ("edit", "🖌️ Edit photo", Ask(Edit)),
    ("note", "📝 Make a note", Ask(Note)),
    ("transcribe", "🎙️ Transcribe", Ask(Transcribe)),
    ("remind", "⏰ Set reminder", Ask(Remind)),
    ("reminders", "📋 Reminders", Reminders),
    ("status", "📊 Status", Status),
    ("new", "💬 New topic", New),
];

// Keep "draw" in callbacks and saved prompt keys, but advertise the existing
// /image command so the same entry also accepts an inline description.
fn command_name(name: &str) -> &str {
    match name {
        "draw" => "image",
        _ => name,
    }
}

fn native_commands() -> Value {
    Value::Array(
        SHORTCUTS
            .iter()
            .map(|&(name, label, _)| json!({"command":command_name(name),"description":label}))
            .collect(),
    )
}

// Re-read both settings on restart or after an ambiguous response. Never
// fall back to Telegram's global scope if the owner chat is unavailable.
async fn sync_commands(api: &Api, chat_id: i64) -> Result<()> {
    let target = json!({"chat_id":chat_id});
    let chat = api.tg("getChat", target.clone()).await?;
    if chat["id"] != chat_id || chat["type"] != "private" {
        return Err("unexpected Telegram menu destination".into());
    }
    let scope = json!({"type":"chat","chat_id":chat_id});
    let commands = native_commands();
    let current = api.tg("getMyCommands", json!({"scope":scope})).await?;
    if !current.is_array() {
        return Err("invalid Telegram command list".into());
    }
    if current != commands
        && api
            .tg("setMyCommands", json!({"scope":scope,"commands":commands}))
            .await?
            != true
    {
        return Err("Telegram did not confirm owner commands".into());
    }
    let button = api.tg("getChatMenuButton", target).await?;
    match button["type"].as_str() {
        Some("commands") => Ok(()),
        Some("default" | "web_app") => {
            if api
                .tg(
                    "setChatMenuButton",
                    json!({"chat_id":chat_id,"menu_button":{"type":"commands"}}),
                )
                .await?
                != true
            {
                return Err("Telegram did not confirm owner menu button".into());
            }
            Ok(())
        }
        _ => Err("invalid Telegram menu button".into()),
    }
}

pub(crate) async fn install_commands(api: Api, chat_id: i64) {
    for attempt in 0..3 {
        let Err(error) = sync_commands(&api, chat_id).await else {
            eprintln!("Telegram owner menu ready");
            return;
        };
        let Some(failure) = error.downcast_ref::<Failure>() else {
            break;
        };
        if attempt == 2 || !matches!(failure.status, 0 | 408 | 429 | 500..=599) {
            break;
        }
        let delay = failure.delay.unwrap_or(2 << attempt).max(1);
        tokio::time::sleep(Duration::from_secs(delay)).await;
    }
    eprintln!("Telegram owner menu setup failed. Use /menu to open the keyboard.");
}

pub(crate) fn action(name: &str) -> Option<(&'static str, Action)> {
    if name == "help" {
        return Some(("help", Help));
    }
    SHORTCUTS
        .iter()
        .find(|entry| entry.0 == name)
        .map(|&(name, _, action)| (name, action))
}

// Only match bare commands or exact keyboard labels in direct owner text.
// Commands with arguments stay on the normal request path.
pub(crate) fn command(msg: &Value) -> Option<(&'static str, Action)> {
    if !msg["forward_origin"].is_null() || !msg["via_bot"].is_null() {
        return None;
    }
    let text = msg["text"].as_str()?;
    let command = text.strip_prefix('/').map(str::trim_end);
    if matches!(command, Some("start" | "help" | "menu")) {
        return action("help");
    }
    SHORTCUTS
        .iter()
        .find(|&&(name, label, _)| text == label || command == Some(command_name(name)))
        .map(|&(name, _, action)| (name, action))
}

pub(crate) fn home(c: &Config, topic: i64) -> Value {
    with_menu(dm_payload(
        c,
        topic,
        "Send me a question, photo, or voice message. Tap Menu or use the shortcut keyboard.\n\nReply to a prompt to use that shortcut. Send /menu to restore the keyboard.",
    ))
}

pub(crate) fn with_menu(mut body: Value) -> Value {
    let rows = SHORTCUTS
        .chunks(2)
        .map(|row| {
            row.iter()
                .map(|(_, label, _)| json!({"text":label}))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    body["reply_markup"] = json!({"keyboard":rows,"is_persistent":true,
        "resize_keyboard":true,"one_time_keyboard":false});
    body
}

// A reply keyboard needs a new message. A confirmed budget panel identifies
// an existing DM. Remember the migration even after outbox retention expires.
pub(crate) fn install_on_upgrade(db: &Store, c: &Config) -> Result<()> {
    let mut conn = db.conn()?;
    let tx = conn.transaction()?;
    let key = format!("keyboard-v1:{}:{}", c.owner_user_id, c.owner_chat_id);
    if tx.execute("INSERT OR IGNORE INTO settings VALUES (?1,1)", [&key])? == 1
        && tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM outbound WHERE key=?1 AND status='sent' AND sent_id>0)",
            [format!("private-budget:{}", c.owner_chat_id)],
            |r| r.get::<_, bool>(0),
        )?
    {
        let mut body = home(c, 0);
        body["disable_notification"] = json!(true);
        send(&tx, &key, 3, &body)?;
    }
    tx.commit()?;
    Ok(())
}

// A prompt affects only a direct reply to that delivered bot message.
// The normal outbox purge bounds retention without a separate session timer.
pub(crate) fn replied_prompt(m: &Model<'_>, job: &Job) -> Result<Option<Prompt>> {
    let msg = &job.event["message"];
    let reply = &msg["reply_to_message"];
    let Some(id) = reply["message_id"].as_i64() else {
        return Ok(None);
    };
    if reply["chat"]["id"] != m.cfg.owner_chat_id
        || reply["chat"]["type"] != "private"
        || private_topic(reply) != private_topic(msg)
        || !msg["external_reply"].is_null()
        || !msg["forward_origin"].is_null()
    {
        return Ok(None);
    }
    let key: Option<String> = m.db.conn()?.query_row(
        "SELECT key FROM outbound WHERE sent_id=?1 AND status='sent' AND key LIKE 'menu-prompt:%'
         ORDER BY id DESC LIMIT 1", [id], |r| r.get(0)).optional()?;
    Ok(
        match key
            .as_deref()
            .and_then(|k| k.split(':').nth(1))
            .and_then(action)
        {
            Some((_, Ask(prompt))) => Some(prompt),
            _ => None,
        },
    )
}
