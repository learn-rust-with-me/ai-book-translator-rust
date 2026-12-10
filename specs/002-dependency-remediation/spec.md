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

## GUI font resource acceptance (T080)
FR-006: Before any fontdb candidate promotion, bound TTC face count before both binary-source allocation and file-source iteration. Reject zero, over-limit, unsupported/truncated headers and out-of-range face offsets without inserting partial faces. Preserve standalone font behavior, original license and copied-parser attribution, and exact resolver/graph checks.
SC-004: Both Windows/Linux must demonstrate matching baseline metadata and valid TTC v1/v2 behavior, candidate-only bounded memory/file fixture (256 accepted, 257 rejected), malformed collection rejection, unchanged protected dependency pins, actual CPU/GPU compile/tests, and strict audit. This experimental limit is per collection, not a whole-process quota or a security certification. Crossfont and GUI/IME acceptance, final license decisions and combined graph remain independent gates.

FR-007: Resolve the reviewed hardened fontdb and Crossfont candidates together with Cargo on both OS; require exact reviewed dependency identity union minus ttf-parser, unchanged prior pins, active CPU/GPU compiler separation and repeated TTC/matching checks. Preserve exact upstream copied-parser license texts. Export actual candidate evidence and run strict audit and unchanged deny independently. No production import before review of exact combined graph, source, license and native risks.
SC-005: Both combined candidates resolve identical lock bytes, no ttf-parser/owned_ttf_parser/ab_glyph or previously pruned packages, no new unrelated versions/checksums, all compatibility and compiler guards pass. Zero strict audit warnings is required for final acceptance; license, visual GUI/IME and other native gates remain separate.

FR-008: Assess actual native Crossfont title rasterization in isolated Linux CI with checksum-verified sctk-adwaita title renderer source, trusted DejaVu fonts, actual system FreeType/fontconfig shared library evidence, per-glyph Vietnamese coverage at two sizes, and nonempty title pixmaps after title/scale/color changes. Verify only fixture dependency edges and restore exact candidate lock/manifest. This is not compositor, IME, packaging or native CVE acceptance.

FR-009: Run the actual default CPU translator-desktop executable with the exact accepted Linux combined candidate lock in a private headless Wayland compositor and private session bus. Require protocol evidence linking title, configured main surface, non-null attached buffer and commit, plus committed CSD child buffer of that same surface. Reject unrelated, unconfigured, null-buffer and missing-decoration traces. Use no actual books or user settings, no X11/display fallback, bounded process/log lifecycle and unchanged lock. This is a compositor/frame smoke, not full visual, input/IME, native GPU, or distribution acceptance.

FR-010: Stage only verified runtime vendor source/notice files and the exact cross-OS Cargo-produced combined root manifest/lock on development branch. Retain original patched candidate manifests and allow only dev-test/example/bench/dependency/profile pruning in active manifests. No upstream CI/shell, font binaries, screenshots or test fixtures imported. Verify inventory/tamper rejection and actual locked graph in permanent CI; rerun TTC, native Crossfont and actual Wayland smoke on committed bytes. All security/license gates remain strict; staging is not release acceptance.

FR-011: Preserve first-party licensing rights and existing security policy; retain exact webpki-roots locked CA data agreement in development artifacts. A read-only policy proposal may test unpublished first-party workspace and exact-version CDLA exception with negative controls, but must not change committed deny.toml, lock or first-party license/publication metadata without explicit owner approval. Full release acceptance still requires actual committed strict gates and runtime/notice review.

FR-012: Under the T092 requested scope, mark exactly five first-party workspace members unpublished and permit only locked webpki-roots 1.0.12 CDLA-Permissive-2.0. Keep original license text, guard exact policy and publication-only manifest deltas, reject auxiliary exceptions, require corrected actual negative controls and full-workspace/all-features Cargo Deny in addition to existing strict audit/default policy/Gitleaks. No public first-party license grant, dependency/lock/TLS change or general exception; no release until actual gates pass.

FR-013: PDF worker failures must not replay raw stderr or JSON parse diagnostics; verify both output files against bounds after process exit and reject invalid/missing/oversized output. Development packagers verify exact CA notice and include original committed vendor notices and SECURITY.md. CI tests actual packages in isolated runners, no unsigned artifact release or automatic native binary fetch. Actual operator IME/visual/hardware GPU and remaining review are distinct requirements.
