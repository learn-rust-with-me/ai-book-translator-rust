# Rust safety

See SEC-008/009/010/011/014 in SECURITY-RULES.md. Keep `unsafe` outside first-party crates; audit native FFI and third-party code separately. Avoid unchecked indices, unbounded recursion, and panics on externally supplied inputs. Use Result, bounded allocation, transactions and test concurrency. No disabling checks for convenience. Follow ANSSI Rust Guide and apply Trail of Bits rust-review to changes. Current execution status: pending Cargo/Clippy/FFI testing.
