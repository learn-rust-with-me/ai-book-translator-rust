# Phase 002 — Consolidated mainline preflight

Status: `PHASE_002_CI_PASS — WAITING_CONSOLIDATED_PR_REVIEW_AND_RUNTIME_UAT` (2026-12-09).

## Frozen accepted source and intended base

- Source: `002-dependency-remediation` at `d00b9b2d23ae4937d07a53b3e01499bc942ddb7f` — all eleven push workflows PASS.
- Base: `master` at `3b4b54ef90cd16ca46dd31fe813fd8fe8564f9ff` when inspected.
- Integration: `integration/phase-002-verified`, a documentation-only descendant of the verified source. Recheck actual PR head/base and proposed merge revision; acceptance is not inferred for later code changes.
- Cargo.lock: 579 packages, 147257 bytes, SHA-256 `b6f270566568e866aa86747dc1be260cdcec2755a5497e7748fee29dedeb548b`.
- Evidence: [verification.md](verification.md), [security workflow](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48281341474), [scoped license regression](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48281341463).

## Consolidation scope

| Prior PR | Head branch | Inspected SHA | Commits beyond previous |
|---|---|---|---:|
| #1 | release/v0.9.5-sync | 182d77183003a255f564c43f19ec7e2702a3c072 | 14 |
| #2 | experiment/iced-0.14-rc | b5a67a7cd118e6bd14cc1c4035d6897a091448e9 | 12 |
| #3 | 001-native-integrity | 1436b7ddad4742bbb62e13114efb0e78b2cd1ee8 | 1 |
| #4 | 002-dependency-remediation | d00b9b2d23ae4937d07a53b3e01499bc942ddb7f | 32 |

Every adjacent compare is ahead/zero behind. Final source 59 ahead/zero behind master; GitHub compare reports 297 changed files before integration docs. Keep original branches/PRs for traceability. Do not merge intermediate red snapshots individually.

Separate `experiment/iced-0.14-renderer` at `05d623df1ae43593e30d4fff9957be064ea8b418`: one divergent commit, changes only the old GUI manifests and feasibility workflow/report; all three original workflows failed. Current final head has reviewed Iced 0.14 migration, CPU fallback and opt-in GPU. Exclude this historical experiment; do not cherry-pick or delete it.

## Accepted CI at the source head

- [x] [Native PDF and OCR validation (synthetic) — 48281341512](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48281341512)
- [x] [Scoped license policy regression (read-only) — 48281341463](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48281341463)
- [x] [Linux native Secret Service migration regression — 48281341832](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48281341832)
- [x] [Native Crossfont title rasterization (read-only) — 48281341362](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48281341362)
- [x] [Actual desktop Wayland compositor smoke (read-only) — 48281341526](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48281341526)
- [x] [Committed Linux XDG portal and theme regression — 48281341534](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48281341534)
- [x] [Committed vendor integrity and native GPU checks — 48281341369](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48281341369)
- [x] [Security gates — 48281341474](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48281341474)
- [x] [Committed GUI font regression — 48281341342](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48281341342)
- [x] [Windows native PDF and OCR validation (synthetic) — 48281341466](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48281341466)
- [x] [Rust build and tests — 48281341549](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48281341549)

Strict Cargo Audit 0 findings; both Cargo Deny policy scopes PASS; Gitleaks PASS. Exact-version CDLA negative controls PASS; no added exceptions. Linux 81 and Windows 80 workspace tests passed, 0 failed, 5 ignored each; native fixtures run separately. Current source has no observed CI regression. Do not interpret this as hardware GPU or complete security certification.

## Blocking mainline acceptance checklist (T057/T094)

- [ ] Re-read exact master and integration PR head; review full consolidated changed-file diff, including security boundaries, dependency/vendor provenance and workflow permissions. No unresolved required review finding. Human review per constitution; four older PRs had no submitted reviews at inspection.
- [ ] Verify actual proposed merge revision and all applicable CI, no conflict, unchanged intended source/lock/policy. Do not accept merely a successful old run. Detailed branch protection/rules were not accessible; check required owner/repository rules without bypass.
- [ ] Record actual target Windows/Linux desktop UAT: real file picker (open/multiple/folder/save/cancel and UTF-8 paths), system theme change, Vietnamese composed/decomposed text and IME input, visual layout/accessibility, CPU first-frame/interaction and real GPU display on target hardware. CI compositor/protocol/compiler probes do not cover these full conditions.
- [ ] Review applicable native library security, deployment and complete third-party notices; verify package scripts, Windows installer/portable and Linux bundle include exact CDLA text. Existing notice fixture verifies the original archive but is not installer execution or full distribution review. Do not claim real OAuth/provider or release acceptance without their separate evidence.
- [ ] With required review and conditional owner authorization, merge only the verified consolidated PR revision into master, recheck master SHA/CI, reconcile prior stacked PRs only after accepted merge, and start next Spec Kit phase from that SHA.

No force push, branch deletion, automatic merge or release/tag. Keep the draft until the checklist is satisfied. This integration preparation changes documentation only, not production code, manifests, lock, licensing or workflow policy.

## T094 revision evidence and remaining work
PR #5 original head 659f363 / base 3b4b54e / proposed merge c5caef77f01eb635c72d7d23f6b04a4bf2d45652: eleven pull_request workflows SUCCESS; checkout logs directly verify the proposed merge SHA in standard/security jobs, exact tree matches integration head. New T094 fixes and packaging workflow require fresh exact-merge CI; prior evidence must not be attributed to new head. See runtime-uat.md for operator-only GUI/IME/GPU checks and verification.md for the risk review. Keep Draft and no merge.

## T094C follow-up on bee5ca2
Ten of twelve PR workflows passed; standard and package jobs failed only at the emitted worker rustfmt diff, before normal build/package execution. Both packaging altered-CDLA negative tests passed. Correct exact formatting, collect notice identity from pinned native fixtures in existing native workflows, and record native and embedded-resource license review. See [native license review](../../security/NATIVE-LICENSE-REVIEW.md). New merge CI, actual packaging, full human review and target UAT still required. The existing old revision acceptance is retained as historical evidence only.

## T094C.3 accepted package revision
Exact ef904a3 passed all 12 PR CI and actual Windows/Linux development packaging; inventory and package hashes in `../../security/evidence/t094c-ef904a3-inventory.json`. Fira notice and new embedded/native notice evidence checks are a further packaging change requiring fresh merge CI. Iced Icons original attribution, full notices, human review and target desktop UAT are still open. Retain Draft.

## T094C.5 — accepted package/font revision and evidence integration
39cd941 all 12 PR workflows PASS, actual four packages, Fira notice and both embedded font identities PASS Windows/Linux. Review commit f1f3f82 integrated as ancestor, package evidence and attribution alternative assessment stored in security/; no runtime or policy changes. Require fresh applicable PR CI on documentation-only descendant. Original Iced glyph attribution or approved replacement, complete applicable native/registry notice review, actual target UAT and independent review remain blocking. Do not mark T057 complete. PR remains Draft.
