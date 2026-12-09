# Plan

1. Base on PR #3 head 1436b7ddad4742bbb62e13114efb0e78b2cd1ee8. Keep a separate stacked draft PR.
2. Add a read-only Serde resolver workflow. Target exact previous stable family 1.0.228 and reject unrelated version changes (except possible syn resolution). Export the actual lock as base64 with Git blob SHA and byte count plus SHA-256. No automatic write. Review actual dependency changes; verify imported blob against runner SHA before committing.
3. Re-run the previously cancelled GPU compatibility probe with longer job timeout, installation before manifest patch and locked graph checks. Compare CPU/GPU graphs. Preserve existing archive, license, security dependency and exact patched version checks. This is exploratory, not a permanent fix.
4. Record remaining dependency chains and license inventory. Do not approve licenses or replace system trust store to hide license failures.
5. Run standard CI on the actual committed lock and native regressions as applicable. Compare audit results from the same head. Revisit upstream remediation for remaining dependencies separately.

Constitution check: Rust application unchanged initially; only CI and documentation. Existing security workflows and deny.toml untouched. No private books, secrets or providers. All output from runners treated as data; only exact verified lock bytes may be imported.

## Additional dependency pruning probe
Iced 0.14's image feature enables image/default; image-without-codecs keeps the widget while relying on explicitly enabled codecs. Confirmed app callers use cover-v1.png and page.png (desktop catalog/ui/workspace, src/ocr.rs, src/workers.rs). Root image dependency already enables PNG with defaults off. Probe the single feature substitution on a disposable runner, forbid package additions, assert removal of ravif/rav1e/paste from the full lock and retain PNG. No production manifest/lock changes yet; other crates may still enable extra codecs, and a failure is evidence to investigate, not a reason to relax the checks. After successful resolution and build, verify native preview/cover/GUI and apply a reviewed lock atop the accepted Serde change. Upstream: https://docs.rs/crate/iced/0.14.0/source/Cargo.toml.orig and https://docs.rs/crate/iced/0.14.0/features.

## Permanent lru candidate review
Prefer maintained upstream replacement if available; otherwise use reproducible local vendor candidate from the exact prior checksum-verified registry archive, preserving all published source and license texts. Only Cargo.toml lru requirement changes to =0.18.5; inventory compares every original vs candidate file hash. Explicit workspace exclusion avoids treating vendor as first-party workspace member. The new read-only workflow uses a stable relative patch, the narrowed Iced image feature and the imported Serde lock; asserts removal of paste/rav1e/ravif and preserved versions, exports Git blob SHA, byte count and SHA-256 for each file before any review-driven commit. No automatic publication. Review vendor content, license obligations and maintenance, then standard/native/GUI tests. Remaining licensing and maintenance warnings block release.


## Reviewed production-only vendor integration
Import the exact runner lock/root manifest and 7 unmodified upstream library source files, all upstream license notices and provenance. Omit samples, binaries, standalone examples, benches, dev dependencies and nested workflows; the local normalized manifest is marked and its hash differs from the full-archive tested manifest. Preserve the original manifest and VCS metadata for traceability. Validate actual committed subset on Windows/Linux with locked CI, explicit GPU compilation, native PDF/OCR and strict audit/deny; add integrity and tamper rejection checks. This is an interim patch until an upstream release can replace it. Re-evaluate maintenance and licensing; no first-party license decision or security exception.


## Convergence after lru import
Treat Windows DX12 failure as a new P0 blocker. Keep renderer feature and existing production lock; run read-only allocator manifest pin probe using exact published archive and same direct windows package ID for wgpu-hal and gpu-allocator. Verify actual resolver output, full lock delta and CPU/GPU regression before importing; no disabling DX12 or unsafe conversion. In parallel inventory active D-Bus chains and test Linux explicit native Secret Service backend (keyring-core plus dbus store, encrypted communication, identical service/user, no disk/mock fallback). Migration to zbus 6 requires consumer API compatibility; actual native credential persistence and file picker/theme behavior need separate validation. Keep license gate and all warnings strict.


## Second convergence iteration
DX12 initial probe stopped because active metadata and root lock disagree. Try named temporary GPU feature with explicit optional allocator, verify workspace root, resolve unfiltered graph and regenerate the disposable lock offline only if necessary; preserve critical pins, compare all dependency changes, never publish regenerated lock automatically. Export candidate source and license hashes if real Windows compilation succeeds. For D-Bus, before promotion build old and new native adapters from the same fixture and run actual Secret Service migration checks within an isolated private GNOME session. Test both-direction overwrite and deletion plus fail-closed missing service; export exact source and Cargo-generated lock after tests, then audit without exceptions. No production adapter changes before review.


## Promote verified Linux credential migration
Import only exact verified runner blobs, preserving the OS-specific boundary and credential identity. Maintain real old/new regression against pinned pre-migration revision; no real credentials and no runtime fallback. Retain strict audit and deny in the dedicated existing Security gates workflow. DX12 retry recovered actual lock and passed identity checks but stopped on previous dependency pruning invariant. Print specific full/active graph parents and allow a disposable compilation to produce diagnostic evidence; continue to reject candidates before export if any previously removed codec-chain packages return. Review optional feature narrowing separately with proof from actual graph. No production GPU changes or policy exemptions.


## Native GPU feature boundary
The Windows allocator pin now has successful compile evidence, but default Iced wgpu enables Metal, whose full lock includes unmaintained paste even when not active on Windows/Linux. Test an explicit opt-in Windows/Linux gpu-native profile with iced/wgpu-bare and wgpu 27.0.1 defaults off, only DX12/Vulkan/GLES plus core features. Keep Tiny-Skia default and preserve existing platform capabilities except that the candidate does not provide macOS Metal acceleration (no production behavior change). Check exact same resolver lock across Windows/Linux, real compile on both, active CPU/GPU graphs and regression tests. Retain absence checks for Metal/paste/codec chain, all prior remediation pins and strict audit. Import only after reviewing actual source/license and lock delta; no blanket feature removal or audit exemption. If macOS GPU is required, address it as a separate feature/security decision.


## Verify actual CPU/GPU compilation units
Native-only backend graph now resolves without Metal/paste, but the metadata-only CPU test failed. Capture both metadata and cargo tree diagnostics; determine actual mode from locked cargo check JSON compiler-artifact records (require build-finished success, exact renderer and desktop feature checks). Fail if any GPU units compile in the default CPU workspace, or if required GPU units/backends are missing in the opt-in GPU build. Keep all full-lock/pruned dependency assertions and strict audit, run CPU tests, require identical candidate lock bytes before/after builds, and log upstream allocator file inventory for later source review. No production change until cross-platform evidence and candidate review.


## Parallel portal/theme remediation
While GPU acceptance runs, test RFD 0.18.0 (native portal via libdbus/zenity, MSRV 1.92) without changing application dialog behavior. Resolve/compile first to remove ashpd. For remaining Mundy consumer, verify exact published 0.2.3 archive against existing lock checksum, then test only zbus 6.6.0 requirement and necessary proxy/runtime feature mapping using registry metadata. Retain system theme detection, portal and Wayland features. Require actual locked compile/tests on Windows/Linux, removed standalone zbus packages, protected prior pins and strict audit. Compare all lock/provenance hashes; before import, verify file picker and theme runtime behavior and Linux packaging prerequisites. Do not disable theme, bypass audit, or mix unverified GPU candidate into this experiment.


## GPU promotion and zbus source convergence
Promote verified 604-package cross-platform GPU lock and opt-in gpu-native manifest, exact allocator source/license bytes and minimal explicitly marked production manifest under stable vendor path. Preserve CPU default and strict whole-lock audit. Verify committed reduced vendor subset, provenance/tamper checks, CPU/GPU compiler artifacts and native regression. Historical runner-only probe retained on pinned baseline. Portal/theme candidate resolves zbus 6 but Linux has nested variant pattern API break; make one verified source substitution per upstream migration guide, rebase temporary candidate on native GPU feature, test both profiles, export exact bytes and review before promotion. Actual portal and theme runtime behavior remains a separate gate. No Metal GPU, merge, release or policy exception.


## Remove unused chrono via upstream PDFium wrapper
Try upstream pdfium-render 0.9.7's optional dates feature, using the existing native ABI 7350 and image/thread-safe functionality. Do not update the native library at the same time. Adapt only fallible bitmap conversions, propagate errors, and verify native extraction/OCR/preview/backup/restore on the exact existing pinned assets. Require unchanged security constraints, actual lock/feature inspection, locked backend check/Clippy/tests, cross-OS lock hashes and strict audit before importing. This is a separate disposable candidate while GPU and portal/theme CI runs; reconcile on the accepted head if other dependencies change. Later assess the production Chromium binary upgrade independently.


## PDFium 0.9.7 compatibility retry
Initial resolver successfully removes chrono but the new signed page-count API requires checked conversion. Preserve bounds, negative-value rejection and source page-count consistency; export the changed extraction module as well. Require exact candidate lock byte equality through native validation, no production imports until accepted. GPU integration has passed committed CI; portal/theme remains runtime-validation pending.


## PDFium runtime lifecycle retry
0.9 requires one process-global binding initialization. Keep original trusted path selection; canonicalize an existing file, serialize first successful initialization, store one process-lifetime Pdfium handle, reject invalid and different library paths rather than implicitly changing config or allowing a system search. No unsafe code or new dependency. Require repeated and concurrent binding regression plus the unchanged multi-book PDF/OCR and CLI native tests on both OS, exact lock stability and audit before import.
