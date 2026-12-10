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

## Round 2: findings on 3aa0493

- Windows and Ubuntu locked cargo check and rustfmt passed; the only reported Clippy error was `unnecessary_map_or` in task-scheduler. Replace with `is_none_or`, preserving the existing cloud-consent check.
- Cargo Audit no longer listed the SQLite or lopdf vulnerabilities. It still rejected 16 warnings (14 unmaintained package/version entries and 2 lru unsoundness advisories). No advisory exception added.
- Lock graph traces lru 0.12.5 to iced_glyphon 0.6.0 -> iced_wgpu. Iced 0.13.1 supports a software-only tiny-skia renderer. Disable default GPU features in both GUI crates; explicitly retain tiny-skia, fonts, theme detection, desktop image and Tokio features. See https://docs.rs/crate/iced/0.13.1/source/Cargo.toml and https://rustsec.org/advisories/RUSTSEC-2026-0253.html. Verify the lockfile removes lru and iced_glyphon; confirm image/text rendering on real desktop before release. This is an intentional software-rendering default, not a verified performance improvement.
- Make tests and build run after successful cargo check even if strict Clippy fails, and cargo-deny run even if audit fails. The original failing steps still fail the workflow; no continue-on-error and no release exemption.
- Remaining unmaintained dependencies need parent upgrades or separately reviewed replacements. See the audited lock graph, especially PDFium/chrono, Iced text stack, wasm-timer and DBus dependencies. Do not suppress them.

Evidence: https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48022243886 and https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48022243701.

### Renderer experiment result (712c648)

The read-only runner succeeded, but neither the targeted update nor a fresh `cargo generate-lockfile` removed `lru`. Fresh lock SHA `f408268afb9090bcb6f58efcc9e06b997047d1b9` exactly matched the existing committed lock. `cargo metadata` reported that iced itself enabled only tiny-skia, fonts, theme detection, image and Tokio, but iced_renderer 0.13.0 still resolved iced_wgpu 0.13.5 with `image`, including iced_glyphon and lru. Restore original Iced manifests to preserve GPU support and avoid claiming this was a security fix. A reviewed renderer dependency migration (e.g. a newer Iced release) or maintained upstream fix is required. Do not omit image support, edit the lock manually, or suppress lru advisories.

Evidence: https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48027081245 and https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48026763656.

Round-2 scheduler lint fix and independent strict CI diagnostics are retained. Further Clippy/test/build results remain pending; do not mark them successful until the runner reports completion.

## Round 3: build, tests and licensing

On `49a4310`, locked cargo check, rustfmt and workspace build succeeded on both Windows and Ubuntu. Strict Clippy failed on four backend diagnostics; workspace tests did not compile because lopdf 0.45 returns Vec<u8> directly from get_page_content. Fixed the unused import, fallible conversion, argument grouping, inclusive range validation, unnecessary parentheses and the obsolete test calls. Retained original-page byte comparison and added nonempty fixture guard. Added exact version constraints for local workspace path dependencies to address wildcard diagnostics without changing the security policy. Revalidation is required.

Cargo Audit still reports 16 denied warnings; Cargo Deny independently reports advisories, wildcard and licensing failures (sources check passes). Workspace crates lack declared licenses and webpki-roots uses CDLA-Permissive-2.0, which is outside the provisional allowlist. Do not select a project license or expand the license allowlist without owner review. The direct ttf-parser advisory and transitive lru advisories also remain open.

Evidence: https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48027301112 and https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48027301102.
