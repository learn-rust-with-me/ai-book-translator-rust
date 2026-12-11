# T008A.2b.2 — Operator package custody companion

Status: ACCEPTED_TECHNICAL at `ea15979b6b9e8c305fd2dd8b87288b23cec83a10` (3/3 workflows, 6/6 jobs PASS). This is a local Rust CLI for trusted operator-controlled builds, not an installer, not an automated UAT or signature verification tool. It shares the reviewed archive and inventory source of the independent verifier, uses the same committed lock and no new dependencies. Use only the exact accepted companion checkout below; see [final evidence](../../security/evidence/t008a2b2-ea15979-ci-final.json).

## Quick procedure

Use the exact candidate and isolated target environment in the [operator runbook](../../specs/003-deterministic-icon-font/t008-independent-operator-packages.md). Build the companion from an accepted integration revision, not an arbitrary executable:

    cargo build --locked --manifest-path tools/t008-package-verifier/Cargo.toml --bin abt-operator-packages

Use the resulting local executable (with .exe on Windows) or cargo run --locked --manifest-path tools/t008-package-verifier/Cargo.toml --bin abt-operator-packages -- followed by the command. Use trusted local Git/Rust tools, clean local clones, no Git configuration/environment overrides or concurrent file changes, a separate disposable target directory and a fresh record filename. Build application packages manually using the unchanged frozen packagers; the companion does not launch packagers, installers, package executables or shell scripts.

    abt-operator-packages preflight CANDIDATE_ROOT
    abt-operator-packages capture KIND CANDIDATE_ROOT NEW_RECORD
    abt-operator-packages inspect RECORD TRUSTED_RECORD_SHA256 PACKAGE

1. Preflight exact candidate SHA/tree, clean tracked state and root Cargo.lock. Build normally from that frozen checkout. Capture records the fixed dist filename, actual archive SHA-256/size and build-side CLI/desktop hashes from fixed target paths (Linux checksum sidecar also required). Capture headless before another build replaces target/release outputs. Supported KIND: windows-portable, windows-installer, linux-headless, linux-desktop. Capture requires the matching x86_64 build OS.
2. Capture writes a new canonical ASCII/LF .abt-record file exclusively and emits JSON with its SHA-256; it never overwrites an existing record. Independently compare package and build-output hashes using native Get-FileHash or sha256sum and record hash with a separate trusted hash command. Retain the expected record and its digest in independent trusted custody, not only beside the transferred package. Compare actual verifier snapshot hashes separately. A record hash proves equality to the trusted bytes, not source provenance or authenticity.
3. Copy the package into an isolated directory as an ordinary single-link file. Transfer the record through trusted custody, pass its independently known digest to inspect. Inspect verifies record schema/identity/digest, exact package filename/size/hash, shared pinned archive safety/inventory/notices and two negative digest controls (one for setup). It never extracts. JSON for successful archives reports STATIC_ARCHIVE_VERIFIED_ONLY, setup reports INSTALLER_HASH_ONLY. Keep the JSON and original native hash observations. On Windows explicitly establish single-link regular input and parent directories before use (e.g. trusted filesystem tooling); stable safe Rust cannot query Windows link counts. Reparse points and symlink checks remain. Hardlinks are permitted only for fixed trusted Cargo output reads on Unix; ordinary input hardlinks are rejected on Unix. No use with untrusted concurrent writers or hostile repository configuration.
4. For Windows installed payload use the **original accepted independent verifier**, passing the CLI/desktop hashes from the record and independent post-install uninstaller digests as described in the runbook. Execute install/uninstall only manually in a disposable target environment using the trusted locally built setup. For ZIP/TAR, inspect then safely extract to a fresh directory, compare binary hashes, perform CLI help and desktop startup with synthetic data. Follow legacy checks, font notices and separate actual UAT requirements. Do not execute an unknown installer simply because it matches a hash.
5. Submit only sanitized JSON and operator observations with OS/toolchain, actual command outcomes, independent custody and target execution evidence. The tool always leaves operator package status NOT_RUN and operator UAT count zero; no release/merge authority. The immutable blank matrix is not changed. The host collector remains separate.

## Boundaries

The canonical record is strictly ordered and bounded to 4096 bytes, with no arbitrary strings/paths; only 4 fixed package kinds and filenames. Build-side hashes stream in 64 KiB blocks, archive inspection retains the existing 512 MiB compressed/expanded and 256 MiB individual-file limits; use a provisioned test host. The operator must independently establish a trusted toolchain/source-to-binary relationship, actual isolation and no concurrent mutation. Metadata/hash checks are not an OS sandbox or proof of Windows file identity under races. Git commands are fixed read-only trusted local calls; no raw subprocess output or paths are exported. No automatic build/installer execution, native downloads, artifact publication, provider calls, secrets, or new dependency graph. A partial write on I/O error is not a valid record; use a new filename after investigating. No installed-payload, physical desktop, GPU or native distribution acceptance is implied by static inspection.


## Initial CI review

At b14810b both platforms passed 26 tests and custody synthetic fixtures. Linux standalone Audit/Deny passed. Windows strict Clippy rejected a boolean guard after the Unix-only branch was removed by cfg; Linux fmt rejected operator.rs. The corrected source uses the reconciled matching CI rustfmt export and equivalent cfg-specific metadata predicates. All length/time comparisons and Unix device/inode/link-count comparisons remain. No lint suppression, no new dependency or policy changes. [CI review](../../security/evidence/t008a2b2-b14810b-ci-review.json). Corrected CI has now passed at ea15979. Historical failure evidence is retained. Windows ordinary input hardlink checks remain an independent operator responsibility.


## Exact operator handoff — Windows and Linux

This is a procedure, not a locally executed result. Stop on failure, unexpected output, dirty tracked checkout or hash mismatch. Follow the [independent runbook](../../specs/003-deterministic-icon-font/t008-independent-operator-packages.md) for prerequisites and original verifier. Use trusted tools, fresh checkouts, separate build/target custody, no concurrent mutation or Git/Cargo overrides, synthetic data only. No external untrusted installer execution or package upload.

| Component | Exact SHA | Tree |
|---|---|---|
| Frozen application | `904fe94cbcd6cdc07852601a943e3ad8c55b496e` | `b2157293aae2eee023c58316d17a7e4082747bd6` |
| Original verifier (including installed payload) | `8ed787260774975d0de6f1e261f852d63546778f` | `f2b3094cf17a8a293f9a25b2e7406169fc504c43` |
| Accepted companion | `ea15979b6b9e8c305fd2dd8b87288b23cec83a10` | `096898a8e2d3c0d77834cb4c2910dc7ae7fbe0aa` |

From a new working directory after cloning candidate and original verifier per runbook, clone companion separately:

```sh
git clone --branch integration/t007-permanent-icon-vendor --single-branch https://github.com/learn-rust-with-me/ai-book-translator-rust.git abt-operator-tool
git -C abt-operator-tool checkout --detach ea15979b6b9e8c305fd2dd8b87288b23cec83a10
git -C abt-operator-tool rev-parse HEAD
git -C abt-operator-tool rev-parse 'HEAD^{tree}'
git -C abt-operator-tool status --porcelain --untracked-files=no
```

Compare exact SHA/tree; tracked status must be empty. Independently check tool Cargo.lock SHA-256 before and after build: `e8a489f9ad90cf1e42398f76575994e797e18ade45b16ef9895cdc34187c9858`; candidate lock `982f589e909363f90e2fb65506f854254fbf95fb5c9c7fc5cd2b13b00556d8d3`. Use Get-FileHash or sha256sum. Build and test:

```sh
cargo test --locked --manifest-path abt-operator-tool/tools/t008-package-verifier/Cargo.toml
cargo build --locked --manifest-path abt-operator-tool/tools/t008-package-verifier/Cargo.toml --bin abt-operator-packages
```

Expect 15 companion and 11 original test executions; check tracked status/lock unchanged. Verify any transferred tool executable against independently retained build-side hash. No downloaded binary implied.

### Windows PowerShell

From the parent of the checkouts:

```powershell
$companion = (Resolve-Path 'abt-operator-tool/tools/t008-package-verifier/target/debug/abt-operator-packages.exe').Path
& $companion preflight abt-candidate
```

Run the frozen build script with trusted Inno Setup in abt-candidate per runbook. Return to parent; capture before rebuilding:

```powershell
& $companion capture windows-portable abt-candidate windows-portable.abt-record
& $companion capture windows-installer abt-candidate windows-installer.abt-record
Get-FileHash -Algorithm SHA256 -LiteralPath 'windows-portable.abt-record','windows-installer.abt-record'
Get-FileHash -Algorithm SHA256 -LiteralPath 'abt-candidate/dist/AI-Book-Translator-0.9.5-win-x64-portable.zip','abt-candidate/dist/AI-Book-Translator-0.9.5-win-x64-setup.exe','abt-candidate/target/x86_64-pc-windows-msvc/release/ai-book-translator.exe','abt-candidate/target/x86_64-pc-windows-msvc/release/translator-desktop.exe'
```

Compare record and build-side native hashes; retain trusted record digests separately. Copy to isolated target directory with exact package filenames. Verify single-link regular files and non-reparse parents independently (e.g. inspect fsutil hardlink list on NTFS; if unavailable, BLOCKED). Use trusted companion on target, set its absolute path, replace placeholders with independently retained 64-hex values:

```powershell
& $companion inspect 'windows-portable.abt-record' 'TRUSTED_PORTABLE_RECORD_SHA256' 'AI-Book-Translator-0.9.5-win-x64-portable.zip'
& $companion inspect 'windows-installer.abt-record' 'TRUSTED_INSTALLER_RECORD_SHA256' 'AI-Book-Translator-0.9.5-win-x64-setup.exe'
```

Expect 30 files for portable and hash-only for setup. Preserve JSON/exit codes and native hashes. Use original verifier 8ed7872 for 32-file installed payload; follow runbook for trusted local setup, isolated installation, observed uninstaller digests, negative controls, CLI help, uninstall and sentinel. Do not launch an installer solely because of INSTALLER_HASH_ONLY.

### Linux bash (x86_64)

From parent:

```bash
companion=./abt-operator-tool/tools/t008-package-verifier/target/debug/abt-operator-packages
"$companion" preflight abt-candidate
```

Build headless per runbook and capture before any subsequent build replaces outputs:

```bash
"$companion" capture linux-headless abt-candidate linux-headless.abt-record
sha256sum linux-headless.abt-record abt-candidate/dist/AI-Book-Translator-0.9.5-linux-headless-x86_64.tar.gz abt-candidate/target/release/ai-book-translator
```

Preserve headless archive/sidecar/record and independent hashes. Prefer another fresh candidate checkout for desktop (adjust root/path if different). After desktop build:

```bash
"$companion" capture linux-desktop abt-candidate linux-desktop.abt-record
sha256sum linux-desktop.abt-record abt-candidate/dist/AI-Book-Translator-0.9.5-linux-desktop-x86_64.tar.gz abt-candidate/target/release/ai-book-translator abt-candidate/target/release/translator-desktop
```

On target use separate trusted record digests (not CI archive hashes or hashes derived solely from untrusted transferred records), ordinary single-link copies, and trusted companion path:

```bash
"$companion" inspect linux-headless.abt-record TRUSTED_HEADLESS_RECORD_SHA256 AI-Book-Translator-0.9.5-linux-headless-x86_64.tar.gz
"$companion" inspect linux-desktop.abt-record TRUSTED_DESKTOP_RECORD_SHA256 AI-Book-Translator-0.9.5-linux-desktop-x86_64.tar.gz
```

Expect 30/31 files and two negative digest controls each. Run original verifier and legacy native checks per runbook; only then extract into fresh private directories, rehash binaries, run CLI help and actual desktop startup where available. Headless servers cannot fill desktop/physical GPU cells.

### Return evidence

Provide sanitized component SHAs/trees and lock hashes, OS/toolchain and actual commands/exit codes, build record with independently retained SHA-256, package/binary hashes, verifier JSON, actual extraction/run or install/uninstall/sentinel observations and separate host collector evidence. Report failures/blocked facts. Use a local copy of the blank matrix; never automatically mark PASS from capture/inspect. Independent operator 0/4 and physical UAT 0/14 at handoff. No merge/release authority.
