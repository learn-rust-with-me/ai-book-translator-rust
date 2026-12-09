# Plan

1. Base on PR #3 head 1436b7ddad4742bbb62e13114efb0e78b2cd1ee8. Keep a separate stacked draft PR.
2. Add a read-only Serde resolver workflow. Target exact previous stable family 1.0.228 and reject unrelated version changes (except possible syn resolution). Export the actual lock as base64 with Git blob SHA and byte count plus SHA-256. No automatic write. Review actual dependency changes; verify imported blob against runner SHA before committing.
3. Re-run the previously cancelled GPU compatibility probe with longer job timeout, installation before manifest patch and locked graph checks. Compare CPU/GPU graphs. Preserve existing archive, license, security dependency and exact patched version checks. This is exploratory, not a permanent fix.
4. Record remaining dependency chains and license inventory. Do not approve licenses or replace system trust store to hide license failures.
5. Run standard CI on the actual committed lock and native regressions as applicable. Compare audit results from the same head. Revisit upstream remediation for remaining dependencies separately.

Constitution check: Rust application unchanged initially; only CI and documentation. Existing security workflows and deny.toml untouched. No private books, secrets or providers. All output from runners treated as data; only exact verified lock bytes may be imported.
