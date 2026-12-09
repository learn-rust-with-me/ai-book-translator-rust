# Feature: Dependency Security Remediation
Branch: 002-dependency-remediation | Baseline: 1436b7d | Created: 2026-12-09

## User stories
- P0: remove yanked Serde package versions with minimal lock changes and verify real resolver output.
- P0: determine whether cryoglyph 0.1.0 compiles with the patched lru 0.18.5 on the explicitly enabled Iced GPU path, without altering production manifests or weakening security checks.
- P1: map other warnings to introducing dependencies and separate license decisions from technical repairs.

## Requirements
FR-001: Replace all three yanked Serde 1.0.229 family versions with compatible non-yanked registry releases, starting with 1.0.228. Require real Cargo resolution, lock identity verification and locked tests.
FR-002: No unreviewed changes to SQLite, lopdf, PDFium, OAuth, cloud consent, secret store, checkpoint, UI or scheduler behavior.
FR-003: Test temporary cryoglyph manifest-only patch using checksum-verified upstream archive and lru 0.18.5 (RustSec RUSTSEC-2026-0253 fixed >=0.18.2). Confirm active GPU graph and compilation; do not commit a temporary lock or vendor package before review.
FR-004: Record baseline, candidate audit findings and license blockers. Keep all existing security gates strict; no exceptions or license decisions without owner approval.
FR-005: Use read-only hosted runners and synthetic tests. Never publish a release, merge master, force push, or claim a fix based only on a probe.

## Acceptance
SC-001: Serde family no longer resolves yanked 1.0.229, actual generated lock committed and verified; Windows/Linux standard gates pass, audit confirms removal of all three yanked findings.
SC-002: GPU compatibility probe passes locked active graph and compilation; permanent lru remediation separately requires reviewed source, reproducible lock and strict audit.
SC-003: Remaining findings and license decisions recorded, no policy downgrade.
