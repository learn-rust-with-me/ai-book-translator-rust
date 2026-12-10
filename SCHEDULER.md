# Persistent Scheduler v0.7.5

## Scope and invariants

The `task-scheduler` crate stores queue metadata and controls independently from Iced and LLM adapters. `src/scheduler.rs` owns execution. It is a local sequential scheduler, not a distributed queue or cloud service. All application code is Rust. No additional external dependency beyond crates already in the workspace was required.

- Library root is the parent of `--work`. Use canonical direct-child book keys and 64-digit SHA-256 checkpoint identity; reject changed identity. A partial unique index prevents more than one active job per key or SHA identity. Batch enqueue is all-or-nothing. Older checkpoint schemas remain intact; leases are the v0.7.0 lazy migration.
- `scheduler-lock.sqlite` holds a separate `BEGIN IMMEDIATE` SQLite transaction for the runner lifetime. This prevents competing cooperating runner processes; local-filesystem SQLite locking is required. Job controls use `scheduler.sqlite` and do not need the runner lock.
- `queued -> running -> completed | paused | failed | limited | cancelled`; queued jobs can pause/cancel directly. Paused and failed can resume to queued. Limited and cancelled are terminal. A running job's control field is checked before every chunk and send. Final successful PDF publication wins if a pause/cancel arrives during final export.
- At enqueue, store provider, model, endpoint, consent and immutable budget. At launch require fresh consent for cloud and remote HTTPS. GUI filters provider/model/URL to current settings. No fallback provider, arbitrary tool calls, or model instructions executing shell. The scheduler is not exposed over MCP.
- Reserve one chunk using the existing Book transaction. Record the private `(job_id, chunk_id, lease_token)` receipt and increment `chunks_started` before contacting a model. Check and precharge `requests_started` before each application-level HTTP send including retries. Release an unsaved lease by exact token on error; never use blanket reset in scheduler. Validate lease on save; never overwrite saved chunks.
- When `remaining == 0`, invoke the existing PDF worker (before applying a new budget gate). Mark completed only if the PDF is ready. Neither limited nor cancelled nor paused implies a fully translated PDF.
- On provider/job failure, mark failed and stop the runner (conservative circuit breaker). Other queued jobs remain available. Pause/resume is cooperative; in-flight requests, backoff and PDF operations can take time. The user must explicitly resume failures; no timed half-open breaker.

## Crash windows

| Point of interruption | Recovery |
|---|---|
| Before job claim commits | Job remains queued |
| After claim, before lease | Running -> queued on next locked runner startup |
| After book reserve, before durable receipt | Unrecorded lease may remain until TTL; no blanket release |
| After receipt, before HTTP | Recovery releases exact unsaved lease; chunk-attempt counter stays charged |
| After HTTP precharge, before send/result | Counter stays charged, possible provider billing; release exact unsaved lease |
| After save, before receipt cleared | Exact release is a no-op for saved block; saved content stays; no retranslation |
| After PDF publish, before job completion | Next runner sees all chunks saved and existing PDF, completes idempotently |
| After a persisted pause/cancel command | Recovery honors the persisted command |

No cross-database atomic transaction between book and job DB is claimed. Receipt recovery errors fail closed and leave state available for repair; do not delete databases or forcibly clear unrelated leases. `jobs run --watch` can be supervised externally; app startup itself does not run cloud jobs automatically. GUI close still terminates its own child scheduler, so use a separate CLI process for unattended execution.

## Limits

One sequential runner per library. Budget counts application send attempts, not tokens, exact network retransmissions, actual provider charges or hard USD cap. Direct CLI `translate` and MCP can bypass job budgets; do not mix for a metered run. Crash recovery cannot guarantee exactly-once external API use. Lease TTL remains 60 minutes for direct worker. No OS-level sandbox, worker pool, hard memory/CPU quotas, persistent retry timer, OCR, or advanced PDF layout reconstruction in this release. Runner lock requires a trusted local disk (no NAS/network/cloud synced database). Native Rust compilation, real provider calls and OS tests are not verified in the packaging environment.

## v0.9.5 usage and memory
`job_usage` is created idempotently on queue open. The runner records observed provider counts after a charged HTTP response, at most once per request sequence; no cache hit increments counts. Missing usage is not zero billing. Optional BOOK_MIN_AVAILABLE_MIB checks host memory before claim and between blocks. A paused job requires explicit resume; watch can wait for available memory before claiming new jobs.
