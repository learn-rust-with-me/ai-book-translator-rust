# T008A.2b.2 Windows operator harness

Status: ACCEPTED_HOSTED_TECHNICAL. Actual operator packages and UAT remain NOT_RUN.

## Specification and acceptance
- Separate Build and Inspect invocations; exact SHA/tree/lock and clean tracked checkouts, native command failure stops processing.
- Build uses only the unchanged frozen packager and locally trusted Inno compiler. No bootstrap, formatting mutation, provider or optional native download.
- Independently compare Get-FileHash with Rust capture and inspect observations. Fresh evidence directory, exclusive JSON, ordinary single-link NTFS inputs and no reparse ancestors. No automatic installer execution/extraction.
- Hosted Windows CI must build both packages, inspect separate copies, reject wrong digest and wrong candidate, preserve tracked files. Same-runner custody is not independent operator custody.
- Operator still needs trusted toolchain, no Git/Cargo environment overrides or concurrent mutation, independently retained record digests and separate isolated target host. Follow original verifier for installed payload, original native/font checks, actual extraction/startup, installer/uninstall/sentinel, and host evidence. No PASS inferred.
- Inno file version is only metadata, not compiler banner; retain actual compiler banner from local console separately. Do not submit raw logs or executable snapshots.

## Plan and tasks
- [x] Add PowerShell harness and hosted workflow.
- [x] Review exact-head CI and remediate any failure (no failed jobs).
- [ ] Collect Windows operator build/custody and target runtime evidence; independently review.
- [ ] Preserve Linux operator records, 14 physical UAT cells and T008B gates.

## Usage (PowerShell 7+)
Use fresh, separate checkouts pinned in [the operator guide](../../tools/t008-package-verifier/OPERATOR.md). From their parent, call the harness from a reviewed integration checkout (replace path with its location):
```powershell
& .\integration\tools\t008-windows-operator\operator.ps1 -Mode Build -CandidateRoot abt-candidate -CompanionRoot abt-operator-tool -VerifierRoot abt-verifier -InnoCompiler 'C:/Program Files (x86)/Inno Setup 6/ISCC.exe' -EvidenceDirectory build-evidence
```
Keep the record SHA-256 values independently. Transfer the two canonical records and two dist packages into a new private NTFS target directory, not the executable snapshots. Build the companion locally on target from the accepted checkout.
```powershell
& .\integration\tools\t008-windows-operator\operator.ps1 -Mode Inspect -CompanionRoot abt-operator-tool -TransferDirectory target-input -EvidenceDirectory target-evidence -TrustedPortableRecordSha256 $portable -TrustedInstallerRecordSha256 $installer
```
The two digest variables must come from independent custody. Submit only observations.json, canonical records and sanitized manual observations. A failed run can leave partial evidence; never reuse its directory. No installer launch is performed by this harness. Follow [manual runbook](t008-independent-operator-packages.md).

## Hosted acceptance

Hosted technical CI accepted at `72021b300a48bca270d2fc07f42ac64f30c6d6cd`: runs 48757852665, 48757852633, 48757852634, 3/3 workflows and 5/5 jobs PASS. Five decoded logs checked; actual hosted build/capture and separate-directory inspect, 30-file portable, installer hash-only, three digest controls, wrong record digest and wrong candidate rejection, unchanged tracked files. Root tests 82 Windows/83 Linux, five ignored each; strict Audit/Deny/Gitleaks PASS. Same runner is not independent operator custody. Actual packages 0/4, UAT 0/14; no installer execution by this harness, no merge/release. Node.js 20 deprecation warning retained. [Evidence](../../security/evidence/t008a2b2-72021b3-windows-harness-ci-final.json).

Use the reviewed harness checkout at the exact SHA above. One command per phase is intentional: do not combine build and inspect into a single custody operation. Supply independently retained lowercase SHA-256 values on the isolated target. Use a fresh evidence directory for each invocation. Manual installed-payload and runtime observations remain mandatory.
