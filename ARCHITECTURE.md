# AI Book Translator architecture — v0.8.0

Existing modular monolith remains the baseline; no broad crate migration while stabilizing. All first-party application logic is Rust. The UI uses Iced and iced-design-framework; security-core is a reusable crate for validation and credentials. No Python runtime.

```
Iced desktop (library, themes, AI, security, tunnel, jobs)
    |-- task-scheduler crate (durable job metadata and controls)
    | typed CLI subprocess commands
    v
ai-book-translator (CLI / MCP HTTP)
    |-- OAuth introspection / request gates / tool schema / library scope
    |-- Book / SQLite blocks + block_leases (transactional)
    |-- Scheduler runner / durable job budgets / circuit breaker
    |-- Direct provider adapters (Ollama, OpenAI, Gemini, Claude)
    |-- PDF worker supervisor (init, cover, build)
            |-- lopdf extraction + PDFium fallback + optional local Tesseract OCR + cover
            |-- structured document index + PDF renderer: original pages + Vietnamese pages + bookmarks
```

A lease table is added using CREATE TABLE IF NOT EXISTS when reserving/saving. Existing block rows and translations remain unchanged. Reserve pending blocks with SQLite IMMEDIATE transaction. MCP TTL 900 s, direct worker TTL 3600 s; after expiry a new token may be issued, stale save denied. Saved rows retain token for idempotent identical retry. Releasing an unsaved lease does not mark it completed. Do not mix old and new executables against a live checkpoint.

GUI direct AI mode enqueues persistent jobs through the task-scheduler crate, then spawns one scheduler runner per library using typed CLI arguments. A separate SQLite lock connection serializes runners; the queue DB remains available for controls. The runner reuses existing block leases and provider adapters, precharges application-level HTTP attempts, and restores only its own recorded leases after interruption. See SCHEDULER.md. Source is staged and published only after complete import. PDF worker receives restricted environment and wall-clock deadline. OS-level sandboxing remains a later required hardening step.

OAuth local mode is diagnostic only. OAuth public mode validates the configured owner per request, one library, and bound resource. Public URL may be discovered once; changing it requires restarting the server. UI book selection is workflow guidance, not an authorization boundary. MCP can't trigger a ChatGPT session without Workspace scheduling/authorization.

See SECURITY.md for trust assumptions, security/THREAT-MODEL.md for risks, and ROADMAP.md for further work.

## v0.8.0 PDF engine

See PDF-ENGINE.md. Existing SQLite block IDs and schema are unchanged for old books. For new books, immutable source checksums, typed blocks, page coverage and OCR coordinates are stored in document.json. Validate the index before publishing a new PDF. OCR uses the same isolated import path, with per-page timeout and an allowlisted environment; it is not an OS sandbox.

## v0.8.5: book-local intelligence

`reserve -> prepare_translation -> exact memory lookup OR existing gated provider HTTP -> save_intelligent -> lease verification + QA provenance + translation commit`. MCP uses the effective glossary and common QA save transaction but does not gain direct-provider memory/context. `src/quality.rs` and `src/quality.sql` extend per-book SQLite. A report/inspection never changes saved translations. No additional service or credential source. Existing scheduler receipts and budgets remain authoritative; a cache hit does not charge an HTTP attempt. See TRANSLATION-INTELLIGENCE.md for limits and consent boundaries.

## v0.9.0 local review boundary
`src/workspace.rs` exposes paged local editor and revision APIs to the desktop library dependency. `src/revisions.sql` extends existing checkpoints without changing chunk IDs. `desktop/src/workspace.rs` owns CAT UI state; backend `preview-page` reuses `workers.rs` process timeout and reduced environment. No MCP edit tool. See WORKSPACE.md.

## v0.9.5 deployment layer
`deployment` samples host resources and provides local doctor and synthetic SQLite benchmark; `backup` stages offline per-book snapshots with SHA-256 and SQLite VACUUM INTO. Scheduler `job_usage` stores monotonic per-request aggregate provider counts (not billing). GUI samples in blocking tasks and reads catalog progress instead of polling subprocesses. Installed and portable data roots differ; Linux service cgroup limits apply to translator descendants, not Ollama.
