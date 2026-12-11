# T008A.2b.2 Windows operator harness

Status: IMPLEMENTED / WAITING EXACT-HEAD HOSTED CI. Actual operator packages and UAT remain NOT_RUN.

## Specification and acceptance
- Separate Build and Inspect invocations; exact SHA/tree/lock and clean tracked checkouts, native command failure stops processing.
- Build uses only the unchanged frozen packager and locally trusted Inno compiler. No bootstrap, formatting mutation, provider or optional native download.
- Independently compare Get-FileHash with Rust capture and inspect observations. Fresh evidence directory, exclusive JSON, ordinary single-link NTFS inputs and no reparse ancestors. No automatic installer execution/extraction.
- Hosted Windows CI must build both packages, inspect separate copies, reject wrong digest and wrong candidate, preserve tracked files. Same-runner custody is not independent operator custody.
- Operator still needs trusted toolchain, no Git/Cargo environment overrides or concurrent mutation, independently retained record digests and separate isolated target host. Follow original verifier for installed payload, original native/font checks, actual extraction/startup, installer/uninstall/sentinel, and host evidence. No PASS inferred.
- Inno file version is only metadata, not compiler banner; retain actual compiler banner from local console separately. Do not submit raw logs or executable snapshots.

## Plan and tasks
- [x] Add PowerShell harness and hosted workflow.
- [ ] Review exact-head CI and remediate any failure.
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
