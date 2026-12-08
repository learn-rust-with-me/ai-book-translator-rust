//! Local durable scheduler. No model calls, secrets, or document content in this database.
//! Only lease receipts are capabilities and must never be included in public status/logs.
#![forbid(unsafe_code)]
use anyhow::{bail, Context, Result};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};

const DB: &str = "scheduler.sqlite";
const LOCK: &str = "scheduler-lock.sqlite";
const SCHEMA: &str = include_str!("schema.sql");
const COLUMNS: &str = "id,book_key,book_id,engine,model,local_url,cloud_consent,remote_consent,max_chunks,max_requests,chunks_started,requests_started,state,control,detail,COALESCE((SELECT reported_responses FROM job_usage WHERE job_id=jobs.id),0),COALESCE((SELECT input_tokens FROM job_usage WHERE job_id=jobs.id),0),COALESCE((SELECT output_tokens FROM job_usage WHERE job_id=jobs.id),0),COALESCE((SELECT additional_input_tokens FROM job_usage WHERE job_id=jobs.id),0),COALESCE((SELECT additional_output_tokens FROM job_usage WHERE job_id=jobs.id),0)";
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Spec {
    pub engine: String,
    pub model: String,
    pub local_url: String,
    pub cloud_consent: bool,
    pub remote_consent: bool,
    pub max_chunks: Option<i64>,
    pub max_requests: Option<i64>,
}
impl Spec {
    pub fn validate(&self) -> Result<()> {
        if !matches!(
            self.engine.as_str(),
            "ollama" | "openai" | "gemini" | "claude"
        ) {
            bail!("Unsupported direct AI engine");
        }
        if self.model.is_empty()
            || self.model.len() > 200
            || !self
                .model
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.:/".contains(&b))
        {
            bail!("Invalid model ID");
        }
        if self.engine == "gemini"
            && !self
                .model
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
        {
            bail!("Gemini needs a bare model ID");
        }
        if self.engine == "ollama" {
            security_core::ollama_url(&self.local_url, self.remote_consent)?;
        } else if !self.cloud_consent || !self.local_url.is_empty() {
            bail!("Cloud consent required; cloud job must not contain a custom endpoint");
        }
        if [self.max_chunks, self.max_requests]
            .into_iter()
            .flatten()
            .any(|n| !(1..=10_000_000).contains(&n))
        {
            bail!("Budget must be positive and at most 10000000");
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Job {
    #[serde(default)]
    pub usage: UsageTotals,
    pub id: i64,
    pub book_key: String,
    pub book_id: String,
    pub spec: Spec,
    pub chunks_started: i64,
    pub requests_started: i64,
    pub state: String,
    pub control: String,
    pub detail: String,
}
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct UsageTotals {
    pub reported_responses: i64,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub additional_input_tokens: i64,
    pub additional_output_tokens: i64,
}
#[derive(Debug, Clone, Copy)]
pub struct TokenUsage {
    pub input: i64,
    pub output: i64,
    pub extra_input: i64,
    pub extra_output: i64,
}
fn row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Job> {
    Ok(Job {
        usage: UsageTotals {
            reported_responses: r.get(15)?,
            input_tokens: r.get(16)?,
            output_tokens: r.get(17)?,
            additional_input_tokens: r.get(18)?,
            additional_output_tokens: r.get(19)?,
        },
        id: r.get(0)?,
        book_key: r.get(1)?,
        book_id: r.get(2)?,
        spec: Spec {
            engine: r.get(3)?,
            model: r.get(4)?,
            local_url: r.get(5)?,
            cloud_consent: r.get(6)?,
            remote_consent: r.get(7)?,
            max_chunks: r.get(8)?,
            max_requests: r.get(9)?,
        },
        chunks_started: r.get(10)?,
        requests_started: r.get(11)?,
        state: r.get(12)?,
        control: r.get(13)?,
        detail: r.get(14)?,
    })
}
// Private capability. Intentionally no Debug or Serialize.
pub struct Receipt {
    pub chunk_id: i64,
    pub lease_token: String,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    Pause,
    Resume,
    Cancel,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gate {
    Proceed,
    Pause,
    Cancel,
    Limited,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Completed,
    Paused,
    Cancelled,
    Failed,
    Limited,
}
impl Outcome {
    fn as_str(self) -> &'static str {
        match self {
            Self::Completed => "completed",
            Self::Paused => "paused",
            Self::Cancelled => "cancelled",
            Self::Failed => "failed",
            Self::Limited => "limited",
        }
    }
}
#[derive(Clone)]
pub struct Queue {
    root: PathBuf,
}
// A dedicated SQLite write lock is held by the runner for its full lifetime. Other clients
// operate on scheduler.sqlite, so pause/cancel/list remain available while the lock is held.
// SQLite releases this lock if the process exits. Local filesystem only.
pub struct Runner {
    queue: Queue,
    _lock: Connection,
}
impl Queue {
    pub fn open(root: &Path) -> Result<Self> {
        std::fs::create_dir_all(root)?;
        let q = Self {
            root: root.canonicalize()?,
        };
        let db = q.db()?;
        db.execute_batch(SCHEMA)?;
        Ok(q)
    }
    pub fn root(&self) -> &Path {
        &self.root
    }
    fn connect(&self, name: &str) -> Result<Connection> {
        for suffix in ["-wal", "-shm", "-journal"] {
            security_core::checked_file(&self.root, &format!("{name}{suffix}"), true)?;
        }
        let db = Connection::open(security_core::checked_file(&self.root, name, true)?)?;
        db.busy_timeout(Duration::from_millis(750))?;
        db.execute_batch("PRAGMA foreign_keys=ON; PRAGMA synchronous=FULL;")?;
        Ok(db)
    }
    fn db(&self) -> Result<Connection> {
        self.connect(DB)
    }
    pub fn book_identity(&self, key: &str) -> Result<(PathBuf, String)> {
        let p = security_core::direct_book(&self.root, key)?;
        let data = security_core::bounded_read(
            &security_core::checked_file(&p, "config.json", false)?,
            security_core::MAX_CONFIG,
        )?;
        let v: serde_json::Value = serde_json::from_slice(&data)?;
        let id = v["book_id"].as_str().context("Missing book identity")?;
        if id.len() != 64 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
            bail!("Invalid book identity");
        }
        Ok((p, id.to_owned()))
    }
    pub fn resolve_job(&self, j: &Job) -> Result<PathBuf> {
        let (p, id) = self.book_identity(&j.book_key)?;
        if id != j.book_id {
            bail!("Checkpoint identity changed; refusing queued job");
        }
        Ok(p)
    }
    /// All selected books are inserted transactionally, or none if an invalid book/conflict exists.
    pub fn enqueue(&self, keys: &[String], spec: &Spec) -> Result<Vec<i64>> {
        spec.validate()?;
        if keys.is_empty() || keys.len() > 1000 {
            bail!("Select 1 to 1000 books");
        }
        let mut seen = std::collections::BTreeSet::new();
        let mut books = Vec::new();
        for key in keys {
            if !seen.insert(key) {
                continue;
            }
            let (_, id) = self.book_identity(key)?;
            books.push((key, id));
        }
        let mut db = self.db()?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut ids = Vec::new();
        let active: i64 = tx.query_row(
            "SELECT count(*) FROM jobs WHERE state IN ('queued','running','paused','failed')",
            [],
            |r| r.get(0),
        )?;
        if active + books.len() as i64 > 1000 {
            bail!("Active job limit reached (1000)");
        }
        for (key, id) in books {
            tx.execute("INSERT INTO jobs(book_key,book_id,engine,model,local_url,cloud_consent,remote_consent,max_chunks,max_requests) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",params![key,id,spec.engine,spec.model,spec.local_url,spec.cloud_consent,spec.remote_consent,spec.max_chunks,spec.max_requests]).context("Cannot queue book; an active job may already exist. Resume or cancel it first.")?;
            ids.push(tx.last_insert_rowid());
        }
        tx.commit()?;
        Ok(ids)
    }
    pub fn get(&self, id: i64) -> Result<Job> {
        Ok(self.db()?.query_row(
            &format!("SELECT {COLUMNS} FROM jobs WHERE id=?1"),
            [id],
            row,
        )?)
    }
    pub fn list(&self) -> Result<Vec<Job>> {
        let db = self.db()?;
        let mut s=db.prepare(&format!("SELECT {COLUMNS} FROM jobs ORDER BY CASE WHEN state IN ('queued','running','paused','failed') THEN 0 ELSE 1 END, CASE WHEN state IN ('queued','running','paused','failed') THEN id ELSE -id END LIMIT 1200"))?;
        let rows = s
            .query_map([], row)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }
    pub fn control(&self, id: i64, c: Control) -> Result<()> {
        let db = self.db()?;
        let sql=match c{
            Control::Pause=>"UPDATE jobs SET state=CASE WHEN state='queued' THEN 'paused' ELSE state END, control=CASE WHEN state='running' THEN 'pause' ELSE '' END, updated=unixepoch() WHERE id=?1 AND (state='queued' OR (state='running' AND control=''))",
            Control::Resume=>"UPDATE jobs SET state='queued',control='',detail='',updated=unixepoch() WHERE id=?1 AND state IN ('paused','failed')",
            Control::Cancel=>"UPDATE jobs SET state=CASE WHEN state='running' THEN state ELSE 'cancelled' END,control=CASE WHEN state='running' THEN 'cancel' ELSE '' END,updated=unixepoch() WHERE id=?1 AND state IN ('queued','running','paused','failed')",
        };
        if db.execute(sql, [id])? != 1 {
            bail!("Job cannot make that transition");
        }
        Ok(())
    }
    /// Pause every queued/running job atomically. Running calls finish cooperatively.
    pub fn pause_all(&self) -> Result<usize> {
        Ok(self.db()?.execute("UPDATE jobs SET state=CASE WHEN state='queued' THEN 'paused' ELSE state END,control=CASE WHEN state='running' THEN 'pause' ELSE '' END,updated=unixepoch() WHERE state='queued' OR (state='running' AND control='')",[])?)
    }
    pub fn runner(&self) -> Result<Runner> {
        let lock = self.connect(LOCK)?;
        lock.execute_batch("BEGIN IMMEDIATE;")
            .context("A scheduler is already running for this library (or lock unavailable)")?;
        Ok(Runner {
            queue: self.clone(),
            _lock: lock,
        })
    }
}
impl Runner {
    pub fn interrupted(&self) -> Result<Vec<Job>> {
        Ok(self
            .queue
            .list()?
            .into_iter()
            .filter(|j| j.state == "running")
            .collect())
    }
    pub fn receipt(&self, id: i64) -> Result<Option<Receipt>> {
        Ok(self
            .queue
            .db()?
            .query_row(
                "SELECT chunk_id,lease_token FROM receipts WHERE job_id=?1",
                [id],
                |r| {
                    Ok(Receipt {
                        chunk_id: r.get(0)?,
                        lease_token: r.get(1)?,
                    })
                },
            )
            .optional()?)
    }
    /// Caller first releases the precise unsaved lease (if present). No blanket reset.
    pub fn recover(&self, id: i64) -> Result<()> {
        let mut db = self.queue.db()?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        if tx.execute("UPDATE jobs SET state=CASE control WHEN 'pause' THEN 'paused' WHEN 'cancel' THEN 'cancelled' ELSE 'queued' END, control='', detail='Recovered interrupted runner; budgets retained',updated=unixepoch() WHERE id=?1 AND state='running'",[id])?!=1{bail!("No interrupted job")}
        tx.execute("DELETE FROM receipts WHERE job_id=?1", [id])?;
        tx.commit()?;
        Ok(())
    }
    /// The launch filter is an additional consent boundary; it does not change stored settings.
    pub fn claim(
        &self,
        filter: Option<(&str, &str, &str)>,
        allow_cloud: bool,
        allow_remote: bool,
    ) -> Result<Option<Job>> {
        let mut db = self.queue.db()?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut s = tx.prepare(&format!(
            "SELECT {COLUMNS} FROM jobs WHERE state='queued' ORDER BY id"
        ))?;
        let jobs = s
            .query_map([], row)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        drop(s);
        let mut job = jobs.into_iter().find(|j| {
            filter.map_or(true, |(e, m, u)| {
                j.spec.engine == e && j.spec.model == m && j.spec.local_url == u
            }) && (j.spec.engine == "ollama" || allow_cloud)
                && (!j.spec.remote_consent || allow_remote)
        });
        if let Some(j) = job.as_mut() {
            tx.execute("UPDATE jobs SET state='running',control='',detail='',updated=unixepoch() WHERE id=?1 AND state='queued'",[j.id])?;
            j.state = "running".into();
        }
        tx.commit()?;
        Ok(job)
    }
    pub fn gate(&self, id: i64, check_chunks: bool, check_requests: bool) -> Result<Gate> {
        let j = self.queue.get(id)?;
        if j.state != "running" {
            bail!("Job not running")
        };
        Ok(gate(&j, check_chunks, check_requests))
    }
    /// Count a chunk attempt before sending any request. Crash after reserve but before this
    /// transaction leaves a normal expiring lease; it is never reset without its exact token.
    pub fn record(&self, id: i64, receipt: &Receipt) -> Result<Gate> {
        let mut db = self.queue.db()?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let j = tx.query_row(
            &format!("SELECT {COLUMNS} FROM jobs WHERE id=?1"),
            [id],
            row,
        )?;
        if j.state != "running" {
            bail!("Job not running")
        };
        let g = gate(&j, true, true);
        if g != Gate::Proceed {
            return Ok(g);
        };
        tx.execute(
            "INSERT INTO receipts VALUES(?1,?2,?3)",
            params![id, receipt.chunk_id, receipt.lease_token],
        )?;
        tx.execute(
            "UPDATE jobs SET chunks_started=chunks_started+1,updated=unixepoch() WHERE id=?1",
            [id],
        )?;
        tx.commit()?;
        Ok(g)
    }
    /// Precharge every outbound HTTP attempt, including retries. Conservative on crash.
    pub fn charge_request(&self, id: i64) -> Result<Gate> {
        let mut db = self.queue.db()?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let j = tx.query_row(
            &format!("SELECT {COLUMNS} FROM jobs WHERE id=?1"),
            [id],
            row,
        )?;
        if j.state != "running" {
            bail!("Job not running")
        };
        let g = gate(&j, false, true);
        if g != Gate::Proceed {
            return Ok(g);
        };
        let n: i64 = tx.query_row("SELECT count(*) FROM receipts WHERE job_id=?1", [id], |r| {
            r.get(0)
        })?;
        if n != 1 {
            bail!("No active receipt")
        }
        tx.execute(
            "UPDATE jobs SET requests_started=requests_started+1,updated=unixepoch() WHERE id=?1",
            [id],
        )?;
        tx.commit()?;
        Ok(g)
    }
    /// Record provider-reported counts for the current charged response, at most once per request number.
    pub fn record_usage(&self, id: i64, u: TokenUsage) -> Result<()> {
        if [u.input, u.output, u.extra_input, u.extra_output]
            .into_iter()
            .any(|v| !(0..=100_000_000).contains(&v))
        {
            bail!("Invalid provider token counts")
        }
        let mut db = self.queue.db()?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let (state, request): (String, i64) = tx.query_row(
            "SELECT state,requests_started FROM jobs WHERE id=?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let receipt: i64 =
            tx.query_row("SELECT count(*) FROM receipts WHERE job_id=?1", [id], |r| {
                r.get(0)
            })?;
        if state != "running" || request <= 0 || receipt != 1 {
            bail!("Usage requires a charged active request")
        }
        tx.execute("INSERT INTO job_usage(job_id,last_request_no,reported_responses,input_tokens,output_tokens,additional_input_tokens,additional_output_tokens) VALUES(?1,?2,1,?3,?4,?5,?6) ON CONFLICT(job_id) DO UPDATE SET last_request_no=excluded.last_request_no,reported_responses=job_usage.reported_responses+1,input_tokens=job_usage.input_tokens+excluded.input_tokens,output_tokens=job_usage.output_tokens+excluded.output_tokens,additional_input_tokens=job_usage.additional_input_tokens+excluded.additional_input_tokens,additional_output_tokens=job_usage.additional_output_tokens+excluded.additional_output_tokens WHERE excluded.last_request_no>job_usage.last_request_no",params![id,request,u.input,u.output,u.extra_input,u.extra_output])?;
        tx.commit()?;
        Ok(())
    }
    pub fn clear_receipt(&self, id: i64) -> Result<()> {
        self.queue
            .db()?
            .execute("DELETE FROM receipts WHERE job_id=?1", [id])?;
        Ok(())
    }
    pub fn finish(&self, id: i64, outcome: Outcome, detail: &str) -> Result<Outcome> {
        let mut db = self.queue.db()?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let j = tx.query_row(
            &format!("SELECT {COLUMNS} FROM jobs WHERE id=?1"),
            [id],
            row,
        )?;
        if j.state != "running" {
            bail!("Job not running")
        };
        let n: i64 = tx.query_row("SELECT count(*) FROM receipts WHERE job_id=?1", [id], |r| {
            r.get(0)
        })?;
        if n != 0 {
            bail!("Unreleased receipt; recovery required")
        };
        let outcome = if outcome == Outcome::Completed {
            outcome
        } else {
            match j.control.as_str() {
                "pause" => Outcome::Paused,
                "cancel" => Outcome::Cancelled,
                _ => outcome,
            }
        };
        tx.execute(
            "UPDATE jobs SET state=?2,control='',detail=?3,updated=unixepoch() WHERE id=?1",
            params![id, outcome.as_str(), detail],
        )?;
        tx.commit()?;
        Ok(outcome)
    }
}
fn gate(j: &Job, chunks: bool, requests: bool) -> Gate {
    if j.control == "cancel" {
        Gate::Cancel
    } else if j.control == "pause" {
        Gate::Pause
    } else if (chunks && j.spec.max_chunks.is_some_and(|v| j.chunks_started >= v))
        || (requests && j.spec.max_requests.is_some_and(|v| j.requests_started >= v))
    {
        Gate::Limited
    } else {
        Gate::Proceed
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (tempfile::TempDir, Queue, Spec) {
        let t = tempfile::tempdir().unwrap();
        for k in ["a", "b"] {
            let p = t.path().join(k);
            std::fs::create_dir(&p).unwrap();
            std::fs::write(
                p.join("config.json"),
                format!("{{\"book_id\":\"{}\"}}", k.repeat(64)),
            )
            .unwrap();
        }
        let q = Queue::open(t.path()).unwrap();
        let s = Spec {
            engine: "ollama".into(),
            model: "test".into(),
            local_url: "http://127.0.0.1:11434".into(),
            cloud_consent: false,
            remote_consent: false,
            max_chunks: Some(2),
            max_requests: Some(1),
        };
        (t, q, s)
    }
    #[test]
    fn token_usage_counts_each_charged_request_once() {
        let (_t, q, mut s) = fixture();
        s.max_requests = Some(3);
        let id = q.enqueue(&["a".into()], &s).unwrap()[0];
        let r = q.runner().unwrap();
        r.claim(None, false, false).unwrap();
        let u = TokenUsage {
            input: 10,
            output: 5,
            extra_input: 2,
            extra_output: 3,
        };
        assert!(r.record_usage(id, u).is_err());
        r.record(
            id,
            &Receipt {
                chunk_id: 1,
                lease_token: "test".into(),
            },
        )
        .unwrap();
        assert_eq!(r.charge_request(id).unwrap(), Gate::Proceed);
        r.record_usage(id, u).unwrap();
        r.record_usage(id, u).unwrap();
        assert_eq!(r.charge_request(id).unwrap(), Gate::Proceed);
        r.record_usage(id, u).unwrap();
        let j = q.get(id).unwrap();
        assert_eq!(j.usage.reported_responses, 2);
        assert_eq!(j.usage.input_tokens, 20);
        assert_eq!(j.usage.additional_output_tokens, 6);
        r.clear_receipt(id).unwrap();
        assert!(r.record_usage(id, u).is_err());
    }
    #[test]
    fn durable_recovery_and_budgets() {
        let (_t, q, s) = fixture();
        let ids = q.enqueue(&["a".into(), "b".into()], &s).unwrap();
        {
            let r = q.runner().unwrap();
            assert!(q.runner().is_err());
            let j = r.claim(None, false, false).unwrap().unwrap();
            assert_eq!(j.id, ids[0]);
            assert_eq!(
                r.record(
                    j.id,
                    &Receipt {
                        chunk_id: 1,
                        lease_token: "dummy-test-receipt".into()
                    }
                )
                .unwrap(),
                Gate::Proceed
            );
            assert_eq!(r.charge_request(j.id).unwrap(), Gate::Proceed);
            assert_eq!(r.charge_request(j.id).unwrap(), Gate::Limited);
        }
        let r = q.runner().unwrap();
        assert_eq!(r.interrupted().unwrap().len(), 1);
        assert!(r.receipt(ids[0]).unwrap().is_some());
        r.recover(ids[0]).unwrap();
        assert_eq!(q.get(ids[0]).unwrap().requests_started, 1);
        assert_eq!(q.get(ids[0]).unwrap().state, "queued");
        assert_eq!(q.get(ids[1]).unwrap().state, "queued");
    }
    #[test]
    fn controls_and_duplicates() {
        let (_t, q, s) = fixture();
        let ids = q.enqueue(&["a".into()], &s).unwrap();
        assert!(q.enqueue(&["b".into(), "a".into()], &s).is_err());
        assert_eq!(q.list().unwrap().len(), 1);
        let r = q.runner().unwrap();
        let j = r.claim(None, false, false).unwrap().unwrap();
        q.control(j.id, Control::Pause).unwrap();
        assert_eq!(r.gate(j.id, true, true).unwrap(), Gate::Pause);
        assert_eq!(
            r.finish(j.id, Outcome::Failed, "test").unwrap(),
            Outcome::Paused
        );
        q.control(ids[0], Control::Resume).unwrap();
        q.control(ids[0], Control::Cancel).unwrap();
        assert!(q.control(ids[0], Control::Resume).is_err());
        assert!(r.claim(None, false, false).unwrap().is_none());
    }
    #[test]
    fn scope_and_consent() {
        let (_t, q, mut s) = fixture();
        assert!(q.enqueue(&["../a".into()], &s).is_err());
        s.engine = "openai".into();
        s.local_url.clear();
        assert!(q.enqueue(&["a".into()], &s).is_err());
        s.cloud_consent = true;
        q.enqueue(&["a".into()], &s).unwrap();
        let r = q.runner().unwrap();
        assert!(r.claim(None, false, false).unwrap().is_none());
        assert!(r
            .claim(Some(("openai", "wrong", "")), true, false)
            .unwrap()
            .is_none());
        assert!(r
            .claim(Some(("openai", "test", "")), true, false)
            .unwrap()
            .is_some());
    }
}
