use crate::{Config, Result, now};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};
use std::{path::PathBuf, time::Duration};

#[derive(Clone)]
pub struct Store(PathBuf);

#[derive(Clone, Copy)]
pub enum JobLane {
    OwnerRequest = 0,
    PublicComment = 1,
    OwnerControl = 2,
    OwnerResearch = 3,
}

pub enum OwnerCommand {
    Help,
    New,
    Status,
    Review,
    Reminders,
    Pause,
    Resume,
}
impl OwnerCommand {
    pub fn parse(text: &str) -> Option<Self> {
        Some(match text {
            "/start" | "/help" => Self::Help,
            "/new" => Self::New,
            "/status" => Self::Status,
            "/review" => Self::Review,
            "/reminders" => Self::Reminders,
            "/pause" => Self::Pause,
            "/resume" => Self::Resume,
            _ => return None,
        })
    }
}
pub struct Job {
    pub id: i64,
    pub event: Value,
    pub chat: i64,
    pub message: i64,
    pub root: i64,
    pub created_topic: Option<i64>,
}
impl Job {
    pub fn owner_topic(&self) -> i64 {
        self.created_topic
            .unwrap_or_else(|| private_topic(&self.event["message"]))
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
    pub fn new(path: PathBuf) -> Result<Self> {
        let this = Self(path);
        let mut db = this.conn()?;
        let version = db.pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))?;
        if version > 4 {
            return Err("database schema is newer than this Helper build".into());
        }
        if version == 0 {
            db.execute_batch("PRAGMA journal_mode=WAL;")?;
        }
        if version < 4 {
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
            migration.execute_batch(include_str!("forwarded_refs.sql"))?;
            migration.commit()?;
        }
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
        let db = Connection::open(&self.0)?;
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
        if let Some(previous) = previous
            && at.saturating_sub(previous) >= 86400
        {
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
        Ok(())
    }
    pub fn ingest(&self, cfg: &Config, updates: &[Value]) -> Result<()> {
        let mut db = self.conn()?;
        let tx = db.transaction()?;
        if !updates.is_empty() {
            tx.execute("DELETE FROM updates WHERE seen<?1", [now() - 6 * 86400])?;
        }
        let mut max_id = None;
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
                if cb["from"]["id"] == cfg.owner_user_id
                    && cb["message"]["chat"]["id"] == cfg.owner_chat_id
                    && cb["message"]["chat"]["type"] == "private"
                {
                    tx.execute("INSERT INTO jobs(lane, event, chat, message, root, created) VALUES (?1,?2,?3,0,0,?4)",params![JobLane::OwnerControl as i64,event.to_string(),cfg.owner_chat_id,now()])?;
                }
                continue;
            }
            let membership = &event["my_chat_member"];
            if cfg.public_enabled
                && membership["chat"]["id"] == cfg.discussion_id
                && matches!(
                    membership["new_chat_member"]["status"].as_str(),
                    Some("left" | "kicked" | "restricted")
                )
            {
                dm(
                    &tx,
                    cfg,
                    &format!("membership-{id}"),
                    0,
                    "Telegram reported that Helper's discussion-group membership or permissions changed. Check that it can still read comments and send replies.",
                )?;
            }
            let edited = !event["edited_message"].is_null();
            let msg = if edited {
                &event["edited_message"]
            } else {
                &event["message"]
            };
            let (Some(chat), Some(mid)) = (msg["chat"]["id"].as_i64(), msg["message_id"].as_i64())
            else {
                continue;
            };
            if msg["via_bot"].is_object() {
                continue;
            }
            if !edited && verified_owner_message(msg, cfg) {
                let lane = if !msg["forward_origin"].is_object()
                    && msg["text"].as_str().and_then(OwnerCommand::parse).is_some()
                {
                    JobLane::OwnerControl
                } else {
                    JobLane::OwnerRequest
                };
                tx.execute("INSERT INTO jobs(lane,event,chat,message,root,created) VALUES(?1,?2,?3,?4,0,?5)",params![lane as i64,event.to_string(),chat,mid,now()])?;
                continue;
            }
            if !cfg.public_enabled || chat != cfg.discussion_id {
                continue;
            }
            let text = |m: &Value| {
                m["text"]
                    .as_str()
                    .or_else(|| m["caption"].as_str())
                    .unwrap_or("")
                    .chars()
                    .take(4000)
                    .collect::<String>()
            };
            if verified_root(msg, cfg.channel_id) {
                let content = text(msg);
                tx.execute("INSERT INTO threads VALUES(?1,?2,?3,?4) ON CONFLICT(chat,message) DO UPDATE SET text=excluded.text,seen=excluded.seen",params![chat,mid,content,now()])?;
                if edited {
                    invalidate(&tx, chat, mid, "root")?;
                }
                continue;
            }
            if msg["from"]["is_bot"] == true && msg["sender_chat"].is_null() {
                continue;
            }
            let parent = &msg["reply_to_message"];
            if parent["from"]["is_bot"] == true && !verified_root(parent, cfg.channel_id) {
                continue;
            }
            let Some(pid) = parent["message_id"].as_i64() else {
                continue;
            };
            if verified_root(parent, cfg.channel_id) {
                tx.execute(
                    "INSERT OR IGNORE INTO threads VALUES(?1,?2,?3,?4)",
                    params![chat, pid, text(parent), now()],
                )?;
            }
            let root = tx.query_row("SELECT message FROM threads WHERE chat=?1 AND message=?2 UNION ALL SELECT root FROM comments WHERE chat=?1 AND message=?2 LIMIT 1",params![chat,pid],|r|r.get::<_,i64>(0)).optional()?;
            let Some(root) = root else { continue };
            let original = msg["text"].as_str().unwrap_or("");
            let fingerprint = crate::fingerprint(original);
            let previous = tx
                .query_row(
                    "SELECT fingerprint FROM comments WHERE chat=?1 AND message=?2",
                    params![chat, mid],
                    |r| r.get::<_, String>(0),
                )
                .optional()?;
            if previous.as_deref() == Some(&fingerprint) {
                continue;
            }
            let bounded = original.chars().take(4001).collect::<String>();
            tx.execute("INSERT INTO comments VALUES (?1,?2,?3,?4,?5,?6,?7) ON CONFLICT(chat,message) DO UPDATE SET text=excluded.text,fingerprint=excluded.fingerprint,seen=excluded.seen,parent=excluded.parent",params![chat,mid,root,bounded,fingerprint,now(),pid])?;
            invalidate(&tx, chat, mid, "message")?;
            if edited {
                invalidate(&tx, chat, mid, "parent")?;
            }
            if edited
                && tx.query_row(
                    "SELECT EXISTS(SELECT 1 FROM outbound WHERE key=?1 AND status='sent')",
                    [format!("reply:{chat}:{mid}")],
                    |r| r.get::<_, bool>(0),
                )?
            {
                dm(
                    &tx,
                    cfg,
                    &format!("post-answer-edit:{chat}:{mid}:{fingerprint}"),
                    1,
                    &format!(
                        "A comment Helper already answered was edited. Review discussion {chat}, message {mid}."
                    ),
                )?;
            }
            if !original.is_empty() {
                let waiting: i64 = tx.query_row(
                    "SELECT count(*) FROM jobs WHERE lane=?1 AND status='queued'",
                    [JobLane::PublicComment as i64],
                    |r| r.get(0),
                )?;
                if waiting >= 150 {
                    dm(
                        &tx,
                        cfg,
                        &format!("intake-capacity:{}", now() / 3600),
                        1,
                        "Helper's public intake queue is full. Some new comments were skipped.",
                    )?;
                    continue;
                }
                let mut item = json!({"text":bounded,"fingerprint":fingerprint,"sender":msg["sender_chat"]["id"].as_i64().or(msg["from"]["id"].as_i64()).unwrap_or(0)});
                item["oversized"] = json!(bounded.chars().count() > 4000);
                tx.execute("INSERT INTO jobs(lane,event,chat,message,root,created) VALUES(?1,?2,?3,?4,?5,?6)",params![JobLane::PublicComment as i64,item.to_string(),chat,mid,root,now()])?;
            }
        }
        if let Some(id) = max_id {
            tx.execute("INSERT INTO cursor VALUES(1,?1,?2) ON CONFLICT(id) DO UPDATE SET next=excluded.next,seen=excluded.seen",params![id+1,now()])?;
        }
        tx.commit()?;
        Ok(())
    }
    pub fn job(&self, lane: JobLane) -> Result<Option<Job>> {
        Ok(self.conn()?.query_row(
            "UPDATE jobs SET status='running' WHERE id=(SELECT id FROM jobs WHERE lane=?1 AND status='queued' ORDER BY id LIMIT 1) RETURNING id,event,chat,message,root",
            [lane as i64], |r| {
                let value:String = r.get(1)?;
                Ok(Job{id:r.get(0)?,event:serde_json::from_str(&value).unwrap_or(Value::Null),chat:r.get(2)?,message:r.get(3)?,root:r.get(4)?,created_topic:None})
            }).optional()?)
    }
    pub fn claim_following_forward(&self, job: &Job, cfg: &Config) -> Result<Option<Job>> {
        let mut db = self.conn()?;
        let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let next = tx
            .query_row(
                "SELECT id,event,message,created FROM jobs
            WHERE lane=?1 AND chat=?2 AND id>?3 AND status='queued' ORDER BY id LIMIT 1",
                params![JobLane::OwnerRequest as i64, job.chat, job.id],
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
            root: 0,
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
    pub fn private_history(&self, c: &Config, job: &Job) -> Result<Vec<Value>> {
        let db = self.conn()?;
        let mut stmt = db.prepare(
            "SELECT role, text FROM private_history
              WHERE chat=?1 AND topic=?2 AND message<?3 AND created>=?4
              ORDER BY message DESC LIMIT ?5",
        )?;
        let mut history = stmt
            .query_map(
                params![
                    c.owner_chat_id,
                    job.owner_topic(),
                    job.message,
                    now() - 604800,
                    c.private_history_messages
                ],
                |row| Ok(json!({"role":row.get::<_,String>(0)?,"text":row.get::<_,String>(1)?})),
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        history.reverse();
        Ok(history)
    }
    pub fn next_outbound(&self) -> Result<Option<Outbound>> {
        Ok(self.conn()?.query_row(
            "UPDATE outbound SET status='sending',attempts=attempts+1
             WHERE id=(SELECT id FROM outbound WHERE status='queued' AND due<=?1
                 AND (json_extract(body,'$.helper_previous') IS NULL OR EXISTS(
                     SELECT 1 FROM outbound prior WHERE prior.key=json_extract(outbound.body,'$.helper_previous') AND prior.status='sent'))
                 AND (key NOT LIKE 'reply:%' OR NOT EXISTS(SELECT 1 FROM settings WHERE key='paused' AND value=1))
                 ORDER BY priority,id LIMIT 1) RETURNING id,method,body,attempts",
            [now()], |r| {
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
             UPDATE outbound SET status='cancelled' WHERE status='queued'
                 AND key IN (SELECT 'reply:'||chat||':'||message FROM drafts WHERE status='approved' AND expires<=unixepoch());
             UPDATE outbound SET status='cancelled',body='null' WHERE method IN ('sendPhoto','sendVoice','sendDocument')
                 AND status='queued' AND json_extract(body,'$.expires_at')<=unixepoch();
             UPDATE outbound SET status='cancelled',body='null' WHERE status='queued'
                 AND json_extract(body,'$.helper_previous') IS NOT NULL AND due<unixepoch()-86400;
             UPDATE drafts SET status='expired', body='' WHERE expires<=unixepoch() AND status IN ('pending','approved');
             UPDATE jobs SET status='failed',event='null' WHERE status='queued' AND created<unixepoch()-3600;
             DELETE FROM jobs WHERE created<unixepoch()-2592000;
             UPDATE drafts SET body='' WHERE created<unixepoch()-604800;
             UPDATE cases SET excerpt='' WHERE created<unixepoch()-604800;
             UPDATE outbound SET body='null' WHERE due<unixepoch()-604800 AND status NOT IN ('sending','queued') AND key NOT LIKE 'private-budget:%';
             UPDATE threads SET text='' WHERE seen<unixepoch()-604800 AND text!='';
             UPDATE comments SET text='' WHERE seen<unixepoch()-604800 AND text!='';
             DELETE FROM threads WHERE seen<unixepoch()-2592000;
             DELETE FROM comments WHERE seen<unixepoch()-2592000;
             DELETE FROM cases WHERE created<unixepoch()-2592000;
             DELETE FROM drafts WHERE created<unixepoch()-2592000;
             DELETE FROM outbound WHERE due<unixepoch()-2592000 AND status NOT IN ('sending','queued') AND key NOT LIKE 'private-budget:%';
             DELETE FROM reminders WHERE due<unixepoch()-2592000 AND status NOT IN ('scheduled','sending');
             DELETE FROM usage WHERE created<unixepoch()-2764800 AND period_end<=unixepoch();
             DELETE FROM notices WHERE created<unixepoch()-2592000;"
        )?;
        Ok(())
    }
}
fn invalidate(db: &Connection, chat: i64, id: i64, field: &str) -> Result<()> {
    // Field names are internal column constants.
    db.execute(&format!("UPDATE outbound SET status='cancelled' WHERE status='queued' AND key IN (SELECT 'reply:'||chat||':'||message FROM drafts WHERE chat=?1 AND {field}=?2 AND status='approved')"),params![chat,id])?;
    db.execute(&format!("UPDATE drafts SET status='stale' WHERE chat=?1 AND {field}=?2 AND status IN ('pending','approved')"),params![chat,id])?;
    if field != "parent" {
        db.execute(&format!("UPDATE jobs SET status='stale',event='null' WHERE chat=?1 AND {field}=?2 AND status='queued' AND lane=?3"),params![chat,id,JobLane::PublicComment as i64])?;
    }
    Ok(())
}
pub fn verified_owner_message(msg: &Value, c: &Config) -> bool {
    msg["chat"]["type"] == "private"
        && msg["chat"]["id"] == c.owner_chat_id
        && msg["from"]["id"] == c.owner_user_id
        && msg["from"]["is_bot"] != true
}

pub fn verified_root(value: &Value, channel: i64) -> bool {
    value["is_automatic_forward"] == true
        && value["forward_origin"]["type"] == "channel"
        && value["forward_origin"]["chat"]["id"] == channel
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
    let text: String = text.chars().take(4000).collect();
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
    if c.private_history_messages > 0 {
        db.execute(
            "INSERT OR IGNORE INTO private_history
             SELECT ?1, COALESCE(json_extract(body,'$.message_thread_id'),0), ?2, 'assistant',
                    substr(json_extract(body,'$.text'),1,4000), ?3
             FROM outbound WHERE id=?4 AND status='sent' AND remember=1
                 AND json_extract(body,'$.chat_id')=?1 AND json_type(body,'$.text')='text'",
            params![c.owner_chat_id, message, now(), outbound_id],
        )?;
    }
    Ok(())
}
