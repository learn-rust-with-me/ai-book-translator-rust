CREATE TABLE IF NOT EXISTS translation_policy (
 id INTEGER PRIMARY KEY CHECK(id=1),
 memory INTEGER NOT NULL CHECK(memory IN (0,1)),
 context INTEGER NOT NULL CHECK(context IN (0,1)),
 strict_inline INTEGER NOT NULL CHECK(strict_inline IN (0,1)),
 global_terms TEXT NOT NULL,
 book_terms TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS quality_records (
 chunk_id INTEGER PRIMARY KEY REFERENCES blocks(id),
 method TEXT NOT NULL CHECK(method IN ('provider','memory','external')),
 profile_hash TEXT NOT NULL,
 memory_key TEXT NOT NULL,
 warning_count INTEGER NOT NULL CHECK(warning_count>=0),
 warnings TEXT NOT NULL,
 reused_from INTEGER REFERENCES blocks(id),
 CHECK((method='memory' AND reused_from IS NOT NULL) OR (method<>'memory' AND reused_from IS NULL))
);
CREATE INDEX IF NOT EXISTS quality_memory ON quality_records(memory_key,method,warning_count);
