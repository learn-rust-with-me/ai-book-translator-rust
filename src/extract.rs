//! Page-by-page PDF extraction with optional local OCR. Never silently drop a failed page.
use crate::{
    document::{self, Block},
    ocr::OcrConfig,
};
use anyhow::{anyhow, bail, Context, Result};
use pdfium_render::prelude::*;
use serde_json::{json, Value};
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
pub(crate) struct ExtractedBook {
    pub blocks: Vec<Block>,
    pub pages: Vec<Value>,
    pub fallback_pages: Vec<u32>,
    pub ocr_pages: Vec<u32>,
    pub blank_pages: Vec<u32>,
    pub review_pages: Vec<u32>,
}
fn usable(text: String) -> Result<String> {
    if text.trim().is_empty() {
        bail!("no readable text layer");
    }
    if text.contains('\u{fffd}') || text.contains('\0') {
        bail!("invalid Unicode in extracted text");
    }
    Ok(text.replace("\r\n", "\n").replace('\r', "\n"))
}
fn resolve_pdfium_path() -> Result<PathBuf> {
    if let Some(path) = std::env::var_os("BOOK_PDFIUM_LIBRARY") {
        let path = PathBuf::from(path);
        if !path.is_absolute() || !path.is_file() {
            bail!("BOOK_PDFIUM_LIBRARY must point to an existing absolute DLL/shared library path: {}", path.display());
        }
        return Ok(path);
    }
    let mut dirs = Vec::new();
    if let Some(root) = std::env::var_os("BOOK_TRANSLATOR_ROOT") {
        dirs.push(PathBuf::from(root).join("native"));
    }
    if let Ok(cwd) = std::env::current_dir() {
        dirs.push(cwd.join("native"));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            dirs.push(parent.to_owned());
            dirs.push(parent.join("native"));
        }
    }
    for dir in dirs {
        let path = Pdfium::pdfium_platform_library_name_at_path(&dir);
        if path.is_file() {
            return Ok(path);
        }
    }
    bail!("PDFium unavailable. Install matching PDFium in native/ or set BOOK_PDFIUM_LIBRARY to an absolute trusted library. System DLL search disabled.")
}

/// PDFium 0.9 uses process-global bindings. Keep one initialized handle alive
/// for the lifetime of the process; serialize initialization and never switch
/// libraries or silently fall back to a system DLL after configuration changes.
static PDFIUM_RUNTIME: std::sync::OnceLock<(PathBuf, Pdfium)> = std::sync::OnceLock::new();
static PDFIUM_INIT: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn bind_pdfium_at(path: &Path) -> Result<&'static Pdfium> {
    if !path.is_file() {
        bail!(
            "PDFium library path is not an existing file: {}",
            path.display()
        );
    }
    let path = path
        .canonicalize()
        .with_context(|| format!("Cannot resolve PDFium library {}", path.display()))?;
    let _guard = PDFIUM_INIT
        .lock()
        .map_err(|_| anyhow!("PDFium initialization lock poisoned"))?;
    if let Some((loaded, pdfium)) = PDFIUM_RUNTIME.get() {
        if loaded != &path {
            bail!("PDFium library already initialized from a different path; restart the process");
        }
        return Ok(pdfium);
    }
    let bindings = Pdfium::bind_to_library(&path)
        .map_err(|e| anyhow!("Cannot load PDFium {}: {e:?}", path.display()))?;
    let pdfium = Pdfium::new(bindings);
    PDFIUM_RUNTIME
        .set((path, pdfium))
        .map_err(|_| anyhow!("PDFium runtime unexpectedly initialized"))?;
    let (_, pdfium) = PDFIUM_RUNTIME
        .get()
        .context("PDFium runtime initialization failed")?;
    Ok(pdfium)
}

pub(crate) fn bind_pdfium() -> Result<&'static Pdfium> {
    let path = resolve_pdfium_path()?;
    bind_pdfium_at(&path)
}

pub(crate) fn extract(source: &Path) -> Result<ExtractedBook> {
    let start = Instant::now();
    security_core::check_pdf(source)?;
    let doc = lopdf::Document::load(source)
        .with_context(|| format!("Cannot open source PDF: {}", source.display()))?;
    crate::pdf::reject_active_content(&doc)?;
    let page_map = doc.get_pages();
    if page_map.is_empty() || page_map.len() > security_core::MAX_PAGES {
        bail!("PDF page limit exceeded or empty PDF");
    }
    let ocr = OcrConfig::from_env()?;
    let mut out = ExtractedBook {
        blocks: vec![],
        pages: vec![],
        fallback_pages: vec![],
        ocr_pages: vec![],
        blank_pages: vec![],
        review_pages: vec![],
    };
    let mut primary_pages = Vec::new();
    let mut primary_bytes = 0usize;
    for (number, id) in &page_map {
        let dict = doc.get_object(*id)?.as_dict()?;
        let blank = dict.get(b"Contents").is_err() && dict.get(b"Annots").is_err();
        let text = if blank {
            Ok(String::new())
        } else {
            doc.extract_text(&[*number])
                .map_err(anyhow::Error::from)
                .and_then(usable)
        };
        if let Ok(t) = &text {
            primary_bytes = primary_bytes.saturating_add(t.len());
            if primary_bytes > security_core::MAX_TEXT {
                bail!("Extracted text exceeds limit");
            }
        }
        primary_pages.push((*number, blank, text));
    }
    let pdfium =
        if let Some((number, _, Err(reason))) = primary_pages.iter().find(|(_, _, t)| t.is_err()) {
            Some(bind_pdfium().with_context(|| {
                format!("Extract page {number}: {reason:#}; PDFium fallback unavailable")
            })?)
        } else {
            None
        };
    let pdf = pdfium
        .as_ref()
        .map(|p| {
            p.load_pdf_from_file(source, None)
                .map_err(|e| anyhow!("PDFium open: {e:?}"))
        })
        .transpose()?;
    if let Some(p) = &pdf {
        let page_count = usize::try_from(p.pages().len()).context("Invalid PDFium page count")?;
        if page_count != page_map.len() {
            bail!("PDFium page count mismatch");
        }
    }
    let mut bytes = 0usize;
    let mut index_bytes = 0usize;
    for (number, empty, primary_result) in primary_pages {
        let first = out.blocks.len();
        let mut geometry = Value::Null;
        let mut low_confidence = false;
        // Only structurally empty pages are automatically marked blank. A visible
        // image-only or ambiguous empty page must be inspected / OCR'd, never skipped.
        let (text, method) = if empty {
            out.blank_pages.push(number);
            (String::new(), "structural_blank")
        } else {
            match primary_result {
                Ok(t) => (t, "lopdf"),
                Err(primary) => {
                    let pdf_pages = pdf.as_ref().context("PDFium unavailable")?.pages();
                    let page = pdf_pages
                        .get((number - 1).try_into()?)
                        .map_err(|e| anyhow!("PDFium page {number}: {e:?}"))?;
                    match page
                        .text()
                        .map_err(|e| anyhow!("PDFium text: {e:?}"))
                        .and_then(|t| usable(t.all()))
                    {
                        Ok(t) => {
                            out.fallback_pages.push(number);
                            (t, "pdfium")
                        }
                        Err(secondary) => {
                            let cfg=ocr.as_ref().with_context(||format!("Extract page {number}: lopdf failed ({primary:#}); PDFium failed ({secondary:#}). Configure local OCR; no page skipped."))?;
                            // Leave a margin for the outer import timeout so the OCR child
                            // is normally reaped before the worker's wall-clock deadline.
                            if start.elapsed() > Duration::from_secs(3300) {
                                bail!("OCR import time budget exhausted at page {number}; split the source into smaller volumes");
                            }
                            let p = cfg
                                .recognize(&page)
                                .with_context(|| format!("OCR page {number}; no page skipped"))?;
                            geometry = p.geometry;
                            low_confidence = p.low_confidence;
                            out.ocr_pages.push(number);
                            (usable(p.text)?, "ocr")
                        }
                    }
                }
            }
        };
        bytes = bytes.saturating_add(text.len());
        if bytes > security_core::MAX_TEXT {
            bail!("Extracted text exceeds limit");
        }
        document::segment(number - 1, &text, method != "ocr", &mut out.blocks)?;
        if method != "structural_blank" && out.blocks.len() == first {
            bail!("No blocks extracted from page {number}");
        }
        let review = method == "ocr" || out.blocks[first..].iter().any(|b| b.review);
        if review {
            out.review_pages.push(number);
        }
        let meta = json!({"page":number,"method":method,"block_start":first,"block_count":out.blocks.len()-first,"review_recommended":review,"low_ocr_confidence":low_confidence,"ocr_geometry":geometry});
        index_bytes = index_bytes.saturating_add(serde_json::to_vec(&meta)?.len());
        if index_bytes as u64 > document::MAX_INDEX_BYTES {
            bail!("Document index exceeds limit");
        }
        out.pages.push(meta);
    }
    if out.blocks.is_empty() {
        bail!("No extractable text");
    }
    Ok(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_unicode_rejected() {
        for s in ["", " ", "bad\u{fffd}", "bad\0"] {
            assert!(usable(s.into()).is_err());
        }
        assert_eq!(usable("a\r\nb".into()).unwrap(), "a\nb");
    }
    #[test]
    fn missing_pdfium_path_is_rejected_without_initialization() {
        let temp = tempfile::tempdir().unwrap();
        assert!(bind_pdfium_at(&temp.path().join("missing-native-library")).is_err());
    }

    #[test]
    #[ignore = "requires trusted PDFium and a local scanned PDF"]
    fn pdfium_binding_lifecycle() {
        let temp = tempfile::tempdir().unwrap();
        let missing = temp.path().join("missing-native-library");
        assert!(bind_pdfium_at(&missing).is_err());

        // Concurrent callers must receive the same initialized handle; never
        // race a second call to Pdfium::new. No concurrent document mutations.
        let handles = std::thread::scope(|scope| {
            let threads: Vec<_> = (0..4)
                .map(|_| scope.spawn(|| bind_pdfium().unwrap()))
                .collect();
            threads
                .into_iter()
                .map(|t| t.join().unwrap())
                .collect::<Vec<_>>()
        });
        let pdfium = handles[0];
        assert!(handles.iter().all(|p| std::ptr::eq(*p, pdfium)));
        let source = PathBuf::from(std::env::var_os("BOOK_TEST_SCAN").expect("Set BOOK_TEST_SCAN"));
        for _ in 0..3 {
            let current = bind_pdfium().unwrap();
            assert!(std::ptr::eq(current, pdfium));
            let doc = current.load_pdf_from_file(&source, None).unwrap();
            assert_eq!(doc.pages().len(), 2);
        }

        // A different existing path must be rejected before the native loader
        // sees it, even though the runtime is already available.
        let other = temp.path().join("different-native-library");
        std::fs::write(&other, b"not a native library").unwrap();
        let error = match bind_pdfium_at(&other) {
            Ok(_) => panic!("switch must fail"),
            Err(error) => error,
        };
        assert!(error.to_string().contains("different path"));
        assert!(bind_pdfium_at(&missing).is_err());
        assert!(std::ptr::eq(bind_pdfium().unwrap(), pdfium));
        println!(
            "ABT-PDFIUM-LIFECYCLE-PASS: concurrent init, repeated reads and rejected path changes"
        );
    }

    #[test]
    #[ignore = "requires native PDFium and a local CMap regression fixture"]
    fn cmap_pdfium_integration() {
        let p = PathBuf::from(std::env::var_os("BOOK_TEST_PDF").expect("Set BOOK_TEST_PDF"));
        let out = extract(&p).unwrap();
        assert!(!out.fallback_pages.is_empty());
    }
    #[test]
    #[ignore = "requires native PDFium, Tesseract and a local scanned PDF"]
    fn scanned_pdf_integration() {
        let p = PathBuf::from(std::env::var_os("BOOK_TEST_SCAN").expect("Set BOOK_TEST_SCAN"));
        let out = extract(&p).unwrap();
        assert!(!out.ocr_pages.is_empty());
        assert!(out.pages.iter().any(|p| p["method"] == "ocr"));
    }
}
