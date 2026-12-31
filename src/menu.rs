use crate::{
    Config, Result,
    model::Model,
    store::{Job, Store, dm_payload, private_topic, send},
};
use rusqlite::OptionalExtension;
use serde_json::{Value, json};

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

pub(crate) fn action(name: &str) -> Option<(&'static str, Action)> {
    if name == "help" {
        return Some(("help", Help));
    }
    SHORTCUTS
        .iter()
        .find(|entry| entry.0 == name)
        .map(|&(name, _, action)| (name, action))
}

// Telegram submits a text button as a normal message. Only reserve exact
// labels in direct text, never captions, forwarded material or transcripts.
pub(crate) fn command(msg: &Value) -> Option<(&'static str, Action)> {
    if !msg["forward_origin"].is_null() || !msg["via_bot"].is_null() {
        return None;
    }
    let text = msg["text"].as_str()?;
    match text {
        "/start" | "/help" | "/menu" => action("help"),
        "/new" | "/status" | "/reminders" => action(&text[1..]),
        _ => SHORTCUTS
            .iter()
            .find(|(_, label, _)| *label == text)
            .map(|&(name, _, action)| (name, action)),
    }
}

pub(crate) fn home(c: &Config, topic: i64) -> Value {
    with_menu(dm_payload(
        c,
        topic,
        "Send me a question, photo, or voice message. Or choose a shortcut by the message box.\n\nReply to a prompt to use that shortcut. Send /menu to restore the keyboard.",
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
