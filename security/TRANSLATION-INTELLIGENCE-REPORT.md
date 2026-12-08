# v0.8.5 implementation verification

Status: development candidate, not production ready. Base: actual v0.8.0 ZIP.

## Executed in packaging environment

- Parsed all 15 TOML, JSON and YAML files in the extracted workspace.
- Ran `src/quality.sql` twice in an in-memory SQLite database (idempotent migration of synthetic old blocks schema).
- Extracted 12 SQL statements from `src/quality.rs`, prepared each with SQLite EXPLAIN and its actual positional bind count.
- Ran the actual policy UPSERT, policy read and active-lease detection queries. Tested rollback of a quality-record insert together with the corresponding translation update.
- Executed the exact-memory lookup for matching and mismatching key/source/kind. Executed the reuse verification query for correct and changed translations. Confirmed a flagged provider record is not eligible and count query reports 3 records, 1 flagged, 1 memory hit, 2 provider records on synthetic data.
- Compared 11 files byte-for-byte with v0.8.0: auth.rs, library.rs, pdf.rs, ocr.rs, extract.rs, workers.rs, task-scheduler lib/schema, security-core lib, design-tokens.json, and PDF fixture. All unchanged. Workspace Cargo package versions were bumped, but no new third-party dependencies added.
- Checked the ZIP integrity after packaging.

These are SQL/config/file-level checks, not a Rust build or execution of the translation engine. No API provider was called.

## Added test source, not executed

- `quality::tests`: warning rules, term boundaries/duplicates, Unicode tail limit.
- `document::tests::long_prose_prefers_boundaries`: preserved source characters and size limit.
- `tests/translation_quality.rs`: opt-in exact reuse, model/book separation, invalid reuse rejection, glossary precedence, bounded preceding context, strict inline rollback, advisory numbers, legacy exclusion/inspection.
- `tests/scheduler_cli.rs::memory_hit_does_not_charge_http_attempt`: loopback-only mock Ollama, one provider attempt and one memory hit, durable budget counters.

## Release blockers and known limits

- No Cargo/rustc installed in the packaging environment. Compilation, Rust tests, actual scheduler HTTP mock, native Iced UI and PDF regression are unverified. Run `cargo generate-lockfile`, `cargo fmt --all`, `cargo check --workspace --locked`, `cargo test --workspace --locked` and `cargo build --workspace --locked` on Windows/Linux. Commit the generated lockfile for CI. Prior security and native PDF release blockers still apply.
- Quality flags are heuristics, not semantic correctness or proof of completeness. Warnings other than the optional inline-code gate do not block save/export. Review output against the source.
- The context is bounded to a prior block; glossary and memory require per-book configuration. No fuzzy memory, second-model review agent, automatic model routing, full chapter context, GUI glossary editor or USD/token meter.
- Existing job budgets remain conservative: reaching an HTTP budget stops the job before a potential subsequent memory hit. Local policy edits are rejected during active leases and should be made after stopping workers. Saved provenance is not retroactively changed.
- No WCAG certification or independent security audit. No OS-level PDF sandbox or hard resource quotas added.
