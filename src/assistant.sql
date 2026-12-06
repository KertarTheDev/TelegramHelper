ALTER TABLE usage ADD COLUMN request_id INTEGER;
CREATE INDEX usage_request ON usage(request_id);
CREATE TABLE research_events(job INTEGER NOT NULL, seq INTEGER NOT NULL, event TEXT NOT NULL, created INTEGER NOT NULL, PRIMARY KEY(job,seq));
CREATE TABLE private_photos(chat INTEGER NOT NULL, topic INTEGER NOT NULL, message INTEGER NOT NULL, file TEXT NOT NULL, created INTEGER NOT NULL, PRIMARY KEY(chat,topic,message));
ALTER TABLE reminders ADD COLUMN source_job INTEGER;
CREATE UNIQUE INDEX reminders_source ON reminders(source_job) WHERE source_job IS NOT NULL;
CREATE UNIQUE INDEX jobs_research_origin ON jobs(root) WHERE lane=3;
PRAGMA user_version=3;
