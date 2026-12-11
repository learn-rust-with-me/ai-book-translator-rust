# T008A.2b — Actual independent development package testing

Status: T008A.2b.1 ACCEPTED_HOSTED_TECHNICAL at 247f978 (4/4 actual packages). T008A.2b.2 independent operator testing READY / NOT_RUN; physical UAT NOT_RUN.

## Scope and invariants

- Frozen application SHA 904fe94cbcd6cdc07852601a943e3ad8c55b496e, tree b2157293aae2eee023c58316d17a7e4082747bd6, root Cargo.lock SHA-256 982f589e909363f90e2fb65506f854254fbf95fb5c9c7fc5cd2b13b00556d8d3.
- Accepted independent Rust verifier SHA 8ed787260774975d0de6f1e261f852d63546778f, tree f2b3094cf17a8a293f9a25b2e7406169fc504c43, tool lock SHA-256 e8a489f9ad90cf1e42398f76575994e797e18ade45b16ef9895cdc34187c9858. [Acceptance evidence](../../security/evidence/t008a2a-8ed7872-ci-final.json).
- Keep all existing workflows, packagers, policy, application and verifier runtime source unchanged. No bootstrap, package upload, release, provider calls, secrets, real books, or public tunnel.

## Requirements and plan

| ID | Required behavior |
|---|---|
| RP-01 | Hosted disposable Windows/Linux runners only. Separate exact frozen source and accepted verifier checkouts, clean tracked state, exact tree/lock preflight, independent registry/pin checks and locked verifier rebuild/tests. Record exact harness SHA and run/attempt. |
| RP-02 | Execute unmodified frozen build scripts with native prerequisites and trusted runner Inno Setup already installed. Build Windows ZIP/setup and Linux headless/desktop TAR.GZ. Preserve headless observation before desktop build. Never auto-download installer compiler or native DLL. |
| RP-03 | Capture expected package hashes from trusted local packager output (Linux checksum sidecar) and build-side files, compare hashlib and native SHA-256 tool, copy package into private temporary directory and independently recompute with Rust. Expected executable hashes come from target/release files, not archive entries. |
| RP-04 | Require actual Rust archive verification reports: 30 Windows portable files, 30 Linux headless files, 31 Linux desktop files; exact notice pins and bounded archive checks. Wrong archive/binary digest controls must fail closed on actual bytes. |
| RP-05 | Verify locally built Windows setup digest before execution. Run only this trusted candidate setup in disposable Windows hosted VM, private destination, silent/per-user flags, reduced environment, no public distribution. Require Rust installed-payload report for 32 files; binary expected hashes from original build. Generated uninstaller pair hashes are post-install observations only, not pre-install authenticity. Reject altered notice and wrong expected executable digest; restore notice; run installed CLI help; uninstall verified generated uninstaller and verify removal and preservation of separate synthetic sentinel. |
| RP-06 | Run unchanged legacy package, negative-control, CLI-help and embedded ABT/Fira/six-notice guards on real frozen builds (desktop font guards only for desktop). Validate report schema and deny authorization/UAT claims. Fail on unexpected metadata, command errors, changes to source/lock or missing required evidence. |
| RP-07 | Log only bounded metadata reports: hashes, counts, filenames, toolchain/OS versions, source/verifier/harness SHA and attempt. Never upload package files or publish release. Mark actual hosted package CI separately from operator package and 14 physical UAT cells. |

## Evidence and acceptance

Workflow `.github/workflows/t008-real-packages.yml` executes on the integration branch. CI helper `tools/t008-package-acceptance/ci.py` is orchestration only, not application runtime. Both jobs must pass on exact harness SHA, and logs must contain exactly four valid `ABT-T008-REAL-PACKAGE-EVIDENCE` observations with correct candidate/verifier/attempt and positive/negative controls, both mode and tracked-clean markers, legacy inventory/CLI-help markers, both applicable embedded font markers, Windows actual install/uninstall observation and unchanged locks. Root Rust/security workflows on new harness SHA must also pass. Review changed paths and preserve old failure evidence; do not weaken safety limits to obtain PASS.

Hosted verification uses a second implementation and build-side hashes, but occurs on the same disposable runner as the build. It does not establish separate operator custody, cross-machine reproducibility, cryptographic publisher authenticity, full installer container parsing, physical GPU or full application UAT. Setup hash-only and observed installed payload are not an installer signature or static container proof. Generated uninstaller hashes are observational. Hosted VM plus private directory/reduced environment is not a formal OS sandbox or network isolation proof. The real operator matrix stays unchanged until actual independent operator checks. All 14 physical cells, native/security/distribution/IdP/human review and separate merge/release approval remain mandatory. No new advisory exceptions.

Next: inspect exact-head hosted CI logs and preserve actual hashes/results in evidence; if failure, correct harness/verifier only after review and rerun relevant gates, never modify frozen candidate. Then perform independent operator package checks on clean target hosts using actual local builds and trusted hashes. Do not upload unsigned executables.


## RP-03a — Trusted Cargo output snapshot boundary

Initial actual package CI at ebb6acb42f888f507daed523bd2dec6e9cf42a03 failed both platform jobs immediately after preflight with unsafe file or size; no packager invocation or package reports. Cargo's possible final-output hardlinks are the leading hypothesis, exact rejected attribute not previously logged. A new private snapshot is permitted only for six fixed Cargo output paths in already exact-checked source/verifier checkouts. Reject symlink/reparse/special files and unsafe directory chain, bound source size, verify metadata identity around exclusive bounded copy, independently compare Python/native hashes on source and single-link snapshot. Only the independent verifier snapshot is invoked. This is not a general permission to process linked inputs; all ordinary file and Rust archive/installed payload controls are unchanged. Preflight regression must exercise actual filesystem hardlinks, strict ordinary-input rejection, allowlist, independent copy and ordinary copy; on Unix also reject a symlink at an approved output path. Real snapshot markers record source link count, size and hash. No separate operator acceptance or sandbox claim. [CI review](../../security/evidence/t008a2b-ebb6acb-ci-review.json).


## RP-03b — Platform-correct handle identity

At bfa06ea Linux real packages and snapshot regressions passed (five Cargo output observations with two links). Windows failed the snapshot selftest with Cargo output changed before package build. Exact mismatched metadata field was not logged. Avoid comparing Windows CRT fstat identity fields with path lstat identity fields. Query open Windows handles using GetFileInformationByHandle, require a nonzero file index, native size/link count/time/attributes, compare independently reopened handles, preserve path metadata before/after, compare source and independent regular snapshot hashes and require distinct snapshot file identity. Keep POSIX device/inode equality, existing no-link/reparse checks for ordinary inputs, bounded copy, approved paths and frozen pins. Require regression for hardlinked alias equality, distinct copy and size mutation on both OS; no new acceptance until exact-head logs confirm. Historical Linux package observations are in [CI review](../../security/evidence/t008a2b-bfa06ea-ci-review.json); do not combine separate SHAs as final acceptance.


## Final hosted acceptance and operator handoff

Exact harness 247f978a2bae61057b5f1f02663afaaa1474a552, attempt 1: 3/3 workflows, 6/6 jobs PASS, all four actual reports validated, Windows and POSIX native handle regressions PASS, eight real link-count-2 build snapshots, digest/notice/inventory and original legacy checks PASS. Windows installer installed 32 verified files, actual CLI help/uninstall and synthetic external sentinel PASS. Inno compiler banner 6.7.1; raw FileVersion 0.0.0.0 retained with limitation. No artifact upload. Linux archive hashes differ from prior run despite matching executable hashes; do not claim reproducibility. [Final evidence](../../security/evidence/t008a2b-247f978-ci-final.json). Proceed to [independent operator packages](t008-independent-operator-packages.md); separate operator custody, execution, physical UAT and all remaining native/security/distribution/human gates are not waived. No automatic merge/release.
