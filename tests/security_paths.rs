use std::fs;
#[test]
fn rejects_traversal_and_reserved_names() {
    for key in [
        "../secret",
        "a/b",
        "a\\b",
        "C:secret",
        "CON.txt",
        ".",
        "..",
        "book.",
        "book ",
        "book:stream",
    ] {
        assert!(!security_core::safe_book_key(key));
    }
}
#[cfg(unix)]
#[test]
fn rejects_symlink_directory_and_file() {
    use std::os::unix::fs::symlink;
    let root = tempfile::tempdir().unwrap();
    let external = tempfile::tempdir().unwrap();
    fs::write(external.path().join("config.json"), "{}").unwrap();
    symlink(external.path(), root.path().join("escape")).unwrap();
    assert!(security_core::direct_book(root.path(), "escape").is_err());
    let book = root.path().join("book");
    fs::create_dir(&book).unwrap();
    symlink(
        external.path().join("config.json"),
        book.join("config.json"),
    )
    .unwrap();
    assert!(security_core::direct_book(root.path(), "book").is_err());
}
#[test]
fn bad_pdf_signature() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("fake.pdf");
    fs::write(&p, "not pdf").unwrap();
    assert!(security_core::check_pdf(&p).is_err());
}
#[test]
fn size_bound() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("big.txt");
    fs::write(&p, vec![0; 10]).unwrap();
    assert!(security_core::bounded_read(&p, 9).is_err());
    assert_eq!(security_core::bounded_read(&p, 10).unwrap().len(), 10);
}
