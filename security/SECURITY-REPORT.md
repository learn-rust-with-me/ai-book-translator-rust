> Historical baseline report for v0.7.0. For v0.7.5 changes and verification, see [SCHEDULER-REPORT.md](SCHEDULER-REPORT.md).

# v0.7.0 security implementation report

Date: 2026-12-08. Status: **development candidate; not production approved**.

## Scope

Baseline: `ai-book-translator-v0.6.2-pdf-fixed-full.zip` (including the Iced button alias and PDF CMap fallback hotfixes). Review focused on the trust boundaries of the translator: PDF files/native parser, MCP/OAuth, filesystem, subprocesses, secrets, cloud providers, concurrency and supply chain. ANSSI Rust guidance, OWASP AISVS/MCP guidance and Trail of Bits review methodology informed the manual review. No external security skill or independent audit was executed. This is not an OWASP or WCAG certification.

## Changes and residual risk

| Finding / risk addressed | Implemented mitigation | Remaining validation or risk |
|---|---|---|
| Unauthenticated access through a tunnel | OAuth required for all MCP tool calls; local diagnostics only; fail closed while public URL is pending; audience pinning | Real IdP and ChatGPT connector tests; single-owner authorization, no per-book ACL |
| Secrets propagated to unrelated processes | OS keyring; no plaintext config fallback; secret-name allowlist and reduced child environment | Validate native keyring on each OS, review third-party processes/logs and memory behavior |
| Untrusted checkpoint paths | Validated book keys and fixed filenames; canonical containment and link checks | Windows junction/ADS/UNC and filesystem race testing; trusted local filesystem assumed |
| Duplicate translation work and stale writes | SQLite immediate transaction, expiring UUID leases, matching lease validation, idempotent repeat save | Rust concurrency and multiprocess crash-recovery tests; no persisted job scheduler yet |
| PDF parser crash or malicious input | File/page bounds, selected active-content checks, PDFium fallback, separate processes with wall-clock/output limits, staged import, no-overwrite export | No OS sandbox, hard memory/CPU quota, exhaustive PDF sanitization, or OCR; native PDFium remains a trust boundary |
| Unintended cloud upload | Explicit cloud consent and remote Ollama opt-in, fixed cloud endpoints, TLS, no redirect or proxy, restricted loopback default | No exhaustive egress/DNS policy; real provider integration and privacy review required |
| Prompt injection and incomplete translations | Treat source as untrusted text, limited tool schemas, no tool execution by direct translation adapter, basic translation checks | No guarantee against all model-level injection or omitted/incorrect translation; semantic validation and structured PDF model pending |
| API abuse | Bounded request/body and response sizes, global rate limit, limited in-flight operations | Load tests, distributed rate limiting and per-user quotas pending |
| Dependency and release risk | Cargo audit/deny, Gitleaks configuration, CI workflow, rules and release checklist | Generate/review Cargo.lock; run all scans and CI, review native dependencies and pin toolchain/tool versions before release |

## Verification actually completed

- Parsed six JSON files, six TOML files and two YAML workflows. Checked that all four Cargo package versions are 0.7.0 and that declared local dependency and workspace paths exist. Parsing is not schema or Cargo build verification.
- Executed the actual lease table creation, SELECT, UPSERT and release SQL from `src/leases.rs` against an in-memory SQLite database: reserve, expiry, reassignment, stale-token release rejection and saved-block exclusion passed. This is a query smoke test, not execution of the Rust implementation, nor a concurrent transaction test.
- Compared the two existing design-token JSON files with the baseline: byte-identical. Confirmed `button as iced_button` hotfix remains present. No Python source, live SQLite, or native DLL in delivery.
- Counted 47 Rust test declarations (including existing tests); none executed here.

## Not verified / release blockers

Rust/Cargo/rustfmt unavailable in the packaging environment; toolchain download was unavailable. No `cargo check`, `cargo test`, Clippy, format gate, dependency audit, Gitleaks, CI workflow, live PDFium, OS keyring, OAuth or API integration run. No generated Cargo.lock provided. The source must be built and tested on the target platform; `cargo fmt --all` is required before enforcing the formatting gate. Existing warnings and dependency compatibility may require fixes. No independent security audit, penetration test, WCAG native assessment, or performance/load test. No claim that every requested security control is complete.

Use synthetic/non-sensitive PDFs for initial tests. Do not publish a real book library via a tunnel until the OAuth and security release checklist has passed. See `SECURITY-TEST-PLAN.md` and `SECURITY-CHECKLIST.md` for the remaining gates.
