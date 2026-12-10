# v0.9.0 verification report

## Executed in packaging environment

- Unpacked the exact v0.8.5 ZIP as the base, rather than recreating the project.
- Parsed all TOML and JSON documents; checked desktop UI token keys against the Rust UiTokens fields.
- Executed the actual quality/revisions SQL schemas using SQLite on a synthetic checkpoint. Executed active pending lease predicate, revision INSERT, QA replacement, block UPDATE, rollback and commit; confirmed five filters and history query, and provider-memory exclusion after QA method becomes external.
- Tested archive rename with a synthetic file: old bytes retained at archive path, current file absent. This does not test Rust PDF export or transaction/rename failure under Windows.
- Byte-compared 14 retained core files with v0.8.5: auth, leases, scheduler, translation, document, extraction, OCR, PDF, security-core, scheduler crate source/schema, design-tokens, security-rules, sample PDF.
- Compared Iced 0.13.1 upstream text editor API (Content, actions, styles) while implementing the GUI.

## Written but not executed

`tests/workspace_review.rs`: four Rust test functions (synthetic DB, no AI/PDFium). Cargo and rustc unavailable in this runtime. No claim of compilation, Rust test results, native PDFium compatibility, final PDF rendering, GUI usability, security certification or WCAG 2.2 AA compliance. Cargo.lock is not included in the inherited baseline; resolve on your machine, review and commit before CI locked builds. Old source files are not fully audited by this release.

## Risks and required manual verification

- Stop all workers, including external processes, before revision or glossary edits. SQLite active leases provide an additional check, not a process-wide exclusive maintenance lock. A scheduler may have completed a job before a later manual edit, so job history is not proof the latest PDF is present.
- Old PDF archive rename and database commit are intentionally ordered for fail-safe current-output invalidation, not atomic across filesystem/database. Rebuild after a crash if the old PDF was archived but the edit did not commit. Test Windows open-file locks and crash recovery; archive files can consume disk space.
- Validate editor with Vietnamese input method, keyboard navigation, focus visibility, scaling, long text and nested scrolling on real Iced renderer. Preview is raster, not accessible PDF text. Verify PDFium 7350, source/output page counts, page boundaries and missing translated PDF handling.
- Verify QA reports and live warning inspection after glossary change; the stored historical warnings are not automatically recomputed.
- Verify no remote edit tool, no unexpected transmission or API charge. HTTP attempt summary is limited to currently loaded matching jobs, not complete billing telemetry.
