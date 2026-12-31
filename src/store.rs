use crate::{Config, Result, now};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};
use std::{path::PathBuf, sync::Arc, time::Duration};
use tokio::sync::Notify;

#[derive(Clone)]
pub struct Store {
    path: PathBuf,
    wake: Arc<Wakeups>,
}

// One consumer per queue. notify_one retains a permit if a commit lands
// between checking SQLite and beginning to wait. The database owns the work.
#[derive(Default)]
struct Wakeups {
    control: Notify,
    request: Notify,
    research: Notify,
    delivery: Notify,
}

pub const INTERACTIVE_PRIORITY: i64 = 1;

#[derive(Clone, Copy)]
pub enum JobLane {
    Request = 0,
    Control = 2,
    Research = 3,
}

#[derive(Clone, Copy)]
pub enum OwnerCommand {
    Help,
    New,
    Status,
    Reminders,
}
impl OwnerCommand {
    pub fn parse(text: &str) -> Option<Self> {
        Some(match text {
            "/start" | "/help" | "/menu" => Self::Help,
            "/new" => Self::New,
            "/status" => Self::Status,
            "/reminders" => Self::Reminders,
            _ => return None,
        })
    }
}
#[derive(Default)]
pub struct TopicContext {
    pub history: Vec<Value>,
    pub references: Vec<Value>,
    pub photo: Option<String>,
    pub tokens: usize,
    pub limit: usize,
}

pub struct Job {
    pub id: i64,
    pub event: Value,
    pub chat: i64,
    pub message: i64,
    pub created_topic: Option<i64>,
}
impl Job {
    pub fn owner_topic(&self) -> i64 {
        self.created_topic.unwrap_or_else(|| {
            if self.event["callback_query"].is_object() {
                private_topic(&self.event["callback_query"]["message"])
            } else {
                private_topic(&self.event["message"])
            }
        })
    }
}
pub fn private_topic(message: &Value) -> i64 {
    message["message_thread_id"]
        .as_i64()
        .filter(|id| *id > 1)
        .unwrap_or(0)
}
pub struct Outbound {
    pub id: i64,
    pub method: String,
    pub body: Value,
    pub attempts: i64,
}

impl Store {
    pub fn job_signal(&self, lane: JobLane) -> &Notify {
        match lane {
            JobLane::Control => &self.wake.control,
            JobLane::Request => &self.wake.request,
            JobLane::Research => &self.wake.research,
        }
    }
    pub fn delivery_signal(&self) -> &Notify {
        &self.wake.delivery
    }

    pub fn new(path: PathBuf) -> Result<Self> {
        let this = Self {
            path,
            wake: Arc::default(),
        };
        let mut db = this.conn()?;
        let version = db.pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))?;
        if version > 5 {
            return Err("database schema is newer than this Helper build".into());
        }
        if version == 0 {
            db.execute_batch("PRAGMA journal_mode=WAL;")?;
        }
        if version < 5 {
            let migration = db.transaction()?;
            if version == 0 {
                migration.execute_batch(include_str!("schema.sql"))?;
            }
            if version < 2 {
                migration.execute_batch(include_str!("private_topics.sql"))?;
            }
            if version < 3 {
                migration.execute_batch(include_str!("assistant.sql"))?;
            }
            if version < 4 {
                migration.execute_batch(include_str!("forwarded_refs.sql"))?;
            }
            if version != 0 {
                migration.execute_batch(include_str!("upgrade_v5.sql"))?;
            }
            migration.pragma_update(None, "user_version", 5)?;
            migration.commit()?;
        }
        // Optional usage counters also work with existing v5 files. An earlier
        // binary can ignore them. A trigger follows its normal usage purge.
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS prompt_usage(
            usage_id INTEGER PRIMARY KEY, input_tokens INTEGER NOT NULL, reads INTEGER NOT NULL,
            writes INTEGER NOT NULL, saved_nanos INTEGER NOT NULL);
            CREATE TRIGGER IF NOT EXISTS purge_prompt_usage AFTER DELETE ON usage
            BEGIN DELETE FROM prompt_usage WHERE usage_id=OLD.id; END;",
        )?;
        let recovery = db.transaction()?;
        recovery.execute_batch(
            "UPDATE jobs SET status='failed',event='null' WHERE status='running';
             UPDATE outbound SET status='uncertain' WHERE status='sending';
             UPDATE outbound SET body='null' WHERE method IN ('sendPhoto','sendVoice','sendDocument') AND status NOT IN ('queued','sending');
             UPDATE reminders SET status='uncertain' WHERE status IN ('scheduled','sending')
               AND EXISTS(SELECT 1 FROM outbound WHERE key='reminder:'||reminders.token AND status='uncertain');",
        )?;
        recovery.commit()?;
        Ok(this)
    }
    pub fn conn(&self) -> Result<Connection> {
        let db = Connection::open(&self.path)?;
        db.busy_timeout(Duration::from_secs(5))?;
        db.pragma_update(None, "secure_delete", true)?;
        db.pragma_update(None, "synchronous", "FULL")?;
        Ok(db)
    }
    pub fn cursor(&self) -> Result<Option<i64>> {
        Ok(self
            .conn()?
            .query_row(
                "SELECT next FROM cursor WHERE seen>?1",
                [now() - 6 * 86400],
                |r| r.get(0),
            )
            .optional()?)
    }
    pub fn record_poll_success(&self, cfg: &Config, at: i64) -> Result<()> {
        let mut db = self.conn()?;
        let tx = db.transaction()?;
        let previous: Option<i64> = tx
            .query_row(
                "SELECT value FROM settings WHERE key='poll_healthy'",
                [],
                |r| r.get(0),
            )
            .optional()?;
        let gap = previous.filter(|previous| at.saturating_sub(*previous) >= 86400);
        if let Some(previous) = gap {
            dm(
                &tx,
                cfg,
                &format!("gap-{previous}"),
                1,
                "Telegram polling was unavailable long enough for some queued updates to expire.",
            )?;
        }
        tx.execute("INSERT INTO settings VALUES('poll_healthy',?1) ON CONFLICT(key) DO UPDATE SET value=excluded.value",[at])?;
        tx.commit()?;
        if gap.is_some() {
            self.delivery_signal().notify_one();
        }
        Ok(())
    }
    pub fn ingest(&self, cfg: &Config, updates: &[Value]) -> Result<()> {
        let mut db = self.conn()?;
        let tx = db.transaction()?;
        if !updates.is_empty() {
            tx.execute("DELETE FROM updates WHERE seen<?1", [now() - 6 * 86400])?;
        }
        let mut max_id = None;
        let mut controls = false;
        let mut requests = false;
        let mut ordered: Vec<_> = updates.iter().collect();
        ordered.sort_by_key(|event| event["update_id"].as_i64());
        for event in ordered {
            let Some(id) = event["update_id"].as_i64() else {
                continue;
            };
            max_id = Some(max_id.map_or(id, |n: i64| n.max(id)));
            if tx.execute(
                "INSERT OR IGNORE INTO updates VALUES (?1,?2)",
                params![id, now()],
            )? == 0
            {
                continue;
            }
            if !event["callback_query"].is_null() {
                let cb = &event["callback_query"];
                if verified_owner_callback(cb, cfg) {
                    controls = true;
                    tx.execute("INSERT INTO jobs(lane, event, chat, message, root, created) VALUES (?1,?2,?3,0,0,?4)",params![JobLane::Control as i64,event.to_string(),cfg.owner_chat_id,now()])?;
                }
                continue;
            }
            let msg = &event["message"];
            let (Some(chat), Some(mid)) = (msg["chat"]["id"].as_i64(), msg["message_id"].as_i64())
            else {
                continue;
            };
            if msg["via_bot"].is_object() {
                continue;
            }
            if verified_owner_message(msg, cfg) {
                let lane = if !msg["forward_origin"].is_object()
                    && msg["text"].as_str().and_then(OwnerCommand::parse).is_some()
                {
                    controls = true;
                    JobLane::Control
                } else {
                    requests = true;
                    JobLane::Request
                };
                tx.execute("INSERT INTO jobs(lane,event,chat,message,root,created) VALUES(?1,?2,?3,?4,0,?5)",params![lane as i64,event.to_string(),chat,mid,now()])?;
            }
        }
        if let Some(id) = max_id {
            tx.execute("INSERT INTO cursor VALUES(1,?1,?2) ON CONFLICT(id) DO UPDATE SET next=excluded.next,seen=excluded.seen",params![id+1,now()])?;
        }
        tx.commit()?;
        if controls {
            self.job_signal(JobLane::Control).notify_one();
        }
        if requests {
            self.job_signal(JobLane::Request).notify_one();
        }
        Ok(())
    }
    pub fn job(&self, lane: JobLane) -> Result<Option<Job>> {
        Ok(self.conn()?.query_row(
            "UPDATE jobs SET status='running' WHERE id=(SELECT id FROM jobs WHERE lane=?1 AND status='queued' ORDER BY id LIMIT 1) RETURNING id,event,chat,message",
            [lane as i64], |r| {
                let value:String = r.get(1)?;
                Ok(Job{id:r.get(0)?,event:serde_json::from_str(&value).unwrap_or(Value::Null),chat:r.get(2)?,message:r.get(3)?,created_topic:None})
            }).optional()?)
    }
    pub fn claim_following_forward(&self, job: &Job, cfg: &Config) -> Result<Option<Job>> {
        let mut db = self.conn()?;
        let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let next = tx
            .query_row(
                "SELECT id,event,message,created FROM jobs
            WHERE lane=?1 AND chat=?2 AND id>?3 AND status='queued' ORDER BY id LIMIT 1",
                params![JobLane::Request as i64, job.chat, job.id],
                |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, i64>(2)?,
                        row.get::<_, i64>(3)?,
                    ))
                },
            )
            .optional()?;
        let Some((id, event, message, created)) = next else {
            return Ok(None);
        };
        let first_created: i64 =
            tx.query_row("SELECT created FROM jobs WHERE id=?1", [job.id], |r| {
                r.get(0)
            })?;
        if message != job.message.saturating_add(1)
            || !(first_created..=first_created + 10).contains(&created)
        {
            return Ok(None);
        }
        let event: Value = serde_json::from_str(&event)?;
        let forward = &event["message"];
        if !verified_owner_message(forward, cfg)
            || !forward["forward_origin"].is_object()
            || !forward["photo"].is_array()
            || private_topic(forward) != private_topic(&job.event["message"])
        {
            return Ok(None);
        }
        tx.execute("UPDATE jobs SET status='running' WHERE id=?1", [id])?;
        tx.commit()?;
        Ok(Some(Job {
            id,
            event,
            chat: job.chat,
            message,
            created_topic: None,
        }))
    }
    pub fn finish(&self, id: i64, failed: bool) -> Result<()> {
        self.conn()?.execute(
            "UPDATE jobs SET status=?2,event='null' WHERE id=?1",
            params![id, if failed { "failed" } else { "done" }],
        )?;
        Ok(())
    }
    pub fn topic_context(&self, c: &Config, job: &Job) -> Result<TopicContext> {
        let mut context = TopicContext::default();
        if job.chat != c.owner_chat_id {
            return Ok(context);
        }
        let available = crate::model::private_budget_remaining(self, c)?;
        let photo_limit = crate::model::history_limit_with_budget(c, true, available);
        context.limit = if job.event["message"]["photo"].is_array()
            || job.event["message"]["reply_to_message"]["photo"].is_array()
        {
            photo_limit
        } else {
            crate::model::history_limit_with_budget(c, false, available)
        };
        let db = self.conn()?;
        // Walk one timeline so a photo or forward cannot outlive the text window.
        // Explicit forwards paired with this request take priority over history.
        let mut stmt=db.prepare(
            "SELECT h.message,h.role,h.text,p.file,0 FROM private_history h
            LEFT JOIN private_photos p ON p.chat=h.chat AND p.topic=h.topic AND p.message=h.message AND p.created>=?4
            WHERE h.chat=?1 AND h.topic=?2 AND h.message<?3 AND h.created>=?4
            UNION ALL
            SELECT message,NULL,text,photo,coalesce(used_by=?3,0) FROM forwarded_refs
            WHERE chat=?1 AND topic=?2 AND created>=?4 AND (message<?3 OR used_by=?3)
            ORDER BY 5 DESC,1 DESC")?;
        let mut rows = stmt.query(params![
            job.chat,
            job.owner_topic(),
            // A control tapped on an older message still shows the current window.
            if job.event["callback_query"].is_object() {
                i64::MAX
            } else {
                job.message
            },
            now() - 604800
        ])?;
        while let Some(row) = rows.next()? {
            let role: Option<String> = row.get(1)?;
            let text: String = row.get(2)?;
            let file: Option<String> = row.get(3)?;
            let paired: bool = row.get(4)?;
            let entry = match &role {
                Some(role) => json!({"role":role,"text":text}),
                None => json!({"text":text,"has_photo":file.is_some()}),
            };
            let tokens = tiktoken_rs::o200k_base_singleton().count_ordinary(&entry.to_string()) + 1;
            let limit = if file.is_some() {
                photo_limit
            } else {
                context.limit
            };
            // A direct attachment is current input even with memory disabled.
            let direct = paired && context.references.is_empty();
            if !direct && context.tokens + tokens > limit {
                break;
            }
            context.limit = limit;
            context.tokens += tokens;
            if context.photo.is_none() {
                context.photo = file;
            }
            if role.is_some() {
                context.history.push(entry);
            } else {
                context.references.push(entry);
            }
        }
        context.history.reverse();
        context.references.reverse();
        Ok(context)
    }
    pub fn next_outbound(&self) -> Result<Option<Outbound>> {
        self.claim_outbound(i64::MAX)
    }
    pub fn claim_outbound(&self, max_priority: i64) -> Result<Option<Outbound>> {
        Ok(self.conn()?.query_row(
            "UPDATE outbound SET status='sending',attempts=attempts+1
             WHERE id=(SELECT id FROM outbound WHERE status='queued' AND due<=?1 AND priority<=?2
                 AND (json_extract(body,'$.helper_previous') IS NULL OR EXISTS(
                     SELECT 1 FROM outbound prior WHERE prior.key=json_extract(outbound.body,'$.helper_previous') AND prior.status='sent'))
                 ORDER BY priority,id LIMIT 1) RETURNING id,method,body,attempts",
            params![now(),max_priority], |r| {
                let raw:String=r.get(2)?;
                Ok(Outbound{id:r.get(0)?,method:r.get(1)?,body:serde_json::from_str(&raw).unwrap_or(Value::Null),attempts:r.get(3)?})
            }).optional()?)
    }
    pub fn purge(&self) -> Result<()> {
        self.conn()?.execute_batch(
            "DELETE FROM updates WHERE seen<unixepoch()-518400;
             DELETE FROM forwarded_refs WHERE created<unixepoch()-604800;
             DELETE FROM research_events WHERE created<unixepoch()-86400;
             DELETE FROM private_photos WHERE created<unixepoch()-604800;
             DELETE FROM private_history WHERE created<unixepoch()-604800;
             UPDATE outbound SET status='cancelled',body='null' WHERE method IN ('sendPhoto','sendVoice','sendDocument')
                 AND status='queued' AND json_extract(body,'$.expires_at')<=unixepoch();
             UPDATE outbound SET status='cancelled',body='null' WHERE status='queued'
                 AND json_extract(body,'$.helper_previous') IS NOT NULL AND due<unixepoch()-86400;
             UPDATE jobs SET status='failed',event='null' WHERE status='queued' AND lane<>3 AND created<unixepoch()-3600;
             DELETE FROM jobs WHERE created<unixepoch()-2592000 AND status NOT IN ('queued','running');
             UPDATE outbound SET body='null' WHERE due<unixepoch()-604800 AND status NOT IN ('sending','queued') AND key NOT LIKE 'private-budget:%';
             DELETE FROM outbound WHERE due<unixepoch()-2592000 AND status NOT IN ('sending','queued') AND key NOT LIKE 'private-budget:%';
             DELETE FROM reminders WHERE due<unixepoch()-2592000 AND status NOT IN ('scheduled','sending');
             DELETE FROM usage WHERE created<unixepoch()-2764800 AND period_end<=unixepoch()
                 AND NOT EXISTS(SELECT 1 FROM jobs WHERE lane=3 AND root=usage.request_id AND status IN ('queued','running'));
             DELETE FROM notices WHERE created<unixepoch()-2592000;"
        )?;
        Ok(())
    }
}
pub fn verified_owner_callback(cb: &Value, c: &Config) -> bool {
    cb["from"]["id"] == c.owner_user_id
        && cb["from"]["is_bot"] != true
        && cb["message"]["chat"]["id"] == c.owner_chat_id
        && cb["message"]["chat"]["type"] == "private"
}
pub fn verified_owner_message(msg: &Value, c: &Config) -> bool {
    msg["chat"]["type"] == "private"
        && msg["chat"]["id"] == c.owner_chat_id
        && msg["from"]["id"] == c.owner_user_id
        && msg["from"]["is_bot"] != true
}

pub fn send(db: &Connection, key: &str, priority: i64, body: &Value) -> Result<()> {
    queue_delivery(db, key, priority, "sendMessage", body)
}
pub fn queue_delivery(
    db: &Connection,
    key: &str,
    priority: i64,
    method: &str,
    body: &Value,
) -> Result<()> {
    db.execute(
        "INSERT OR IGNORE INTO outbound(key,priority,method,body,due) VALUES(?1,?2,?3,?4,?5)",
        params![key, priority, method, body.to_string(), now()],
    )?;
    Ok(())
}
pub fn dm(db: &Connection, c: &Config, key: &str, priority: i64, text: &str) -> Result<()> {
    send(db, key, priority, &dm_payload(c, 0, text))
}

pub fn dm_payload(c: &Config, topic: i64, text: &str) -> Value {
    let mut body =
        json!({"chat_id":c.owner_chat_id,"text":text,"link_preview_options":{"is_disabled":true}});
    if topic > 0 {
        body["message_thread_id"] = json!(topic);
    }
    body
}

pub fn remember(
    db: &Connection,
    chat: i64,
    topic: i64,
    message: i64,
    role: &str,
    text: &str,
) -> Result<()> {
    if !text.trim().is_empty() {
        db.execute(
            "INSERT OR IGNORE INTO private_history VALUES(?1,?2,?3,?4,?5,?6)",
            params![chat, topic, message, role, text, now()],
        )?;
    }
    Ok(())
}

pub fn send_conversation(
    db: &Connection,
    key: &str,
    body: &Value,
    memory_enabled: bool,
) -> Result<()> {
    db.execute("INSERT OR IGNORE INTO outbound(key,priority,method,body,due,remember) VALUES(?1,2,'sendMessage',?2,?3,?4)",params![key,body.to_string(),now(),memory_enabled])?;
    Ok(())
}

pub fn remember_delivery(
    db: &Connection,
    c: &Config,
    outbound_id: i64,
    message: i64,
) -> Result<()> {
    if c.memory_enabled() {
        db.execute(
            "INSERT OR IGNORE INTO private_history
             SELECT ?1, COALESCE(json_extract(body,'$.message_thread_id'),0), ?2, 'assistant',
                    json_extract(body,'$.text'), ?3
             FROM outbound WHERE id=?4 AND status='sent' AND remember=1
                 AND json_extract(body,'$.chat_id')=?1 AND json_type(body,'$.text')='text'",
            params![c.owner_chat_id, message, now(), outbound_id],
        )?;
    }
    Ok(())
}
