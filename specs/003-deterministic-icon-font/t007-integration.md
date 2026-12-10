# T007 — Permanent Vendor & Integration Candidate

Branch: `integration/t007-permanent-icon-vendor`. Base `6a87603dec7d80eccd0d252a035defdb22a85932` is a documentation-only child of accepted technical head `3fbd4b5a8d79845f9edcfd1a14d0dc76022c2eaf`. Human acceptance [record](../../security/evidence/t007-human-acceptance.json) explicitly allows isolated staging only.

## T007A — exact source materialization

- Re-run existing checksum-pinned crate extraction and actual Cargo resolver on Windows and Linux. Require exact reviewed Cargo.lock SHA-256 982f589e... and Cargo.toml SHA-256 4cfbd68d..., exact vendor inventory SHA-256 4ad10ca0..., identical 16920-byte generated font and metadata graph. No old icon bytes in output.
- New permanent guard validates all three vendor inventories, manifests, MIT licenses, fonts and six notices; reconstructs original lock/manifest byte identities and exact 579 package records. Existing experimental evidence remains immutable; user approval is a separate overlay.
- Export deterministic source-only ZIP plus exact per-file manifest and bounded base64 fallback, with no runner secrets, unrelated source, original Iced icon font or built executables. CI has contents:read, never pushes. Verify both exports independently before import.
- Include actual reviewed installer/package verifier wiring and exact Git byte attributes in handoff. Neither lock nor permanent vendor files are committed at T007A.

## T007B — atomic import and migration (required)

1. Reconstruct all exported files from two successful exact-head jobs; verify sizes, SHA-256, Git blob IDs, exact allowlist, source paths and approval scope. Commit actual Cargo-resolved bytes, not a hand-authored lock. Require previous accepted vendor files unchanged.
2. Migrate existing `scripts/verify-committed-gui-vendor.py` and `scripts/verify-license-remediation.py` by validating new permanent guard first, then use exact reverse-projected baseline lock/root manifest for existing identity predicates; actual metadata and five unpublished workspace members still checked. Do not overwrite historical provenance or weaken advisory/license policy.
3. Migrate actual `scripts/verify-development-packages.py` and installer inventory to include all six notices, retained Fira/CDLA and provenance. Adapt embedded-font evidence to prove new/Fira present and old font absent without requiring removed registry dependency in committed lock. Adapt Wayland hash guard narrowly. Review all remaining active hardcoded baseline references.
4. Add committed CPU/GPU renderer fixture using exact Cargo artifact paths and real legacy/per-unit regression. Run all applicable CI from actual committed head, not just disposable experiment, including native/packaging and source integrity/negative controls. Record artifact checks and preserve strict policy.

## T007C/T008

Require exact-head and proposed-merge CI evidence before any later integration decision. T008 unchanged: physical GPU, actual Windows/Linux operator visual/IME/accessibility UAT, applicable full native/registry distribution notices, independent human release review. No master merge or release authorized. No assertion of exact Tiny-Skia publisher Git revision.

## Implemented T007B handoff

The corrected exact materialization run 48488603832 at 1d0af48 produced byte-identical 106-file exports on Linux and Windows. All source files and deterministic ZIP independently reconstructed from logs and rehashed. The imported Git tree was checked against all 106 indexed blob IDs and sizes; no removal, unexpected changes, deny.toml change or application source change. See ../../security/evidence/t007b-materialization-and-import.json and ../../security/evidence/t007a-verified-materialization-index.json. The committed renderer workflow replaces the pre-import materialization workflow (historical commits and run evidence retained). Legacy guards now require exact new candidate bytes, then reverse-project the old lock/manifest to preserve prior identity checks; actual Cargo metadata is validated against the approved fingerprints. Full exact-head committed acceptance remains pending. T008 unchanged.

## T007B.2 metadata-scope regression

The committed head d63df93 completed 13 workflows; seven jobs failed in five workflows at the same all-targets fingerprint predicate. The exact all-features graph remains verified by both committed renderer jobs and security. Legacy callers passed default metadata. Preserve the legacy GUI/default-feature checks on the actual default graph, require the exact all-features graph separately and reject accidental default-as-full input using real Cargo metadata; require GPU feature absent/present in the respective desktop feature sets. No new fingerprint or policy exception. Re-run all 13 exact-head committed workflows via shared guard path triggers; do not advance T007C until the matrix and scope regression markers pass. See ../../security/evidence/t007b2-d63df93-ci.json.

## T007B.2c accepted — T007C preparation

Exact technical head 0d050665cf3e7da0fa24d29d60d3946114b359cb passed all 13 workflows and 20 jobs. All seven regression jobs record actual 551/579 metadata scope separation and default-scope rejection. All full committed CI gates and prior pins pass; see [final evidence](../../security/evidence/t007b2c-0d05066-ci.json). Scope is committed-source technical acceptance, not independent package execution, physical GPU/IME/visual UAT or release approval. The documentation-only evidence commit does not extend the exact-head CI claim to a new SHA.

At review, master `3b4b54ef90cd16ca46dd31fe813fd8fe8564f9ff` is an ancestor of the tested head (77 ahead, zero behind), and open PR #5 head `784c0f2a89648747fb2613ddecf6f28fa3193eeb` is an ancestor (12 ahead, zero behind). These are snapshots, not a guarantee of future mergeability. The master compare API returned 300 changed-file entries; do not treat it as exhaustive. T007C must refetch actual refs, perform exhaustive tree/commit review and run proposed-merge validation on an isolated target without changing master or PR #5. Record exact source/base/proposed tree identities and CI coverage. Keep all T008 gates, owner acceptance scope and explicit release prohibition unchanged.

## T007C frozen proposed merge

Full recursive tree review and all 78 linear commits recorded in [evidence](../../security/evidence/t007c-full-tree-and-history-review.json). Master `3b4b54ef90cd16ca46dd31fe813fd8fe8564f9ff` is an ancestor of PR #5 and frozen T007 `00b38f16d64737476b5c3d2764373d96bcc61448`; no conflict resolution required. Synthetic validation commit `904fe94cbcd6cdc07852601a943e3ad8c55b496e` on `validation/t007c-proposed-merge` has ordered parents master/source and exact source tree `b2157293aae2eee023c58316d17a7e4082747bd6`. A fast-forward from the earlier T007 integration seed triggers all 13 applicable committed gates (no historical branch-specific probes). This is not GitHub's live PR merge ref or branch protection approval. Exact-head CI pending; do not mark T007C accepted. [T008 operator plan](t008-operator-uat.md) preserves original Phase 002 gates and remains unexecuted. The review evidence update on integration is documentation-only, not part of the frozen test tree; refreeze for any later source change.


## T007C.2a — partial exact-head observation (2026-12-10)

12/13 workflow PASS, 1 RUNNING, 0 FAIL; 19/20 job PASS, 1 RUNNING at `904fe94cbcd6cdc07852601a943e3ad8c55b496e`. Verified ordered master/source parents, unchanged candidate source tree, all 106 materialized Git blob IDs and sizes, all 13 exact-head push runs at attempt 1, 20 job statuses/steps and 19 decoded completed-job logs. Both platform package jobs passed actual payload/notice and negative controls. Linux renderer 70 rasterizations passed; Windows renderer job 149021579602 is still running, so 140 rasterizations and final acceptance are not yet established. See [progress evidence](../../security/evidence/t007c-904fe94-ci-progress.json). No completed non-success result or code remediation required at this observation. Pinned checkout Node.js 20 deprecation warning recorded, not a gate waiver. T008, master/PR #5 and release prohibitions unchanged. Documentation-only evidence commit does not alter frozen candidate or extend exact-head CI to integration HEAD.
