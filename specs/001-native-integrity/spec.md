# Feature Specification: Native PDFium integrity (RC-021)
**Feature branch:** 001-native-integrity | **Created:** 2026-12-09 | **Status:** Implementation candidate

## User stories
**US1 (P1): Reproduce native Windows verification.** As a maintainer, I can rerun the previously successful native PDF/OCR suite against the same PDFium asset. Given the recorded successful baseline, when metadata and archive match the fixed identity, then existing native tests may execute.
**US2 (P1): Reject unexpected artifacts.** Given a wrong asset name, ID, size, digest, URL or missing archive, the validation fails before extraction or loading. A same-size corrupt archive must fail SHA-256.
**US3 (P2): Review evidence.** A reviewer can identify baseline and candidate results separately and see remaining release blockers.

## Requirements
- FR-001: Require exact Windows PDFium release tag, asset name, ID, size, URL and SHA-256 observed in successful run 48103967033.
- FR-002: Verify downloaded bytes against the fixed expected size and SHA-256 before archive extraction.
- FR-003: Test positive metadata and negative metadata/archive cases without network or credentials.
- FR-004: Preserve existing native OCR, original-page integrity, preview and backup/restore checks, read-only CI and locked dependencies.
- FR-005: Do not change application code, Rust dependency versions, license policy or release state. Only synthetic test data.
- FR-006: Record scope, evidence and remaining risks.

## Success criteria
SC-001: Both valid metadata encodings accepted and all ten negative cases rejected.
SC-002: Native Windows job succeeds on the candidate commit with the pin and both ignored native tests executed, preview and backup/restore verified.
SC-003: No security gate relaxed; review of changed files and actual CI results required.

Out of scope: production approval of PDFium 7350, CMap fixture, GPU/lru fix, GUI/IME, real AI translation and release.
