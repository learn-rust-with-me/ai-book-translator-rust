# Tasks
- [x] T001 Verify baseline PR and audit/deny logs.
- [x] T002 Map dependency chains and specify acceptance.
- [x] T003 Implement read-only targeted Serde resolver and candidate verification.
- [x] T004 Restart isolated GPU compatibility probe with explicit locked checks.
- [ ] T005 Retrieve actual Serde lock output, verify SHA/length, review diff, commit if valid.
- [ ] T006 Verify committed lock CI and exact audit delta.
- [ ] T007 Verify GPU probe, then design reviewed permanent lru solution.
- [ ] T008 Review remaining unmaintained dependencies and licensing with owner.
- [ ] T009 Complete convergence and release gate (no merge or release in this phase).

## Parallel scope extension (no policy changes)
- [x] T010 Trace paste through Iced image/default -> image -> ravif -> rav1e and inspect PNG callers.
- [x] T011 Add a separate read-only image codec probe; enforce no package additions, retain PNG and security baseline.
- [ ] T012 Verify removal of paste/rav1e/ravif, locked workspace checks and tests. Only after review, apply manifest and real resolver lock on top of the accepted Serde change; validate native PNG/GUI before promotion.
