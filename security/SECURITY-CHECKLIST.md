# Release checklist (initial state: unchecked)

- [ ] Cargo.lock regenerated/reviewed and committed; toolchain and native dependency version/checksum recorded.
- [ ] Windows and Linux cargo fmt/check/clippy/test/build pass.
- [ ] RustSec/cargo-deny and Gitleaks clean or explicitly reviewed exceptions with expiry.
- [ ] OAuth pending/invalid/valid/revoked-token tests and public challenge tests pass.
- [ ] No book data accessible in local diagnostic mode or via unauthorized remote requests.
- [ ] Concurrent and crashed worker test; no overwrite or stale-token save.
- [ ] Native PDFium CMap regression, malformed-file and resource-limit tests pass.
- [ ] OS-level PDF isolation and output sanitization assessed; remaining risk accepted by owner before use.
- [ ] OS credential store and secret redaction checked on target platforms.
- [ ] Cloud consent, direct API and local AI tested without accidental transmission.
- [ ] Native Iced UI and accessibility tested.
- [ ] Independent security review / release approval; no unresolved critical/high findings.
