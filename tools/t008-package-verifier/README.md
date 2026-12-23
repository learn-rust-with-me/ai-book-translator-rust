# T008A.2a — Independent Package Verifier (development, pending CI)

Rust-only read-only verifier for frozen candidate 904fe94. No extraction, execution, installation, network calls or provider calls. Not a general archive parser or release certification.

## Trust boundary

Use a trusted independently acquired digest of the complete package plus independent SHA-256 digests of the actual expected built binaries. Do not derive both expected and observed values from the untrusted archive. A digest identifies bytes, not publisher authenticity or build provenance. Use a clean isolated local directory, trusted compiler and no concurrent mutation; this tool is not an OS sandbox and does not eliminate filesystem races or every archive parser discrepancy. Inputs are bounded to 512 MiB compressed, 256 MiB each file, 512 MiB total expanded file content and 128 entries. Compressed archive is held in memory; use a suitably provisioned disposable host. The strict subset rejects unsupported formats rather than attempting to repair them.

28 static source/document/notice pins are compiled from exact frozen Git blobs (SHA-256, Git blob ID, explicit CRLF alternative only for checkout-convertible Windows files). All 6 icon notices, Fira and CDLA, 12 original vendor notices and inventory are required. No optional native PDFium or extra data payload. Allowed ZIP32 methods stored/deflate, no encryption, ZIP64, comments or ambiguous local/central records; only narrowly allowed extra metadata tags. Single gzip member and ordinary GNU/POSIX TAR records; no PAX, GNU long-name/sparse, special files or links. Actual Inno Setup container is not decoded or executed: hash-only checks cannot verify installer contents. Separately check an operator-created installed directory in an isolated environment, using trusted independent hashes of installed executables and uninstaller outputs. Do not run untrusted setup based on this result. All actual UAT and independent package evidence remain pending until real operator execution and review.

## Build and invocation

The separate lock was materialized from four byte-identical actual Cargo resolver exports from Windows/Linux, with 15 reviewed registry identities. CI now requires the exact committed lock (SHA-256 e8a489f9ad90cf1e42398f76575994e797e18ade45b16ef9895cdc34187c9858) and locked metadata, rejects dependency identities/checksums outside the frozen baseline, and runs the locked tests. Final committed-lock technical CI accepted at 8ed787260774975d0de6f1e261f852d63546778f; see ../../security/evidence/t008a2a-8ed7872-ci-final.json. Actual package and physical operator validation remain required. Never substitute this lock for the application lock. No application dependencies or policy exceptions change.

From repository root after separate lock acceptance:

    cargo build --locked --manifest-path tools/t008-package-verifier/Cargo.toml

Invoke the built executable with the following positional arguments (all hashes are 64 hex digits):

    abt-package-verifier windows-portable archive.zip archive_sha cli_sha desktop_sha
    abt-package-verifier linux-headless archive.tar.gz archive_sha cli_sha
    abt-package-verifier linux-desktop archive.tar.gz archive_sha cli_sha desktop_sha
    abt-package-verifier installer-hash setup.exe setup_sha
    abt-package-verifier installed-payload isolated-directory cli_sha desktop_sha uninstaller_sha uninstaller_dat_sha

Success is a JSON observation with one of STATIC_ARCHIVE_VERIFIED_ONLY, INSTALLER_HASH_ONLY, STATIC_INSTALLED_PAYLOAD_ONLY. Failure is nonzero with fixed sanitized diagnostic; no private path or raw payload logged. No observation grants merge/release authorization or sets any operator UAT cell to PASS. Full native notice coverage, embedded font identity checks, signature/provenance, actual install/uninstall, physical GPU, security/human review remain separate.

CI uses synthetic (non-runnable) binary bytes, independently generated fixture archives and native Windows/Linux archive creation. It never publishes binaries or installs the synthetic fixture. The Python helper is CI-only; no Python runtime requirement for the verifier.


T008A.2a technical acceptance at `8ed787260774975d0de6f1e261f852d63546778f`: all applicable locked CI, strict security and regression checks PASS. See [final evidence](../../security/evidence/t008a2a-8ed7872-ci-final.json). [T008A.2b hosted real package testing](../../specs/003-deterministic-icon-font/t008-actual-package-testing.md) uses this immutable accepted verifier checkout, separate frozen application build and no public package upload. Operator execution remains separate.
