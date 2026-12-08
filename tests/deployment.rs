//! Offline synthetic checkpoints: no API key, PDFium or actual PDF parser required.
use ai_book_translator::{backup, deployment, Book};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};
fn fixture(path: &Path) {
    fs::create_dir(path).unwrap();
    let source = b"%PDF-1.4\nsynthetic backup test (signature only)";
    fs::write(path.join("source.pdf"), source).unwrap();
    fs::write(path.join("font.ttf"), b"synthetic font").unwrap();
    fs::write(
        path.join("config.json"),
        serde_json::json!({"book_id":format!("{:x}",Sha256::digest(source)),"glossary":""})
            .to_string(),
    )
    .unwrap();
    let db = rusqlite::Connection::open(path.join("state.sqlite")).unwrap();
    db.execute_batch("CREATE TABLE blocks(id INTEGER PRIMARY KEY,page INTEGER,kind TEXT,source TEXT,translation TEXT);INSERT INTO blocks VALUES(0,0,'text','hello','xin chao'),(1,0,'text','world',NULL);").unwrap();
    fs::write(path.join("unrelated-secret.txt"), b"must not copy").unwrap();
}
#[test]
fn backup_restore_roundtrip_and_no_overwrite() {
    let t = tempfile::tempdir().unwrap();
    let a = t.path().join("a");
    fixture(&a);
    let b = t.path().join("backup");
    let c = t.path().join("restored");
    assert!(backup::create(&a, &b, false).is_err());
    assert!(!b.exists());
    backup::create(&a, &b, true).unwrap();
    assert!(!b.join("unrelated-secret.txt").exists());
    assert!(backup::create(&a, &b, true).is_err());
    backup::restore(&b, &c, true).unwrap();
    assert_eq!(
        Book::open(&a).unwrap().progress().unwrap(),
        Book::open(&c).unwrap().progress().unwrap()
    );
    assert!(backup::restore(&b, &c, true).is_err());
}
#[test]
fn tampering_does_not_publish() {
    let t = tempfile::tempdir().unwrap();
    let a = t.path().join("a");
    fixture(&a);
    let b = t.path().join("backup");
    let c = t.path().join("restored");
    backup::create(&a, &b, true).unwrap();
    fs::write(b.join("font.ttf"), b"tampered").unwrap();
    assert!(backup::restore(&b, &c, true).is_err());
    assert!(!c.exists());
}
#[test]
fn rejects_manifest_traversal() {
    let t = tempfile::tempdir().unwrap();
    let a = t.path().join("a");
    fixture(&a);
    let b = t.path().join("backup");
    let c = t.path().join("restored");
    backup::create(&a, &b, true).unwrap();
    let mf = b.join("backup-manifest.json");
    let mut v: serde_json::Value = serde_json::from_slice(&fs::read(&mf).unwrap()).unwrap();
    v["files"][0]["name"] = serde_json::json!("../outside");
    fs::write(mf, serde_json::to_vec(&v).unwrap()).unwrap();
    assert!(backup::restore(&b, &c, true).is_err());
    assert!(!c.exists());
}
#[test]
fn synthetic_benchmark_small() {
    let v = deployment::benchmark_checkpoint(4, 2).unwrap();
    assert_eq!(v["blocks"], 8);
    assert_eq!(v["integrity"], "ok");
    assert!(deployment::benchmark_checkpoint(5001, 1).is_err());
}
