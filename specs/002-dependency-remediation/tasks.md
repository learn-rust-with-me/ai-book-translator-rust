# Tasks
- [x] T001 Verify baseline PR and audit/deny logs.
- [x] T002 Map dependency chains and specify acceptance.
- [x] T003 Implement read-only targeted Serde resolver and candidate verification.
- [x] T004 Restart isolated GPU compatibility probe with explicit locked checks.
- [x] T005 Retrieve actual Serde lock output, verify SHA/length, review diff, commit if valid.
- [ ] T006 Verify committed lock CI and exact audit delta.
- [x] T007 Verify GPU probe and design a reviewed permanent lru solution (vendor candidate; integration remains pending).
- [ ] T008 Review remaining unmaintained dependencies and licensing with owner.
- [ ] T009 Complete convergence and release gate (no merge or release in this phase).

## Parallel scope extension (no policy changes)
- [x] T010 Trace paste through Iced image/default -> image -> ravif -> rav1e and inspect PNG callers.
- [x] T011 Add a separate read-only image codec probe; enforce no package additions, retain PNG and security baseline.
- [x] T012 Verify runner-only removal of paste/rav1e/ravif, locked check/tests, retained PNG/JPEG.

- [x] T013 Export codec lock/manifest and add reproducible read-only combined vendor candidate workflow.
- [ ] T014 Review actual combined candidate lock, exact source inventory, original license texts, manifest-only patch and CPU/GPU results; commit verified artifacts if accepted.
- [ ] T015 Verify committed candidate on Windows/Linux, native PNG and GUI smoke tests, strict audit and deny; no release while blockers remain.

- [x] T016 Verify codec candidate hashes, review all lock changes and import exact Cargo-generated 588-package lock and manifest. Enable native regression workflows on feature branch.
- [ ] T017 Verify the committed codec candidate on both operating systems, including native PDF/OCR and preview; GUI display/IME remains a separate smoke test.
