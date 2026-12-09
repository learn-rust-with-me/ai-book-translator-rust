# Implementation Plan: Native PDFium integrity

## Baseline
PR #2 head b5a67a7cd118e6bd14cc1c4035d6897a091448e9; Windows native run 48103967033 succeeded. Standard Windows/Linux build run 48103988623 succeeded; security run 48103988331 failed. GPU compatibility run 48098902451 was cancelled before compilation.

## Design and constitution check
Use a CI-only PowerShell helper returning a fixed pin and assertions for publisher metadata and archive bytes. Independently record expected metadata in a synthetic offline test. Call the helper in the existing read-only Windows runner before extraction. Retain the existing release-tag and single-asset checks, safe extraction, pinned Tesseract, locked Rust tests, preview and backup/restore. Enable native run on this feature branch and on changes to the helper. No application or Cargo.lock changes.

## File map
- scripts/windows-pdfium-pin.ps1: fixed identity and validations
- scripts/test-windows-pdfium-pin.ps1: positive and negative cases
- .github/workflows/native-windows.yml: invoke tests and enforce pin
- security/NATIVE-VALIDATION.md: baseline and residual risks

## Verification
Run offline PowerShell self-test first, then native Windows workflow; check head-specific Windows/Linux standard CI and dependency policy. Compare only current-commit results. No merges or tags.

## Risks
Publisher metadata and historical logs do not provide independent signature assurance. Fixed SHA-256 establishes repeatability, not production security. Existing download length check occurs after download; no hard transfer-byte cap added. PowerShell and Rust execution require hosted runners; no local runtime available here.
