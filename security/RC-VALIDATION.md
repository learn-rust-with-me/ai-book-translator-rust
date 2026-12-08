# RC validation record

Status: not approved for release. Keep PR #1 in draft until the release gates pass.

## Observed CI results (35c6cf5)

- Rust check on Linux and Windows failed in pdfium-render 0.8.35 (libloading DlOpen fields).
- Cargo Audit reported 2 vulnerabilities and 16 denied warnings. Gitleaks passed.
- RUSTSEC-2026-0459: libsqlite3-sys 0.30.1; audit requires >=0.39.0.
- RUSTSEC-2026-0187: lopdf 0.34.0; audit requires >=0.42.0.
- RUSTSEC-2026-0253 and RUSTSEC-2026-0002: lru 0.12.5 unsoundness warnings; unresolved.
- Other unmaintained transitive dependencies remain open. No advisory ignore list is authorized.

## Remediation under test

- pdfium-render 0.8.36: upstream compatibility fix for libloading; retain the existing PDFium API build 7350 requirement pending native verification.
- rusqlite 0.42.0 in all three dependent workspace manifests, bundled SQLite and fallible unsigned integer conversions retained for existing queries. Verify actual linked runtime with regression test.
- lopdf 0.45.0: includes the nesting-depth fix, subsequent bounds on decompression and object recursion, and crafted-PDF crash fixes. Unused optional date and parallel parsing features disabled; verify PDF extraction, rendering, bookmarks and performance.
- Regenerate lockfile on a read-only CI runner; verify exact blob hash before commit. Do not accept a missing/stale lockfile for release.

## Evidence

- [Build failure](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48020903963)
- [Audit failure](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48020903954)
- [PDFium wrapper fix](https://github.com/ajrcarey/pdfium-render)
- [rusqlite release notes](https://github.com/rusqlite/rusqlite/releases)
- [lopdf changelog](https://github.com/J-F-Liu/lopdf/blob/main/CHANGELOG.md)

## Pending

Locked builds, Rustfmt, Clippy, tests, renewed audit and deny checks, native PDFium/OCR integration, recovery testing, and artifact packaging. Keep security checks unchanged. Do not tag v1.0.0 until verified.
