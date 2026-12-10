# Third-party notice — Mozilla CA root data

This directory accompanies AI Book Translator development artifacts; it is not a license for the first-party application and is not a complete third-party notice inventory.

- Package: `webpki-roots 1.0.12`, from crates.io, transitive through reqwest 0.12.28 and hyper-rustls 0.27.10.
- Registry SHA-256: `7265c9301c16a8711c992c2d8da90ee77ef54b1ed51482d6dfeb00dc756b1297`.
- Upstream: https://github.com/rustls/webpki-roots/tree/b5d2438fce188490ae60193c187a3b0b02f61d54
- Upstream license expression: CDLA-Permissive-2.0.
- Exact upstream license text: [CDLA-Permissive-2.0.txt](webpki-roots-1.0.12/CDLA-Permissive-2.0.txt), Git blob `8e84169cf7b2fa0fa8b098acb63a758fa2dc460a`.
- Underlying data: CCADB, https://www.ccadb.org/rootstores/usage#ccadb-data-usage-terms.
- Canonical agreement: https://cdla.dev/permissive-2.0/.

Section 2.1 requires the agreement text to accompany shared Data, including modified Data. The bundle retains this text conservatively with the compiled application that uses the root data. This does not change TLS validation, trust roots, dependencies, or the license of any first-party or other third-party code. No complete release compliance, public distribution permission, or owner approval of a policy exception is asserted. Review all dependency and native library notices before external distribution.

## Path-vendored notices in development packages
The packagers additionally copy the original license files for the six committed path-vendored packages into `third-party-notices/vendor/`, preserving their paths and bytes, including both original inlined ttf-parser agreements. These are development bundles; this is still not a complete registry/native dependency notice inventory or a grant of first-party distribution rights. The CDLA agreement must match the reviewed 2371-byte SHA-256 before packaging. No native binaries are automatically fetched or bundled by CI.

The Fira Sans 4.203 notice folder preserves the font's actual copyright and upstream OFL 1.1 text; the Iced Icons glyph attribution remains a separate unresolved review item. The packaged executable check must prove the locked crate contains the reviewed font bytes. These notices do not grant distribution rights to the first-party application or certify a complete dependency inventory.

## ABT UI Icons — reviewed T007 integration candidate

The six verbatim notices and pinned artwork attribution are in `abt-ui-icons/` and included in actual development ZIP/TAR.GZ packages and Windows installer. The original Iced icon font is replaced with the deterministic Lucide/Feather-derived font, retaining Fira Sans. The three path vendors (`iced_graphics`, `iced_tiny_skia`, `iced_wgpu`) retain their Iced MIT notice. Tiny-Skia source-content equivalence was accepted for isolated staging; the archive-declared publisher revision remains unresolved. This is not a complete distribution notice review or release approval; T008 remains required.
