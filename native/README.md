# PDFium native library (optional)

Download a trusted binary compatible with pdfium-render 0.8.35 (PDFium API build 7350): https://github.com/bblanchon/pdfium-binaries/releases/tag/chromium%2F7350

Windows x64: extract `pdfium-win-x64.tgz` and copy `bin/pdfium.dll` here as `pdfium.dll`. Linux x64: copy `lib/libpdfium.so` from the matching archive here. Use the correct CPU architecture. Alternatively set `BOOK_PDFIUM_LIBRARY` to the absolute path to the trusted DLL/shared library. Restart the GUI, or install the binary in `native/` and click Retry covers. The ZIP intentionally contains no native executable or DLL. The rest of the GUI works without PDFium; covers show a placeholder and an actionable error. Render only PDFs you trust; use maintained, compatible PDFium builds.

v0.7.0: native rendering and extraction are launched in separate PDF worker processes. `native/` or absolute `BOOK_PDFIUM_LIBRARY` is required; system library search is disabled. Pin and verify the exact DLL/shared-library checksum from its trusted publisher. Do not copy arbitrary DLLs into the project. Process isolation is not an OS sandbox.
