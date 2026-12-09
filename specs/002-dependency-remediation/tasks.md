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
