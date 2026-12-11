# T008A.2a — Independent Package Verifier specification

Status: ACCEPTED_TECHNICAL at 8ed7872; T008A.2b actual package CI pending. Frozen application candidate 904fe94, tree b2157293aae2eee023c58316d17a7e4082747bd6 remains unchanged.

## User story and requirements
- PV-01 independently hash complete ZIP/TAR.GZ bytes before parsing; require externally trusted expected package and binary digests. No implicit trust of package-provided checksum.
- PV-02 exact candidate inventory: Windows portable 30 files, Linux headless 30, Linux desktop 31; compare 28 frozen source pins (platform-specific service omitted on Windows), six icon notices, Fira, CDLA and 12 vendor notices. Reject unexpected/missing/duplicate entries and altered bytes. Windows alternatives explicitly pinned for checkout-convertible text only.
- PV-03 bounded read-only archive parsing. ZIP32 local/central congruence, CRC, stored/deflate, size and span checks; gzip/TAR checksum, regular files/directories, executable permissions, no links, traversal, absolute/drive/device/ADS paths, hidden data or extra gzip members. Reject unsupported formats fail-closed.
- PV-04 verify setup hash separately and independently inspect a supplied installed directory (32 expected files, including generated uninstaller pair); never execute or extract a setup. Static checks cannot establish installer payload provenance or replace actual install/uninstall.
- PV-05 Rust independent workspace, exact direct dependency versions from reviewed root graph, actual separately resolved lock, approved registry identity/checksum subset, strict security policy. No root lock, application, candidate, existing workflow or policy change.
- PV-06 positive and negative Rust regression tests plus cross-platform synthetic native-format fixtures, independent pin/lock verification and standalone security scan. Record exact workflow/job/attempt/log evidence; no fake lock or test results.
- PV-07 fixed metadata-only output, no raw payload, no automatic UAT/merge/release status. Keep 14 actual UAT cells and four independent package records NOT_RUN until actual evidence.

## Implementation plan
1. Freeze and review baseline exact-head CI and package format. Derive static source pins directly from frozen blobs, independently recheck them in CI.
2. Implement strict subset ZIP/TAR.GZ reader, inventory/digests and directory observation in isolated Rust tool. No extraction or execution. Limits and trust assumptions documented.
3. Resolve actual separate Cargo.lock from reviewed seed on both runners, compare registry identities/checksums, audit/deny without relaxing policy. Export actual lock bytes for independent cross-OS reconciliation.
4. Execute Rust unit tests, native-format synthetic positive/negative fixtures, strict Clippy and formatting. Remediate exact-head failures; commit actual verified tool lock and rerun locked CI.
5. T008A.2b: independently obtain/build actual packages; compare supplied build hashes, actual archive/installer and installed payload in isolated operator environment, record results. Fuzz/parser hardening and independent human review required before broader untrusted use. No UAT waiver or distribution approval.

## Acceptance
T008A.2a requires both verifier jobs and all applicable existing exact-head workflows PASS, identical actual tool lock bytes accepted/committed, approved dependency scope, synthetic fixtures and strict policy. T008A.2b and actual Windows/Linux physical UAT remain distinct. Installer binary content is not parsed; actual installed files do not independently prove contents of unexecuted setup. Root cause/failure evidence retained. No automatic master merge or release.


The original resolver stage is completed: four matching exports at dffd799 and 6386a66, 3520 bytes, 15 approved registry identities. After materialization, CI requires exact committed lock SHA-256 e8a489f9ad90cf1e42398f76575994e797e18ade45b16ef9895cdc34187c9858 and locked metadata; no bootstrap fallback. See [lock reconciliation](../../security/evidence/t008a2a-lock-reconciliation.json). The two corrected Clippy lints still require fresh exact-head CI.


Committed-lock CI at 89f3c6f: both verifier jobs passed all 11 unit tests and synthetic/native archive fixtures, strict Clippy; Windows fmt passed. Linux standalone Audit ran (16 packages), but Deny 0.22.3 rejected command argument placement, before checking the policy. The workflow now requires an exact frozen-approved temporary policy copy in the isolated workspace and performs locked workspace/all-features Deny. No policy edits or skips; fresh exact-head CI must confirm actual success. See [CI review](../../security/evidence/t008a2a-89f3c6f-ci-review.json).


Final technical acceptance at 8ed787260774975d0de6f1e261f852d63546778f: 3/3 workflows and 6/6 jobs PASS, actual standalone Audit/Deny exact-policy marker, locked scope, strict Clippy and fmt on both OS, all required synthetic regressions. [Evidence](../../security/evidence/t008a2a-8ed7872-ci-final.json). Subsequent real package testing is defined in [T008A.2b](t008-actual-package-testing.md); actual operator and physical UAT remain separate.
