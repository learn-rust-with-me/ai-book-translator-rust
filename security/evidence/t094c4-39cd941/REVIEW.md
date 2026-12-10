# T094C.4 — exact native notice and glyph evidence

2026-12-10. Review-only branch from integration head f943364950826b24d3cd2e4c4017f09abb4ab9f1; tested merge 39cd94148d23d0e5c12d6a8e53168eea683523a9. This is not a distribution approval and does not change the active PR.

## Native notices

Both actual native jobs [Linux 148843992366](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48455966416/job/148843992366) and [Windows 148843992295](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48455966300/job/148843992295) completed SUCCESS and checked out the exact merge. Independently decoded all 34 notice exports (227701 bytes); contiguous unique chunk indices, exact length and SHA-256 matched all 34 prior ef904a3 inventory entries. [notices.json](notices.json) retains original base64 bytes, not normalized text. Non-UTF-8 notice(s): Linux/pdfium-archive/licenses/freetype.txt, Windows/pdfium-archive/licenses/freetype.txt. Byte-level comparison works without recoding.

| PDFium notice | Identical bytes | Identical after CRLF normalization |
|---|---|---|
| LICENSE | no | yes |
| licenses/freetype.txt | yes | yes |
| licenses/icu.txt | no | yes |
| licenses/libopenjpeg.txt | yes | yes |
| licenses/llvm-libc.txt | no | yes |
| licenses/fast_float.txt | no | yes |
| licenses/libjpeg_turbo.md | no | yes |
| licenses/pdfium.txt | yes | yes |
| licenses/agg23.txt | yes | yes |
| licenses/libtiff.txt | yes | yes |
| licenses/libpng.txt | no | yes |
| licenses/zlib.txt | yes | yes |
| licenses/lcms.txt | yes | yes |
| licenses/libjpeg_turbo.ijg | no | yes |
| licenses/abseil.txt | no | yes |

Actual Linux text review identifies binary builder MIT, PDFium BSD-style plus Apache 2.0, FreeType Project License, Unicode License V3 and additional ICU notices, OpenJPEG BSD-2-Clause, LLVM Apache 2.0 with LLVM Exceptions and additional terms, fast_float MIT, IJG/modified BSD/zlib for libjpeg-turbo, AGG 2.3 permissive grant, libtiff notice, PNG Reference Library License v2 and legacy terms, zlib, Little CMS permissive notice, Abseil Apache 2.0. Keep compound notices intact; do not reduce them to one SPDX string. Platform-specific Windows originals preserved and byte/line-ending comparisons recorded. Distro copyright: Tesseract Apache-2.0 and MIT; eng data Apache-2.0; DejaVu bitstream-vera, public domain changes and GPL-2+ for specified package material, not necessarily the font itself. Distro notices reference common license files; complete native linked dependency/version/security review remains open.

Windows installed Tesseract doc/LICENSE matches the exact upstream 5.5.3 LICENSE (blob d645695673349e3947e8e5ae42332d0ac3164cd7, SHA-256 cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30). Only one notice found in Windows installed tree; not enough to establish Leptonica, codecs, traineddata and other linked dependency obligations. PDFium/OCR binaries are excluded from default development packages; do not redistribute optional native payload without separate complete notice/security review.

## Iced Icons glyph provenance

Exact Iced 0.14.0 font blob f6b5a4edf585e8118f8fd28644719be0beacb1a7: E800 down-dir, E801 iced, E802–E805 uniE802–uniE805, F00C ok. Fontello original authors and svg2ttf recorded; no license name record. Upstream [2c8ba65](https://github.com/iced-rs/iced/commit/2c8ba652a7929ac6c2af28ac60a8bd4b8e8e2f10) introduced checkbox icon font; [e29feef](https://github.com/iced-rs/iced/commit/e29feef8ba4f95f286039fcc1ca2e53bfe5019c5) added arrow rendering; [1305d3c](https://github.com/iced-rs/iced/commit/1305d3c00fabdf04af179d16135e4b5b1ff22740) added logo; [99748b8](https://github.com/iced-rs/iced/commit/99748b89dea3dc24db24a73d79d5fa3e410b73a4) added four scroll arrows and exact final font blob. Commit history proves introduction, not underlying artwork rights.

Compared actual Font Awesome v4.7.0 font blob 35acda2fa1196aad98c2adf4378a7611dd713aa3 against Iced: approximate sampled-outline symmetric Hausdorff distance (normalized by largest bounding-box dimension).
| Iced | FA candidate | Distance |
|---|---|---:|
| U+E800 down-dir | U+F0D7 | 0.001748 |
| U+F00C ok | U+F00C | 0.003060 |
| U+E802 scroll up | U+F0D8 | 0.240799 |
| U+E803 scroll down | U+F0D7 | 0.230881 |
| U+E804 scroll left | U+F0D9 | 0.230943 |
| U+E805 scroll right | U+F0DA | 0.241206 |

E800/F0D7 and F00C/F00C are strong geometric candidates (0.175%/0.306%); four FA caret candidates do not match scroll arrows (23–24%). Exact [Font Awesome v4.7.0 configuration](https://github.com/FortAwesome/Font-Awesome/blob/v4.7.0/_config.yml) specifies SIL OFL 1.1 for fonts, MIT for code and CC BY 3.0 for docs. Do not assign FA license to all Iced glyphs. Need original Fontello export/config or separate original glyph/source license evidence; logo/scroll arrow rights remain unresolved. No font binary or external code imported. Fira notice in integration head still requires actual package evidence.

## Remaining gates

Full current PR CI, actual packaged embedded font verification, complete linked component and registry/native notice review, independent human review, actual target desktop IME/picker/accessibility/hardware GPU UAT. No master merge or release. This evidence branch avoids invalidating active PR CI.
