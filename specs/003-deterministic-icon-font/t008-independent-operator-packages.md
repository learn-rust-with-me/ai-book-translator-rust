# T008A.2b.2 — Independent operator package testing

**Status: READY / NOT_RUN.** Hosted real package prerequisite passed 4/4 at 247f978a2bae61057b5f1f02663afaaa1474a552, see [final evidence](../../security/evidence/t008a2b-247f978-ci-final.json). No package binary was uploaded. The assistant cannot claim operator execution without actual evidence from the operator environment. This runbook is a manual procedure, not a test result.

## 1. Isolation and exact source identity

Use trusted Rust/MSVC or Linux native build tools, disposable target test environment, separate test account and synthetic data only. Use a fresh candidate checkout on the operator build machine and a separate checkout of the reviewed verifier. Preserve separate build-side hashes and package custody records when copying into the isolated target test environment. The independent operator must control the local build or independently validate the trusted origin. Do not trust expected executable hashes derived from archive contents. Do not execute externally supplied or unsigned unknown installers merely because a hash matches. Do not run any optional native DLL, provider call, public tunnel or production book in this phase.

Frozen source: 904fe94cbcd6cdc07852601a943e3ad8c55b496e; tree b2157293aae2eee023c58316d17a7e4082747bd6; Cargo.lock SHA-256 982f589e909363f90e2fb65506f854254fbf95fb5c9c7fc5cd2b13b00556d8d3.
Accepted verifier: 8ed787260774975d0de6f1e261f852d63546778f; tree f2b3094cf17a8a293f9a25b2e7406169fc504c43; separate Cargo.lock SHA-256 e8a489f9ad90cf1e42398f76575994e797e18ade45b16ef9895cdc34187c9858.

Use these commands in a new working directory (both Windows PowerShell and Linux shell); stop on any failure:

```
git clone --branch validation/t007c-proposed-merge --single-branch https://github.com/learn-rust-with-me/ai-book-translator-rust.git abt-candidate
git -C abt-candidate checkout --detach 904fe94cbcd6cdc07852601a943e3ad8c55b496e
git -C abt-candidate rev-parse HEAD
git -C abt-candidate rev-parse HEAD^{tree}
git -C abt-candidate status --porcelain --untracked-files=no
git clone --branch integration/t007-permanent-icon-vendor --single-branch https://github.com/learn-rust-with-me/ai-book-translator-rust.git abt-verifier
git -C abt-verifier checkout --detach 8ed787260774975d0de6f1e261f852d63546778f
git -C abt-verifier rev-parse HEAD
git -C abt-verifier rev-parse HEAD^{tree}
git -C abt-verifier status --porcelain --untracked-files=no
```

In PowerShell quote the revision argument 'HEAD^{tree}' if required. Compare both HEADs, trees and clean tracked state with the above pins. Check lockfiles with Get-FileHash -Algorithm SHA256 or sha256sum before/after. Record OS build, architecture, rustc -Vv, cargo -V, trusted build tools and Inno engine version (actual compiler banner, not just PE FileVersion). Require clean source and no bootstrap/format mutation. Build the independent verifier:

```
cargo test --locked --manifest-path abt-verifier/tools/t008-package-verifier/Cargo.toml
cargo build --locked --manifest-path abt-verifier/tools/t008-package-verifier/Cargo.toml
```

Use the executable under abt-verifier/tools/t008-package-verifier/target/debug. Verify all tests and copy its bytes into a separate regular-file snapshot; compare source and destination hashes, reject symlink/reparse point and do not use hardlinks for verification inputs. On target, independently recheck the verifier snapshot hash. Use [verifier README](../../tools/t008-package-verifier/README.md). Never bypass a verifier rejection. The strict parser handles only the reviewed package subset.

## 2. Independent builds and hash custody

Follow [operator preparation](t008-operator-preparation.md) and candidate DEPLOYMENT.md for trusted platform prerequisites. From abt-candidate, Windows:

```powershell
.\scripts\build-windows.ps1 -Installer -InnoCompiler 'C:/Program Files (x86)/Inno Setup 6/ISCC.exe'
Get-FileHash -Algorithm SHA256 -LiteralPath 'target/x86_64-pc-windows-msvc/release/ai-book-translator.exe'
Get-FileHash -Algorithm SHA256 -LiteralPath 'target/x86_64-pc-windows-msvc/release/translator-desktop.exe'
Get-FileHash -Algorithm SHA256 -LiteralPath 'dist/AI-Book-Translator-0.9.5-win-x64-portable.zip'
Get-FileHash -Algorithm SHA256 -LiteralPath 'dist/AI-Book-Translator-0.9.5-win-x64-setup.exe'
```

Linux headless, in a fresh checkout:

```bash
bash scripts/build-linux.sh --headless
sha256sum target/release/ai-book-translator dist/AI-Book-Translator-0.9.5-linux-headless-x86_64.tar.gz
```

Preserve headless package, build-side digest record and original checksum sidecar outside staging before building desktop. Prefer a separate fresh checkout for desktop:

```bash
bash scripts/build-linux.sh
sha256sum target/release/ai-book-translator target/release/translator-desktop dist/AI-Book-Translator-0.9.5-linux-desktop-x86_64.tar.gz
```

Never overwrite previous evidence. Record file sizes, SHA-256 of actual package bytes and corresponding original build executables, toolchain and source tree, build/verification operator, date, commands and outcomes. Cross-check digests with another trusted local tool (e.g. openssl dgst -sha256 or certutil -hashfile) and recheck after copy into a private single-link directory. Use regular copies only, no archive or payload symlinks/hardlinks. Keep the trusted build-side expected record separate from transferred archive. CI hashes are not expected values for a new build: build/archive timestamps and toolchain may differ. The historical Linux reports show different archive bytes even though observed binary digests matched.

## 3. Static verifier checks on target before execution

The following are invocation patterns: replace the named arguments with the actual file path and trusted 64-digit hashes from section 2. Do not paste placeholders as hashes. Use verified snapshot of abt-package-verifier (.exe on Windows).

| Kind | Arguments | Required Rust report |
|---|---|---|
| Windows portable | windows-portable ZIP ZIP_SHA CLI_SHA DESKTOP_SHA | STATIC_ARCHIVE_VERIFIED_ONLY, 30 files |
| Linux headless | linux-headless TGZ TGZ_SHA CLI_SHA | STATIC_ARCHIVE_VERIFIED_ONLY, 30 files |
| Linux desktop | linux-desktop TGZ TGZ_SHA CLI_SHA DESKTOP_SHA | STATIC_ARCHIVE_VERIFIED_ONLY, 31 files |
| Windows setup | installer-hash SETUP SETUP_SHA | INSTALLER_HASH_ONLY, 0 files (not container validation) |
| Installed Windows | installed-payload INSTALL_DIR CLI_SHA DESKTOP_SHA UNINS_EXE_SHA UNINS_DAT_SHA | STATIC_INSTALLED_PAYLOAD_ONLY, 32 files |

Require exit 0, exact candidate, expected kind/count/hash, schema 1, and operator_uat_executed=0, merge_authorized=false, release_authorized=false. Run negative controls using wrong expected package and executable digests; require exit 1 and no success report. Keep all 28 static pins (platform-specific service excluded on Windows) and original notices intact. Before any extraction, verify actual archive safety; extract only into a new private directory with trusted tooling after verification, inspect extracted regular-file inventory, rehash binaries against build-side digests, ensure no unexpected files, links or writes outside. Do not treat the parser as an OS sandbox. Run CLI help and, for desktop, actual startup/navigation in target desktop separately. Linux headless may run on a server, but a headless host cannot satisfy Linux desktop/physical GPU UAT.

## 4. Isolated Windows install/uninstall

Use only the setup built from the pinned source by the trusted operator. Check setup hash, then install using the trusted locally built setup in a disposable Windows VM or isolated non-production profile, custom fresh private installation destination. No production privileges/data; no new external executable. Establish a separate synthetic library sentinel outside the install directory and record its digest. Keep setup hash and source build-side CLI/desktop hashes as expected values.

After install, independently hash the generated unins000.exe and unins000.dat, recording that these are post-install observations, not expected pre-install digests or publisher proof. Require 32-file installed-payload Rust report. Run wrong expected binary digest and altered notice tests only on a disposable test copy (or restore exact original bytes before final positive check); do not execute altered files. Verify installed CLI --help, run desktop startup on a real target desktop where available, then uninstall using the exact locally generated uninstaller whose observed digest has been rechecked. Confirm installed files removed, external sentinel and unrelated synthetic data unchanged. Record actual results, no untrusted installer execution, no claim of full static Inno container inspection or signature validation. If any step fails, STOP, record FAIL/BLOCKED and retain evidence for remediation.

## 5. Operator acceptance and evidence

Start from a local copy of [blank operator matrix](../../security/evidence/t008-operator-preparation.json). Do not edit the canonical blank matrix or automatically populate PASS. For each of the four package records capture kind, actual source/verifier SHA, package size/hash, independent expected build-side hashes, copy hash, OS/toolchain/engine banner, sanitized operator/date, commands+exit codes, static verifier report, negative controls, original notice/font checks, extraction or install/run/uninstall observations and sentinel result where applicable. Run the frozen original package checks and embedded font identity guards in the trusted build environment per the accepted workflow, preserving their sanitized markers; full native/registry notices are still T008B. Include failures/unsupported formats and missing facts. Store raw logs locally; share only sanitized metadata, no private paths, account IDs, keys, real books or executable binaries.

Return actual sanitized evidence for independent review; do not certify your own full UAT based on the verifier JSON. Operator PASS requires actual build/custody and target execution evidence, not just the hosted four reports. After package records are reviewed, complete 14 separate actual desktop UAT cells under [operator UAT](t008-operator-uat.md) and original Phase 002. Physical GPU, native PDF/OCR, IdP/provider, native CVE/isolation, full notices and independent human review remain mandatory. No master merge or release approval. No automatic package upload.

This is documentation prepared at handoff, not locally executed or tested as a script. Use the exact frozen package build scripts and accepted verifier; report any operator command/environment incompatibility rather than altering pins or suppressing checks.


## 6. Optional Rust custody companion (T008A.2b.2)

Use the [operator package companion](../../tools/t008-package-verifier/OPERATOR.md) at exact accepted SHA `ea15979b6b9e8c305fd2dd8b87288b23cec83a10` (tree `096898a8e2d3c0d77834cb4c2910dc7ae7fbe0aa`). Final technical CI accepted; see [evidence](../../security/evidence/t008a2b2-ea15979-ci-final.json). It reuses the accepted verifier core, adds strict build-side digest capture and target-side record/hash/inventory inspection, no new dependency and no automatic install/build. Capture each package immediately after its corresponding local build; independently record/cross-check native hashes and retain the record SHA-256 in trusted custody. Run inspect against the copied package using that independently acquired SHA-256. Preserve its metadata-only JSON alongside the original independent verifier/host observations and actual extraction/install/uninstall/desktop execution logs. The installed Windows payload still uses the accepted verifier separately. On Windows explicitly establish ordinary single-link input copies before execution; the companion cannot verify NTFS link count via stable safe Rust. No operator or UAT cell is accepted by the tool alone. No real package/operator execution claimed by this implementation commit.


### Companion CI remediation status

Initial companion CI at `b14810bddfa91b56cd4fdc88c3396aba37891554` passed synthetic custody regression on both OS but failed Windows Clippy and Linux Rustfmt. See [CI review](../../security/evidence/t008a2b2-b14810b-ci-review.json). The minimal correction preserves metadata checks and applies the reconciled CI-generated formatting. Corrected exact-head acceptance is now recorded at ea15979 (3/3 workflows, 6/6 jobs PASS). The original accepted verifier at 8ed7872 and manual runbook remain unchanged. No operator records or physical UAT have been executed.


## 7. Actual operator execution handoff

Use three distinct trusted checkouts: frozen candidate `904fe94cbcd6cdc07852601a943e3ad8c55b496e`, original verifier `8ed787260774975d0de6f1e261f852d63546778f`, and accepted custody companion `ea15979b6b9e8c305fd2dd8b87288b23cec83a10`. The [companion guide](../../tools/t008-package-verifier/OPERATOR.md) includes exact checkout/build and platform-specific capture/inspect examples. Operator acceptance still requires separate trusted build and target custody, original verifier results, actual extraction/run or install/uninstall/sentinel, sanitized host/toolchain evidence and independent review. No automatic PASS in the blank matrix. A headless Linux server cannot satisfy desktop/physical GPU UAT. All four operator package records and 14 UAT cells remain NOT_RUN; T008B and human/release gates remain open.

## 8. Operator quick start

Use a new private directory on each machine. Prepare trusted prerequisites from sections 1–7. Use PowerShell 7 on NTFS or Bash on Linux x86_64. Disable Git/Cargo overrides and Python optimization, avoid concurrent writers and stop on any error. Keep the build and isolated target under separate custody. Never substitute a hosted hash for a new build digest.

### Windows portable and installer

Run this setup on both machines. The target builds its own tools.

```powershell
$ErrorActionPreference = 'Stop'
function Checkout-AbtPin($dir,$sha) {
  git clone --no-checkout -c core.autocrlf=false https://github.com/learn-rust-with-me/ai-book-translator-rust.git $dir
  if ($LASTEXITCODE) { throw 'Clone failed' }
  git -C $dir checkout --detach $sha
  if ($LASTEXITCODE) { throw 'Checkout failed' }
  $actual = git -C $dir rev-parse HEAD
  if ($LASTEXITCODE -or $actual -cne $sha) { throw 'Wrong HEAD' }
}
Checkout-AbtPin integration 72021b300a48bca270d2fc07f42ac64f30c6d6cd
Checkout-AbtPin abt-operator-tool ea15979b6b9e8c305fd2dd8b87288b23cec83a10
Checkout-AbtPin abt-verifier 8ed787260774975d0de6f1e261f852d63546778f
$h = '.\integration\tools\t008-windows-operator\operator.ps1'
```

Build machine only. Adjust the trusted ISCC path if needed and retain the compiler banner.

```powershell
Checkout-AbtPin abt-candidate 904fe94cbcd6cdc07852601a943e3ad8c55b496e
& $h -Mode Build -CandidateRoot abt-candidate -CompanionRoot abt-operator-tool -VerifierRoot abt-verifier -InnoCompiler 'C:/Program Files (x86)/Inno Setup 6/ISCC.exe' -EvidenceDirectory build-evidence
(Get-Content -Raw build-evidence/observations.json | ConvertFrom-Json).packages | ForEach-Object { Write-Output "$($_.kind) $($_.record_sha256)" }
```

Keep both digests separately. Copy windows-portable.abt-record and windows-installer.abt-record from build-evidence plus the matching portable ZIP and setup EXE from abt-candidate/dist into target-input on the target. Use ordinary single-link copies. On the target after setup, enter the digests from independent custody.

```powershell
$portable = Read-Host 'Portable record SHA-256'
$installer = Read-Host 'Installer record SHA-256'
& $h -Mode Inspect -CompanionRoot abt-operator-tool -TransferDirectory target-input -EvidenceDirectory target-evidence -TrustedPortableRecordSha256 $portable -TrustedInstallerRecordSha256 $installer
```

### Linux headless and desktop

Perform setup on each machine in Bash. Use the same shell for the corresponding phase.

```bash
set -euo pipefail
checkout_abt_pin() {
  git clone --no-checkout -c core.autocrlf=false https://github.com/learn-rust-with-me/ai-book-translator-rust.git "$1"
  git -C "$1" checkout --detach "$2"
  test "$(git -C "$1" rev-parse HEAD)" = "$2"
}
checkout_abt_pin integration 05cf6d47f4942a18c618ca9405d34e8ab603b43b
checkout_abt_pin abt-operator-tool ea15979b6b9e8c305fd2dd8b87288b23cec83a10
checkout_abt_pin abt-verifier 8ed787260774975d0de6f1e261f852d63546778f
h=integration/tools/t008-linux-operator/operator.sh
```

Build machine only. Each kind gets a clean candidate.

```bash
for k in linux-headless linux-desktop; do
  checkout_abt_pin "candidate-$k" 904fe94cbcd6cdc07852601a943e3ad8c55b496e
  bash "$h" build "$k" "candidate-$k" abt-operator-tool abt-verifier "build-$k"
  sha256sum "build-$k/$k.abt-record"
done
```

Retain each digest separately. Copy each build-$k/$k.abt-record and candidate-$k/dist/AI-Book-Translator-0.9.5-$k-x86_64.tar.gz to input-$k on the isolated target as regular files. On the target after setup, run the relevant kinds only.

```bash
for k in linux-headless linux-desktop; do
  read -r -p "$k independent record SHA-256: " digest
  bash "$h" inspect "$k" "input-$k" abt-operator-tool "$digest" "inspect-$k"
done
```

### Evidence for independent review

Stop on mismatch. Preserve failed evidence locally and retry in fresh directories. Inspect verifies archives statically and checks only the installer hash. Complete the original verifier, negative controls, native and font checks and runtime steps above. For portable and Linux record safe extraction, executable hashes and startup. For setup record the installed payload, startup, uninstall and external sentinel preservation. Desktop requires a real graphical session.

Submit separate build and target observations.json files labelled by phase and platform, canonical records, independently retained digest references, original verifier reports and sanitized host, toolchain and runtime observations. Exclude binaries, tool snapshots, raw logs, secrets and personal paths. Review each package independently. Physical UAT requires its own evidence.
