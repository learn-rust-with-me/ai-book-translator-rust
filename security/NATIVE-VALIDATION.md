# Native validation (RC Phase 7)

Experimental Linux CI, no release approval. Uses the existing two-page synthetic mixed PDF, Tesseract English OCR and distro DejaVu Sans font. It installs no model and uses no API key, private book or customer data.

The documented PDFium 7350 library is used solely as a compatibility test against pdfium-render 0.8.36. The read-only runner checks the exact publisher release tag, asset name, size and GitHub API SHA-256 before extracting only the expected regular ELF library. If publisher digest is absent, stop. Record the asset ID/digest in logs for subsequent immutable pin review. This initial check relies on the publisher's live metadata, not a previously pinned independent digest. It does not certify that this older native library is secure for production or arbitrary PDFs.

Tests: run mixed_pdf_round_trip_and_tamper_rejection and scanned_pdf_integration explicitly, including OCR geometry, preservation of original PDF page content and outline, missing-block rejection. Exercise CLI import, page preview in isolated worker, PNG dimensions and offline backup/restore equivalence. The CMap test still needs a dedicated synthetic fixture; no claim of complete ignored-test coverage. Windows native smoke tests, actual GUI/IME, real provider requests and crash testing remain pending. Existing release gates are unchanged.

## First native run and follow-up

Run 48099439959 at eeed0ef verified PDFium publisher archive (asset ID 281345410, size 2948065, SHA-256 5a53c802a970d7d1414c0d2fdd8a0900e239b3e7e4eff7a5ddcbd433322606f2), initialized the mixed PDF, asserted OCR page/geometry and rejected premature export. The test then failed at deliberate block deletion because the quality_records foreign key correctly rejected it (SQLite constraint 787). The export of the intact fixture and preview/backup steps were not reached.

Pin the exact observed asset ID, size and digest in the workflow in addition to publisher metadata checks. This is a reproducibility pin for a compatibility fixture, not a security attestation or independent publisher signature. Revise the tamper test to assert the foreign-key rejection, remove only the corresponding QA row and source block inside a transaction on the disposable test database, verify no pending blocks remain, and require export to fail without publishing a PDF. Do not relax foreign-key checks in production or tests. Rerun native validation to confirm the intact export and preview path.

## Actual process termination regression

Add a cross-platform scheduler CLI regression with a loopback-only mock Ollama that records request arrival and deliberately withholds its response. Kill and reap the real scheduler process only after the durable receipt and HTTP charge are observable. Restart through the existing CLI and require the exhausted request budget to remain exhausted, no second provider request, no saved partial translation, only the recorded lease released, unrelated lease retained, and SQLite quick_check successful. The test uses a disposable checkpoint and no paid API or private data. This complements the existing orderly runner-drop recovery test; it does not simulate power loss, OS/filesystem corruption or exactly-once provider billing. Results pending CI.
