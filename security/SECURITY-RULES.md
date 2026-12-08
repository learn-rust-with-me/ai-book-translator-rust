# Project security rules

These project-specific rules use the ANSSI Rust Guide, OWASP AISVS/MCP, OWASP Cheat Sheets and Trail of Bits risk-first review methodology as references. They do not assert complete conformance to any upstream standard. `security-rules.json` is the machine-readable inventory, not an automatic policy enforcement engine by itself.

| ID | Control | Required evidence |
|---|---|---|
| SEC-001 | Store API and OAuth credentials only in native keyring or injected environment. Never print values or pass as argv. Strip known secrets from subprocesses; PDF child has environment allowlist. | Secret handling tests, real OS store checks, Gitleaks |
| SEC-002 | HTTPS OAuth introspection on each request, fail closed for missing/invalid issuer, subject, resource, audience, expiry and scope. Bind discovered audience once. | OAuth claims tests and real IdP integration |
| SEC-003 | Allowlist MCP tools, validate argument types and lengths, require book_key and lease; local mode denies data tools. Reject invalid Origin and forwarded local requests. | HTTP negative tests, MCP inspector, actual ChatGPT |
| SEC-004 | Treat files as untrusted. Reject non-PDF, oversized inputs and known active content, limit extraction, render in child with timeouts; preserve source and fail if any page unreadable. | PDF regression fixtures; full sandbox and fuzzing still required |
| SEC-005 | Separate prompt instructions from document data. LLM is not allowed shell, arbitrary network, credential, path or policy tools. Validate output; preserve original. | Prompt-injection/translation fidelity tests still required |
| SEC-006 | Canonical library root, fixed filenames, reject traversal, links/reparse points, NTFS ADS and reserved names. Never accept a model-supplied file path. | Path tests including Windows junctions, TOCTOU review |
| SEC-007 | TLS always enabled; no redirects for credentials; cloud endpoints fixed. Default Ollama loopback IP, remote HTTPS only after opt-in. Public diagnostic URL must be a hostname. | URL tests; DNS/egress policy and TLS integration still required |
| SEC-008 | Parameterized SQL, immediate transaction for save/lease, no overwrite, staged PDF output. No arbitrary SQL tool. | Migration and concurrent writer tests |
| SEC-009 | Audit Cargo.lock and native binaries; deny unknown registries, unreviewed licenses and advisories. Do not suppress findings by default. | cargo audit/deny and PDFium SBOM/checksum |
| SEC-010 | First-party forbid unsafe on backend, desktop and security-core. Check FFI, memory bounds and panics, external crates separately. | Clippy, rust-review, fuzz and native integration |
| SEC-011 | Use typed commands with args, not shell. Separate PDF worker process, bounded stdout/stderr, kill on timeout. Do not inherit provider secrets. | Process tests; OS restricted token/sandbox not implemented |
| SEC-012 | No secrets or document text in application logs. Sanitize remote errors, keep local logs private, retain minimal metadata. Third-party logs need review. | Secret tests, inspection and log retention policy |
| SEC-013 | Body max 512 KiB, provider response max 4 MiB, token introspection response max 64 KiB, global token bucket and concurrency gates, retry bounds. | HTTP tests; load/DoS testing required |
| SEC-014 | SQLite lease token and expiry, save requires exact lease, stale worker rejected; release only by current token or explicit local owner recovery. | Concurrent reservation, stale-token, idempotency tests |
| SEC-015 | CI with least permission, full lockfile, dependency and secret scans, native security gate and human review. No releases until all required tests executed. | Windows/Linux CI logs and security sign-off |

## Review workflow

1. Establish baseline, changed files and trust boundaries. Identify changed entry points and call paths.
2. Review auth, secret handling, file parsing, subprocesses, SQL, and provider/network calls first. Check fail-closed paths and regression impact.
3. Add negative and positive tests and verify changed code matches documented invariants. Run formatting, compiler, clippy, tests, dependency scans and native integrations.
4. Record severity, confidence, evidence, status, residual risk and coverage. Block release for unmitigated high/critical findings. Only mark PASS with actual results.

## References

- ANSSI: https://anssi-fr.github.io/rust-guide/
- OWASP AISVS: https://github.com/OWASP/AISVS (C10 MCP Security)
- OWASP MCP: https://cheatsheetseries.owasp.org/cheatsheets/MCP_Security_Cheat_Sheet.html
- MCP authorization: https://modelcontextprotocol.io/specification/2025-11-25/basic/authorization
- Trail of Bits: https://github.com/trailofbits/skills (rust-review, differential-review, insecure-defaults)
- Wiz: https://github.com/wiz-sec-public/secure-rules-files (agent-instruction structure, not Rust rules copied verbatim)
- RustSec: https://rustsec.org/ ; cargo-deny: https://embarkstudios.github.io/cargo-deny/ ; Gitleaks: https://github.com/gitleaks/gitleaks
