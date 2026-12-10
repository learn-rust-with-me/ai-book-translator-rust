# Deployment & Performance verification (v0.9.5)

Independent checks executed in packaging environment; not Rust compilation or full application performance.

- SQLite: v0.9.0 scheduler -> v0.9.5 schema migration, legacy rows, duplicate/out-of-order usage UPSERT, rollback: PASS
- SQLite: read-only VACUUM INTO with committed WAL + quick_check: PASS
- Independent SQLite workload: 500 synthetic pages, 2000 blocks; insert 5.7 ms; 2000 commits 654.2 ms; 50 reads 47.5 ms; 4112384 bytes; integrity PASS
- Independent SQLite workload: 1000 synthetic pages, 4000 blocks; insert 31.1 ms; 4000 commits 1221.0 ms; 50 reads 91.4 ms; 8224768 bytes; integrity PASS
- JSON/TOML/YAML parse and workspace member versions: PASS
- Linux build script syntax (bash -n): PASS
- Systemd directive verification with /bin/true placeholder (not deployed): exit=0; no diagnostics
- 14 protected source/token files byte-identical to v0.9.0: PASS

Not run: Cargo check/build/test/clippy/audit/deny, PowerShell/Inno Setup, actual Linux service, real PDFium/Tesseract integration through Rust, GUI, provider billing, Windows memory hard limits. No Rust toolchain; downloading toolchain failed DNS.
