# T006.2 — Promotion readiness

Status: FINAL_TECHNICAL_PASS / RELEASE_CONTENT_EQUIVALENT / OWNER_ACCEPTED_FOR_T007_ONLY.

## Evidence

- [Machine-readable evidence](../../security/evidence/t0062-48472047064.json) records exact technical head `8920ec5bcbc4e5235589219fe6c35e6c4c36f7ed`, three workflows and eight jobs, 13 independently rehashed exports.
- [Upstream release commit df71aa9](https://github.com/iced-rs/iced/commit/df71aa93b9750b20f45dcc4b2137c6c15488e3ee) on branch 0.14, 2026-09-06. Workspace version 0.14.1 and MIT license. All 11 original Rust source files and original manifest match CI archive-derived inventory; retained notice matches root MIT LICENSE. Archive checksum separately pinned by CI.
- Archive declares `0ecf60664df7b8ac7d7aef5f7279d5323027f693`; exact commit returns 422/404, exact source/license contents return 404. The archive has no LICENSE; its normalized manifest declares MIT and upstream repository. The same retained notice is verified against the public content-equivalent release, not the unresolved publisher revision.
- Content-equivalence excludes Cargo-generated normalized Cargo.toml, lock and VCS metadata; original archive SHA protects those. No claim of exact publisher commit proof. Do not rewrite archive metadata or weaken security policy.

## Required decision before T007

- [x] Fresh exact-head CI succeeds both OS, including ABT-TINY-SKIA-RELEASE-CONTENT-MATCH-PASS and source/notice/manifest/extra-file negative controls. 3fbd4b5: 7/7 workflows, 15/15 jobs.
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

## Historical attribution evidence (T006.2c)

The public Feather commit [b15b4a7](https://github.com/feathericons/feather/commit/b15b4a7535d83172d7dee408b4cf099b0550bdcb) and initial Lucide fork [433bbae](https://github.com/lucide-icons/lucide/commit/433bbae4f1d4abb50a26306d6679a38ace5c8b78) have identical full tree `d5c5bae1cdf4ff793e2804ecf10104b04f11af01`. All seven original named SVGs and the original 2017 MIT LICENSE are in that tree. Current Lucide release 7 SVG/7 metadata pins independently verified; do not claim the changed current SVGs equal their ancestors. Preserve verbatim original MIT and both intermediate ISC notices (Featherity 2020 and Lucide 2020), alongside current ISC, reference Feather MIT and Iced MIT. See [historical evidence](../../security/evidence/t0062c-feather-ancestry.json) and expanded provenance. Fresh preflights for 9e5e666 passed Tiny-Skia guard; full candidate jobs were still running. New exact-head packaging/installer checks must prove all six notices. Human decision remains pending.

### Human decision record — unsigned

- Reviewer: pending actual human reviewer
- Date: pending
- Reviewed exact head and workflow IDs: `3fbd4b5a8d79845f9edcfd1a14d0dc76022c2eaf`; all seven and 15 jobs recorded in [final technical evidence](../../security/evidence/t0062c3-48480295446.json)
- Alternative Tiny-Skia evidence: ACCEPT / REJECT (record explicit choice; archive SHA itself remains unverified)
- Historical attribution and notice inventory: ACCEPT / REJECT
- Scope: permit T007 isolated integration staging only; not master merge, release, legal certification or waiver of T008.

## Final technical acceptance

All seven workflows and 15 jobs pass at the exact reviewed head. All six notices verified by CI package inventory/hash checks and actual silent installer payload, with explicit Inno compression log evidence; 13 exported files independently SHA-256 rehashed from all four icon jobs and identical across OS. See [final evidence](../../security/evidence/t0062c3-48480295446.json). No uploaded candidate artifacts, independent package execution or hardware GPU/IME/visual UAT. All technical requirements for this experiment are satisfied in their tested scope. The exact archive-declared revision is still unresolvable; the alternative evidence requires an actual human decision. This record is unsigned; the AI reviewer has not supplied human acceptance.

## Owner decision — recorded 2026-12-10

The project owner explicitly accepted Tiny-Skia source-content equivalence and historical attribution at `3fbd4b5a8d79845f9edcfd1a14d0dc76022c2eaf` in the current conversation, and authorized T007 on a separate branch only. [Decision record](../../security/evidence/t007-human-acceptance.json). This supersedes the earlier unsigned decision template for staging authorization, not the immutable CI facts or unverified exact archive publisher revision. No cryptographic signature or independent release review claimed; no merge/release approval or T008 waiver. T007 branch: `integration/t007-permanent-icon-vendor`. See [integration plan](t007-integration.md).
