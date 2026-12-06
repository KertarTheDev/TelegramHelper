CREATE TABLE forwarded_refs(
    chat INTEGER NOT NULL,
    message INTEGER NOT NULL,
    source_topic INTEGER NOT NULL,
    topic INTEGER NOT NULL,
    text TEXT NOT NULL,
    photo TEXT,
    created INTEGER NOT NULL,
    used_by INTEGER,
    PRIMARY KEY(chat,message)
);
CREATE INDEX forwarded_refs_topic ON forwarded_refs(chat,topic,message);
PRAGMA user_version = 4;
