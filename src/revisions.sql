CREATE TABLE IF NOT EXISTS translation_revisions (
 id INTEGER PRIMARY KEY AUTOINCREMENT,
 chunk_id INTEGER NOT NULL REFERENCES blocks(id),
 previous_text TEXT NOT NULL,
 revised_text TEXT NOT NULL,
 archived_pdf TEXT,
 created INTEGER NOT NULL DEFAULT (unixepoch())
);
CREATE INDEX IF NOT EXISTS revisions_chunk ON translation_revisions(chunk_id,id DESC);
