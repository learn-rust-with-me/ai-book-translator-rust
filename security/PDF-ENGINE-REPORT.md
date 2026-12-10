# v0.8.0 verification report

Baseline: exact ai-book-translator-v0.7.5-rust.zip. Development candidate, not a verified release.

## Executed

- Created a synthetic two-page fixture, then rendered both pages and inspected them. Page 1 has native text and vector diagram; page 2 is raster-only. No private book included.
- Independent smoke test using the installed Python PDFium wrapper (QA only, not part of the app) confirmed native text on page 1 and no text layer on page 2. Rendered page 2 at 2200 x 3112 pixels and invoked the installed Tesseract CLI with `-l eng --psm 3 tsv` and `OMP_THREAD_LIMIT=1`, a reduced environment and 45s timeout. It returned 28 words, including both expected sentences; word coordinates were within bitmap and confidence values in range. This tests the external OCR components, NOT the Rust integration or pinned PDFium ABI.
- Rust unit tests for segmentation, OCR TSV, index validation and an optional end-to-end fixture test were authored. They have NOT been run.

## Outstanding

No Rust toolchain available in this environment. Cargo build/check/test, Clippy, formatting, security audit, native Windows PDFium/Tesseract integration, real book regression, exported PDF visual comparison and accessibility tests are not verified. No production-ready claim. No full layout reconstruction, accurate native reading order, OCR of text-image mixed pages with a readable text layer, or semantic proof of complete translation. Original source pages remain in output; image contents are not translated by the reflow renderer. No OS-level isolation or hard memory limits.

The new index detects source-block removal or alteration relative to the stored local metadata, not a malicious actor able to rewrite all checkpoint metadata and hashes. No new remote MCP tool, network endpoint or AI secret handling. Existing scheduler/auth/lease implementations retained. Tesseract is an explicitly configured trusted native executable; version and DLL/data files need operator review.
