# Native validation (RC Phase 7)

Experimental Linux CI, no release approval. Uses the existing two-page synthetic mixed PDF, Tesseract English OCR and distro DejaVu Sans font. It installs no model and uses no API key, private book or customer data.

The documented PDFium 7350 library is used solely as a compatibility test against pdfium-render 0.8.36. The read-only runner checks the exact publisher release tag, asset name, size and GitHub API SHA-256 before extracting only the expected regular ELF library. If publisher digest is absent, stop. Record the asset ID/digest in logs for subsequent immutable pin review. This initial check relies on the publisher's live metadata, not a previously pinned independent digest. It does not certify that this older native library is secure for production or arbitrary PDFs.

Tests: run mixed_pdf_round_trip_and_tamper_rejection and scanned_pdf_integration explicitly, including OCR geometry, preservation of original PDF page content and outline, missing-block rejection. Exercise CLI import, page preview in isolated worker, PNG dimensions and offline backup/restore equivalence. The CMap test still needs a dedicated synthetic fixture; no claim of complete ignored-test coverage. Windows native smoke tests, actual GUI/IME, real provider requests and crash testing remain pending. Existing release gates are unchanged.
