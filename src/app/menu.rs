use super::*;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Prompt {
    Research,
    Analyze,
    Draw,
    Edit,
    Note,
    Transcribe,
    Remind,
}

impl Prompt {
    pub(super) fn question(self) -> &'static str {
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
pub(super) enum Action {
    Ask(Prompt),
    Control(OwnerCommand),
}

// Keep the wire names stable so previously delivered keyboards still work.
use Action::{Ask, Control};
use OwnerCommand::{Help, New, Reminders, Status};
use Prompt::*;
const SHORTCUTS: &[(&str, &str, Action)] = &[
    ("research", "🔎 Research", Ask(Research)),
    ("photo", "📷 Analyze photo", Ask(Analyze)),
    ("draw", "🎨 Create image", Ask(Draw)),
    ("edit", "🖌️ Edit photo", Ask(Edit)),
    ("note", "📝 Make a note", Ask(Note)),
    ("transcribe", "🎙️ Transcribe", Ask(Transcribe)),
    ("remind", "⏰ Set reminder", Ask(Remind)),
    ("reminders", "📋 Reminders", Control(Reminders)),
    ("status", "📊 Status", Control(Status)),
    ("new", "💬 New topic", Control(New)),
];

pub(super) fn action(name: &str) -> Option<Action> {
    if name == "help" {
        return Some(Control(Help));
    }
    SHORTCUTS
        .iter()
        .find(|entry| entry.0 == name)
        .map(|entry| entry.2)
}

pub(super) fn home(c: &Config, topic: i64) -> Value {
    let mut body = dm_payload(
        c,
        topic,
        "Send me a question, photo, or voice message. Or choose a shortcut below.\n\nReply to a prompt to use that shortcut. Send /menu to see these options again.",
    );
    let rows = SHORTCUTS
        .chunks(2)
        .map(|row| {
            row.iter()
                .map(
                    |(name, label, _)| json!({"text":label,"callback_data":format!("menu:{name}")}),
                )
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    body["reply_markup"] = json!({"inline_keyboard":rows});
    body
}

pub(super) fn menu_row() -> Vec<Value> {
    vec![json!({"text":"🧭 Menu","callback_data":"menu:help"})]
}

pub(super) fn with_menu(mut body: Value) -> Value {
    body["reply_markup"] = json!({"inline_keyboard":[menu_row()]});
    body
}

// A prompt affects only a direct reply to that delivered bot message.
// The normal outbox purge bounds retention without a separate session timer.
pub(super) fn replied_prompt(m: &Model<'_>, job: &Job) -> Result<Option<Prompt>> {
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
            Some(Ask(prompt)) => Some(prompt),
            _ => None,
        },
    )
}
