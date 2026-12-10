# Tasks
- [x] T001 Verify baseline PR and audit/deny logs.
- [x] T002 Map dependency chains and specify acceptance.
- [x] T003 Implement read-only targeted Serde resolver and candidate verification.
- [x] T004 Restart isolated GPU compatibility probe with explicit locked checks.
- [x] T005 Retrieve actual Serde lock output, verify SHA/length, review diff, commit if valid.
- [x] T006 Verify committed Serde lock CI and exact audit delta (10 warnings vs 13).
- [x] T007 Verify GPU probe and design a reviewed permanent lru solution (vendor candidate; integration remains pending).
- [ ] T008 Review remaining unmaintained dependencies and licensing with owner.
- [ ] T009 Complete convergence and release gate (no merge or release in this phase).

## Parallel scope extension (no policy changes)
- [x] T010 Trace paste through Iced image/default -> image -> ravif -> rav1e and inspect PNG callers.
- [x] T011 Add a separate read-only image codec probe; enforce no package additions, retain PNG and security baseline.
- [x] T012 Verify runner-only removal of paste/rav1e/ravif, locked check/tests, retained PNG/JPEG.

- [x] T013 Export codec lock/manifest and add reproducible read-only combined vendor candidate workflow.
- [x] T014 Review actual combined candidate lock, source and original licenses; import verified production-only vendor subset and Cargo lock. Revalidate reduced manifest separately.
- [ ] T015 Verify committed candidate on Windows/Linux, native PNG and GUI smoke tests, strict audit and deny; no release while blockers remain.

- [x] T016 Verify codec candidate hashes, review all lock changes and import exact Cargo-generated 588-package lock and manifest. Enable native regression workflows on feature branch.
- [x] T017 Verify committed codec candidate on Windows/Linux: standard and native jobs passed, audit 9 warnings. GUI display/IME remains a separate smoke test.

- [x] T018 Add committed vendor integrity/tamper check and explicit GPU compilation on both OS.
- [ ] T019 Confirm new committed vendor subset integrity, locked CPU/GPU CI, native regression, strict audit and deny. Compare with 8-warning full-archive runner result.

## Convergence: Windows DX12 and remaining D-Bus warnings
- [x] T020 Read committed-head lru integrity, Linux GPU, native and audit evidence; confirm 8 warnings remain, no lru/paste/yanked Serde finding.
- [x] T021 Diagnose Windows DX12 E0308/E0277: gpu-allocator 0.27.0 uses windows 0.57 vs wgpu-hal 27.0.4 windows 0.58. Add read-only exact archive manifest pin probe with active edge equality and DX12 enabled. Record resolver lock coverage discrepancy.
- [x] T022 Add D-Bus dependency inventory and Linux-only explicit Secret Service candidate. No production credential changes.
- [ ] T023 Verify Windows DX12 probe and real lock; review full allocator vendor/source/license delta before any integration; no blanket Windows update or disabling DX12.
- [ ] T024 Verify keyring candidate, remaining zbus 4/5 chains, upstream zbus 6 compatibility and actual Secret Service credential compatibility with isolated synthetic entries. No mock or disk fallback. Review all OS credential backends before integration.

- [x] T025 Analyze completed probes: D-Bus native adapter compiles and three unit tests pass; old zbus 4 chain removed in candidate. DX12 stopped on missing allocator lock entry, before applying patch. Preserve fail-closed behavior.
- [x] T026 Extend DX12 experiment with explicit temporary GPU feature, workspace-root verification, actual lock coverage check and offline resolver regeneration only when needed. Review all generated changes before import.
- [x] T027 Add CI-only synthetic old/new Secret Service migration fixture, private HOME/XDG/D-Bus session, read/write/overwrite/delete and no-service failure test, exact candidate export and strict audit. No production credentials or adapter changed.
- [x] T028 Verify completed migration integration and audit; review and import exact accepted Linux adapter and Cargo-generated lock. All committed-head OS gates still required.
- [ ] T029 Verify DX12 lock coverage and allocator compatibility; review exact lock, source, license and feature changes. No production GPU import without passing evidence.

- [x] T030 Review failed DX12 retry: actual GPU lock coverage recovered (588 -> 621), allocator pin accepted and Windows edge checks passed; the final guard against reintroduced paste/ravif/rav1e failed. Add full/active graph diagnostic and allow read-only compilation before the unchanged rejection/export guard. Do not import candidate while guard fails.
- [x] T031 Convert one-shot migration probe to repeatable committed-source regression against pinned pre-migration baseline; keep strict audit/deny in existing Security gates workflow.
- [x] T032 Verify committed migration regression, Windows/Linux locked checks, native PDF/OCR and actual strict audit delta (5 remaining). GUI and other OS native credential smoke remain pending.

- [x] T033 Verify Windows DX12 runner compile success and trace reintroduced paste solely to Metal 0.32.0, not image codecs. Preserve the strict pruning guard.
- [x] T034 Implement read-only Windows/Linux native GPU feature candidate using iced/wgpu-bare and explicit wgpu DX12/Vulkan/GLES; retain default software renderer, exact verified allocator manifest pin, actual complete lock, active CPU/GPU graph assertions and strict audit. This is not a macOS Metal GPU solution.
- [x] T035 Verify both OS candidate GPU and CPU checks/tests, identical full lock SHA-256, absence of Metal/paste and other pruned crates, actual strict audit. Review all lock and vendor bytes/license obligations before import; no default renderer or release change.

- [x] T036 Inspect both jobs of 48232887068: Windows edge and restricted GPU features pass; full candidate lock has 604 packages before allocator patch and no Metal/paste/ravif/rav1e afterward. Both jobs stop at CPU metadata graph assertion before compilation.
- [x] T037 Add cargo tree diagnostics and strict compiler-artifact based CPU/GPU separation checks on both OS; preserve all dependency, DX12, workspace tests and lock guards. Record original allocator file inventory for later import review.
- [x] T038 Verify actual compiled renderer units (CPU must not compile GPU crates; GPU must compile requested backends), compare lock hashes across OS and actual audit; review candidate source/license delta before import.

- [x] T039 Trace remaining zbus 5 consumers: ashpd 0.11.1 via rfd 0.15.4 and mundy 0.2.3 via iced_winit 0.14.1. Inspect app dialog usages and explicit design theme configuration.
- [x] T040 Add independent read-only Windows/Linux portal/theme candidate: exact rfd 0.18.0, checksum-verified Mundy 0.2.3 manifest-only zbus 6.6.0 trial, preserve portal/Wayland and Linux system-theme detection, protected lock versions and strict audit. No production imports.
- [ ] T041 Verify both candidate compiles, lock/pruning invariants and audit, review native portal runtime dependencies (libdbus/zenity), actual file open/multi-select/folder/save/cancel and theme-change behavior before promotion. If the manifest-only zbus change fails, inspect actual errors and migrate source explicitly; no feature disable workaround.

- [x] T042 Import verified GPU lock and opt-in feature, reviewed allocator source/license subset and provenance; use stable vendor path, omit upstream standalone examples/dev dependencies. Extend committed integrity and CPU/GPU compiler-unit gates. Archive historical probe on pinned baseline.
- [x] T043 Inspect portal/theme candidate: RFD upgrade and zbus 6 resolution passed, Windows tests/audit confirmed 2 warnings; Linux E0164 on Value::Value pattern. Apply narrow Variant pattern migration in disposable runner, rebase probe onto imported GPU configuration and test both profiles; export exact artifacts for review.
- [x] T044 Verify committed GPU profile and allocator subset (both OS, native PDF/OCR, strict audit confirms 5 existing warnings; deny still blocks release); runtime GPU rendering and macOS Metal outside scope.
- [ ] T045 Verify portal/theme corrected Linux source, full lock delta and both OS CPU/GPU, runtime portal/theme compatibility; import only after review.

- [x] T046 Inspect GPU integration HEAD and identify upstream pdfium-render 0.9.7 optional dates feature as chrono remediation candidate. Confirm existing app uses PDFium text/bitmap operations, not annotation date setters.
- [x] T047 Add read-only Windows/Linux PDFium wrapper upgrade probe. Keep explicit PDFium ABI 7350, image_025, thread_safe; disable unused dates; adapt fallible bitmap conversion without changing image limits or fail-closed behavior. Reuse pinned native asset validations and native PDF/OCR/preview/backup tests, export only after successful tests, strict audit remains.
- [x] T048 Verify candidate locks match across OS, all tests and dependency guards, review exact source and lock changes before import. Native Chromium/PDFium binary upgrade and security assessment remain separate.

- [x] T049 Record committed d54cd6f GPU/native/Secret Service CI success and strict audit (5 findings). Portal/theme corrected candidate passes both OS CPU/GPU and tests, identical 577-package lock and 2 findings; no runtime picker/theme acceptance yet.
- [x] T050 First PDFium candidate resolves 0.9.7, removes chrono/iana-time-zone and preserves ABI/image/thread_safe. Linux compile fails two signed page-count conversions. Fix with TryFrom plus Context (no unchecked casts), export changed extraction module too and compare exact lock bytes before/after native tests.
- [ ] T051 Verify corrected PDFium candidate native tests, cross-OS hashes and audit; review source and lock delta. Complete portal/theme runtime compatibility review separately before import.

- [x] T052 Inspect PDFium retry 48249635621: Linux resolver/check/strict Clippy passed with chrono absent, native round-trip failed on second Book::init with PdfiumLibraryBindingsAlreadyInitialized.
- [x] T053 Add candidate process-wide PDFium runtime with checked/canonical path resolution, serialized fallible initialization, no system fallback or library switching, and regression for concurrent initialization, repeated reads, missing path and different-path rejection. Keep full native round-trip and OCR tests.
- [x] T054 Verify both OS lifecycle, all native PDF/OCR/preview/backup checks, exact lock/hash and strict audit (4 warnings; no chrono); review candidate before import.

- [x] T055 Record owner conditional permission to merge tested increments into master; preserve constitution and security gates, no automatic release. Current stacked PRs remain open/draft because outstanding acceptance and dependency/license blockers remain.
- [x] T056 Fix lifecycle regression Clippy err_expect finding with explicit Result match (does not require Pdfium: Debug or suppress lint); rerun candidate.
- [ ] T057 Review and validate consolidated accepted head against current master; all applicable tests, dependency/security/license checks and required review must pass. Merge only verified eligible revision; verify master and branch next phase from accepted SHA. No release implied.

- [x] T058 Import verified PDFium 0.9.7 lock, manifest and three Rust modules exactly. Update committed native lifecycle tests, trigger native/keyring regressions on applicable future branches and PRs, pin historical probe and rebase portal/theme candidate onto accepted PDFium wrapper.
- [ ] T059 Verify committed-head standard, native, vendor/GPU, keyring and strict security gates; compare current audit with four-warning candidate result. No native library production approval.
- [ ] T060 Revalidate combined portal/theme candidate with PDFium 0.9.7 and chrono absent; review source and licenses and establish runtime picker/theme evidence before import. Two independent candidates are not a verified combined lock. Target one maintenance warning remains hypothetical until audit.

- [x] T061 Check 04d8161 CI: standard, Windows native, GPU/vendor, keyring and secret-scan passed; Linux native stopped on GitHub metadata HTTP 403 rate limit before PDF/OCR. Committed strict audit confirms four maintenance warnings. Combined portal/PDFium candidate Ubuntu passes compile/tests, 574-package lock and one warning; Windows audit running at observation.
- [x] T062 Add scoped read-only metadata authentication to committed Linux native asset step, refuse redirects with Authorization, keep exact publisher/asset size and digest validation, download archive without token. Rerun native CI.
- [x] T063 Add isolated Linux XDG protocol regression using real RFD/Mundy client and a synthetic D-Bus portal: single/multi/folder/save/cancel, Unicode and spaces, nested dark variant and light change. No real desktop, file selection or theme mutation; fixture-only dev edge validated, restore exact candidate lock before export.
- [x] T064 Verify protocol fixture, compare combined cross-OS lock/audit and review candidate source/manifest/licenses. Real visual file-dialog/IME and desktop environment smoke remain separately required before mainline acceptance.

- [x] T065 Import exact combined lock/desktop manifest and checksum-reviewed Mundy source/build/license subset into development branch; add committed vendor integrity and portal protocol regression, update keyring graph guard to zbus 6. Record native Linux metadata retry success.
- [x] T066 Verify committed-head CI on both OS (standard, native, GPU/vendor, credential regression, portal protocol PASS; strict audit 1 and deny still fail). Visual GNOME/KDE/Windows file picker/theme, IME and GPU display acceptance still pending; no merge yet.
- [ ] T067 Trace remaining ttf-parser consumers, find maintained compatible font pipeline, prove Vietnamese glyph/metrics and PDF/font embedding fidelity before import; license compliance remains separate.

- [x] T068 Trace final advisory: direct first-party PDF exporter, fontdb 0.23 via cosmic-text 0.15 and owned_ttf_parser via ab_glyph/sctk-adwaita. Add read-only first-party skrifa 0.44 candidate using already locked version and exact baseline/candidate glyph, metrics, wrapping and PDF font-object fingerprints on both OS; retain native integration tests and strict audit.
- [x] T069 Verify exact candidate source/lock and per-host baseline fingerprints/native integration on Windows/Linux. No measured drift. Remaining GUI edges handled separately; no feature disabling or advisory ignore.

- [x] T070 Inspect font compatibility run 48260039132: both OS match baseline glyph/metrics/wrapping/PDF font fingerprints, strict Clippy and all native/backend tests passed, same 574-package lock; final cargo tree root-scope diagnostic failed before export/audit.
- [x] T071 Fix workspace-scoped cargo tree and enforce exact remaining two ttf-parser reverse edges using full locked Cargo metadata; preserve every prior test/lock guard, export and audit.
- [x] T072 Add independent read-only GUI alternatives: checksum-verified cosmic-text 0.15.0 manifest-only fontdb 0.24.0, and iced_winit 0.14.1 manifest-only Wayland CSD crossfont feature. Both retain existing source, theme, X11/Wayland and CPU/GPU, verify actual graph and protected pins, compile/test on both OS and strict audit.
- [ ] T073 Review fontdb 0.24 upstream copied parser scope, maintenance/license, and font selection/shaping behavior; review crossfont native FreeType/fontconfig security/license/deployment and real Wayland title rendering. No imports based solely on removed advisory edge. Reconcile independently tested candidates only on actual accepted lock.

- [x] T074 Inspect 48262104640: both Wayland candidates fail before compilation because published iced_winit archive has no LICENSE; do not bypass review. Add exact archive VCS-based MIT supplement, pinned reviewed license Git blob and bounded no-redirect unauthenticated retrieval.
- [x] T075 Review public fontdb 0.24.0 source scope: inlined 0.25.1 parser reads names, table records and OS/2, raw TTC face count is used for allocation/iteration. Add same-host baseline/candidate four-font family/weight/style matching fingerprints, malformed/truncated (small TTC) rejection and source/license inventory. Do not claim DoS protection or complete security from these tests.
- [ ] T076 Verify new Wayland candidate license provenance, CPU/GPU and exact lock/feature graph; review native FreeType/fontconfig and actual title rendering. Verify fontdb differential, bound malformed collection count/resource use before adopting copied parser, review notices; actual shaping/GUI/IME acceptance remains open.

- [x] T077 Accept PDF skrifa candidate 48262104419: both OS native/check/Clippy/backend, per-host fingerprints, exact lock/metadata reverse-edge guard passed, strict audit reports only existing ttf-parser warning. Independently verify three exported files and exact source/lock delta; import exact bytes.
- [x] T078 Make native font regression permanent on both OS, pin historical probe to tested baseline, add committed PDF parser graph guard, rebase GUI candidates onto verified root skrifa edge.
- [ ] T079 Verify committed-head CI, GUI alternatives, font metadata/matching and bounded resource handling. Confirm no direct ttf-parser edge or new advisories; remaining transitive warning and licensing block merge.

- [x] T080 Inspect actual historical GUI jobs: Linux fontdb metadata/matching and Linux Crossfont compile/tests/provenance passed, strict audit retained the expected advisory. Current committed skrifa native Windows/Linux, Secret Service and portal regression passed. Review both fontdb 0.24 TTC call sites and add an isolated checked count/header/offset candidate with exact source provenance, lock-delta guard and bounded memory/file fixtures.
- [ ] T081 Verify actual hardened fontdb candidate on Windows/Linux, including boundary and malformed TTC fixtures, same-host matching, CPU/GPU, lock identity and strict audit. Review parser attribution and deployment compatibility before any vendor import. Confirm remaining crossfont/native and real desktop GUI/IME acceptance; no merge until security/license and all other gates pass.

- [x] T082 Inspect completed 48265095368 logs: both OS fontdb TTC bounds and matching, CPU/GPU/workspace tests passed, exact source hashes and per-candidate lock hashes match across OS; Crossfont independent compiler/tests/provenance passed; each still fails strict audit with one existing warning. Do not promote independently or mark full T081 acceptance complete.
- [x] T083 Add read-only combined Cargo resolution and exact dependency-identity union guard, compiler artifact separation, repeated TTC/matching, original copied-parser license supplement, bounded candidate export and strict audit/deny. Preserve actual runtime/production source and lock.
- [x] T084 Verify completed combined run on both OS: strict audit PASS, exact 10 exports and 123-file inventory identical, reviewed retained edge delta and license failures. Technical candidate accepted for development staging only; release licensing and native deployment/visual acceptance remain blocked.

- [x] T085 Observe combined 48271524797 Linux successful graph/CPU-GPU/tests/TTC/matching/export and strict audit; Windows resolver succeeds but remaining steps pending. Standard CI 48271524869 passed, committed security 48271524944 remains red. Live job log unavailable (404 BlobNotFound); no lock/source import from incomplete results.
- [x] T086 Review exact sctk-adwaita 0.10.1 Crossfont title path and add separate native Linux fixture for actual system FreeType/fontconfig linkage, Vietnamese glyphs and upstream title pixmap rendering. No changes to running combined workflow, production app or license policy.
- [x] T087 Verify native title probe 48272789592: actual system shared-library linkage, 208 glyph-size checks, original title pixmap transitions and exact lock restoration passed, same combined Linux lock SHA-256. Record remaining title/cache/shaping and native distribution risks; do not claim actual compositor/IME approval.
- [x] T088 Add actual default CPU desktop Wayland compositor smoke with private Weston/Pixman, synthetic empty library, private bus, trace parser controls and main/CSD surface buffer evidence. No production source or lock change.
- [x] T089 Verify Weston actual desktop frame/CSD smoke and exact Windows/Linux lock and exported source identity. Stage verified runtime vendor and licenses on development branch, with explicit dev-only packaging delta, integrity and permanent CI. No release/license change.
- [x] T090 Nghiệm thu committed vendor technical integration on 18910cb: nine technical workflows PASS; actual committed Cargo Audit strict PASS, Gitleaks PASS; Cargo Deny only four license failures. Lock, provenance, TTC, native title, Wayland and both OS tests verified. No runtime regression found.
- [x] T091 Prepare exact webpki-roots CDLA notice, include in development packaging and installer, document owner choices and implement isolated, read-only license policy experiment with original/private-only/wrong-version/exact-version checks. No active policy or first-party license grant.
- [ ] T092 Verify license proposal and packaging evidence; obtain explicit owner approval of first-party licensing/publication and scoped CDLA policy; implement approved choice, rerun actual Security Gates and required CI. No master merge/release while policy or other required runtime gates fail.

- [x] T092A Inspect 48279654500: archive/notice and graph passed; policy test failed due to invalid `-c` flag (color). Apply only requested unpublished workspace scope and exact CDLA 1.0.12 exception on development branch, with permanent scope/notice/lock guards and corrected negative controls. No first-party license or dependency change.
- [x] T092B Verify actual scoped policy regression and committed Security Gates (default plus full workspace/all-features), all 11 push workflows and unchanged lock on d00b9b2. All passed; strict audit zero warnings, deny all four categories OK; no further exception or regression fix required. Actual package/notice bundle execution remains separate.
- [x] T093 Prepare consolidated integration branch and draft PR from the verified Phase 002 source, retaining all stacked PRs and exact lock; audit branch ancestry and exclude superseded divergent renderer experiment. Documentation-only delta records evidence and remaining gates.
- [ ] T094 Verify the actual consolidated PR merge revision, independent changed-file/human review and real target desktop GUI/IME/GPU/picker/theme acceptance. Complete packaging/native notice and deployment review as applicable. Recheck master/head, all required gates and owner authorization before T057 merge. No automatic release.

- [x] T094A Verify original PR #5 merge revision c5caef7 and all 11 PR workflows; inspect trust-boundary source and package scripts, identify worker output privacy/limit and package notice/documentation gaps.
- [x] T094B Implement narrow worker redaction/post-exit bounds with tests, exact notice/package changes, actual Windows/Linux packaging acceptance CI and operator UAT checklist. No dependency or policy change.
- [ ] T094C Verify fresh exact merge CI, actual package test results and remaining human review/UAT. Fix failures without weakening gates. Only then consider T057.

- [x] T094C.1 Inspect all 12 workflows at bee5ca2; identify identical Rust formatting failure on Linux/Windows and both packagers. Apply exact rustfmt diff; retain all required checks.
- [x] T094C.2 Review native/embedded source license obligations and prepare exact pinned fixture notice evidence collection in existing native workflows. Record limitations, no distribution approval.
- [ ] T094C.3 Verify new exact-merge CI and actual packaging/notice inventory, review actual native/embedded/registry notices and remaining human review and real target UAT before T057.

- [x] T094C.3a Verify ef904a3 all 12 PR workflows, actual four packages and worker privacy/output regression; record exact package SHA-256/native inventory from checkout-verified jobs.
- [x] T094C.3b Inspect exact upstream embedded font name records; retain Fira 4.203 copyright and OFL original text, extend package inventory/installer and prepare locked-archive/executable font check plus native text export. No new dependency/license exception.
- [ ] T094C.4 Verify new exact merge CI, compare and review native notice export, embedded Fira proof and unresolved Iced Icons glyph sources/complete dependency notices. Complete human review/target UAT before T057.

- [x] T094C.4a Reassemble and independently hash all 34 native notice exports on 39cd941, compare prior inventory and cross-platform notice contents, preserve originals and document linked-component gaps.
- [x] T094C.5a Accept all 12 PR workflows on exact 39cd941 and actual four packages; verify two embedded font identities and Fira notice on both OS. Store package/notice evidence.
- [x] T094C.5b Integrate evidence-only review commit and assess exact pinned Lucide/Feather replacement sources, with codepoint/renderer and vendor/security migration plan. No font implementation or new license grant.
- [ ] T094C.6 Resolve original Iced glyph source/rights or implement and accept reviewed replacement experiment; complete applicable dependency/native attribution; verify fresh consolidated PR CI. Do not call identity proof full distribution approval.
- [ ] T094D Record real target Windows/Linux UAT and independent human review on actual proposed revision; apply T057 only after remaining gates and required approvals.

- [x] T094C.6a Stage isolated icon font experiment: exact Lucide sources and notices, deterministic Rust generator and separate actual candidate CI. See ../003-deterministic-icon-font/tasks.md. This is implementation only; no generated lock or acceptance yet.
- [ ] T094C.6b Verify Windows/Linux candidate logs, cross-OS byte-identical font and real lock, strict security, package and renderer proof; resolve any failures without weakening baseline guards. Integrate only independently reviewed candidate bytes after acceptance.
