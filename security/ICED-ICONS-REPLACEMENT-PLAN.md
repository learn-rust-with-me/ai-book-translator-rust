# T094C.5 — Iced Icons attribution alternatives (assessment only)

Status: `REPLACEMENT_SOURCE_EVALUATED — IMPLEMENTATION_NOT_STARTED` (2026-12-10).
The current verified application embeds the exact upstream Iced-Icons.ttf. Its name records do not state a license. See [byte-level native/glyph review](evidence/t094c4-39cd941/REVIEW.md) and [actual package/font evidence](evidence/t094c5-39cd941/package-font-evidence.json). A license declaration for iced_graphics or a geometrically similar glyph does not establish all original artwork rights. Do not treat this design assessment as attribution closure or distribution approval.

## Alternatives

1. Obtain the original Fontello config/export and per-glyph copyright/license, including logo and scroll arrows, from upstream. Preserve exact sources, license texts and modified-font terms; no dependency change if the existing font is fully documented. Lowest technical risk, currently missing evidence.
2. Replace the entire seven-glyph font with sources that have explicit provenance. Recommended if original proof cannot be obtained. A new font family and API-compatible codepoint mapping remove dependency on uncertain original artwork. No copying original contours, logo, hinting, metrics or font bytes.
3. Merely replacing icons in application widgets or loading another font at startup does not solve the binary obligation. Iced graphics/src/text.rs includes the old font unconditionally at line 123. Tiny-Skia and WGPU both reference the same family and seven constants (tiny_skia/src/lib.rs 255–262 and wgpu/src/lib.rs 722–729, Iced 0.14.0). Checkbox, pick_list and scrollable widgets use renderer constants. Disabling Fira Sans does not remove Iced Icons. Reject this as an attribution fix.

## Pinned candidate source inventory

Lucide 0.468.0 tag resolves to commit `f12b0de177fbc2a6795e99be065887e72b237123`. Inspected each exact SVG and its adjacent metadata JSON. All are 24×24, stroke width 2 with round caps/joins. The upstream root LICENSE Git blob `325e8ff0aae2dde3134c1ceed780a11d7bd8f544` declares ISC and identifies Feather portions (Cole Bemis, MIT). Exact Feather v4.29.2 LICENSE blob `1f4f4336baff1185dc78ae9e78cac46628dcc869` is a reference MIT text, not proof of the exact historical ancestor version; verify the retained Feather attribution chain and preserve both applicable original notices when implementing. Source links: [Lucide license](https://github.com/lucide-icons/lucide/blob/f12b0de177fbc2a6795e99be065887e72b237123/LICENSE), [Feather license](https://github.com/feathericons/feather/blob/v4.29.2/LICENSE). No source asset imported into the product by this assessment.

| Codepoint | Source SVG | Exact Git blob | Metadata contributors | Intended semantics |
|---|---|---|---|---|
| U+E800 | [chevron-down](https://github.com/lucide-icons/lucide/blob/f12b0de177fbc2a6795e99be065887e72b237123/icons/chevron-down.svg) | `e70d30b88399a721cd5d20d0d26756608cf8c42b` | colebemis | Dropdown caret |
| U+E801 | [book-open](https://github.com/lucide-icons/lucide/blob/f12b0de177fbc2a6795e99be065887e72b237123/icons/book-open.svg) | `6906352100b65a53ff9572db0e8695c89d79d61c` | colebemis, csandman, ericfennis | Neutral book symbol instead of Iced brand logo |
| U+E802 | [arrow-up](https://github.com/lucide-icons/lucide/blob/f12b0de177fbc2a6795e99be065887e72b237123/icons/arrow-up.svg) | `50a81cb370d77bccdab4e91c1aeff36b763cdfbf` | colebemis, ericfennis | Scroll up |
| U+E803 | [arrow-down](https://github.com/lucide-icons/lucide/blob/f12b0de177fbc2a6795e99be065887e72b237123/icons/arrow-down.svg) | `3244b63e3147e5e8b359f20458106bc74572d331` | colebemis, ericfennis | Scroll down |
| U+E804 | [arrow-left](https://github.com/lucide-icons/lucide/blob/f12b0de177fbc2a6795e99be065887e72b237123/icons/arrow-left.svg) | `b40bff851c85eff44f678eb7984fc6070d7ea721` | colebemis, ericfennis | Scroll left |
| U+E805 | [arrow-right](https://github.com/lucide-icons/lucide/blob/f12b0de177fbc2a6795e99be065887e72b237123/icons/arrow-right.svg) | `433ded3fcc5f7bd2b6a59356c6ffe8eceac6b7e3` | colebemis, ericfennis | Scroll right |
| U+F00C | [check](https://github.com/lucide-icons/lucide/blob/f12b0de177fbc2a6795e99be065887e72b237123/icons/check.svg) | `5abe1527434e7b251bde0661f99af96178976d8c` | colebemis | Checkbox |

E801 is deliberately a neutral book glyph, not a recreation of the Iced logo. It changes appearance/branding, not the codepoint ABI. Preserve attribution to Iced code separately; if an upstream UI uses the logo, review its label and behavior rather than representing the new glyph as the Iced trademark.

## Proposed implementation: isolated Spec Kit experiment

- Record the exact SVG bytes, Git blob IDs, metadata and license texts in a provenance manifest. Preserve all applicable copyrights and permission notices. No network retrieval or execution at ordinary runtime/build. Review the generator and its dependencies before importing them.
- Use deterministic audited conversion (prefer Rust or an offline, pinned build tool) of these seven source vector paths to filled TrueType outlines, expanding strokes/caps/joins. Generate a distinct family such as ABT-UI-Icons. Document source-to-font transformation, own build provenance, derived font notices and deterministic byte hash. Validate SFNT table bounds/checksums, cmap, metrics, maxp, contour limits, all seven mappings, non-overlapping output, and malformed-input rejection. No original Iced glyph outline or binary reuse. Do not label the derivative with an unsupported OFL declaration.
- Candidate path-vendor iced_graphics 0.14.0 from the exact locked registry archive (SHA-256 234ca1c2cec4155055f68fa5fad1b5242c496ac8238d80a259bca382fb44a102), with minimal font resource/load change; update renderer family references in both iced_tiny_skia and iced_wgpu if distinct family cannot be resolved with a reviewed fontdb alias. Keep all seven codepoints and semantics. Prefer upstream patch if available. Do not patch registry cache in-place in permanent builds.
- Generate candidate Cargo.lock using actual Cargo on both OS; require exact dependency delta, unchanged resolved versions/checksums of unaffected packages, new vendor provenance and narrow manifest-guard migration. Current T092 guard binds exact manifests/lock, so a deliberate reviewed graph change is needed; do not simply remove checks or expand exceptions. Preserve strict audit, default/full-workspace/all-features deny, Gitleaks, existing CPU/GPU compiler separation and prior vendor integrity.
- Prove byte-identical new font on both OS and verify its exact bytes in actual desktop executable (CPU and opt-in GPU profile); require original Iced Icons 5700-byte payload absent from both. Verify Fira remains unchanged, new font notice is packaged and installer payload matches; old font binary cannot remain in a vendored source bundle. Run synthetic rendering and actual checkbox, dropdown, autoscroll directional glyph tests (including E801), 100/150/200% scaling, light/dark, real IME/picker and GPU UAT. No merge before these results.
- Start isolated branch only after review of selected approach. Current step is feasibility/provenance assessment, not a code, lockfile, policy or license change.

## Scope and remaining gates

Verified 39cd941 12/12 CI and all four package formats, actual Fira/Iced font bytes on both OS. Fira notice present; original Iced glyph licensing remains unresolved. Full native/registry attribution and linked component notice review remain open, as do actual operator target UAT and independent human review. No release or master merge.
