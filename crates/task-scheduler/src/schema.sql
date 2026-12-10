CREATE TABLE IF NOT EXISTS jobs (
 id INTEGER PRIMARY KEY AUTOINCREMENT,
 book_key TEXT NOT NULL,
 book_id TEXT NOT NULL,
 engine TEXT NOT NULL CHECK(engine IN ('ollama','openai','gemini','claude')),
 model TEXT NOT NULL,
 local_url TEXT NOT NULL,
 cloud_consent INTEGER NOT NULL CHECK(cloud_consent IN (0,1)),
 remote_consent INTEGER NOT NULL CHECK(remote_consent IN (0,1)),
 max_chunks INTEGER CHECK(max_chunks > 0),
 max_requests INTEGER CHECK(max_requests > 0),
 chunks_started INTEGER NOT NULL DEFAULT 0 CHECK(chunks_started >= 0),
 requests_started INTEGER NOT NULL DEFAULT 0 CHECK(requests_started >= 0),
 state TEXT NOT NULL DEFAULT 'queued' CHECK(state IN ('queued','running','paused','failed','cancelled','limited','completed')),
 control TEXT NOT NULL DEFAULT '' CHECK(control IN ('','pause','cancel')),
 detail TEXT NOT NULL DEFAULT '',
 created INTEGER NOT NULL DEFAULT (unixepoch()),
 updated INTEGER NOT NULL DEFAULT (unixepoch())
);
CREATE UNIQUE INDEX IF NOT EXISTS one_active_job_per_book ON jobs(book_key)
 WHERE state IN ('queued','running','paused','failed');
CREATE UNIQUE INDEX IF NOT EXISTS one_active_job_per_identity ON jobs(book_id)
 WHERE state IN ('queued','running','paused','failed');
CREATE INDEX IF NOT EXISTS jobs_state_id ON jobs(state,id);
CREATE TABLE IF NOT EXISTS receipts (
 job_id INTEGER PRIMARY KEY REFERENCES jobs(id),
 chunk_id INTEGER NOT NULL,
 lease_token TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS job_usage (
 job_id INTEGER PRIMARY KEY REFERENCES jobs(id),
 last_request_no INTEGER NOT NULL CHECK(last_request_no > 0),
 reported_responses INTEGER NOT NULL CHECK(reported_responses > 0),
 input_tokens INTEGER NOT NULL CHECK(input_tokens >= 0),
 output_tokens INTEGER NOT NULL CHECK(output_tokens >= 0),
 additional_input_tokens INTEGER NOT NULL CHECK(additional_input_tokens >= 0),
 additional_output_tokens INTEGER NOT NULL CHECK(additional_output_tokens >= 0)
);
