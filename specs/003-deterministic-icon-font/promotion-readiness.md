# T006.2 — Promotion readiness

Status: TECHNICAL_BASELINE_PASS / RELEASE_CONTENT_EQUIVALENT / FRESH_GUARD_CI_AND_HUMAN_REVIEW_PENDING.

## Evidence

- [Machine-readable evidence](../../security/evidence/t0062-48472047064.json) records exact technical head `8920ec5bcbc4e5235589219fe6c35e6c4c36f7ed`, three workflows and eight jobs, 13 independently rehashed exports.
- [Upstream release commit df71aa9](https://github.com/iced-rs/iced/commit/df71aa93b9750b20f45dcc4b2137c6c15488e3ee) on branch 0.14, 2026-09-06. Workspace version 0.14.1 and MIT license. All 11 original Rust source files and original manifest match CI archive-derived inventory; retained notice matches root MIT LICENSE. Archive checksum separately pinned by CI.
- Archive declares `0ecf60664df7b8ac7d7aef5f7279d5323027f693`; exact commit returns 422/404, exact source/license contents return 404. The archive has no LICENSE; its normalized manifest declares MIT and upstream repository. The same retained notice is verified against the public content-equivalent release, not the unresolved publisher revision.
- Content-equivalence excludes Cargo-generated normalized Cargo.toml, lock and VCS metadata; original archive SHA protects those. No claim of exact publisher commit proof. Do not rewrite archive metadata or weaken security policy.

## Required decision before T007

- [ ] Fresh exact-head CI succeeds both OS, including ABT-TINY-SKIA-RELEASE-CONTENT-MATCH-PASS and source/notice/manifest/extra-file negative controls.
- [ ] Human reviewer verifies archive checksum, source hashes, original MIT copyright notice and release evidence; records name, date, decision and scope. Accept content-equivalence evidence in lieu of unavailable exact publisher revision or require exact publisher proof/maintainer confirmation.
- [ ] Human reviewer confirms Lucide/Feather and Iced source/notice attribution and reviewed inventory. Cargo Deny alone is not distribution compliance approval.
- [ ] Record decision before T007. No production dependency change, PR #5 change, merge or release under experiment.

## T007 proposed staging — not started

1. Create isolated integration candidate from reviewed source baseline and accepted evidence.
2. Stage only reviewed vendor files and deterministic replacement font; retain notices and both VCS identities, exclude old icon bytes.
3. Generate actual Cargo-resolved lock and validate exact 579 package graph, three planned registry-to-path changes only. Preserve security policy and all other dependency edges.
4. Migrate committed vendor/lock and package guards atomically, with negative controls; verify old icon absence from actual CPU/GPU executables and retain Fira/CDLA notices.
5. Re-run all applicable exact-head and proposed-merge CI; T008 remains separate for actual Windows/Linux visual, IME, accessibility and hardware GPU UAT, full applicable distribution notices and independent human release review.

Human approval is pending; do not invent reviewer or approval date.
