ALTER TABLE reminders ADD COLUMN topic INTEGER NOT NULL DEFAULT 0;
ALTER TABLE outbound ADD COLUMN remember INTEGER NOT NULL DEFAULT 0;
CREATE TABLE private_history(
    chat INTEGER NOT NULL,
    topic INTEGER NOT NULL,
    message INTEGER NOT NULL,
    role TEXT NOT NULL CHECK(role IN ('user','assistant')),
    text TEXT NOT NULL,
    created INTEGER NOT NULL,
    PRIMARY KEY(chat,topic,message)
);
PRAGMA user_version = 2;
