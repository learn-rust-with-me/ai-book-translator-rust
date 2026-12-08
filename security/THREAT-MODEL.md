# Threat model

Scope: personal desktop/headless translator, local library, external identity provider, tunnel, optional direct AI providers. Assets: PDF text/images, translation, checkpoint, provider credentials, authorization binding, API budget, executable integrity. Trust boundaries: operator → GUI/CLI → backend → child/native PDFium/SQLite; ChatGPT/MCP → public HTTPS tunnel → OAuth guard → library; worker → explicit AI endpoint; OS keyring → authorized process.

| Threat | Mitigation in candidate | Residual risk |
|---|---|---|
| Unauthenticated remote tools | Local denies data calls; OAuth guard before JSON; audience pin | Actual IdP and MCP client behavior untested, owner has whole library |
| Wrong-token or wrong-book writes | Subject/audience/scope checks; fixed keys; book ID and lease | Owner compromise, no per-book OAuth ACL |
| Malicious PDF | Limits, known active content rejection, child timeout and reduced env | Native memory bugs, incomplete sanitizer, same-user process privileges, decompression memory blowup |
| Prompt injection | Instruction/data separation, limited tool set, explicit provider consent | Model may omit/mistranslate data or misuse its authorized tool access; no robust semantic validation |
| Path traversal | Canonical direct child, fixed filenames, no links/ADS/reparse | Same-user TOCTOU, hard links, OS-specific behavior unverified |
| Concurrent writes | Immediate transaction, token+expiry, no overwrite; one SQLite scheduler lock per library and exact receipt recovery | Duplicate API work after TTL; reserve/receipt crash gap; old executables, manual reset, and other direct/MCP workers bypass job budgets |
| Job replay or overspend | Precharge durable attempt counters; provider/model filter, consent at enqueue and launch; no automatic provider fallback | Transport retries, provider billing ambiguity, no token/USD hard cap, trusted local DB required |
| Secret exfiltration | OS keyring or env, strip known vars, reduced worker env, fixed cloud host/no redirect | Compromised user/OS/toolchain, third-party CLI logs, other env values, DNS risks |
| Resource abuse | body/response size, global rate/concurrency, PDF worker timeout | No hard RAM/CPU quotas, proxy/DNS attacks, slow connections and disk exhaustion |
| Dependency compromise | CI audit/deny/secret scan templates; trusted DLL explicit | Cargo.lock not generated here, dependency audit and native binary verification pending |

Out of scope for this iteration: enterprise multi-tenant authorization, hostile local administrator, fully sandboxed native runtime, cryptographic protection of SQLite at rest, formal WCAG/security certification. Do not equate process separation with sandboxing.
