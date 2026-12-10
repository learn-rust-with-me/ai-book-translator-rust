use ai_book_translator::Book;
use serde_json::json;
#[test]
fn existing_checkpoint_and_no_overwrite() {
    let root = std::env::temp_dir().join(format!("book-test-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(
        root.join("config.json"),
        r#"{"book_id":"test","glossary":""}"#,
    )
    .unwrap();
    let db = rusqlite::Connection::open(root.join("state.sqlite")).unwrap();
    db.execute_batch("CREATE TABLE blocks(id INTEGER PRIMARY KEY,page INTEGER,kind TEXT,source TEXT,translation TEXT); INSERT INTO blocks VALUES(0,0,'text','Hello',NULL);").unwrap();
    drop(db);
    let book = Book::open(&root).unwrap();
    assert_eq!(book.progress().unwrap()["remaining"], json!(1));
    assert!(book.build().is_err());
    assert!(book.save("wrong", 0, "Xin chào").is_err());
    book.save("test", 0, "Xin chào").unwrap();
    assert!(book.save("test", 0, "Khác").is_err());
    assert_eq!(
        Book::open(&root).unwrap().progress().unwrap()["remaining"],
        json!(0)
    );
    std::fs::remove_dir_all(root).unwrap();
}
