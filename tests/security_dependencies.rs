//! Regression guard for the bundled SQLite security upgrade.

#[test]
fn sqlite_runtime_is_at_least_3_54_0() {
    let version = rusqlite::version_number();
    assert!(
        version >= 3_054_000,
        "SQLite runtime {} is below the patched baseline 3.54.0",
        rusqlite::version()
    );
}
