# T008A.0 — Operator preparation and independent verification

Status: PREPARED / NOT EXECUTED. Target 904fe94cbcd6cdc07852601a943e3ad8c55b496e, tree b2157293aae2eee023c58316d17a7e4082747bd6. Follow [operator UAT](t008-operator-uat.md) and [Phase 002 runtime UAT](../002-dependency-remediation/runtime-uat.md). No production data, credentials or public tunnel. No release.

## 1. Prepare isolated desktop hosts

Windows: dedicated non-admin test account or disposable VM for installer tests; physical GPU host for UAT-05. Install trusted Rust stable/MSVC build tools, Windows SDK and Inno Setup 6. Use a separate Windows user profile for installer and keyring tests. Linux: actual desktop session, preferably Wayland and a physical GPU; install prerequisites from DEPLOYMENT.md and frozen candidate workflows. Headless/virtual GPU is not physical GPU acceptance. Record OS build, architecture, display session, Rust/Cargo versions, GPU model/driver/backend, installed native dependency versions and trusted source/checksum. Do not upload host identifiers or credentials.

On each host clone the validation branch and detach to the exact candidate as specified in the operator UAT. Before building run:

```
git rev-parse HEAD
git rev-parse HEAD^{tree}
git status --porcelain --untracked-files=no
rustc -Vv
cargo -V
cargo metadata --locked --format-version 1 --no-deps
```

Require exact candidate and tree above, no tracked changes; otherwise STOP. Use a fresh checkout and isolated BOOK_TRANSLATOR_ROOT. Do not use bootstrap-lock or format flags. Verify Cargo.lock SHA-256 982f589e909363f90e2fb65506f854254fbf95fb5c9c7fc5cd2b13b00556d8d3 before and after. Run doctor using only trusted local PDFium/Tesseract and synthetic inputs; doctor alone is not PDF/OCR acceptance.

## 2. Independent development package build

CI run 48508842737 reported zero uploaded artifacts in existing acceptance evidence; do not present CI checksums as downloaded package evidence. Build independently from the frozen checkout, recording commands, exit codes and sanitized logs.

Windows PowerShell:
```powershell
.\scripts\build-windows.ps1 -Installer -InnoCompiler 'C:/Program Files (x86)/Inno Setup 6/ISCC.exe'
Get-ChildItem dist -File | Get-FileHash -Algorithm SHA256
git status --porcelain --untracked-files=no
```

Linux bash (separate fresh checkouts or clean isolated staging for each build):
```bash
bash scripts/build-linux.sh --headless
sha256sum dist/*.tar.gz
bash scripts/build-linux.sh
sha256sum dist/*.tar.gz
git status --porcelain --untracked-files=no
```

Preserve the headless artifact and its digest outside staging before desktop build. Record actual package file names, size and SHA-256, source SHA, OS/toolchain, independent operator, and test date. A matching checksum file proves integrity relative to its trusted origin, not authenticity; local rebuilds need not be byte-reproducible across toolchains. Do not bundle optional PDFium DLL at this stage. Inspect archive paths before extraction; reject traversal, absolute paths, unexpected executable/native payload or links. Use the candidate package verifier, inspect actual inventory and compare all six historical icon notices, Fira OFL and CDLA notice against frozen source. Verify executable new icon/Fira presence and old icon absence using existing candidate guards. In isolated Windows profile verify installed payload, startup and uninstall while preserving synthetic data; on Linux test both archives, CLI help and desktop startup. Record failures, not just exit codes. No package distribution/signing approval implied.

## 3. Native distribution security review

Start with security/NATIVE-LICENSE-REVIEW.md and existing T094C.4/5 evidence. Build a per-platform inventory of actual PDFium archive/library, Tesseract executable, traineddata, linked libraries, embedded fonts and registry/path crates. Record versions, hashes, trusted origin, link/runtime relationship, SPDX/license and retained notice path. Match current local binaries to evidence rather than assuming earlier fixture versions. Obtain platform-specific dependency inventory using trusted tools (Windows dumpbin /DEPENDENTS; Linux readelf -d and package manager metadata); inspect untrusted binaries statically, not via ldd. Record transitive dependencies and unresolved dynamic loads. Check authoritative vendor advisories and OS security trackers with date, version and applicability; Cargo Audit does not cover native libraries. Assess worker timeouts, file/output bounds, privileges, network isolation and malformed synthetic inputs in disposable environment. Record missing Windows OCR linked notices, traineddata obligations, PDFium transitive notices, full registry notice coverage and unresolved Tiny-Skia archive revision separately. No PASS until evidence and independent review exist. No policy relaxation or automatic download.

## 4. Evidence and decision

Copy the [blank evidence matrix](../../security/evidence/t008-operator-preparation.json) to a new local observation file; retain NOT_RUN until actual execution. For each test record platform, exact SHA, status PASS/FAIL/BLOCKED, commands, observed result, sanitized evidence references and operator/date. Store package digests and native inventory separately. No real book content, tokens, private paths or unsanitized logs. Review all 14 cells plus independent package, native security, complete notices, IdP/provider interoperability and human review before requesting separate merge/release approval. Refreeze and rerun exact-head CI after source changes. This preparation is not an execution result.


## T008A.2b.2 — Hosted package prerequisite accepted

Hosted package CI at `247f978a2bae61057b5f1f02663afaaa1474a552` passed all four real development packages. See [final CI evidence](../../security/evidence/t008a2b-247f978-ci-final.json) and the [independent operator package runbook](t008-independent-operator-packages.md) for exact verifier checkout, local per-build hash acquisition, isolated target execution and the operator evidence contract. Hosted checks do not fill the operator matrix, and no executable artifact was uploaded. Use locally built or independently trusted copies only, not the historical CI digests as expected digests for a new build. All four independent packages and 14 actual UAT cells remain NOT_RUN. Native and release-blocking reviews remain required.
