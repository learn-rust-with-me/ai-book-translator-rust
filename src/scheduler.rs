//! Durable local translation runner. Reuses the existing provider and PDF worker boundaries.
use crate::translation::{Engine, Translator};
use ai_book_translator::{workers, Book, WORKER_TTL};
use anyhow::{anyhow, bail, Context, Result};
use serde_json::{json, Value};
use task_scheduler::{Gate, Job, Outcome, Queue, Receipt, Runner};

fn engine(name: &str) -> Result<Engine> {
    match name {
        "ollama" => Ok(Engine::Ollama),
        "openai" => Ok(Engine::Openai),
        "gemini" => Ok(Engine::Gemini),
        "claude" => Ok(Engine::Claude),
        _ => bail!("Unknown job provider"),
    }
}
fn stop(g: Gate) -> Option<(Outcome, &'static str)> {
    match g {
        Gate::Proceed => None,
        Gate::Pause => Some((Outcome::Paused, "Paused at safe boundary")),
        Gate::Cancel => Some((Outcome::Cancelled, "Cancelled; saved chunks retained")),
        Gate::Limited => Some((
            Outcome::Limited,
            "Durable chunk or HTTP attempt budget reached",
        )),
    }
}

async fn execute(
    q: &Queue,
    r: &Runner,
    j: &Job,
    allow_cloud: bool,
    allow_remote: bool,
) -> Result<(Outcome, String)> {
    j.spec.validate()?;
    let book = Book::open(&q.resolve_job(j)?)?;
    let mut translator = None;
    loop {
        let g = r.gate(j.id, false, false)?;
        if let Some((state, detail)) = stop(g) {
            return Ok((state, detail.into()));
        }
        if !ai_book_translator::deployment::memory_ready()? {
            return Ok((
                Outcome::Paused,
                "Host memory below configured threshold; free memory and resume".into(),
            ));
        }
        let progress = book.progress()?;
        if progress["total"].as_u64().unwrap_or(0) == 0 {
            bail!("Checkpoint contains no chunks")
        }
        if progress["remaining"] == 0 {
            workers::build(book.root())?;
            if book.progress()?["pdf_ready"] != true {
                bail!("PDF not published")
            }
            return Ok((Outcome::Completed, "All chunks saved; PDF ready".into()));
        }
        if let Some((state, detail)) = stop(r.gate(j.id, true, true)?) {
            return Ok((state, detail.into()));
        }
        if translator.is_none() {
            translator = Some(Translator::new(
                engine(&j.spec.engine)?,
                j.spec.model.clone(),
                j.spec.local_url.clone(),
                j.spec.cloud_consent && allow_cloud,
                j.spec.remote_consent && allow_remote,
            )?);
        }
        let t = translator.as_ref().context("Translator unavailable")?;
        let v = book.reserve(1, WORKER_TTL)?;
        let Some(chunk) = v["chunks"].as_array().and_then(|a| a.first()) else {
            return Ok((Outcome::Paused,"Pending chunks are leased elsewhere; resume after lease expiration or other worker completes".into()));
        };
        let id = chunk["id"].as_i64().context("Invalid chunk ID")?;
        let token = chunk["lease_token"].as_str().context("Missing lease")?;
        let book_id = v["book_id"].as_str().context("Missing book ID")?;
        let source = chunk["source"].as_str().context("Missing source")?;
        // Reservation must be recorded before any provider request. A crash before record
        // can leave an unrecorded expiring lease, never an unsafe blanket lease reset.
        match r.record(
            j.id,
            &Receipt {
                chunk_id: id,
                lease_token: token.to_owned(),
            },
        ) {
            Ok(Gate::Proceed) => {}
            Ok(g) => {
                book.release(book_id, id, token)?;
                let (state, detail) = stop(g).context("Unexpected gate")?;
                return Ok((state, detail.into()));
            }
            Err(e) => {
                let _ = book.release(book_id, id, token);
                return Err(e);
            }
        }
        let mut blocked = None;
        let result = match book.prepare_translation(id, token, &t.profile()) {
            Ok(prepared) => {
                let text = if let Some(text) = &prepared.memory {
                    Ok(text.clone())
                } else {
                    t.request_gated(
                        source,
                        &prepared,
                        || {
                            let g = r.charge_request(j.id)?;
                            if g == Gate::Proceed {
                                Ok(())
                            } else {
                                blocked = Some(g);
                                Err(anyhow!("Request stopped by scheduler"))
                            }
                        },
                        |usage| r.record_usage(j.id, usage),
                    )
                    .await
                };
                text.and_then(|text| book.save_intelligent(book_id, id, token, &text, &prepared))
            }
            Err(e) => Err(e),
        };
        // Release only the exact capability, never another worker's lease. For saved chunks
        // release is a no-op; the old token remains for idempotent replay.
        if result.is_err() {
            book.release(book_id, id, token)?;
        }
        r.clear_receipt(j.id)?;
        if let Some(g) = blocked {
            let (state, detail) = stop(g).context("Unexpected gate")?;
            return Ok((state, detail.into()));
        }
        result?;
        eprintln!("Scheduler job {} saved chunk {}", j.id, id);
    }
}

// Map only known error categories to status. Never store arbitrary provider or PDF error bodies.
fn safe_failure(e: &anyhow::Error) -> String {
    let s = e.to_string();
    let reason = if s.starts_with("Provider HTTP 401") || s.starts_with("Provider HTTP 403") {
        "Provider rejected credentials or permission (401/403)"
    } else if s.starts_with("Provider HTTP 429") {
        "Provider rate limit or quota (429)"
    } else if s.starts_with("Provider HTTP 404") {
        "Provider/model endpoint unavailable (404)"
    } else if s.starts_with("Provider HTTP 5") {
        "Provider server error (5xx)"
    } else if s.starts_with("Missing OPENAI_API_KEY")
        || s.starts_with("Missing GEMINI_API_KEY")
        || s.starts_with("Missing ANTHROPIC_API_KEY")
        || s.starts_with("Empty credential")
    {
        "Missing provider credential; check environment or OS keyring"
    } else if s.starts_with("Provider network error") {
        "Provider network error"
    } else if s.starts_with("Quality gate:") {
        "Quality gate rejected missing inline code; inspect translation policy and retry"
    } else if s.starts_with("PDF worker") {
        "PDF worker failed; use local build command for diagnostics"
    } else if s.starts_with("Checkpoint identity changed") {
        "Checkpoint identity changed; cancel this job and inspect the source"
    } else {
        "Job failed: check provider, model, checkpoint and PDF worker"
    };
    format!("{reason}; resume explicitly")
}

pub async fn run(
    q: Queue,
    filter: Option<(&str, &str, &str)>,
    allow_cloud: bool,
    allow_remote: bool,
    watch: bool,
) -> Result<Value> {
    let r = q.runner()?;
    // The dedicated local SQLite lock proves the previous scheduler is no longer active.
    // Restore only its recorded leases; direct CLI/MCP leases remain untouched.
    for j in r.interrupted()? {
        if let Some(receipt) = r.receipt(j.id)? {
            let b = Book::open(&q.resolve_job(&j)?)?;
            b.release(&j.book_id, receipt.chunk_id, &receipt.lease_token)?;
        }
        r.recover(j.id)?;
        eprintln!("Recovered scheduler job {}", j.id);
    }
    let mut processed = 0u64;
    loop {
        if !ai_book_translator::deployment::memory_ready()? {
            if !watch {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_secs(15)).await;
            continue;
        }
        let Some(j) = r.claim(filter, allow_cloud, allow_remote)? else {
            if !watch {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_secs(3)).await;
            continue;
        };
        let (outcome, detail) = match execute(&q, &r, &j, allow_cloud, allow_remote).await {
            Ok(v) => v,
            Err(e) => {
                // No raw provider response, model content, token or private path in scheduler status.
                // If cleanup failed, retain receipt and running state for the next recovery.
                if r.receipt(j.id)?.is_some() {
                    bail!("Scheduler cleanup failed; restart runner to recover its recorded lease")
                }
                (Outcome::Failed, safe_failure(&e))
            }
        };
        let outcome = r.finish(j.id, outcome, &detail)?;
        processed += 1;
        eprintln!("Scheduler job {}: {:?}", j.id, outcome);
        if outcome == Outcome::Failed {
            // Circuit breaker: don't repeat an outage or bad credential across the entire queue.
            // Failed job and remaining queued jobs stay on disk. Operator can resume/restart.
            bail!(
                "Scheduler stopped after job {} failed; remaining jobs retained",
                j.id
            )
        }
    }
    Ok(
        json!({"processed":processed,"message":"No more eligible queued jobs; paused, failed or other provider jobs remain on disk"}),
    )
}
