# T008 — Operator UAT and distribution readiness (prepared, not executed)

Status: READY FOR OPERATOR / NOT RUN. T007C exact proposed-merge technical acceptance completed (13/13 workflows, 20/20 jobs, attempt 1); see [final evidence](../../security/evidence/t007c-904fe94-ci-final.json). All 14 operator cells remain NOT RUN; merge/release remain blocked. The original Phase 002 [runtime UAT](../002-dependency-remediation/runtime-uat.md) remains required; this handoff updates only the candidate identity and adds icon-specific evidence. Do not use the earlier PR #5 checkout as evidence for T007.

## Operator preparation (T008A.0)

Follow [host preparation and independent package/native review](t008-operator-preparation.md) and [blank evidence matrix](../../security/evidence/t008-operator-preparation.json). Preparation is complete; no operator cells or distribution reviews have been executed.

## Frozen validation target

- Branch: `validation/t007c-proposed-merge`
- Exact candidate: `904fe94cbcd6cdc07852601a943e3ad8c55b496e`
- Source tree: `b2157293aae2eee023c58316d17a7e4082747bd6`
- Base master: `3b4b54ef90cd16ca46dd31fe813fd8fe8564f9ff`
- If any candidate source changes, refreeze and obtain new exact-head CI; do not reuse old operator results automatically.

## Clean local checkout (T007C technical prerequisite satisfied)

Windows PowerShell:
```powershell
git clone --branch validation/t007c-proposed-merge --single-branch https://github.com/learn-rust-with-me/ai-book-translator-rust.git abt-t008-uat
Set-Location abt-t008-uat
git checkout --detach 904fe94cbcd6cdc07852601a943e3ad8c55b496e
git rev-parse HEAD
$env:BOOK_TRANSLATOR_ROOT = Join-Path (Get-Location) 'uat-data'
New-Item -ItemType Directory -Path (Join-Path $env:BOOK_TRANSLATOR_ROOT 'work')
cargo run -p translator-desktop --locked
# Close CPU app normally; test opt-in GPU separately.
cargo run -p translator-desktop --locked --features gpu-native
```

Linux desktop:
```bash
git clone --branch validation/t007c-proposed-merge --single-branch https://github.com/learn-rust-with-me/ai-book-translator-rust.git abt-t008-uat
cd abt-t008-uat
git checkout --detach 904fe94cbcd6cdc07852601a943e3ad8c55b496e
git rev-parse HEAD
export BOOK_TRANSLATOR_ROOT="$PWD/uat-data"
mkdir -p "$BOOK_TRANSLATOR_ROOT/work"
cargo run -p translator-desktop --locked
# Close CPU app normally; test opt-in GPU separately.
cargo run -p translator-desktop --locked --features gpu-native
```

Require exact SHA and clean tracked source; install native prerequisites described in DEPLOYMENT.md. Use trusted synthetic fixtures, separate test data, no production keys/books/instances or public tunnel. A headless server cannot substitute for Linux desktop UAT.

## Required operator matrix

| Gate | Windows | Linux desktop | Acceptance |
|---|---|---|---|
| UAT-01 CPU startup/navigation | NOT RUN | NOT RUN | All screens, first frame, interaction, normal close without panic |
| UAT-02 native Vietnamese IME | NOT RUN | NOT RUN | Compose/edit NFC/NFD text, preedit, commit, selection, paste, backspace; no lost marks |
| UAT-03 real file picker | NOT RUN | NOT RUN | Open/multi/folder/save/cancel, UTF-8 synthetic paths, cancel no mutation |
| UAT-04 theme/accessibility/icons | NOT RUN | NOT RUN | Keyboard focus, contrast, scaling 100/150/200%, layout, checkbox, dropdown, four scroll directions, neutral book symbol where used; no fallback or clipping |
| UAT-05 real GPU | NOT RUN | NOT RUN | Record hardware adapter, driver and backend; resize/navigate/preview/close on physical hardware; software fallback alone is not PASS |
| UAT-06 PDF/OCR | NOT RUN | NOT RUN | Trusted local dependencies and synthetic PDF; source unchanged, every page accounted for, code/images preserved; no provider call |
| UAT-07 deployment | NOT RUN | NOT RUN | Independently build or obtain verified development packages, verify SHA-256 and all required notices, isolated install/extract/uninstall, preserve test data |

The final proposed-merge packaging run 48508842737 passed both platform jobs but published zero artifacts (verified API listing). No CI artifact was uploaded by prior packaging workflows. Obtain independent packages through the documented local build procedure or a separately reviewed source-only CI artifact workflow; do not publish a release. Check six icon notices, Fira OFL, CDLA data notice, package inventory and actual installer payload; full native/registry notice review remains separate.

## Remaining release-blocking reviews

- Review native dependency inventory (PDFium/Tesseract and their applicable native dependencies), CVE status, isolation/sandbox and distribution obligations; preserve all Phase 002 checks.
- Complete applicable third-party license/notice inventory and independent human code/security/release review. Owner approval recorded at T006.2c.3 covers isolated T007 staging, not legal certification or release.
- Exact archive-declared Tiny-Skia revision remains unavailable; retain approved content-equivalence evidence and historical notices; never claim publisher commit identity.
- Real IdP/provider interoperability and other existing gates are not waived. Record PASS/FAIL/BLOCKED with evidence; no automatic merge or release.

## Evidence template

Record exact SHA, OS/build, desktop environment, GPU/driver/backend, test ID, status, sanitized observation and optional synthetic screenshot. Do not upload real book content, credentials, private paths or unsanitized logs. All fourteen OS/test cells are NOT RUN; independent human review remains pending.
