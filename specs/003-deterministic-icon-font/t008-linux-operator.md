# T008A.2b.2 Linux operator harness

Status: IMPLEMENTED / WAITING EXACT-HEAD HOSTED CI. Independent operator packages 0/4; physical UAT 0/14.

## Specification
- Separate Linux x86_64 headless/desktop build and target inspect; fresh candidate checkout per kind.
- Pin candidate 904fe94, companion ea15979 and original verifier 8ed7872 by full SHA/tree/lock. No changes to frozen packager or dependency policy.
- Native sha256sum, stat, strict Rust observation and sidecar cross-check; reject links on ordinary inputs and symlink ancestors. Cargo outputs may be snapshotted from trusted paths. No concurrent writers; trusted tools/configuration only.
- Python 3 standard library parses JSON and checks filesystem metadata; Bash orchestrates. No new application dependencies. Fresh evidence directory. No extraction or execution of packages.
- Hosted matrix builds both packages and inspects separate copies; wrong SHA, record digest, hardlink and symlink controls. Same runner is not independent custody.

## Plan and tasks
- [x] Implement Bash harness and hosted regression workflow.
- [ ] Review exact-head hosted CI and remedy failures before acceptance.
- [ ] Collect independent actual Linux operator records, original verifier reports and runtime observations.
- [ ] Preserve physical UAT and T008B gates.

## Usage
Prepare pinned independent checkouts as in [operator guide](../../tools/t008-package-verifier/OPERATOR.md). Use trusted Bash, GNU coreutils, Python 3, Git, Rust and frozen native prerequisites. From the parent directory:

```bash
bash integration/tools/t008-linux-operator/operator.sh build linux-headless abt-candidate abt-operator-tool abt-verifier headless-build-evidence
```

For desktop use a fresh candidate checkout and `linux-desktop` with a new evidence directory. Retain record SHA-256 separately; transfer the canonical record and matching archive as regular copies to an isolated target. Rebuild trusted tool locally there.

```bash
bash integration/tools/t008-linux-operator/operator.sh inspect linux-headless target-input abt-operator-tool "$trusted_record_sha256" headless-target-evidence
```

Supply the independently retained lowercase digest, not one computed solely from the transferred record. Submit observations.json, canonical record and sanitized manual observations only; do not upload executable snapshots. Original verifier/negative controls, native/font checks, safe extraction, binary hashes and actual runtime evidence remain required per [runbook](t008-independent-operator-packages.md). Headless cannot satisfy desktop or GPU UAT. No merge/release authorization.
