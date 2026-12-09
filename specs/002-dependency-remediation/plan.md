# Plan

1. Base on PR #3 head 1436b7ddad4742bbb62e13114efb0e78b2cd1ee8. Keep a separate stacked draft PR.
2. Add a read-only Serde resolver workflow. Target exact previous stable family 1.0.228 and reject unrelated version changes (except possible syn resolution). Export the actual lock as base64 with Git blob SHA and byte count plus SHA-256. No automatic write. Review actual dependency changes; verify imported blob against runner SHA before committing.
3. Re-run the previously cancelled GPU compatibility probe with longer job timeout, installation before manifest patch and locked graph checks. Compare CPU/GPU graphs. Preserve existing archive, license, security dependency and exact patched version checks. This is exploratory, not a permanent fix.
4. Record remaining dependency chains and license inventory. Do not approve licenses or replace system trust store to hide license failures.
5. Run standard CI on the actual committed lock and native regressions as applicable. Compare audit results from the same head. Revisit upstream remediation for remaining dependencies separately.

Constitution check: Rust application unchanged initially; only CI and documentation. Existing security workflows and deny.toml untouched. No private books, secrets or providers. All output from runners treated as data; only exact verified lock bytes may be imported.

## Additional dependency pruning probe
Iced 0.14's image feature enables image/default; image-without-codecs keeps the widget while relying on explicitly enabled codecs. Confirmed app callers use cover-v1.png and page.png (desktop catalog/ui/workspace, src/ocr.rs, src/workers.rs). Root image dependency already enables PNG with defaults off. Probe the single feature substitution on a disposable runner, forbid package additions, assert removal of ravif/rav1e/paste from the full lock and retain PNG. No production manifest/lock changes yet; other crates may still enable extra codecs, and a failure is evidence to investigate, not a reason to relax the checks. After successful resolution and build, verify native preview/cover/GUI and apply a reviewed lock atop the accepted Serde change. Upstream: https://docs.rs/crate/iced/0.14.0/source/Cargo.toml.orig and https://docs.rs/crate/iced/0.14.0/features.
