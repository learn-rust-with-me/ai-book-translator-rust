# Scheduler verification report — v0.7.5

Status: **development candidate, not production approved**. Baseline: `ai-book-translator-v0.7.0-rust.zip`.

## Implemented changes

- New `task-scheduler` crate with SQLite job schema, partial unique indexes, exclusive local runner lock, persisted controls, receipt recovery and durable attempt counters.
- New `src/scheduler.rs` and CLI `jobs` commands; optional watch mode; circuit breaker stops on a failed job. Existing provider adapter now checks a gate before each application-level HTTP send, with bounded retry on connect/timeout as well as 429/5xx.
- Iced Hàng đợi (Alt+8), controls and job settings; multi-book selection now enqueues transactionally. Existing PDF, OAuth, MCP, lease validation, security-core implementation and design tokens retained.

## Checks actually performed

Executed the actual SQL schema and SQL literals extracted from `crates/task-scheduler/src/lib.rs` using SQLite in a temporary local directory:

1. Schema creation; duplicate active book key and SHA identity constraints; all-or-nothing batch rollback.
2. Separate SQLite lock prevents a second process from taking the runner lock while queue writes and pause remain available.
3. Receipt insertion and durable counter increments; recovery honors a persisted pause and preserves counters; terminal jobs permit a new job.
4. A separate process exited abruptly while holding the lock; subsequent process acquired the lock.

All four SQL smoke checks passed. This does **not** execute the Rust wrappers, network adapter, or actual Iced app. JSON/TOML/YAML parsing, five Cargo package versions and local dependency paths checked. Lexical bracket balance checked for changed Rust files (not a Rust syntax or type checker). Twelve critical baseline files were compared byte for byte, including auth, leases, workers, PDF, security-core and both design-token files. No Python runtime, live DB, PDFium library or credentials packaged. Source contains 53 Rust test attributes (including previous tests); new scheduler unit tests and mock CLI integration tests cover persistence, consent, duplicate jobs, request budget including retry, and precise lease recovery. None of the Rust tests have been executed here.

## Release blockers and residual risks

Cargo/rustc unavailable; toolchain fetch could not resolve the host. No compiler, rustfmt, Clippy, dependency audit, real OAuth/AI/PDFium/OS keyring, Windows/Linux native UI or accessibility testing completed. No generated Cargo.lock. Build and validate on target before trusting the candidate. The SQLite smoke tests ran on Linux, not on Windows. No independent security audit or certification.

Scheduler runs one job at a time per local library. Job and book databases do not share an atomic transaction; unrecorded leases can remain until expiry. Counters can conservatively overcount on crash. No exactly-once provider billing, hard monetary/token budget, worker pool, OS-level CPU/RAM limits or sandbox. Pause/cancel is cooperative. CLI watch must be started/supervised by the operator; GUI does not auto-start cloud work. MCP and legacy direct `translate` bypass scheduler budgets; avoid mixing them. No changes to PDF extraction fidelity or OCR in this version.

See `SCHEDULER.md`, `SECURITY.md` and the release checklist for further gates. Do not expose private documents to a public tunnel before security integration tests pass.
