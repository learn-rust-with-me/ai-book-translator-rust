//! Local-only editor tests: synthetic checkpoints, no API or PDFium required.
use ai_book_translator::{Book, WORKER_TTL};
use serde_json::Value;
use std::path::Path;
fn fixture(path: &Path) -> Book {
    std::fs::create_dir(path).unwrap();
    std::fs::write(
        path.join("config.json"),
        r#"{"book_id":"fixture","glossary":"thread = luồng"}"#,
    )
    .unwrap();
    let db = rusqlite::Connection::open(path.join("state.sqlite")).unwrap();
    db.execute_batch("CREATE TABLE blocks(id INTEGER PRIMARY KEY,page INTEGER,kind TEXT,source TEXT,translation TEXT); INSERT INTO blocks VALUES(0,0,'text','Use `spawn()` for 42 thread items.',NULL),(1,1,'code','fn main() {}','fn main() {}'),(2,1,'text','Use a thread.',NULL);").unwrap();
    Book::open(path).unwrap()
}
fn token(b: &Book, id: i64) -> String {
    b.workspace_block(id).unwrap()["token"]
        .as_str()
        .unwrap()
        .to_owned()
}
fn saved(b: &Book) {
    b.save("fixture", 0, "Dùng `spawn()` cho 42 mục luồng.")
        .unwrap();
}
#[test]
fn local_revision_archives_old_pdf_and_is_optimistic() {
    let tmp = tempfile::tempdir().unwrap();
    let b = fixture(&tmp.path().join("a"));
    saved(&b);
    let old_token = token(&b, 0);
    std::fs::write(b.root().join("book_vi.pdf"), b"old-export").unwrap();
    let r = b
        .revise_translation(
            "fixture",
            0,
            &old_token,
            "Sử dụng `spawn()` cho 42 mục luồng.",
        )
        .unwrap();
    assert_eq!(r["changed"], true);
    assert_eq!(b.progress().unwrap()["pdf_ready"], false);
    let archive = r["archived_pdf"].as_str().unwrap();
    assert_eq!(
        std::fs::read(b.root().join(archive)).unwrap(),
        b"old-export"
    );
    assert!(b
        .revise_translation("fixture", 0, &old_token, "Dùng `spawn()` cho 42 mục luồng.")
        .is_err());
    assert!(b
        .save("fixture", 0, "Dùng `spawn()` cho 42 mục luồng.")
        .is_err());
    let h = b.workspace_history(0, 0).unwrap();
    assert_eq!(
        h["revisions"][0]["previous_text"],
        "Dùng `spawn()` cho 42 mục luồng."
    );
    let t = token(&b, 0);
    b.revise_translation("fixture", 0, &t, "Dùng `spawn()` cho 42 mục luồng.")
        .unwrap();
    assert_ne!(token(&b, 0), old_token);
    assert_eq!(
        b.workspace_history(0, 0).unwrap()["revisions"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
}
#[test]
fn strict_inline_and_active_lease_leave_checkpoint_intact() {
    let tmp = tempfile::tempdir().unwrap();
    let b = fixture(&tmp.path().join("a"));
    saved(&b);
    b.configure_quality(None, None, Some(true), None, None)
        .unwrap();
    let old = token(&b, 0);
    std::fs::write(b.root().join("book_vi.pdf"), b"old").unwrap();
    assert!(b
        .revise_translation("fixture", 0, &old, "Dùng 43 mục luồng.")
        .is_err());
    assert_eq!(b.progress().unwrap()["pdf_ready"], true);
    assert_eq!(token(&b, 0), old);
    let v = b.reserve(1, WORKER_TTL).unwrap();
    let c = &v["chunks"][0];
    assert_eq!(c["id"], 2);
    assert!(b
        .revise_translation("fixture", 0, &old, "Sử dụng `spawn()` cho 42 mục luồng.")
        .is_err());
    b.release("fixture", 2, c["lease_token"].as_str().unwrap())
        .unwrap();
    assert!(b
        .revise_translation("wrong", 0, &old, "Sử dụng `spawn()` cho 42 mục luồng.")
        .is_err());
    assert!(b
        .revise_translation("fixture", 1, &token(&b, 1), "Changed code")
        .is_err());
    assert!(b
        .revise_translation("fixture", 2, "", "Dùng luồng.")
        .is_err());
    assert_eq!(
        b.workspace_history(0, 0).unwrap()["revisions"],
        serde_json::json!([])
    );
}
#[test]
fn qa_filter_and_glossary_conflicts() {
    let tmp = tempfile::tempdir().unwrap();
    let b = fixture(&tmp.path().join("a"));
    saved(&b);
    assert_eq!(b.workspace_blocks("all", 100).unwrap()["offset"], 0);
    assert_eq!(b.workspace_blocks("pending", 0).unwrap()["total"], 1);
    assert_eq!(b.workspace_block(2).unwrap()["token"], Value::Null);
    assert_eq!(b.workspace_block(1).unwrap()["editable"], false);
    assert!(b.workspace_blocks("all; DROP TABLE blocks", 0).is_err());
    let g = b.workspace_glossary().unwrap();
    b.workspace_set_glossary("thread = tiểu trình", "thread = luồng xử lý", &g)
        .unwrap();
    assert!(b.workspace_set_glossary("thread = khác", "", &g).is_err());
    assert!(b.workspace_glossary().unwrap()["effective"]
        .as_str()
        .unwrap()
        .contains("luồng xử lý"));
    b.revise_translation(
        "fixture",
        0,
        &token(&b, 0),
        "Dùng `spawn()` cho 43 mục luồng.",
    )
    .unwrap();
    let rows = b.workspace_blocks("flagged", 0).unwrap();
    assert_eq!(rows["total"], 1);
    let w = b.workspace_block(0).unwrap()["warnings"].clone();
    assert!(w.as_array().unwrap().iter().any(|v| v == "number_review"));
}
#[test]
fn manual_revision_invalidates_memory_origin_and_old_worker_token() {
    let tmp = tempfile::tempdir().unwrap();
    let b = fixture(&tmp.path().join("a"));
    b.configure_quality(Some(true), None, None, None, None)
        .unwrap();
    let db = rusqlite::Connection::open(b.root().join("state.sqlite")).unwrap();
    db.execute(
        "UPDATE blocks SET source=(SELECT source FROM blocks WHERE id=0) WHERE id=2",
        [],
    )
    .unwrap();
    drop(db);
    let v = b.reserve(1, WORKER_TTL).unwrap();
    let c = &v["chunks"][0];
    let lease = c["lease_token"].as_str().unwrap();
    let prepared = b.prepare_translation(0, lease, "local-a").unwrap();
    b.save_intelligent(
        "fixture",
        0,
        lease,
        "Dùng `spawn()` cho 42 mục luồng.",
        &prepared,
    )
    .unwrap();
    b.revise_translation(
        "fixture",
        0,
        &token(&b, 0),
        "Sử dụng `spawn()` cho 42 mục luồng.",
    )
    .unwrap();
    assert!(b
        .save_leased("fixture", 0, lease, "Sử dụng `spawn()` cho 42 mục luồng.")
        .is_err());
    let v = b.reserve(1, WORKER_TTL).unwrap();
    let c = &v["chunks"][0];
    assert_eq!(c["id"], 2);
    assert!(b
        .prepare_translation(2, c["lease_token"].as_str().unwrap(), "local-a")
        .unwrap()
        .memory
        .is_none());
}
