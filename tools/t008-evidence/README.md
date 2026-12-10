# T008A.1a independent evidence collector

Build with trusted Rust and Git, outside the application workspace. No external Rust dependencies. Run against a separate clean checkout of frozen candidate 904fe94:

    cargo run --offline --manifest-path tools/t008-evidence/Cargo.toml -- /path/to/candidate

Redirect stdout to a new local evidence JSON file only after verifying the exit code. The collector reads Git HEAD/tree, tracked status and exact working Cargo.lock Git blob and length. Use a trusted clean clone without local Git overrides; this is not a hostile repository sandbox. No environment dump, hostname, file contents, credentials, native execution or network calls by the collector. OS and architecture are compile target values, not proof of a desktop or physical GPU. All 14 UAT cells are NOT_RUN. Package verification, native SBOM/CVE and human observations are later tasks. No signature or release approval. Root application Cargo.lock and workspace unchanged. The separate dependency-free tool lock is generated locally by Cargo; never substitute it for the application lock.
