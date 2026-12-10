# T094 target desktop UAT (operator checklist; not yet executed)

Use a clean clone of the exact current PR #5 head after CI acceptance. Do not reuse live work/, real PDFs, provider credentials or existing installations. Record commit, OS/build, desktop environment, GPU/driver, renderer, test result and sanitized screenshot only if needed. No token, book text, user home paths or private settings in evidence.

## Windows
```powershell
git clone --branch integration/phase-002-verified --single-branch https://github.com/learn-rust-with-me/ai-book-translator-rust.git abt-uat
Set-Location abt-uat
git rev-parse HEAD
$env:BOOK_TRANSLATOR_ROOT = Join-Path (Get-Location) 'uat-data'
New-Item -ItemType Directory -Path (Join-Path $env:BOOK_TRANSLATOR_ROOT 'work')
cargo run -p translator-desktop --locked
# Close the CPU app normally before the GPU test.
cargo run -p translator-desktop --features gpu-native --locked
```

## Linux desktop
```bash
git clone --branch integration/phase-002-verified --single-branch https://github.com/learn-rust-with-me/ai-book-translator-rust.git abt-uat
cd abt-uat
git rev-parse HEAD
export BOOK_TRANSLATOR_ROOT="$PWD/uat-data"
mkdir -p "$BOOK_TRANSLATOR_ROOT/work"
cargo run -p translator-desktop --locked
# Close the CPU app normally before the GPU test.
cargo run -p translator-desktop --features gpu-native --locked
```
Use the native build prerequisites in DEPLOYMENT.md/CI, including libfreetype6-dev on Linux. Headless Ubuntu server is appropriate for CLI, not sufficient for this GUI test.

| ID | Test | PASS criterion |
|---|---|---|
| UAT-01 | CPU startup and navigation | First frame, every page reachable, clean close; no panic |
| UAT-02 | Vietnamese text | Enter and edit "Tiếng Việt: Nguyễn, Trường, ắ, ộ, ữ, đ" via native IME; verify preedit/commit, backspace, cursor, selection, paste and NFD text round-trip without lost marks |
| UAT-03 | Picker | Real open, multi-select, folder, save and cancel with synthetic UTF-8 paths; cancel leaves state unchanged; do not overwrite real files |
| UAT-04 | Theme/accessibility | System light/dark switch, keyboard focus, scroll, 100/150/200% display scaling, legible font and no clipping |
| UAT-05 | GPU | Build opt-in profile and verify actual hardware adapter/renderer, navigation, resizing, preview and clean close; software fallback alone is not GPU PASS |
| UAT-06 | PDF/OCR | Trusted local native dependency and synthetic fixture, source unchanged, all pages accounted for, preserve code/images, no cloud call |
| UAT-07 | Deployment | Install/extract verified development artifact into separate directory; check exact notices and markers, local data separation and normal uninstall without deleting test data |

Record PASS/FAIL/BLOCKED per OS. Actual physical GPU, native IME, real desktop picker and human visual checks cannot be inferred from CI. Real IdP/provider interoperability, native CVE/sandbox and complete notice review are separate gates. Do not upload private logs or start public tunnels in UAT. No merge while required entries or human review remain blocked.

## Evidence to return (one row per OS/test)
Record only exact commit SHA, OS version, desktop environment, GPU model/driver, test ID, PASS/FAIL/BLOCKED, and a short sanitized observation. For GPU identify actual hardware adapter and renderer; software fallback is not PASS. For IME use the synthetic Vietnamese text above. Do not submit real book data, credentials, home paths or system logs containing private data. Operator/human review remains pending until this evidence is available.
