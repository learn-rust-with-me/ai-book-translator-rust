//! Local-only fixtures: no PDF renderer, provider credentials or real documents.
use ai_book_translator::{Book, WORKER_TTL};
use serde_json::Value;
use std::path::Path;
fn checkpoint(path: &Path) -> Book {
    std::fs::create_dir(path).unwrap();
    std::fs::write(
        path.join("config.json"),
        r#"{"book_id":"fixture","glossary":"thread = luồng"}"#,
    )
    .unwrap();
    let db = rusqlite::Connection::open(path.join("state.sqlite")).unwrap();
    db.execute_batch("CREATE TABLE blocks(id INTEGER PRIMARY KEY,page INTEGER,kind TEXT,source TEXT,translation TEXT); INSERT INTO blocks VALUES(0,0,'text','Use a thread.',NULL),(1,0,'text','Use a thread.',NULL),(2,1,'text','Use a thread.',NULL),(3,1,'text','Use `spawn()` for 42 items.',NULL),(4,2,'code','```rust\nlet x=1;\n```','```rust\nlet x=1;\n```');").unwrap();
    Book::open(path).unwrap()
}
fn lease(b: &Book) -> (i64, String) {
    let v = b.reserve(1, WORKER_TTL).unwrap();
    let c = &v["chunks"][0];
    (
        c["id"].as_i64().unwrap(),
        c["lease_token"].as_str().unwrap().to_owned(),
    )
}
#[test]
fn exact_memory_is_opt_in_and_profile_scoped() {
    let t = tempfile::tempdir().unwrap();
    let b = checkpoint(&t.path().join("a"));
    b.configure_quality(Some(true), None, None, None, None)
        .unwrap();
    let (id, token) = lease(&b);
    let p = b.prepare_translation(id, &token, "local-model-a").unwrap();
    assert!(p.memory.is_none());
    assert!(b
        .configure_quality(Some(false), None, None, None, None)
        .is_err());
    b.save_intelligent("fixture", id, &token, "Dùng một luồng.", &p)
        .unwrap();
    let (id, token) = lease(&b);
    let p = b.prepare_translation(id, &token, "local-model-a").unwrap();
    assert_eq!(p.memory.as_deref(), Some("Dùng một luồng."));
    assert!(b
        .save_intelligent("fixture", id, &token, "Khác", &p)
        .is_err());
    b.save_intelligent("fixture", id, &token, p.memory.as_deref().unwrap(), &p)
        .unwrap();
    let (id, token) = lease(&b);
    let p = b
        .prepare_translation(id, &token, "different-model")
        .unwrap();
    assert!(p.memory.is_none());
    b.release("fixture", id, &token).unwrap();
    let report = b.quality_report(100).unwrap();
    assert_eq!(report["memory_hits"], 1);
    assert_eq!(report["qa_recorded"], 2);
    assert_eq!(report["preserved_code"], 1);
    let c = checkpoint(&t.path().join("b"));
    c.configure_quality(Some(true), None, None, None, None)
        .unwrap();
    let (id, token) = lease(&c);
    assert!(c
        .prepare_translation(id, &token, "local-model-a")
        .unwrap()
        .memory
        .is_none());
}
#[test]
fn context_and_glossary_override_and_strict_rejection() {
    let t = tempfile::tempdir().unwrap();
    let b = checkpoint(&t.path().join("a"));
    let g = t.path().join("global.txt");
    let local = t.path().join("book.txt");
    std::fs::write(&g, "Thread = tiểu trình\nprocess = tiến trình").unwrap();
    std::fs::write(&local, "thread = luồng xử lý").unwrap();
    b.configure_quality(Some(true), Some(true), Some(true), Some(&g), Some(&local))
        .unwrap();
    let (id, token) = lease(&b);
    let p = b.prepare_translation(id, &token, "a").unwrap();
    assert_eq!(p.context, Value::Null);
    assert!(p
        .glossary
        .as_str()
        .unwrap()
        .contains("thread = luồng xử lý"));
    assert!(!p.glossary.as_str().unwrap().contains("tiểu trình"));
    b.save_intelligent("fixture", id, &token, "Dùng một luồng xử lý.", &p)
        .unwrap();
    let (id, token) = lease(&b);
    let p = b.prepare_translation(id, &token, "a").unwrap();
    assert_eq!(p.context["previous_source_tail"], "Use a thread.");
    assert!(p.memory.is_none());
    b.save_intelligent("fixture", id, &token, "Dùng một luồng xử lý.", &p)
        .unwrap();
    let (id, token) = lease(&b);
    b.save_leased("fixture", id, &token, "Dùng một luồng xử lý.")
        .unwrap();
    let (id, token) = lease(&b);
    assert!(b
        .save_leased("fixture", id, &token, "Dùng 43 mục.")
        .is_err());
    assert_eq!(b.progress().unwrap()["remaining"], 1);
    assert_eq!(b.quality_report(100).unwrap()["qa_recorded"], 3);
    b.save_leased("fixture", id, &token, "Dùng `spawn()` cho 43 mục.")
        .unwrap();
    let r = b.quality_report(100).unwrap();
    assert_eq!(r["flagged"], 1);
    assert_eq!(r["warnings"][0]["warnings"][0], "number_review");
}
#[test]
fn legacy_saved_is_not_implicitly_trusted() {
    let t = tempfile::tempdir().unwrap();
    let b = checkpoint(&t.path().join("a"));
    let db = rusqlite::Connection::open(b.root().join("state.sqlite")).unwrap();
    db.execute(
        "UPDATE blocks SET translation='Dùng một luồng.' WHERE id=0",
        [],
    )
    .unwrap();
    drop(db);
    b.configure_quality(Some(true), None, None, None, None)
        .unwrap();
    let (id, token) = lease(&b);
    assert!(b
        .prepare_translation(id, &token, "a")
        .unwrap()
        .memory
        .is_none());
    assert_eq!(b.quality_report(100).unwrap()["legacy_unreviewed"], 1);
    assert_eq!(
        b.inspect_quality(0).unwrap()["warnings"],
        serde_json::json!([])
    );
    assert_eq!(b.quality_report(100).unwrap()["legacy_unreviewed"], 1);
}
