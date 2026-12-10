# Security policy — v0.7.5 development preview

**Not certified or production-ready.** Source hardening is included, but Rust compilation, real OAuth/provider connections, PDFium native integration and dependency audits have not been executed in the packaging environment. Do not publicly expose a private book library before the release gates pass.

## Supported security model

Single local operator / one authorized OAuth subject. MCP OAuth is a resource server (RFC 7662 introspection, RFC 9728 protected resource metadata), not an authorization server. Validate issuer, audience, subject, expiry, not-before and scope per request. Local MCP mode is diagnostics only; tools/call returns 403. For public mode configure a trusted compatible external authorization server, HTTPS tunnel, and one private library. The owner may access all books under the configured library, so a UI selection is **not** an authorization boundary. No token passthrough to providers.

## Secret storage

`secrets set NAME` prompts invisibly and stores in Windows Credential Manager, Linux Secret Service or macOS Keychain. A configured environment variable takes precedence. No plaintext fallback. On headless Linux without Secret Service use process environment from a protected service configuration. Don't put actual secrets into command history, .env committed files, logs, or issue reports. Ngrok may maintain its own credentials outside this project. OS storage does not defend against an already compromised user account.

## Untrusted PDFs

Input size, font, glossary, page/text limits, known active-action rejection, immutable source hash, and staged output are implemented. Native parser/renderer work is delegated to a separate process with timeout and reduced environment. This is **not** an OS sandbox; PDFium/lopdf remain dependency and FFI attack surfaces. Hard RAM/CPU quotas, filesystem/network sandboxing, comprehensive PDF sanitization and protection against malicious local file replacement are outstanding. Keep libraries private and only import trusted PDFs until tested in an appropriately isolated OS account/container. Do not distribute original-page-containing PDFs as sanitized files.

## Reporting

Report security problems privately to the project owner/repository administrator. If a repository is configured, enable GitHub private vulnerability reporting. Do not post API keys, access tokens, private PDFs, unredacted logs or real checkpoint files. Provide version, component, reproducible steps with synthetic data, expected/actual results and platform. Rotate exposed credentials at their issuing service.

## Release gate

See [rules](security/SECURITY-RULES.md), [threat model](security/THREAT-MODEL.md), [tests](security/SECURITY-TEST-PLAN.md), [report](security/SECURITY-REPORT.md). No known critical/high unresolved defects or failed required checks may be waived silently. Review Cargo.lock, pin native PDFium artifact and checksum, confirm permissions, and complete CI plus native tests before deployment. No upstream skill or OWASP certification is implied.

## Durable scheduler

Local-only job database; it is not exposed as MCP tools. A dedicated SQLite writer lock prevents simultaneous schedulers per local library. Stored receipts contain a local lease capability; do not share or log scheduler database files. Job identity checks, explicit cloud/remote consent at enqueue and launch, bounded budgets, and precharge transactions are designed to fail closed. Use only trusted local filesystem, no concurrent old executables or network filesystem. Existing direct `translate` and MCP can use leases without the scheduler budget, so do not mix them for a metered run. See SCHEDULER.md and security/SCHEDULER-REPORT.md for crash windows, remaining tests and limitations.

## v0.8.0 OCR trust boundary

See PDF-ENGINE.md and security/PDF-ENGINE-REPORT.md. OCR invokes only an explicitly configured local executable without a shell, via bounded TSV and wall-clock timeout, with reduced environment. Native execution is not sandboxed; do not treat OCR confidence or document index as semantic validation. Keep the operator's existing permission and lease policies. Verify OCR/native dependencies and run integration tests before release.

## v0.8.5 intelligence boundaries

No cross-book cache, no secret storage, no additional MCP methods. Local policy configuration rejects active pending leases. Context and exact memory are opt-in per book. Context uses bounded same-book prior text and is outbound only through already-consented direct providers. QA/provenance is committed with the translation; strict inline-code failures roll back. Warnings are not a security or semantic certification. Do not import secrets as glossary terms; SQLite files remain user document data, not encrypted by this release.

## v0.9.0 local revision controls
Do not expose revision/glossary/preview write endpoints over MCP. Local revision must validate identity, optimistic token and active leases; reject protected code and strict QA violations; archive current output before commit. Operator must stop all workers and back up data. No extra provider calls. See WORKSPACE.md and security/WORKSPACE-REPORT.md for crash and disk limitations.

## v0.9.5 deployment boundaries
Backup/restore is offline and local-only, requires explicit confirmation, checks allowlisted filenames and SHA-256, restores into a new directory, never includes the OS keyring or queue. It is not encrypted/authenticated and cannot prove all writers stopped. Host memory admission is advisory; only the configured Linux service has cgroup hard limits, not Windows or a separate Ollama server. Provider token counts are partial, no billing guarantee. Release builds remain unsigned/unverified until native/security gates pass. See DEPLOYMENT.md.
