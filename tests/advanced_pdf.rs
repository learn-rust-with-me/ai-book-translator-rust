//! Local-only end-to-end regression against a synthetic two-page PDF.
//! Requires the optional PDFium native binary, Tesseract and a Vietnamese TTF.
//! No AI provider, network, API key or private PDF is used.
use ai_book_translator::Book;
use std::path::{Path, PathBuf};
fn font() -> PathBuf {
    PathBuf::from(
        std::env::var_os("BOOK_TEST_FONT").expect("Set BOOK_TEST_FONT to a Vietnamese TTF"),
    )
}
fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mixed-document.pdf")
}
fn save_mock(book: &Book) {
    loop {
        let pending = book.next(8).unwrap();
        let chunks = pending["chunks"].as_array().unwrap();
        if chunks.is_empty() {
            break;
        }
        let id = pending["book_id"].as_str().unwrap();
        for c in chunks {
            let source = c["source"].as_str().unwrap();
            let text = format!("Bản dịch kiểm thử. {}", source);
            book.save(id, c["id"].as_i64().unwrap(), &text).unwrap();
        }
    }
}
#[test]
#[ignore = "requires trusted PDFium, Tesseract eng and BOOK_TEST_FONT"]
fn mixed_pdf_round_trip_and_tamper_rejection() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("book");
    let book = Book::init(&root, &fixture(), &font(), None).unwrap();
    let report = book.pdf_report().unwrap();
    assert_eq!(report["extraction"]["page_count"], 2);
    assert_eq!(report["extraction"]["ocr_pages"], serde_json::json!([2]));
    let index: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("document.json")).unwrap()).unwrap();
    assert_eq!(index["pages"].as_array().unwrap().len(), 2);
    assert!(index["pages"][1]["ocr_geometry"]["lines"].is_array());
    assert!(book.build().is_err());
    save_mock(&book);
    assert_eq!(book.progress().unwrap()["remaining"], 0);
    // A missing source block must not be mistaken for a complete book.
    let db = rusqlite::Connection::open(root.join("state.sqlite")).unwrap();
    let id: i64 = db
        .query_row("SELECT max(id) FROM blocks", [], |r| r.get(0))
        .unwrap();
    db.execute("DELETE FROM blocks WHERE id=?", [id]).unwrap();
    assert!(book.build().is_err());
    // Independent intact checkpoint, including original page IDs/content and outlines.
    let root2 = temp.path().join("intact");
    let book2 = Book::init(&root2, &fixture(), &font(), None).unwrap();
    save_mock(&book2);
    book2.build().unwrap();
    let original = lopdf::Document::load(fixture()).unwrap();
    let result = lopdf::Document::load(root2.join("book_vi.pdf")).unwrap();
    let out_pages = result.get_pages();
    assert!(out_pages.len() >= 4);
    for id in original.get_pages().values() {
        assert!(out_pages.values().any(|out| out == id));
        let original_content = original.get_page_content(*id);
        assert!(
            !original_content.is_empty(),
            "fixture page must have content"
        );
        assert_eq!(original_content, result.get_page_content(*id));
    }
    let cat = result.trailer.get(b"Root").unwrap().as_reference().unwrap();
    assert!(result
        .get_object(cat)
        .unwrap()
        .as_dict()
        .unwrap()
        .get(b"Outlines")
        .is_ok());
}
