# Security test plan

All tests listed below are **written or planned; Rust execution pending** unless report explicitly marks a static check.

| Area | Automated tests in code | Manual / integration release requirement |
|---|---|---|
| OAuth | src/auth.rs claims, src/main.rs pending/challenge/pinning HTTP tests | Correct IdP subject/audience/scope, valid token, expired token, revoked token, redirect and introspection failure |
| MCP | src/main.rs local-only 403, forwarded header, 413 request limit, schema check | Inspector initialize/list/call, unauthorized public request 401, actual ChatGPT plugin and owner scope |
| Lease | tests/security_leases.rs concurrent reservation, idempotency, stale lease, reset preserving saved rows | Two processes against real SQLite; crash during save; old checkpoint migration |
| Durable jobs | task-scheduler crate tests; tests/scheduler_cli.rs loopback mock | Cross-process runner lock, pause during in-flight call, actual process kill/restart, stale checkpoint and budget recovery; native Windows/Linux run required |
| Path | tests/security_paths.rs traversal, Unix symlink, size/signature | Windows junction, ADS, UNC paths, reparse points and race tests |
| Secret | tests/security_secrets.rs strip known vars, name allowlist | Windows Credential Manager, Linux Secret Service, missing/locked store, verify no log/argv disclosure |
| Cloud | tests/security_cli.rs no-consent and loopback restrictions; provider response tests | Real Ollama and each API, timeout, quota, redacted errors, no hidden fallback |
| PDF | src/extract.rs recovery tests, src/pdf.rs known active-content tests, tests/security_paths.rs | Real CMap regression file, 500–1000 pages, image-only and blank pages, malformed PDFs, worker timeout, safe export, PDFium DLL version/hash |
| UI | existing framework/catalog tests | keyboard traversal, native screen reader, theme, multi-book import, queue, Security Center |
| Supply chain | workflows and deny/gitleaks config | cargo fmt/check/clippy/test/build, audit/deny/gitleaks, lockfile, native dependency inventory and checksums |

Run on Windows and Linux after backup. Keep fixtures synthetic or licensed. For CMap integration use a local permitted PDF with known error:

```powershell
$env:BOOK_TEST_PDF = "C:/path/to/test.pdf"
cargo test -p ai-book-translator cmap_pdfium_integration -- --ignored
```

Do not mark a successful mocked test as proof of live provider, IdP, PDFium, or ChatGPT interoperability.
