# Iced 0.14 feasibility experiment

Isolated branch, not release-ready. Both GUI manifests select Iced 0.14.0 with tiny-skia and the existing image and Tokio support. Native X11/Wayland and theme detection remain enabled. The GPU backend is intentionally disabled in this experiment only. Upstream Iced 0.14 GPU rendering uses cryoglyph 0.1, whose published manifest still requires lru 0.16; that does not satisfy the newer advisory requiring 0.18.2. Verify actual candidate resolution before accepting any security improvement.

Read-only CI resolves the candidate lock and records dependency metadata, then runs cargo check --all-targets. No automatic commits, no merge, no security exclusions. This first experiment does not yet migrate changed UI APIs or establish runtime performance or visual compatibility. Keep release branch on the existing Iced until the experiment passes security, API, native viewer and accessibility checks.

References: https://docs.rs/crate/iced/0.14.0/features ; https://docs.rs/crate/cryoglyph/0.1.0 ; https://docs.rs/crate/iced_renderer/0.14.0/source/Cargo.toml ; https://rustsec.org/advisories/RUSTSEC-2026-0253.html
