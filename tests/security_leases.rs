use ai_book_translator::{Book, MCP_TTL};
use rusqlite::Connection;
use std::sync::{Arc, Barrier};
fn fixture() -> (tempfile::TempDir, Book) {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("config.json"),
        r#"{"book_id":"test","glossary":""}"#,
    )
    .unwrap();
    let db = Connection::open(dir.path().join("state.sqlite")).unwrap();
    db.execute_batch("CREATE TABLE blocks(id INTEGER PRIMARY KEY,page INTEGER,kind TEXT,source TEXT,translation TEXT); INSERT INTO blocks VALUES(0,0,'text','Hello',NULL),(1,0,'text','World',NULL);").unwrap();
    drop(db);
    let book = Book::open(dir.path()).unwrap();
    (dir, book)
}
#[test]
fn simultaneous_workers_get_different_chunks() {
    let (_dir, book) = fixture();
    let barrier = Arc::new(Barrier::new(2));
    let workers: Vec<_> = (0..2)
        .map(|_| {
            let b = book.clone();
            let gate = barrier.clone();
            std::thread::spawn(move || {
                gate.wait();
                b.reserve(1, MCP_TTL).unwrap()["chunks"][0]["id"]
                    .as_i64()
                    .unwrap()
            })
        })
        .collect();
    let ids: Vec<_> = workers.into_iter().map(|t| t.join().unwrap()).collect();
    assert_ne!(ids[0], ids[1]);
    assert_eq!(
        book.reserve(1, MCP_TTL).unwrap()["chunks"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
}
#[test]
fn lease_validation_and_idempotency() {
    let (_dir, b) = fixture();
    let chunk = b.reserve(1, MCP_TTL).unwrap()["chunks"][0].clone();
    let id = chunk["id"].as_i64().unwrap();
    let token = chunk["lease_token"].as_str().unwrap();
    assert!(b.save_leased("other", id, token, "Xin chao").is_err());
    assert!(b.save_leased("test", id, "wrong", "Xin chao").is_err());
    assert!(b.save("test", id, "Xin chao").is_err());
    assert!(b.save_leased("test", id, token, "Xin chao").is_ok());
    assert_eq!(
        b.save_leased("test", id, token, "Xin chao").unwrap()["duplicate"],
        true
    );
    assert!(b.save_leased("test", id, token, "Khac").is_err());
    assert!(b.build().is_err());
}
#[test]
fn expired_token_cannot_save_or_release_new_lease() {
    let (dir, b) = fixture();
    let c = b.reserve(1, MCP_TTL).unwrap()["chunks"][0].clone();
    let token = c["lease_token"].as_str().unwrap();
    let db = Connection::open(dir.path().join("state.sqlite")).unwrap();
    db.execute("UPDATE block_leases SET expires=0", []).unwrap();
    assert!(b.save_leased("test", 0, token, "Xin chao").is_err());
    let next = b.reserve(1, MCP_TTL).unwrap();
    let new_token = next["chunks"][0]["lease_token"].as_str().unwrap();
    assert_ne!(token, new_token);
    assert_eq!(b.release("test", 0, token).unwrap()["released"], false);
    assert!(b.save_leased("test", 0, new_token, "Xin chao").is_ok());
}
#[test]
fn reset_preserves_completed_data() {
    let (_dir, b) = fixture();
    let chunks = b.reserve(2, MCP_TTL).unwrap();
    let token = chunks["chunks"][0]["lease_token"].as_str().unwrap();
    b.save_leased("test", 0, token, "Xin chao").unwrap();
    b.reset_leases().unwrap();
    assert_eq!(b.progress().unwrap()["completed"], 1);
    assert_eq!(b.reserve(1, MCP_TTL).unwrap()["chunks"][0]["id"], 1);
}
