# Roadmap to v1.0

- v0.7.0 development candidate: security-core, OS credential storage, request gates, PDF worker, SQLite leases, security rules and CI templates. First release gate is compilation/test and native validation.
- v0.7.x: fix compiler and integration findings; OS sandbox (Windows restricted token/Job Object; Linux isolated user/cgroup), hard RAM/CPU/disk limits, full PDF sanitization assessment, native dependency SBOM, independent audit and fuzzing. Pin dependencies/toolchain after resolving Cargo.lock.
- v0.7.5 development candidate: durable job scheduler, SQLite control state, one runner per library, cooperative pause/resume/cancel, crash receipt recovery, chunk/HTTP attempt budgets, CLI watch, Iced job manager. Compiler/mock Rust/native integration gates pending. No worker pool, monetary/token budget, or OS sandbox yet.
- Outstanding release gate: validate v0.7.0/0.7.5 builds on Windows and Linux, real PDF/provider integrations, abrupt termination and security gates.
- v0.8.0 development candidate: structured block index, OCR fallback and coordinates, fenced-code preservation, word wrapping and Vietnamese page bookmarks. Full native layout, mixed text/image recognition, table/formula reconstruction, review workflow and compiled integration remain open.
- v0.8.5 development candidate: per-book glossary snapshots/overrides, opt-in exact translation memory and bounded context, heuristic prose splitting, deterministic QA provenance and library counters. Native build and Rust integration gates pending; second-model semantic review, fuzzy memory and automatic model routing not implemented.
- v0.9.0 development candidate: raster PDF viewer, bilingual local editor, revision history, QA filters, glossary editor, explicit re-export and historical scheduler HTTP counters. Full native validation, semantic Review Agent, model discovery, token and monetary cost tracking remain open.
- v0.9.5: installers and service deployment, signed release, performance and accessibility testing.
- v1.0.0: only after production gates and documented verification pass.

- v0.9.5 development candidate: local doctor, host CPU/RAM telemetry, opt-in memory admission, usage counts, offline per-book snapshot, synthetic SQLite benchmark, Windows packaging source and Linux headless/systemd template. Actual Cargo build, security gates, native renderer, installer signing and real-book load tests remain pending. v1.0.0 is not eligible until verified.
