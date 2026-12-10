# Iced 0.14 migration experiment

Branch: `experiment/iced-0.14-rc`. Base: `182d771`. Not approved for release.

Purpose: evaluate removal of the lru 0.12.5 unsoundness dependency while preserving PDF/image rendering and keyboard navigation. The 0.13 CPU-only attempt did not remove lru from Cargo.lock. Iced 0.14 has newer text and renderer dependencies, but its upstream GPU path uses cryoglyph, which may itself resolve an affected lru version. Do not claim the advisory is fixed until the actual lockfile and strict audit confirm it.

First pass: pin Iced 0.14.0 in both UI crates; explicit software-renderer, X11/Wayland, theme, fonts and image features. GPU acceleration is deliberately omitted in this isolated experiment, not on the release branch. Adapt application startup, keyboard subscription, focus and scroll operations, text input/editor/pick list states, space widget, palette warning and widget pixel snapping. Keep all provider, authentication, lease, checkpoint and export logic unchanged.

Read-only migration probe generates an actual candidate lock, exports public generated data and checks the workspace. The committed lock is not manually fabricated. Standard CI remains strict; initial runs may fail the stale lockfile check until the reviewed runner output is committed. Review dependency differences and verify blob SHAs before committing. No license decision, advisory exception or merge is authorized.

Acceptance: no affected lru versions (must be absent or >=0.18.2 per observed RUSTSEC-2026-0253); no regressions in strict lint/test/build; GUI smoke tests of library, PDF viewer, keyboard focus, themes, Vietnamese editor/IME and image rendering. Full audit and native integration remain required.

Upstream reference: https://github.com/iced-rs/iced/tree/0.14.0 and https://github.com/iced-rs/iced/blob/0.14.0/CHANGELOG.md.

## First actual probe (4f2883b)

Cargo resolution succeeded; generated lock contains 638 packages (old 652), Iced 0.14.0, cryoglyph 0.1.0, lru 0.16.4. The older rustybuzz and wasm-timer dependencies are absent, and old ttf-parser versions are removed. `lru` remains below 0.18.2: RUSTSEC-2026-0253 is NOT resolved. This is an experimental candidate lock, not a security-approved release. Preserve the prior SQLite/lopdf/PDFium patch versions. Import exact lock and formatted desktop main from runner logs only after verifying blob SHAs. First compiler error: Iced 0.14 Pixels no longer accepts u16; convert headline size to u32. Further compile errors may remain.

Evidence: https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48095501745. See https://rustsec.org/advisories/RUSTSEC-2026-0253.html. Do not merge while security remains unresolved.

## Local-only cryoglyph compatibility probe

The published cryoglyph 0.1.0 manifest requires lru 0.16; RustSec RUSTSEC-2026-0253 is fixed at >=0.18.2. A separate read-only workflow fetches the exact registry archive from the committed lock, validates its SHA-256, checks the upstream license, and changes only the lru requirement to =0.18.5 in a temporary extraction. It resolves the workspace using a temporary Cargo patch and checks the patched cryoglyph package against that candidate lock. No patched dependency, generated lock, new license selection, external fork, or ignore entry is committed by this probe. Any future vendoring/fork needs review of upstream source provenance, license obligations, compatibility and ongoing maintenance. A compile success alone does not establish memory safety or production readiness.

The first compatibility probe (run 48096706723) stopped before patching: archive verification passed, but the manifest's exact field order differed. Replace that formatting assumption with semantic TOML validation, a single section-scoped version edit, and a full parsed-manifest equality check. Keep archive checksum and license guards intact. The retry remains experimental; no vendor or lockfile patch is committed by this workflow.

## Second compile pass

Run 48097041645 reached desktop compilation after the Pixels migration. Fix all eight reported diagnostics: five horizontal progress bars now use `girth`, two consent checkboxes use `checkbox(bool).label(...)` while retaining the exact labels and editability gate, and the editor extracts `Line.text` while preserving the existing LF-join semantics. Add a regression test for Vietnamese text, code and a blank line. No change to cloud consent defaults or backend behavior. Strict build, lint, test and audit results remain pending.

## Third compile pass and GPU activation probe

The Iced 0.14 migration compiled successfully in run 48097603347 at 80af88a (Linux, all targets). The CPU-only compilation log did not show iced_wgpu, cryoglyph or lru. These packages still occur in the committed lock, so the strict audit policy still requires remediation. The temporary patched cryoglyph resolver succeeded in run 48097317230; only lru 0.18.5 was present in that temporary lock. Compilation did not reach the patched crate: Cargo panicked with `did not find features for ... cryoglyph ... within activated_features` when checking an inactive optional dependency by package name. The revised read-only probe compares the CPU and GPU active graphs, explicitly activates `iced/wgpu` for the runner, asserts the patched lru and existing security baselines, then checks translator-desktop and all its targets with the temporary patch. The production manifests remain CPU-only on this branch; no vendor source, security bypass, or temporary lockfile is committed.
