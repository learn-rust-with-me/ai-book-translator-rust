# Feature 003 — Deterministic icon font replacement (T094C.6)

Status: Candidate implementation; acceptance pending. Base 784c0f2a89648747fb2613ddecf6f28fa3193eeb. Branch `experiment/t094c6-deterministic-icons`.

## User story

Replace the unresolved-provenance embedded Iced Icons font with a seven-glyph compatible font derived from pinned Lucide SVGs, without altering the accepted production dependency graph until the experiment passes.

## Requirements

- FR-001: Source artwork and contributor metadata exactly match Lucide commit f12b0de177fbc2a6795e99be065887e72b237123. Retain Lucide ISC, reference Feather MIT and Iced MIT notices and explicit provenance. No original Iced outlines, logo, metrics or font bytes reused. Neutral book symbol at E801.
- FR-002: Rust std-only generator, fixed-input conversion (no general SVG parser); integer 192×192 stroke union, round caps/joins, quantized book arcs, closed grid contours and no overlapping filled area; deterministic SFNT with distinct family ABT UI Icons, no hint instructions, all seven existing codepoints and .notdef. Same input/toolchain and across OS byte identities required.
- FR-003: Disposable path patches for exact registry iced_graphics 0.14.0, iced_tiny_skia 0.14.1, iced_wgpu 0.14.0. Keep Fira bytes, codepoint constants and package versions; only graphics resource path and two renderer family literals change. Do not write original icon font into candidate vendor source.
- FR-004: Actual Cargo resolution, 579 package identities with exactly three registry-to-path transitions and no other lock entries/edges changed; retain five unpublished workspace members, original deny.toml and all existing production guards. Strict audit, default and full-workspace/all-features deny; baseline secret scan. No additional runtime deps or policy exceptions.
- FR-005: Require locked real CPU and GPU executable builds, verify compiler artifact separation, actual font byte presence and original byte absence. Standalone Rust fixture links actual compiled renderer libraries, checks seven constants, selected face bytes, shapes and rasterizes every glyph at five sizes without fallback. Linux actual private Wayland CPU first-frame smoke. These tests do not prove real hardware GPU/IME/visual UAT.
- FR-006: Actual development packaging Windows ZIP/installer and Linux desktop/headless with original notice guards and candidate notice inventory, original Fira and CDLA; actual installer payload and negative controls. No upload/release.
- FR-007: Export font/lock/root manifest/vendor inventory with byte hashes/chunks for independent review, compare both OS; do not commit generated candidate lock before verified review. Keep original PR #5 unchanged.

## Acceptance

Both matrix jobs completed SUCCESS; all required evidence markers, exported bytes and lock agree, policy gates and baseline CI pass, candidate source and license review complete. Then plan minimal promotion including permanent guard migration; actual desktop operator UAT and independent human review remain separate. No automatic merge or distribution permission.
