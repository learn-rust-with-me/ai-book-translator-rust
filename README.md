# v0.9.5 — Deployment & Performance (Development Candidate)

<!-- ABT-CONTINUATION:BEGIN -->
## CURRENT DEVELOPMENT PLAN — bàn giao sang hội thoại mới

**Cập nhật:** 2026-12-14 (Asia/Bangkok). **Version:** v0.9.5 development candidate.  
**Checkpoint hiện hành:** `T008A2B2_WAITING_OPERATOR_PACKAGE_EVIDENCE`.  
**Ưu tiên duy nhất tiếp theo:** T008A.2b.2 — [Chạy operator độc lập trên Windows và Linux](specs/003-deterministic-icon-font/t008-independent-operator-packages.md#8-operator-quick-start). Hai harness đã qua CI kỹ thuật. Kiểm tra CI của HEAD mới riêng. Chờ observations Build và Inspect, record, báo cáo verifier và bằng chứng chạy thật. Operator 0/4 và UAT 0/14 NOT_RUN. T008B vẫn mở. Không merge hoặc release.

Mục này là nguồn trạng thái hiện hành; các checkpoint, cảnh báo chưa biên dịch và hướng dẫn bootstrap ở phần lịch sử phía dưới không phải trạng thái mới nhất. Không mặc định đọc README của master: master chưa được phép merge. Đọc trực tiếp README trên [nhánh tích hợp](https://github.com/learn-rust-with-me/ai-book-translator-rust/blob/integration/t007-permanent-icon-vendor/README.md).

### 1. Repository, refs và exact-head

| Vai trò | Ref/SHA đóng băng |
|---|---|
| Repository | `learn-rust-with-me/ai-book-translator-rust` |
| Nhánh phát triển và ghi hồ sơ | `integration/t007-permanent-icon-vendor` — luôn lấy head mới nhất trước khi sửa |
| Master (không sửa) | `3b4b54ef90cd16ca46dd31fe813fd8fe8564f9ff` |
| PR #5 (giữ nguyên, open) | `784c0f2a89648747fb2613ddecf6f28fa3193eeb` |
| T007B exact technical PASS | `0d050665cf3e7da0fa24d29d60d3946114b359cb` |
| T007 source đã đóng băng để mô phỏng merge | `00b38f16d64737476b5c3d2764373d96bcc61448` |
| Nhánh proposed-merge validation | `validation/t007c-proposed-merge` |
| Exact candidate đã nghiệm thu kỹ thuật | [`904fe94cbcd6cdc07852601a943e3ad8c55b496e`](https://github.com/learn-rust-with-me/ai-book-translator-rust/commit/904fe94cbcd6cdc07852601a943e3ad8c55b496e) |
| Candidate Git tree | `b2157293aae2eee023c58316d17a7e4082747bd6` |

Candidate có hai parent theo thứ tự master và T007 source đóng băng; tree trùng source. Đây là merge mô phỏng riêng, không phải merge master hay merge ref của PR thực tế. Các commit cập nhật README/bằng chứng trên nhánh tích hợp không tự động thay đổi candidate hoặc thừa hưởng kết quả exact-head CI của nó.

### 2. Roadmap và trạng thái

| Giai đoạn | Trạng thái | Kết quả/việc còn lại |
|---|---|---|
| Phase 001/002 | Kế thừa, CI đã nghiệm thu theo hồ sơ | Native integrity, dependency remediation, consolidated PR #5; human review và release gates còn lại |
| T005–T006.2c.3 | DONE trong phạm vi kỹ thuật và phê duyệt staging | Exact graph, renderer, security, nguồn gốc icon, sáu notices; [owner acceptance](security/evidence/t007-human-acceptance.json) |
| T007A | DONE | 106 file xuất từ Windows/Linux trùng byte, 92 vendor files; actual Cargo lock, không dùng lock giả |
| T007B | DONE | Exact head 0d05066: 13/13 workflow, 20/20 job PASS, sửa metadata default/all-features |
| T007C.1 | DONE | Exhaustive Git tree/history review: 460 thay đổi, 78 commits, 106 imported blobs exact; tạo isolated proposed merge |
| T007C.2 | DONE — technical | 13/13 workflow, 20/20 job PASS tại 904fe94 (attempt 1); 106/106 materialized Git blobs, 140 icon rasterizations, 208 Crossfont checks, security và packaging PASS. [Final evidence](security/evidence/t007c-904fe94-ci-final.json). |
| T008A.1b | DONE — technical | d4e8779: 3/3 workflow, 6/6 job PASS; 82f3088: 2/2 workflow, 4/4 job PASS. APT retry recovered without source edits. [Final evidence](security/evidence/t008a1b-d4e8779-ci-final.json). |
| T008A.2a | DONE — technical | 8ed7872: 3/3 workflows, 6/6 jobs PASS; 22/22 verifier tests, committed-lock, exact policy standalone Audit/Deny, Clippy/fmt, root security/build. [Final evidence](security/evidence/t008a2a-8ed7872-ci-final.json). |
| T008A.2b.1 | DONE — hosted technical | 247f978: 3/3 workflows, 6/6 jobs, 4/4 actual packages PASS. Native handle regression both OS; installer payload 32/32, uninstall and sentinel PASS. [Final evidence](security/evidence/t008a2b-247f978-ci-final.json). |
| T008A.2b.2 tool CI | DONE — technical | ea15979: 3/3 workflows, 6/6 jobs PASS; 52 verifier/companion test executions, synthetic custody 4/4, accepted core/lock byte comparison, Strict Clippy/fmt and standalone Audit/Deny PASS. [Final evidence](security/evidence/t008a2b2-ea15979-ci-final.json). |
| T008A.2b.2 operator | READY / NOT RUN | Exact companion ea15979, original verifier 8ed7872 and frozen source 904fe94; independent builds, trusted record custody and separate target execution. [Guide](tools/t008-package-verifier/OPERATOR.md), [runbook](specs/003-deterministic-icon-font/t008-independent-operator-packages.md). Operator packages 0/4; physical UAT 0/14. |
| T008 | READY FOR OPERATOR / NOT RUN | UAT Windows và Linux desktop thực tế, independent package test, native security, full distribution notices và independent human review |
| Mainline integration / release | NOT AUTHORIZED | Chỉ thực hiện khi có phê duyệt riêng sau tất cả gate; không tự merge master hoặc release |

### 3. T007C.2 — CI theo dõi exact candidate

Final technical acceptance 2026-12-10 (attempt 1, exact head): 13/13 workflow, 20/20 job PASS, 0 FAIL, 0 RUNNING. Windows Renderer 149021579602 đã hoàn tất và log xác nhận đủ 35 CPU + 35 GPU rasterizations. [Final evidence](security/evidence/t007c-904fe94-ci-final.json). Kết quả chỉ áp dụng cho candidate đã đóng băng:

| Workflow | Run ID | Trạng thái snapshot |
|---|---|---|
| Security Gates | [48508842899](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48508842899) | PASS |
| Rust Build & Tests | [48508842998](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48508842998) | PASS |
| Committed Icon Renderer | [48508842778](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48508842778) | PASS |
| Development Packaging | [48508842737](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48508842737) | PASS |
| GUI Font Regression | [48508842853](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48508842853) | PASS |
| Vendor Integrity & GPU | [48508842821](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48508842821) | PASS |
| Native Crossfont | [48508842859](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48508842859) | PASS |
| Wayland Smoke | [48508842818](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48508842818) | PASS |
| Windows Native PDF/OCR | [48508842889](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48508842889) | PASS |
| Linux Native PDF/OCR | [48508842848](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48508842848) | PASS |
| XDG Portal & Theme | [48508842923](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48508842923) | PASS |
| Scoped License Policy | [48508842924](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48508842924) | PASS |
| Linux Secret Service | [48508842879](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48508842879) | PASS |

13 run đã hoàn tất; không cần chờ CI cũ. Hội thoại mới phải kiểm tra lại refs/attempt và evidence, không mặc định áp dụng PASS cho HEAD mới. Trạng thái tác vụ theo dõi tự động không quyết định acceptance.

### 4. Quy trình nghiệm thu T007C.2 (đã hoàn tất; áp dụng lại nếu ref/source thay đổi)

1. Đọc mục này, [Spec Kit tasks](specs/003-deterministic-icon-font/tasks.md), [T007 integration plan](specs/003-deterministic-icon-font/t007-integration.md) và [full tree/history evidence](security/evidence/t007c-full-tree-and-history-review.json).
2. Kết nối GitHub; refetch master, PR #5, integration head và validation head. Xác nhận SHA, hai parent, tree và 13 workflow run ở trên. Nếu refs/source đổi, không tái sử dụng kết quả cũ: rà soát delta và freeze lại trước khi nghiệm thu.
3. Kiểm tra tất cả workflow/job/attempt và log. Nếu còn chạy, ghi trạng thái đúng và không đánh dấu PASS. Nếu FAIL, xác định root cause theo file/dòng, sửa tối thiểu trên nhánh tích hợp/validation riêng, thêm regression test khi phù hợp, commit/push bằng cập nhật fast-forward có kiểm tra head, tạo/freeze lại candidate và chạy đủ CI. Không nới guard hoặc thay pin chỉ để CI xanh.
4. Acceptance: xác minh 106 materialized files, 92 icon + 52 GUI vendor files, exact graph 579/357/413; default/all-features 551/579, cả hai marker `ABT-T007-DEFAULT-METADATA-REJECTED-AS-ALL-FEATURES` và `ABT-T007-METADATA-SCOPE-SEPARATION-PASS`; 140 icon rasterizations, 208 Crossfont checks, TTC, CPU/GPU compile separation, Fira present/old Iced Icons absent; native Wayland, strict Audit/Deny/Gitleaks, scoped license controls, sáu notices và actual package/installer payload, PDF/OCR, portal và Secret Service. Đối chiếu đầy đủ log và evidence; không tính skipped/ignored là test đã chạy.
5. Khi toàn bộ CI kỹ thuật PASS, lưu evidence exact-head (run/job IDs, kết quả, markers, giới hạn) trong `security/evidence/`, cập nhật tasks, plan và mục README này. Hoàn tất T007C kỹ thuật, chuyển sang T008 operator handoff. Không coi synthetic merge là actual PR merge approval/branch protection approval.

### 5. T008 — công việc ưu tiên tiếp theo và các gate không được bỏ qua

T007C technical prerequisite đã PASS. T008 sẵn sàng bàn giao cho operator, chưa có kết quả UAT. Bắt đầu bằng checkout đúng candidate `904fe94`, môi trường Windows/Linux desktop sạch và synthetic data. Ghi nhận từng ô UAT với OS, GPU/driver, SHA, kết quả và bằng chứng đã lọc thông tin nhạy cảm. Thực hiện kiểm thử package độc lập bằng local build có hash xác minh; run packaging 48508842737 có 0 artifact. Rà soát security/native/distribution và human review song song khi có dữ liệu thực. Không đánh dấu bất kỳ ô nào PASS chỉ từ CI.

- [T008 Operator UAT](specs/003-deterministic-icon-font/t008-operator-uat.md) và [Phase 002 runtime UAT](specs/002-dependency-remediation/runtime-uat.md): UAT-01 startup/navigation CPU, UAT-02 native Vietnamese IME, UAT-03 native picker, UAT-04 theme/accessibility/icons/scaling, UAT-05 physical GPU, UAT-06 PDF/OCR, UAT-07 deployment/install/uninstall trên Windows và Linux desktop. Tất cả 14 ô OS/test vẫn NOT RUN; cần bằng chứng thực tế, không suy ra từ CI.
- Kiểm thử độc lập package bằng artifact có hash xác minh hoặc local build; packaging CI trước đây không upload artifact. Dùng synthetic data, không dùng sách thật, key hoặc tunnel public.
- Rà soát native dependency/CVE/sandbox, toàn bộ notice phân phối, independent human code/security/release review và IdP/provider interoperability theo các gate còn tồn tại.
- Tiny-Skia exact archive revision `0ecf60664df7b8ac7d7aef5f7279d5323027f693` vẫn chưa xác minh. Owner đã chấp nhận content-equivalent release `df71aa93b9750b20f45dcc4b2137c6c15488e3ee` và historical attribution cho T007 staging riêng, không phải legal certification, merge hay release approval.
- Trước bất kỳ mainline merge nào, cần kiểm tra actual PR merge SHA, branch rules, exact CI và phê duyệt riêng. Không sửa PR #5, không merge master, không release, không force-push, không xóa nhánh hoặc bỏ gate T008.

T008A.0 preparation completed: [operator preparation](specs/003-deterministic-icon-font/t008-operator-preparation.md) and [blank evidence matrix](security/evidence/t008-operator-preparation.json). Actual hosts, packages and native review remain unexecuted. Next: execute on frozen candidate, record sanitized evidence; T008B remains open.

T008A.1a accepted at 0d168621: 3/3 workflows, 6/6 jobs, 14/14 collector tests, exact candidate positive and wrong-head negative controls. [Evidence](security/evidence/t008a1a-0d168621-ci.json). T008A.1b final technical acceptance at `d4e877938f092ee63f1da57df4133152b91dd9dd`: 3/3 workflows, 6/6 jobs PASS (Rust attempt 2; collector/security attempt 1). Ubuntu APT failure recovered without code/config edits; 83 Linux and 82 Windows workspace tests PASS, five ignored on each OS; collector 14/14 per OS. Documentation commit `82f308823084118419d7bae41933adc0786fa423` also passed 2/2 workflows and 4/4 jobs: Rust 48697889346 and Security 48697889416 (attempt 1). [Final evidence](security/evidence/t008a1b-d4e8779-ci-final.json). No new UAT result; all 14 operator cells and four packages remain NOT_RUN. The next task is T008A operator preflight, independent package verification and actual physical host evidence; do not infer UAT from CI. Documentation-only acceptance records apply to their named tested SHAs; check any new HEAD CI separately, without endlessly recommitting unchanged historical acceptance.

T008A.2a: baseline `24730678523907a1eb0ea00dcba468227d3eb48a` verified 2/2 workflows and 4/4 jobs (48698801634, 48698801625; attempt 1). New standalone [package verifier](tools/t008-package-verifier/README.md) uses 28 exact frozen source pins, bounded read-only ZIP32/TAR.GZ validation and trusted package/binary SHA-256. Installer hash-only and operator-supplied installed-directory static check are distinct; no automatic setup execution. First verifier matrix at dffd799 failed three TAR tests due to an incorrect POSIX magic literal; corrected at 6386a66, both OS then passed 11/11 unit tests and full synthetic/native-format fixtures but failed two Clippy style lints. All four jobs independently resolved byte-identical 3520-byte tool lock (SHA-256 e8a489f9ad90cf1e42398f76575994e797e18ade45b16ef9895cdc34187c9858), 15 registry identities/checksums match frozen application lock. Actual lock is materialized, LF-pinned, and required by locked CI; use both runners' matching rustfmt exports and fix both Clippy diagnostics without suppression. Recheck fresh exact-head locked verifier and security/Rust workflows. [Lock reconciliation](security/evidence/t008a2a-lock-reconciliation.json). No source or policy changes to frozen candidate; no real UAT/package acceptance.

T008A.2a committed-lock review at `89f3c6f40e44448bb9c92f14ac8c15007f559931`: runs 48700375597 and 48700375728 PASS, verifier run 48700375638 FAIL only on Ubuntu job 149698161619 at cargo-deny 0.22.3 invocation (`unexpected argument '--config' found`, exit 2). Both OS 11/11 verifier tests, pinned source/lock, synthetic native archive fixtures and strict Clippy PASS; Windows fmt PASS. Standalone audit ran against 16 packages, then installed Deny successfully; no standalone Deny result, Linux fmt skipped. Correct workflow only: copy exact frozen-approved deny.toml to temporary isolated tool workspace, check byte identity/Git blob, run locked workspace/all-features deny with default config discovery, compare policy/lock unchanged and remove temporary policy. Recheck new exact-head verifier/root Rust/security CI; never waive this gate. [CI review](security/evidence/t008a2a-89f3c6f-ci-review.json). T008A.2b is conditional on technical acceptance; actual operator package checks and all 14 UAT cells remain NOT_RUN.

T008A.2a final technical acceptance at `8ed787260774975d0de6f1e261f852d63546778f`: 3/3 workflows, 6/6 jobs PASS (48701246578, 48701246522, 48701246592, attempt 1), decoded all six logs. Both verifier jobs 11/11, 28 exact source pins, 15 approved registry identities and committed-lock SHA, synthetic native archive regressions, strict Clippy/fmt PASS. Standalone Audit 16 packages, Deny exact policy marker PASS on Linux; root audit 579, root Deny and Gitleaks PASS. [Final evidence](security/evidence/t008a2a-8ed7872-ci-final.json). T008A.2b now has a dedicated hosted CI harness, separately checks out frozen application and accepted verifier, actual locked builds using unchanged packagers, cross-hash and Rust static archive checks, wrong hash controls, trusted locally built Windows installer hash/installed-payload checks, isolated install/help/uninstall and external synthetic sentinel preservation, original packaging/embedded font guards. [Spec](specs/003-deterministic-icon-font/t008-actual-package-testing.md), [preparation evidence](security/evidence/t008a2b-ci-preparation.json). No executable upload or release. Recheck fresh exact-head CI and actual four metadata reports; do not count hosted checks as independent operator custody/physical UAT. Operator 4 packages and 14 cells remain NOT_RUN. No source/lock/policy or frozen ref changes.

T008A.2b.1 review at `ebb6acb42f888f507daed523bd2dec6e9cf42a03`: all 8 logs reviewed; 3/4 workflows, 6/8 jobs PASS. Both real package jobs (48704696922) passed exact checkout, pin/lock, report controls and 11 verifier tests, then failed with `unsafe file or size` immediately before any frozen packager invocation. No actual package report. Source trace identifies the strict check on Cargo's verifier output as the first common suspect; link count was not logged, so Cargo hardlink cause is a hypothesis, not a measured fact at that SHA. Fix: only known output paths beneath exact trusted checkout may be snapshotted into private independent regular files; check source type, size, no symlink/reparse directory chain, identity before/after bounded copy, independently cross-check source and destination hashes. Run verifier from snapshot; collect application binary hashes from the same narrow path rule. All other input files, archives, installer, notices, installed payload and the pinned Rust verifier retain the strict link policy. New selftest creates hardlinked synthetic build output, rejects linked ordinary inputs and wrong path, confirms independent copy, ordinary copy and Unix symlink rejection. Fresh CI and all four actual reports required. [CI review](security/evidence/t008a2b-ebb6acb-ci-review.json). No frozen source/verifier/policy/lock changes; do not advance operator acceptance.

T008A.2b.1 snapshot review at `bfa06eaeb3a5ec84ff9017cbcebe7df4fdde0200`: 2/3 workflows, 5/6 jobs PASS. Linux actual package job 149716547642 PASS; observed Cargo executable link count 2 in all five snapshots, confirming actual hardlinks on this Linux runner. Two validated real reports: headless 6317984 bytes, SHA-256 7c7e2ee236ff5e67ceae7dd146cdbb4ad4cb6a107bafbb58eaae31cd1e64785c, 30 files; desktop 15222206 bytes, SHA-256 f655208a24064bbf92762c914f3ba342e97954efcb8332cc91bff3f321d2862d, 31 files. Original package/CLI/negative controls, source notice hashes, embedded Fira and six icon notices PASS. Windows job 149716548248 failed preflight snapshot selftest with `Cargo output changed`, before packager or installer. Source trace narrows failure to old cross-API lstat/fstat identity comparisons; exact mismatching field was not logged. Remediation uses native Windows GetFileInformationByHandle volume/file-index/size/link count/time/attributes, same-API handle comparison, path metadata unchanged, independent source and copy hashes, bounded copy and distinct file ID. POSIX device/inode check retained. Add handle identity regression for alias, distinct copy and size mutation. [Evidence](security/evidence/t008a2b-bfa06ea-ci-review.json). Historical Linux PASS remains attached to bfa06ea; fresh exact-head both OS and four reports required, not a cross-SHA final acceptance. Operator packages 4/4 and UAT 14/14 remain NOT_RUN. No policy, runtime, frozen source/verifier, lock, master or release changes.

T008A.2b.1 final hosted technical acceptance at `247f978a2bae61057b5f1f02663afaaa1474a552`: 3/3 workflows, 6/6 jobs PASS (48713861880, 48713861878, 48713861870 attempt 1). All six logs reviewed; native Windows volume/file index and POSIX device/inode regressions PASS, eight real build-output snapshots (link count 2), 4/4 validated real package reports (Windows ZIP 30 files, setup actual installed payload 32 files, Linux headless 30 and desktop 31). Independent SHA-256, seven actual archive/setup digest negative controls, two installed-payload negative controls, legacy inventory/CLI and embedded Fira/ABT six notices PASS. Actual local-build Windows install/help/uninstall preserved synthetic external data. Compiler FileVersion raw 0.0.0.0, engine banner Inno Setup 6.7.1. [Final evidence](security/evidence/t008a2b-247f978-ci-final.json). No artifact upload (0), no installer signature/container certification, no reproducibility claim; Linux archive hashes differ from previous build although reported executable hashes match. All evidence is scoped to the named harness SHA. **Next T008A.2b.2:** use [operator runbook](specs/003-deterministic-icon-font/t008-independent-operator-packages.md) with independent fresh local build/custody, accepted Rust verifier and actual isolated target execution. No operator evidence has been supplied; all 4 operator packages and 14 UAT cells remain NOT_RUN. Do not rerun unchanged historical CI merely to replace this acceptance record; check any newer HEAD CI separately. No merge or release authorization.

T008A.2b.2 baseline documentation head `6c00493b8dfbd1dd6714d4ece57e091bd2e68b78`: 2/2 workflows, 4/4 jobs PASS (48716628423, 48716628396, attempt 1), reviewed logs, root 82 Windows/83 Linux tests, 5 ignored each, strict security PASS. Add separate Rust `abt-operator-packages` binary in existing verifier workspace (same lock, shared archive/inventory code; original verifier default retained). Read-only exact frozen preflight, fixed per-build digest capture into exclusive canonical bounded record, externally trusted record SHA-256 and target static inspection with digest negative controls. No automatic package execution/extraction or build; installed payload remains original accepted verifier/manual isolation. Add CI synthetic custody regression and byte comparison of accepted core/lock; preserve all existing gates and run fresh exact-head CI. Windows link-count limitation requires independent single-link verification before extraction/execution. [Guide](tools/t008-package-verifier/OPERATOR.md), [preparation evidence](security/evidence/t008a2b2-operator-tool-preparation.json). Real independent operator packages 0/4, physical UAT 0/14. Do not use companion as accepted tool until its own CI passes; no package upload or merge/release.

T008A.2b.2 initial exact-head `b14810bddfa91b56cd4fdc88c3396aba37891554` review (48726642305, 48726642311, 48726642276, attempt 1): 2/3 workflows, 4/6 jobs PASS; all six logs reviewed. Both verifier jobs passed 15 companion tests (11 shared + 4 companion-specific), 11 original verifier tests, 28 pins, 15 registry identities, exact committed lock, accepted core/lock byte comparison, native format fixtures and all synthetic custody positive/negative controls. Windows job 149785632907 failed Strict Clippy at operator.rs:212 (`needless_bool`, because Unix-only identity block is compiled out); formatting skipped. Linux job 149785633241 passed Strict Clippy and standalone Audit (16 packages)/Deny with exact policy marker, then failed Rustfmt on operator.rs only. Apply matching Windows/Linux actual Rustfmt export of operator.rs (19696 bytes, reconciled against original ignoring only formatting/trailing delimiters); rewrite unchanged metadata predicate as common length/modified equality plus Unix device/inode/link-count equality, using cfg-specific functions. Windows retains exactly the existing size/time checks and documented independent NTFS single-link requirement. No lint suppression, no new dependencies, original verifier/parser/inventory/pins/locks and all workflows/policies unchanged. [CI review](security/evidence/t008a2b2-b14810b-ci-review.json). The required fresh exact-head gates were subsequently satisfied at ea15979; see final acceptance below. Original accepted verifier and manual operator runbook remain available; do not infer physical tests. Operator packages 0/4, UAT 0/14.

T008A.2b.2 final technical acceptance at `ea15979b6b9e8c305fd2dd8b87288b23cec83a10`: runs 48735704199, 48735704213, 48735704186 attempt 1, 3/3 workflows and 6/6 jobs PASS. All six decoded logs reviewed; 26 verifier/companion test executions per OS (11 original + 15 companion, including shared tests), 82 Windows/83 Linux root tests, 10 ignored root executions total; 217 PASS executions, zero failures. Both OS strict Clippy/fmt, native format and four synthetic custody kinds, accepted core/lock byte comparison, 28 source pins and 15 registry identities PASS. Linux standalone Audit 16 dependencies and exact policy Deny marker PASS; root Audit 579, Deny default/GPU, Gitleaks and unchanged license/vendor policy PASS. [Final evidence](security/evidence/t008a2b2-ea15979-ci-final.json). No further source, dependency or workflow changes required. Pin companion to this exact SHA/tree for operator use; original installed-payload verifier remains 8ed7872, frozen application remains 904fe94. Independent per-build hashes, record custody, isolated target execution and manual NTFS single-link checks required. All four operator packages and 14 UAT cells remain NOT_RUN until actual evidence. Hosted 4/4 at 247f978 remains historical evidence; synthetic tests are not operator results. Docs-only handoff CI is separate. No master merge/release.

### 6. Evidence và các pin kỹ thuật

| Hồ sơ | Đường dẫn |
|---|---|
| Owner approval | [t007-human-acceptance.json](security/evidence/t007-human-acceptance.json) |
| Exact materialization | [t007a-verified-materialization-index.json](security/evidence/t007a-verified-materialization-index.json) |
| Permanent vendor import | [t007b-materialization-and-import.json](security/evidence/t007b-materialization-and-import.json) |
| Committed CI PASS | [t007b2c-0d05066-ci.json](security/evidence/t007b2c-0d05066-ci.json) |
| Full proposed-merge review | [t007c-full-tree-and-history-review.json](security/evidence/t007c-full-tree-and-history-review.json) |
| Proposed-merge CI progress (historical) | [t007c-904fe94-ci-progress.json](security/evidence/t007c-904fe94-ci-progress.json) |
| Proposed-merge final acceptance | [t007c-904fe94-ci-final.json](security/evidence/t007c-904fe94-ci-final.json) |
| T008A.1b CI rerun (historical) | [t008a1b-d4e8779-ci-rerun.json](security/evidence/t008a1b-d4e8779-ci-rerun.json) |
| T008A.1b final acceptance | [t008a1b-d4e8779-ci-final.json](security/evidence/t008a1b-d4e8779-ci-final.json) |
| T008A.2a final technical acceptance | [evidence](security/evidence/t008a2a-8ed7872-ci-final.json) |
| T008A.2b.1 hosted real package final acceptance | [evidence](security/evidence/t008a2b-247f978-ci-final.json) |
| T008A.2b.2 final companion CI acceptance | [evidence](security/evidence/t008a2b2-ea15979-ci-final.json) |
| T008A.2b.2 initial CI review / lint-format remediation | [evidence](security/evidence/t008a2b2-b14810b-ci-review.json) |
| T008A.2b.2 operator custody tool implementation | [guide](tools/t008-package-verifier/OPERATOR.md), [evidence](security/evidence/t008a2b2-operator-tool-preparation.json) |
| T008A.2b.2 independent operator handoff | [runbook](specs/003-deterministic-icon-font/t008-independent-operator-packages.md) |
| T008A.2b Linux reports / Windows identity review | [evidence](security/evidence/t008a2b-bfa06ea-ci-review.json) |
| T008A.2b initial CI review / snapshot fix | [evidence](security/evidence/t008a2b-ebb6acb-ci-review.json) |
| T008A.2b real package CI preparation | [spec](specs/003-deterministic-icon-font/t008-actual-package-testing.md), [evidence](security/evidence/t008a2b-ci-preparation.json) |
| T008A.2a committed-lock CI review | [evidence](security/evidence/t008a2a-89f3c6f-ci-review.json) |
| T008A.2a lock reconciliation | [evidence](security/evidence/t008a2a-lock-reconciliation.json) |
| T008A.2a implementation | [spec](specs/003-deterministic-icon-font/t008-package-verifier.md), [evidence](security/evidence/t008a2a-implementation.json) |
| Spec, plan, tasks | [Spec 003](specs/003-deterministic-icon-font/spec.md), [plan](specs/003-deterministic-icon-font/plan.md), [tasks](specs/003-deterministic-icon-font/tasks.md) |

Cargo.lock: 146828 bytes; SHA-256 `982f589e909363f90e2fb65506f854254fbf95fb5c9c7fc5cd2b13b00556d8d3`; đúng ba registry-to-path transitions: iced_graphics 0.14.0, iced_tiny_skia 0.14.1, iced_wgpu 0.14.0. Font ABT UI Icons: 16920 bytes; SHA-256 `ac2231ef8e7cf59cf511418935bbeb232f073eaff583479aa2d493723c5735e4`. Giữ nguyên deny.toml và exact metadata fingerprints trong evidence; không chạy generate-lockfile/bootstrap tùy tiện trên baseline đã nghiệm thu.

### 7. Prompt dùng khi mở hội thoại mới

> Kết nối GitHub repository learn-rust-with-me/ai-book-translator-rust. Đọc README.md trên nhánh integration/t007-permanent-icon-vendor, mục CURRENT DEVELOPMENT PLAN (ABT-CONTINUATION), và tiếp tục đúng checkpoint hiện hành theo Spec Kit. Kiểm tra GitHub Actions thật, tự sửa lỗi nếu có, commit/push trên nhánh riêng, lưu evidence và cập nhật lại mục bàn giao trong README sau mỗi giai đoạn. Không hỏi lại thông tin đã có trong repository. Không merge master, thay đổi PR #5 hoặc release nếu chưa được phê duyệt riêng; giữ toàn bộ gate T008.

**Quy tắc duy trì:** mỗi phiên phát triển cập nhật chính block ABT-CONTINUATION này (checkpoint, branch/SHA, workflow IDs, PASS/FAIL/BLOCKED, ưu tiên tiếp theo, links evidence). Không chỉ nối thêm checkpoint xuống cuối README. Giữ lịch sử bên dưới để truy vết và không biến snapshot CI thành phê duyệt release.


**Windows operator harness:** Hosted technical CI accepted at `72021b300a48bca270d2fc07f42ac64f30c6d6cd`: runs 48757852665, 48757852633, 48757852634, 3/3 workflows and 5/5 jobs PASS. Five decoded logs checked; actual hosted build/capture and separate-directory inspect, 30-file portable, installer hash-only, three digest controls, wrong record digest and wrong candidate rejection, unchanged tracked files. Root tests 82 Windows/83 Linux, five ignored each; strict Audit/Deny/Gitleaks PASS. Same runner is not independent operator custody. Actual packages 0/4, UAT 0/14; no installer execution by this harness, no merge/release. Node.js 20 deprecation warning retained. [Final evidence](security/evidence/t008a2b2-72021b3-windows-harness-ci-final.json); [Spec Kit and PowerShell usage](specs/003-deterministic-icon-font/t008-windows-operator.md). Build/capture and target inspect are separate; no automatic installation or physical UAT acceptance. Checkpoint remains `T008A2B2_WAITING_OPERATOR_PACKAGE_EVIDENCE`.

**Linux operator harness:** Đã nghiệm thu kỹ thuật trên GitHub Actions tại `05cf6d47f4942a18c618ca9405d34e8ab603b43b` (49204247008, 49204246955, 49204246878) và baseline `fbf722c4b9b5fd81236d392187fcf57703a8738f` (49203998882, 49203998918). 5/5 workflow, 10/10 job PASS. Headless 30 tệp, Desktop 31 tệp. [Bằng chứng và cảnh báo](security/evidence/t008a2b2-05cf6d4-linux-harness-ci-final.json) · [Bash](specs/003-deterministic-icon-font/t008-linux-operator.md). Cùng runner, chỉ xác minh tĩnh.

<!-- ABT-CONTINUATION:END -->

---

## Lịch sử phát triển và hướng dẫn theo phiên bản (không phải checkpoint hiện hành)

**Mã nguồn chưa xác nhận biên dịch.** Đọc [DEPLOYMENT.md](DEPLOYMENT.md) và [DEPLOYMENT-REPORT.md](security/DEPLOYMENT-REPORT.md). Bản này thêm Doctor, host CPU/RAM monitor, giới hạn nhận việc theo RAM, thống kê token do provider báo, backup/restore từng sách với SHA-256, benchmark SQLite, script build/package Windows + Linux headless và systemd unit mẫu. Không kèm EXE/DLL/installer đã build. Dừng các worker và sao lưu `work/` trước khi nâng cấp.

Windows: `cargo generate-lockfile` (lần đầu), `cargo fmt --all`, `cargo check --workspace --locked`, `cargo test --workspace --locked`, `cargo build --workspace --locked`, `cargo run -p translator-desktop --locked`. Hoặc `./scripts/build-windows.ps1 -BootstrapLock -Format`. Ubuntu headless: `bash scripts/build-linux.sh --headless --bootstrap-lock --format`. Chỉ tạo artifact nếu build/test thành công. Kiểm tra môi trường: `cargo run -p ai-book-translator --locked -- doctor`.

Các mục dưới là lịch sử hướng dẫn những tính năng cũ; version hiện tại 0.9.5. Không tự động kích hoạt cloud, upload dữ liệu hay mở tunnel.

---

# v0.9.0 — Professional Workspace (Development Release)

**Ban phat trien:** xem [WORKSPACE.md](WORKSPACE.md) de biet cach su dung va gioi han. Mo thu vien (Alt+2), chon `Mo khong gian hieu dinh`; Alt+9 mo lai workspace. Cac nut tren giao dien co dau tieng Viet. Viewer dung PDFium native 7350, chi render mot trang moi lan. Editor chi sua khoi da dich, luu revision SQLite, kiem tra token, active lease va QA. PDF da xuat duoc doi ten thanh ban luu tru truoc khi commit; can xuat lai sau hieu dinh. Dung tat ca worker va MCP truoc khi sua. Sao luu work/ truoc khi nang cap.

```powershell
cargo generate-lockfile
cargo fmt --all
cargo check --workspace --locked
cargo test --workspace --locked
cargo build --workspace --locked
cargo run -p translator-desktop --locked
```

Kiem thu editor khong can API key: `cargo test -p ai-book-translator --test workspace_review --locked`. Chua chay Cargo trong moi truong dong goi. Xem [WORKSPACE-REPORT.md](security/WORKSPACE-REPORT.md). Cac phan ben duoi la huong dan lich su cho tinh nang da co; version hien tai la 0.9.0.

---

# AI Book Translator v0.8.5 — Translation Intelligence (development preview)

Ứng dụng Rust + Iced dịch sách PDF Anh → Việt, quản lý nhiều sách, lưu checkpoint SQLite và kết nối Ollama, OpenAI, Gemini, Claude hoặc ChatGPT Workspace qua MCP. Giữ năm giao diện, runtime Design System, thư viện bìa PDF, hàng đợi nhiều sách bền vững và Tunnel Manager của v0.6.2 đã vá lỗi PDF/ToUnicode CMap.

**Trạng thái:** bản mã nguồn thử nghiệm, chưa được xác nhận biên dịch và chưa qua kiểm định bảo mật thực tế. Không triển khai public với tài liệu riêng tư trước khi hoàn thành [SECURITY-CHECKLIST](security/SECURITY-CHECKLIST.md). Không có Python runtime. Native PDFium, Tesseract OCR và chương trình ngrok/cloudflared cài riêng khi cần.

## 1. Nâng cấp từ v0.7.5, v0.7.0 hoặc v0.6.2 đã vá lỗi

1. Dừng dịch, MCP và tunnel; đóng ứng dụng. Sao lưu toàn bộ thư mục `work/` và file cấu hình JSON cũ. Đóng cả các phiên CLI, dịch vụ cũ.
2. Giải nén ZIP vào thư mục mới hoặc ghi đè mã nguồn sau khi sao lưu. Chép lại `work/`, `native/pdfium.dll` (hoặc shared library phù hợp), `appearance.json`, `theme-registry.json`, `dashboard-layout.json`, `desktop-settings.json`, `engine-settings.json` nếu có. Kiểm tra lại đường dẫn backend trong GUI nếu thư mục thay đổi.
3. Không chạy executable phiên bản khác chung một checkpoint. Từ v0.7.0, backend tự tạo bảng `block_leases` khi cấp phát/lưu lần đầu; không xóa bảng `blocks` hoặc bản dịch đã lưu.
4. Nếu đã kết nối plugin ChatGPT, cập nhật danh sách tool và Agent Instructions từ `agent-instructions.md`: `get_next_chunks` giờ cấp lease và `save_translation` bắt buộc `lease_token`. Cấu hình lại plugin nếu cache schema cũ.

### Windows / PowerShell

Cài Rust stable (rustup), Visual Studio Build Tools C++ Desktop Development và Windows SDK. Mở PowerShell tại project.

```powershell
rustup update stable
rustup component add rustfmt clippy
cargo --version
cargo generate-lockfile
cargo fmt --all
cargo check --workspace --locked
cargo test --workspace --locked
cargo build --workspace --locked
cargo run -p translator-desktop --locked
```

Nếu đã có `Cargo.lock` từ bản cũ, có thể dùng `cargo check --workspace` một lần để cập nhật dependency, rồi kiểm tra diff lockfile và dùng `--locked` cho các lần sau. ZIP không chứa Cargo.lock được tạo mới vì môi trường đóng gói không có Cargo. Không xóa lockfile đã kiểm định. Kiểm tra đúng hai file `target/debug/ai-book-translator.exe` và `target/debug/translator-desktop.exe`. Chỉ một lệnh Cargo tại một thời điểm để tránh file lock. Không cần `cargo clean` khi cập nhật bình thường.

### Ubuntu (desktop)

```bash
sudo apt update
sudo apt install build-essential pkg-config libdbus-1-dev libxkbcommon-dev libwayland-dev libx11-dev libfontconfig1-dev libgtk-3-dev fonts-dejavu-core
rustup update stable
rustup component add rustfmt clippy
cargo generate-lockfile
cargo fmt --all
cargo check --workspace --locked
cargo test --workspace --locked
cargo build --workspace --locked
cargo run -p translator-desktop --locked
```

Linux headless: chạy backend CLI, không cần mở Iced. Secret Service cần phiên D-Bus/kho bí mật hoạt động; có thể dùng biến môi trường từ cấu hình dịch vụ riêng nếu không có GUI. Không chạy bằng root.

## 1A. Tính năng v0.8.0 — PDF scan và chỉ mục tài liệu

- Bổ sung OCR tùy chọn chạy cục bộ qua Tesseract CLI, không gửi ảnh sang AI.
- `document.json` cho sách nhập mới: số trang, loại khối, nguồn trích xuất, tọa độ OCR, checksum và cảnh báo. Các checkpoint cũ tiếp tục dùng được; không tự phân đoạn lại bản dịch đã lưu.
- Hàng đợi và MCP chỉ nhận các khối chưa lưu. Mã nguồn có fence rõ ràng trong lớp text gốc được lưu nguyên văn; ứng viên code/table/formula cần đối chiếu, không tự bỏ qua.
- PDF mới giữ các trang gốc, thêm trang dịch có heading, dàn dòng và bookmark tiếng Việt. Cần đối chiếu OCR và bố cục trước khi dùng như bản dịch hoàn chỉnh.
- Thư viện hiển thị số trang, số trang OCR, số khối giữ nguyên, cảnh báo cần kiểm tra và nút mở chỉ mục JSON.

**Windows PowerShell:** cài Tesseract 5 từ nguồn tin cậy, đảm bảo có ngôn ngữ `eng`, và cài PDFium như hướng dẫn bên dưới. Đổi đường dẫn nếu nơi cài khác:

```powershell
$env:BOOK_OCR_EXECUTABLE = "C:/Program Files/Tesseract-OCR/tesseract.exe"
$env:BOOK_OCR_LANG = "eng"
# Chỉ cần nếu Tesseract không tìm thấy tessdata mặc định:
# $env:BOOK_OCR_TESSDATA = "C:/Program Files/Tesseract-OCR/tessdata"
& $env:BOOK_OCR_EXECUTABLE --list-langs
cargo run -p translator-desktop
```

Import file `tests/fixtures/mixed-document.pdf` để thử OCR mà không cần AI key. Với sách mới, kiểm tra:

```powershell
cargo run -p ai-book-translator -- --work work/book pdf-report
```

OCR chỉ chạy khi cả lopdf và PDFium không trích xuất được lớp text hợp lệ. Chưa nhận diện chính xác trang có một ít text nhưng phần còn lại là ảnh. Không tự bỏ qua trang scan rỗng hoặc chỉ có hình; cần kiểm tra hoặc xử lý bản sao trước khi nhập. Để tắt OCR, dùng `Remove-Item Env:BOOK_OCR_EXECUTABLE -ErrorAction SilentlyContinue` và khởi động lại GUI.

## 2. PDFium và thư viện sách

Thư viện Iced cho phép chọn nhiều PDF, hiển thị bìa trang đầu, tiến độ riêng mỗi cuốn, tìm kiếm/lọc/phân trang, dịch các sách đã chọn theo thứ tự và mở PDF gốc/bản dịch. Bìa cache `cover-v1.png` trong mỗi checkpoint. Nếu thiếu PDFium, hiển thị placeholder; một số sách lỗi CMap cần PDFium để đăng ký được.

Xem [native/README.md](native/README.md). `pdfium-render = 0.8.36` theo dependency hiện tại; sử dụng thư viện PDFium tương thích, tải từ nguồn đáng tin, kiểm tra checksum/chữ ký do nhà cung cấp công bố và kiến trúc máy. Đặt DLL trong `native/pdfium.dll` trên Windows hoặc `native/libpdfium.so` trên Linux. Có thể khai báo đường dẫn tuyệt đối `BOOK_PDFIUM_LIBRARY`. Không tự tải DLL hoặc tìm DLL qua PATH hệ thống trong backend.

Chọn **Thư viện sách (Alt+2)**, thêm các file PDF. Có thể giữ thư mục cha `work/` cho toàn bộ thư viện. Font PDF mặc định trên Windows: `C:/Windows/Fonts/arial.ttf`, trên Ubuntu: `/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf`. Font phải có TrueType outlines và dấu tiếng Việt.

Giới hạn: PDF 256 MiB, 5.000 trang, văn bản trích xuất 64 MiB, 100.000 khối, chỉ mục 32 MiB. Import/build thông thường 300 giây, tạo bìa 45 giây. Nếu bật OCR, thời hạn import 3.600 giây và OCR mỗi trang tối đa 45 giây. Từ chối một số active content đã biết; chưa có OS sandbox/hard RAM limit. Xem [PDF-ENGINE.md](PDF-ENGINE.md) để cấu hình OCR, phân loại khối, kiểm tra chỉ mục và bookmark. PDF vẫn xen kẽ trang gốc và trang dịch có dàn dòng cải tiến; không bảo đảm tái tạo bố cục hoặc nhận diện tất cả mã nguồn/công thức/bảng.

CLI mẫu:

```powershell
cargo run -p ai-book-translator -- --work work/book init --input book.pdf --font "C:/Windows/Fonts/arial.ttf" --glossary glossary.example.txt
cargo run -p ai-book-translator -- --work work/book status
cargo run -p ai-book-translator -- --work work/book cover
```

Thư mục `work/book` phải chưa tồn tại khi đăng ký sách mới. Import thành công mới publish checkpoint. Không tạo `config.json` hoặc `state.sqlite` thủ công. Đọc lỗi chi tiết trong GUI hoặc terminal. Nếu mất điện trong khi import, thư mục `.pdf-import-*` có thể còn sót; chỉ dọn sau khi chắc chắn không có worker đang chạy.

## 3. Bảo vệ API Key bằng OS Keyring

`secrets set` nhập bí mật bằng prompt ẩn và lưu qua Windows Credential Manager / Linux Secret Service / macOS Keychain. `secrets status` chỉ hiển thị tên và có/không; không in giá trị. `secrets delete` xóa khỏi keyring, không thu hồi key ở nhà cung cấp. Biến môi trường nếu tồn tại sẽ được ưu tiên. Không có fallback ghi key ra file JSON hoặc SQLite.

```powershell
cargo run -p ai-book-translator -- secrets set GEMINI_API_KEY
cargo run -p ai-book-translator -- secrets status GEMINI_API_KEY
cargo run -p ai-book-translator -- secrets delete GEMINI_API_KEY
```

Tên được hỗ trợ: `OPENAI_API_KEY`, `GEMINI_API_KEY`, `ANTHROPIC_API_KEY`, `BOOK_OAUTH_CLIENT_SECRET`, `NGROK_AUTHTOKEN`, `TUNNEL_TOKEN`. Thay tên ở lệnh trên tùy provider. Chỉ xóa key khi bạn thực sự muốn xóa. Không nhập key vào command bar Iced hoặc chat. Không dán key vào đối số dòng lệnh. Ngrok cũng có thể dùng cấu hình riêng đã thiết lập bằng CLI của ngrok; việc bảo vệ cấu hình/log của ứng dụng bên thứ ba vẫn thuộc trách nhiệm người vận hành.

## 4. Dịch bằng AI Local / Cloud API

Vào **Cấu hình AI (Alt+3)**, chọn provider và model ID thực tế. Mặc định thử 5 lượt nhận khối/job. Xóa giới hạn lượt nhận và HTTP attempts để dịch đến hết. Với cloud, tích vào xác nhận gửi nội dung sách tới provider. Consent chỉ dùng trong phiên hiện tại; đổi model/provider cần đồng ý lại. Không tự chuyển model/provider, không cần MCP hoặc tunnel khi chạy direct worker.

| Provider | Điều kiện |
|---|---|
| Ollama | Chạy Ollama server và model đã tải, không cần key |
| OpenAI | OPENAI_API_KEY tại https://platform.openai.com/api-keys |
| Gemini | GEMINI_API_KEY tại https://aistudio.google.com/apikey |
| Claude | ANTHROPIC_API_KEY tại https://console.anthropic.com/ |
| ChatGPT Workspace | MCP + external OAuth + lịch/phiên Agent do Workspace hỗ trợ; không dùng Platform API key |

Ví dụ Ollama (Windows/Ubuntu):

```bash
ollama pull qwen2.5:7b
cargo run -p ai-book-translator -- --work work/book translate --engine ollama --model qwen2.5:7b --max-chunks 5
```

Với Ubuntu server không GPU/RAM 16 GB: thử một model phù hợp tài nguyên, một worker. Nếu Ollama chạy trên server khác, ưu tiên SSH forwarding:

```bash
ssh -N -L 11434:127.0.0.1:11434 user@your-server
```

Sau đó vẫn dùng `http://127.0.0.1:11434` trên máy desktop. Mặc định backend chỉ nhận IP loopback (không dùng hostname `localhost` để tránh resolution bất ngờ). Nếu dùng remote HTTPS do bạn quản lý, phải đồng ý trên GUI hoặc dùng `--allow-remote-ollama --local-url https://ai.example.com`. Không cho phép remote HTTP. Không mở Ollama không xác thực ra Internet.

Ví dụ cloud (model ID thay bằng model thật được tài khoản hỗ trợ):

```powershell
cargo run -p ai-book-translator -- secrets set GEMINI_API_KEY
cargo run -p ai-book-translator -- --work work/book translate --engine gemini --model YOUR_GEMINI_MODEL_ID --allow-cloud --max-chunks 5
```

Tương tự `--engine openai` hoặc `--engine claude` và key tương ứng. `--allow-cloud` là xác nhận gửi nội dung sách cho dịch vụ đó; không bỏ cờ kiểm tra trong mã nguồn. Khi chưa đặt giới hạn số khối, worker tự lặp tới hết hoặc dừng với lỗi. Khi tất cả khối đã dịch thành công, hệ thống tự xuất PDF. Lệnh translate cũ chỉ giới hạn số khối đã lưu trong phiên. Dùng jobs để có ngân sách bền vững theo lượt nhận khối và HTTP attempts; chưa có hard cap theo USD. Dừng hoặc khởi động lại không xóa bản dịch đã lưu.

## 5. Lease, khôi phục tiến trình và chống dịch trùng

Bảng `block_leases` được tạo tự động trên checkpoint cũ. MCP reserve 15 phút; direct worker reserve 60 phút. Mỗi reservation có `lease_token` riêng và hết hạn để tránh một worker cũ ghi kết quả lên nhiệm vụ đã được cấp lại. Lưu kết quả bằng transaction, không ghi đè bản dịch có sẵn. Khi timeout hoặc lỗi API, worker thử giải phóng lease của nó; khi bị kill/mất điện, lease hết hạn mới tự cấp lại. Việc gửi API có thể lặp sau expiry; không cam kết exactly-once billing.

Nếu cần tiếp tục ngay sau khi dừng đột ngột, **dừng tất cả worker và MCP (kể cả máy khác)**, sau đó chỉ reset lease chưa lưu:

```powershell
cargo run -p ai-book-translator -- --work work/book release-leases --confirm-all-workers-stopped
cargo run -p ai-book-translator -- --work work/book status
```

Lệnh này không xóa bản dịch đã lưu. Không dùng trong khi còn worker hoạt động. Từ v0.7.5, scheduler ghi receipt cho lease của chính job trước khi gửi API. Sau sự cố, lần chạy scheduler tiếp theo lấy khóa độc quyền của thư viện, giải phóng đúng lease đã ghi nhận và khôi phục job. Không cần reset toàn bộ lease trong trường hợp bình thường. Khoảng gián đoạn giữa lúc reserve và lúc ghi receipt vẫn phải chờ lease hết hạn.

## 5A. Hàng đợi dịch bền vững (v0.7.5)

### Quy trình trên Iced (Windows/Linux)

1. **Thư viện sách (Alt+2):** chọn một hoặc nhiều PDF đã đăng ký, kiểm tra bìa và checkpoint.
2. **Cấu hình AI (Alt+3):** chọn Ollama/OpenAI/Gemini/Claude, model và endpoint hợp lệ; xác nhận gửi sách nếu dùng cloud hoặc remote HTTPS. Giới hạn khối và HTTP attempts là ngân sách **mỗi job**, được lưu khi enqueue. Để trống cả hai để tự chạy đến hết sách. Mặc định vẫn thử 5 lượt nhận khối; không tự đặt lại khi resume.
3. Từ Thư viện, nhấn **Dịch các sách đã chọn** hoặc từ Cấu hình AI nhấn **Thêm job và chạy**. Mọi job được lưu trong một transaction trước khi khởi chạy backend. Nếu một cuốn đã có job hoạt động, toàn bộ lần enqueue mới bị từ chối; dùng job cũ hoặc hủy nó trước. Mỗi checkpoint/SHA-256 sách chỉ có một job chưa kết thúc.
4. Vào **Hàng đợi (Alt+8)**: xem trạng thái, model, số lượt nhận, HTTP attempts, phần trăm checkpoint và PDF. Dữ liệu cập nhật khoảng 3 giây. Các job lịch sử hiển thị tiến độ checkpoint hiện tại, không phải ảnh chụp tiến độ tại thời điểm job kết thúc.
5. **Tạm dừng** hoặc **Tạm dừng tất cả** ngừng nhận việc mới tại ranh giới an toàn. HTTP đang gửi hoặc PDF worker đang chạy có thể hoàn tất trước; không hủy khoản phí đã phát sinh. **Hủy job** là trạng thái cuối, không xóa bản dịch. Nếu PDF đã được xuất thành công trong lúc yêu cầu dừng, trạng thái cuối là completed.
6. **Đưa về hàng đợi** (Resume) áp dụng cho paused/failed. Nếu cấu hình hiện tại khác job, nhấn **Dùng cấu hình job** và xác nhận quyền gửi dữ liệu lại. Nhấn **Chạy / khôi phục hàng đợi** nếu runner đã thoát. Resume không đặt lại ngân sách. Job limited/cancelled đã kết thúc; tạo job mới để dịch phần còn lại, sau khi kiểm tra ngân sách mới.
7. Khi đóng GUI, tiến trình scheduler do GUI tạo bị dừng như trước. SQLite giữ job và khối đã lưu. Lần khởi chạy scheduler kế tiếp khôi phục trạng thái interrupted; không tự gửi dữ liệu ngay khi mở app. Để chạy độc lập khi đóng GUI, sử dụng CLI riêng như dưới đây.

### CLI headless

`--work work/book` chọn thư viện **cha `work/`**, không bắt buộc có checkpoint tên `book` khi dùng `jobs list/run`. Dùng `--book` nhiều lần với các `book_key` đã tồn tại (tên thư mục con trực tiếp). Nếu bỏ `--book`, enqueue dùng tên cuối của `--work`. Các lệnh dưới đây giả định `work/rust-atomics` và `work/linux` đã được đăng ký; thay tên bằng tên thật của bạn.

```powershell
# Tạo job cho hai sách, dịch đến hết bằng Ollama (không giới hạn attempts)
cargo run -p ai-book-translator -- --work work/book jobs enqueue --book rust-atomics --book linux --engine ollama --model qwen2.5:7b
# Xem job ID
cargo run -p ai-book-translator -- --work work/book jobs list
# Tự động khôi phục và xử lý mọi job phù hợp rồi thoát
cargo run -p ai-book-translator -- --work work/book jobs run --engine ollama --model qwen2.5:7b
```

Ví dụ thử API với ngân sách tối đa 5 lượt nhận khối và 10 lần gọi ở tầng ứng dụng cho **mỗi sách**:

```powershell
cargo run -p ai-book-translator -- secrets set GEMINI_API_KEY
cargo run -p ai-book-translator -- --work work/book jobs enqueue --book rust-atomics --engine gemini --model YOUR_GEMINI_MODEL_ID --max-chunks 5 --max-requests 10 --allow-cloud
cargo run -p ai-book-translator -- --work work/book jobs run --engine gemini --model YOUR_GEMINI_MODEL_ID --allow-cloud
```

Cloud phải được đồng ý **khi tạo job và khi chạy runner**. GUI luôn lọc theo provider/model/URL hiện chọn; CLI `jobs run` không có filter chỉ nhận các job được quyền theo cờ launch (mặc định Ollama loopback; nếu chủ động dùng `--allow-cloud` thì có thể chạy mọi cloud job đã đồng ý). Remote Ollama yêu cầu cờ `--allow-remote-ollama` cả hai bước và HTTPS. URL matching là chuỗi chính xác đã lưu, không tự thay đổi endpoint/provider.

Thao tác trong terminal khác (thay `1` bằng ID từ `jobs list`):

```powershell
cargo run -p ai-book-translator -- --work work/book jobs pause 1
cargo run -p ai-book-translator -- --work work/book jobs resume 1
cargo run -p ai-book-translator -- --work work/book jobs cancel 1
cargo run -p ai-book-translator -- --work work/book jobs pause-all
```

Khi runner đã thoát, chạy lại `jobs run` để xử lý các job đã resume. Chạy liên tục trên Ubuntu headless:

```bash
cargo build -p ai-book-translator --release
# Chạy trong tmux hoặc dịch vụ unprivileged do bạn cấu hình
./target/release/ai-book-translator --work work/book jobs run --engine ollama --model qwen2.5:7b --watch
```

`--watch` chờ 3 giây khi không còn job phù hợp, nhận thêm job mới; Ctrl+C dừng tiến trình, lần chạy tiếp theo khôi phục. Không tự cài service hoặc tự khởi động theo OS. Khi provider/lỗi job thất bại, circuit breaker dừng runner, còn job queued giữ nguyên; kiểm tra lỗi, resume job và chạy lại. Không tự restart với cấu hình dịch vụ làm mất ý nghĩa circuit breaker (nếu dùng systemd, có thể chọn `Restart=on-abnormal`, không `always`). GUI không dùng watch và không tự mở runner khi khởi động app.

### Trạng thái và lưu trữ

| State | Ý nghĩa |
|---|---|
| queued | Chờ đúng runner |
| running | Job đã được nhận; nếu tiến trình mất đột ngột, đây có thể là trạng thái cũ đang chờ recovery |
| paused | Tạm dừng, cần resume; cũng dùng nếu các khối còn lại đang được worker khác giữ lease |
| failed | Lỗi, circuit breaker dừng runner; resume thủ công |
| limited | Hết ngân sách durable; tạo job mới nếu muốn tiếp tục |
| cancelled | Hủy job, giữ checkpoint |
| completed | Đã lưu đủ khối và xác nhận PDF được tạo |

- `work/scheduler.sqlite`: job, trạng thái, tham số provider, ngân sách và lease receipt riêng tư. Không chứa API key hoặc nội dung sách. Chỉ status job (không receipt/token) được xuất bởi `jobs list`, tối đa 1000 active + lịch sử gần nhất trong 1200 dòng.
- `work/scheduler-lock.sqlite`: khóa ghi SQLite riêng, giữ suốt runner. Một scheduler tuần tự cho mỗi thư viện trên ổ đĩa local. Không xóa hoặc đổi tên file khi còn tiến trình. Không sử dụng trên thư mục chia sẻ mạng/NAS hoặc đồng bộ cloud đang hoạt động.
- `work/<book_key>/state.sqlite`: dữ liệu bản dịch và lease từ v0.7.0, không cần dịch lại. Mỗi lần ghi API attempt/receipt dùng transaction, trước `send()`. Nếu crash, ngân sách giữ nguyên; có thể đếm dư một attempt chưa gửi, tránh vượt giới hạn do khởi động lại. Đây là số lần gọi tầng ứng dụng (có retry), **không phải số tiền USD hoặc bảo đảm chính xác số lần provider tính tiền**. Không thể đảm bảo exactly-once billing nếu API đã nhận request nhưng tiến trình chết.
- Lệnh `translate` cũ và MCP không sử dụng ngân sách scheduler. Không chạy chung nếu muốn kiểm soát tổng chi phí; lease vẫn chống ghi đè nhưng không ngăn tất cả việc gọi API trùng khi TTL hết hạn. GUI ngăn chạy đồng thời MCP do GUI quản lý và direct runner. Chỉ điều phối trực tiếp bốn provider, không tự kích hoạt ChatGPT Workspace; sử dụng Agent/lịch Workspace như trước.
- Tài nguyên: 1 worker mỗi thư viện, chưa có worker pool/hard CPU-RAM quota, chưa có đo token/USD trực tiếp. PDF engine v0.8.0 có OCR tùy chọn; không thay đổi ngân sách scheduler. Một job bị lỗi/lease ngoài có thể cần người dùng xử lý thay vì retry vô hạn.

### Kiểm thử v0.7.5

```powershell
cargo test -p task-scheduler
cargo test -p ai-book-translator --test scheduler_cli
cargo test --workspace --locked
```

Các test mới dùng dữ liệu text tổng hợp và HTTP mock trên loopback, không gọi AI trả phí. Xem [SCHEDULER.md](SCHEDULER.md) và [SCHEDULER-REPORT.md](security/SCHEDULER-REPORT.md) cho invariant, kiểm tra đã thực hiện và giới hạn.

## 6. MCP cục bộ và OAuth

### Local diagnostics (không gửi nội dung sách)

```powershell
$env:BOOK_AUTH_MODE = "local"
cargo run -p ai-book-translator -- --work work/book serve --port 8765
```

Mở terminal khác:

```powershell
curl.exe http://127.0.0.1:8765/health
curl.exe -i http://127.0.0.1:8765/mcp -H "Content-Type: application/json" --data '{"jsonrpc":"2.0","id":1,"method":"ping"}'
```

`/health` xác nhận service, version và `local_diagnostics_only`. `ping`, `initialize`, `tools/list` có thể dùng để kiểm tra giao thức. **Từ v0.7.0, mọi tools/call trong local mode trả 403**, không phải lỗi. Không mở tunnel cho chế độ này. Dùng OAuth để truy cập sách, hoặc chạy AI direct qua CLI/GUI.

### OAuth (ChatGPT Workspace)

MCP resource server sử dụng nhà cung cấp OAuth bên ngoài đã cấu hình Authorization Code + PKCE, metadata discovery, resource audience và RFC 7662 introspection. Token hợp lệ phải trả active=true, iss, sub, aud đúng resource URL, exp chưa hết hạn, scope `books:translate` (và nbf nếu có). Single owner theo `BOOK_OAUTH_SUBJECT`. Phải thiết lập redirect URI và client của ChatGPT theo yêu cầu của Workspace/IdP. Những URL sau là ví dụ, không phải dịch vụ đã cấp sẵn.

```powershell
$env:BOOK_AUTH_MODE = "oauth"
$env:BOOK_PUBLIC_URL = "https://YOUR_PUBLIC_HOST/mcp"
$env:BOOK_OAUTH_ISSUER = "https://auth.example.com"
$env:BOOK_OAUTH_INTROSPECTION_URL = "https://auth.example.com/introspect"
$env:BOOK_OAUTH_CLIENT_ID = "YOUR_RESOURCE_SERVER_CLIENT"
$env:BOOK_OAUTH_SUBJECT = "YOUR_AUTHORIZED_SUBJECT"
cargo run -p ai-book-translator -- secrets set BOOK_OAUTH_CLIENT_SECRET
cargo run -p translator-desktop
```

Nếu sử dụng Ngrok tự khám phá URL, bỏ `BOOK_PUBLIC_URL` và để trống Public HTTPS URL trong GUI. OAuth pending mode trả 503 trước khi biết public audience. Sau khi gắn URL đầu tiên, audience được pin cho đến khi dừng MCP; thay đổi URL phải khởi động lại. Endpoint introspection chỉ HTTPS, không redirect. Không đưa access token qua query string. OAuth cho phép chủ sở hữu truy cập toàn bộ thư viện đã chọn (không chỉ các sách đánh dấu trên GUI); dành riêng thư mục thư viện cho dữ liệu muốn chia sẻ.

## 7. Tunnel Manager và kết nối plugin

- Ngrok: `winget install --id Ngrok.Ngrok`, lấy Authtoken từ dashboard.ngrok.com; dùng keyring hoặc cấu hình riêng ngrok. Không cần mua domain nếu tài khoản có development domain. Chọn Ngrok trong GUI. Nếu API agent 4040 đang chạy, dừng phiên ngrok cũ trước.
- Cloudflare Named: cài `winget install --id Cloudflare.cloudflared`, tạo Named Tunnel + public hostname (domain bạn quản lý), route HTTP tới `127.0.0.1:8765`; lưu `TUNNEL_TOKEN` bằng keyring hoặc môi trường.
- Cloudflare Quick: chỉ thử nghiệm dữ liệu giả; URL thay đổi, không đảm bảo uptime, SSE không hỗ trợ. HTTP 429 là lỗi cấp tunnel; retry có backoff và giới hạn, không flood. Không tự chuyển provider.

Trong **Kết nối MCP (Alt+4)**: chọn provider → START MCP → Test Connection → START TUNNEL (OAuth phải được xác minh đang bật) → đợi URL public → Copy HTTPS URL. Trong ChatGPT custom MCP Plugin chọn **Server URL**, nhập `https://.../mcp` và OAuth. Không nhập local URL, Cloudflare Tunnel ID, token hoặc chọn Secure MCP Tunnel của OpenAI nếu đang sử dụng Ngrok/Cloudflare. Việc kết nối ChatGPT còn phụ thuộc quyền Workspace, OAuth provider và transport tương thích; kiểm tra trước khi dùng dữ liệu thật.

MCP tools: `list_books`, `get_progress`, `get_next_chunks`, `save_translation`, `release_chunk`, `build_pdf`. V0.7.0 thay đổi schema: `get_next_chunks` lấy `book_key, limit` và trả lease token; `save_translation` cần `book_key, book_id, chunk_id, lease_token, translation`. `release_chunk` cần 4 định danh (không có translation). Dùng agent instructions mới. Agent không tự kích hoạt phiên ChatGPT từ Rust nếu không có quyền API/lịch; Rust API direct tự chạy không cần Workspace.

## 8. Xuất PDF, theme và Security Center

PDF chỉ tạo khi toàn bộ khối đã lưu. Đường dẫn `work/<book-key>/book_vi.pdf`. Lệnh:

```powershell
cargo run -p ai-book-translator -- --work work/book build
```

**Giao diện (Alt+5)**: Translator Professional, RawBlock, ShopVibe, Flip7, Verdana Health, import JSON/Markdown có `design-tokens`, layout panel và custom theme; không thay đổi nghiệp vụ. **Bảo mật (Alt+7)**: trạng thái MCP/OAuth/public endpoint, hướng dẫn quản lý bí mật, cloud consent và quality gate. Không đánh dấu security audit đã đạt chỉ vì kết nối hoặc policy được cấu hình. Khả năng accessibility WCAG native vẫn phải kiểm tra thực tế. Preview HTML cũ là tài liệu minh họa, không phải giao diện v0.8.0 chạy thực tế.

## 9. Security Quality Gate

Cài các công cụ đã duyệt và kiểm tra Cargo.lock trước khi phát hành:

```powershell
cargo install --locked cargo-audit
cargo install --locked cargo-deny
cargo fmt --all -- --check
cargo check --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --locked
cargo audit --deny warnings
cargo deny --locked check
```

Cài Gitleaks từ https://github.com/gitleaks/gitleaks (xác minh release), chạy trong repository Git:

```bash
gitleaks git --redact --log-opts="--all"
gitleaks dir --redact .
```

Không đưa `work/`, log, khóa, PDF thật lên Git. `deny.toml` có allowlist license bảo thủ ban đầu; nếu fail, kiểm tra dependency và license, không thêm ignore tùy tiện. GitHub Actions đã có template `rust-ci.yml`, `security.yml`; cần commit lockfile, chạy formatter, review/pin version tools/action và bật required checks trong branch protection. Chưa có kết quả CI thực tế.

## 10. Xử lý lỗi thường gặp

| Lỗi | Xử lý |
|---|---|
| os error 3 / executable not found | Build cả workspace, chọn backend đúng đường dẫn, kiểm tra `work/` và `BOOK_TRANSLATOR_ROOT` |
| ToUnicode CMap | Kiểm tra PDFium đúng API; nếu không phục hồi, bật Tesseract OCR (xem PDF-ENGINE.md); không bỏ trang |
| 403 local | Theo thiết kế v0.7.0; chỉ diagnostics; dùng OAuth hoặc AI direct |
| 401 public | Kiểm tra issuer, subject, aud, exp, scope và introspection endpoint |
| 503 OAuth pending | Chưa gắn URL hoặc URL đã thay đổi; dừng MCP và tạo lại audience |
| 429 | Tôn trọng Retry-After, giảm tần suất/worker; tunnel có thể gặp giới hạn riêng |
| Pending chunks leased | Khởi chạy scheduler để recovery đúng receipt trước; nếu lease thuộc worker khác, đợi hoặc dừng tất cả worker rồi mới dùng release-leases |
| Scheduler already running | Một runner mỗi thư viện; xem tiến trình CLI/GUI, không xóa lock DB đang dùng |
| Job limited | Ngân sách đã hết, tạo job mới với giới hạn phù hợp; không reset counter cũ |
| No more eligible queued jobs | Kiểm tra job state, provider/model/URL, đồng ý cloud/remote; resume nếu paused/failed |
| API key missing | Dùng secrets set/status, kiểm tra OS keyring đã mở hoặc biến môi trường phiên chạy |
| Cloud consent required | Tích xác nhận trong GUI hoặc dùng --allow-cloud chủ động |
| Remote Ollama rejected | SSH forwarding tới loopback hoặc HTTPS đã đồng ý |
| PDF worker timeout / output limit | Kiểm tra tài liệu, giới hạn và nguồn file; không bỏ qua lỗi; sandbox và giới hạn tài nguyên cần kiểm định thêm |
| Cargo fmt/clippy fail | Chạy formatter và sửa warning thực tế, không tắt gate; source cũ chưa được rustfmt ở môi trường đóng gói |

## 11. Tài liệu và trạng thái phát hành

- [ARCHITECTURE.md](ARCHITECTURE.md) — kiến trúc, migration và trust boundaries.
- [AGENTS.md](AGENTS.md) — rules cho coding agents.
- [SECURITY.md](SECURITY.md), [SECURITY-RULES.md](security/SECURITY-RULES.md), [security-rules.json](security-rules.json).
- [THREAT-MODEL.md](security/THREAT-MODEL.md), [SECURITY-TEST-PLAN.md](security/SECURITY-TEST-PLAN.md), [SECURITY-REPORT.md](security/SECURITY-REPORT.md), [SECURITY-CHECKLIST.md](security/SECURITY-CHECKLIST.md).
- [DESIGN.md](DESIGN.md), [design-tokens.json](design-tokens.json), [ROADMAP.md](ROADMAP.md).

Các kiểm tra cấu trúc tĩnh không chứng minh chương trình build được hoặc đã bảo mật. Chưa chạy Cargo, OS keyring, OAuth thực, native PDFium, các AI API, tunnel và kiểm thử tải trong môi trường đóng gói. Không tuyên bố tuân thủ hoàn toàn OWASP/ANSSI, không cài hay chạy Trail of Bits plugin trong môi trường này. Đọc báo cáo để biết việc đã làm và việc cần thực hiện trước khi sử dụng thật.

## v0.8.5 — Translation Intelligence (development candidate)

Existing checkpoint and scheduler formats remain compatible; back up `work/` before upgrading. The new SQLite policy and QA tables migrate lazily. No new third-party Rust dependencies. No Python runtime required.

```powershell
cargo generate-lockfile
cargo fmt --all
cargo check --workspace --locked
cargo test --workspace --locked
cargo build --workspace --locked
cargo run -p translator-desktop --locked
```

Use the actual checkpoint directory in place of `work/my-book`. Stop all workers and MCP before modifying the per-book policy.

```powershell
cargo run -p ai-book-translator -- --work work/my-book quality-config --memory true --context true --strict-inline true
cargo run -p ai-book-translator -- --work work/my-book quality-config --global-glossary glossary.global.example.txt --book-glossary glossary.book.example.txt
cargo run -p ai-book-translator -- --work work/my-book quality-report
cargo run -p ai-book-translator -- --work work/my-book quality-inspect --chunk 0
cargo test -p ai-book-translator --test translation_quality
cargo test -p ai-book-translator --test scheduler_cli memory_hit_does_not_charge_http_attempt
```

Mặc định chỉ ghi cảnh báo kiểm định khi lưu bản dịch mới. Bộ nhớ, ngữ cảnh và chặn mã inline phải bật riêng; ngữ cảnh có thể gửi thêm nội dung sách tới provider đã đồng ý. Bộ nhớ chỉ tái sử dụng khối trùng hoàn toàn trong cùng sách, cấu hình/model/ngữ cảnh, không có cảnh báo. Xem số khối đã kiểm định, cần hiệu đính và tái sử dụng trong Thư viện sách. `quality-report` chỉ báo cáo, không khẳng định bản dịch chính xác. Chi tiết: [TRANSLATION-INTELLIGENCE.md](TRANSLATION-INTELLIGENCE.md). Các test Rust mới được viết nhưng chưa chạy trong môi trường đóng gói không có Cargo. Xem [báo cáo kiểm tra](security/TRANSLATION-INTELLIGENCE-REPORT.md).

## Development checkpoint — Phase 002 (2026-12-09)

Branch `002-dependency-remediation`, [PR #4](https://github.com/learn-rust-with-me/ai-book-translator-rust/pull/4). Current continuation: `T005B3_WINDOWS_SYS_DRIFT_IDENTIFIED — WAITING_BASELINE_PRESERVING_RESOLUTION`. Independent fontdb TTC bounds/matching and Crossfont build/test passed on Windows/Linux ([run 48265095368](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48265095368)); strict audit still reported one ttf-parser warning for each separate graph. A read-only combined Cargo resolver/CI probe is the next acceptance stage; no production GUI font dependency import yet. Follow [Spec Kit tasks](specs/002-dependency-remediation/tasks.md), [plan](specs/002-dependency-remediation/plan.md), and [verification](specs/002-dependency-remediation/verification.md). Actual desktop/IME, native FreeType/fontconfig and license policy review remain outstanding. Only merge master after verified required gates pass; no automatic release.

Combined candidate [48271524797](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48271524797): Linux passed strict audit and prior compatibility/export steps; Windows and final license results pending at checkpoint. Separate read-only native title probe verifies system FreeType/fontconfig linkage and synthetic Vietnamese glyph/title pixmaps; this is not actual compositor/IME acceptance. No production lock imported.

Native Crossfont [48272789592](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48272789592) passed 208 Vietnamese glyph-size checks, title pixmaps and real native linkage, matching combined Linux lock. Next: actual default CPU desktop first-frame/CSD-buffer smoke on a private Wayland compositor; Windows combined audit/deny, vendor review, license decisions and real visual/IME/GPU acceptance remain required. See T084 and T087-T089.

T089: Combined [48271524797](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48271524797) strict audit PASS both OS; exact cross-OS 579-package lock and 10 exports/123 file inventory identical. Actual [Wayland smoke 48273719084](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48273719084) PASS with main and five CSD buffers. Verified GUI vendor runtime and licenses staged using exact root lock; active Cosmic Text/fontdb manifests omit dev-only upstream targets/dependencies and preserve exact candidate copies for integrity review. See `vendor/gui-font-provenance.json`. Linux build dependencies include `libfreetype6-dev` and `libfontconfig1-dev`. Next T090: committed-head regression and all security/native gates; no owner license approval, visual IME/GPU or production release yet.

T090: all nine technical workflows at 18910cb passed, strict committed Cargo Audit/Gitleaks passed. Cargo Deny licenses alone fail. See [License review](security/LICENSE-REVIEW.md), exact [CA data notice](third-party-notices/README.md), and T091/T092. Read-only proposal is not approved release policy; owner decision and actual security check still required.

T092: proposal run 48279654500 proved exact CCADB notice and committed graph but failed due to cargo-deny `-c` (color). Apply requested scope on development branch: five unpublished workspace crates (`publish=false`) and only `webpki-roots@1.0.12` CDLA-Permissive-2.0 with retained notice. Corrected `--config` regression and policy/manifest scope guards, plus full workspace/all-features Security Gates. Cargo.lock and dependency/TLS configuration unchanged. New checks pending; no first-party license grant, master merge or release. See T092A/T092B and [license review](security/LICENSE-REVIEW.md).

## Phase 002 — consolidated mainline preparation (2026-12-09)

All eleven push workflows on exact source head `d00b9b2d23ae4937d07a53b3e01499bc942ddb7f` passed, including strict Cargo Audit (579 dependencies, zero warnings), Cargo Deny default and workspace/all-features (advisories/bans/licenses/sources OK), Gitleaks, Windows/Linux native and standard tests, committed GUI/vendor integrity, GPU compiler checks, and scoped license controls. The separate integration branch `integration/phase-002-verified` adds documentation only to that source head. See [integration preflight and remaining review/UAT](specs/002-dependency-remediation/integration.md) and [evidence](specs/002-dependency-remediation/verification.md). The draft consolidated PR must validate its actual proposed merge revision and required review/runtime gates; do not merge intermediate red snapshots. No merge, public release or production security certification implied. Do not merge the divergent superseded `experiment/iced-0.14-renderer` feasibility experiment. No dependency, first-party licensing or security-policy change in this documentation commit.

T094: original consolidated PR #5 merge `c5caef7` passed all 11 PR workflows. Risk-first review identified PDF worker diagnostic exposure/post-exit bounds and packaging notice gaps; narrow fixes, actual package CI and [target UAT checklist](specs/002-dependency-remediation/runtime-uat.md) added. Fresh merge CI and actual target GUI/IME/GPU/human review still required. No Cargo.lock, dependency, license policy or first-party ownership changes. No merge or release.

T094C: PR #5 merge bee5ca2 completed 10/12 workflows; Rust and actual development packagers stopped at the same rustfmt difference in src/workers.rs, before normal build/package execution. Both tampered-CDLA negative controls and security/native workflows passed. Corrected precisely the emitted formatting diff; added native fixture notice evidence collection and [native/embedded license review](security/NATIVE-LICENSE-REVIEW.md). Fresh merge CI, actual packaging, complete human review and target UAT remain pending. No dependency/lock/policy change, merge or release.

T094C.3: exact PR #5 merge ef904a3 passed 12/12 CI, four actual development packages and Windows installer payload, Linux 83/Windows 82 workspace tests, zero failures, 5 ignored each, strict audit and full deny. Frozen [package/native inventory](security/evidence/t094c-ef904a3-inventory.json), exact upstream Fira 4.203 metadata and OFL notice added; bounded native notice-text export and packaged embedded-font identity checks pending new CI. Iced Icons source attribution/full notices and target operator UAT/human review remain blocking. No master merge or release.

## T094C.5 — embedded font and package acceptance (2026-12-10)
Exact PR #5 head f943364 / merge 39cd941: 12/12 workflows PASS, all four real development packages and Windows installer payload PASS, Fira Sans and Iced Icons actual binary bytes match across OS. [Package/font evidence](security/evidence/t094c5-39cd941/package-font-evidence.json); [34 exact native notices and glyph provenance](security/evidence/t094c4-39cd941/REVIEW.md) integrated from review/t094c4-native-notices. [Pinned Lucide alternative](security/ICED-ICONS-REPLACEMENT-PLAN.md) evaluated, not implemented. Original Iced glyph attribution and full registry/native distribution notices unresolved; operator target [UAT](specs/002-dependency-remediation/runtime-uat.md) and independent human review pending. This integration delta is documentation/evidence only; fresh applicable PR CI must be checked. No master merge, release, runtime/lock/policy change.

## T094C.6 — isolated icon font experiment
Branch `experiment/t094c6-deterministic-icons` from 784c0f2. [Experiment Spec Kit](specs/003-deterministic-icon-font/spec.md), [plan](specs/003-deterministic-icon-font/plan.md) and [tasks](specs/003-deterministic-icon-font/tasks.md). Pinned seven Lucide SVGs, contributor metadata, exact license bytes; std-only deterministic Rust fixed-grid converter; disposable CI candidate patches exact iced_graphics 0.14.0, iced_tiny_skia 0.14.1 and iced_wgpu 0.14.0. CI must resolve real Cargo lock, prove only three path identities, retain strict policy, prove original font absent and Fira/new font present in CPU/GPU executable, shape/rasterize seven glyphs and verify actual packages. No actual candidate test result yet. No changes to production Cargo.lock, manifests, runtime or PR #5; no merge or release.

T005 run 48459497121: baseline Rust and Security PASS; Linux generator 5/5 tests, two exact outputs, independent SFNT verification; 16920 bytes SHA-256 ac2231ef8e7cf59cf511418935bbeb232f073eaff583479aa2d493723c5735e4. Both candidate jobs FAIL before graph: Linux raw revision license URL HTTP 404; Windows deny.toml byte hash assertion (likely CRLF checkout). Preserve exact policy bytes with Git attributes, retain pinned tag MIT notice provisionally only for checksum-verified MIT archive from expected repository and export revision/source/notice inventory, no network fallback. Require exact Linux font identity on both OS and split preflight from expensive full candidate jobs. Archive-specific license provenance remains a promotion blocker; no actual candidate graph/security/package results yet. PR #5 remains unchanged.
T005 follow-up run 48461595209: both OS generator 5/5, SFNT and same 16920-byte font; compared all six exported base64 chunks directly (identical), SHA-256 ac2231ef8e7cf59cf511418935bbeb232f073eaff583479aa2d493723c5735e4. Archive provenance and vendor inventory SHA-256 identical across OS. Actual Cargo update reported exactly three registry-to-path replacements, but full expected-vs-actual package dictionaries failed equality on both OS; full candidate jobs skipped. Added full raw Cargo lock export before rejection and exact per-field graph diff without weakening original guard. Exact 0.14.0 archive revisions/source and upstream MIT notice confirmed for graphics and WGPU; tiny-skia 0.14.1 VCS revision 0ecf606... exact LICENSE/source API 404, still provisional. See security/evidence/t005-48461595209.json. No promotion or PR #5 change.
T005B.3: run 48461910393 rejected 579-package candidate; independently reconstructed 49 lock chunks on each OS, exact same 146828 bytes SHA-256 0713afb177071f35802f090133458580301eeb3ea003c7dc26a8cb28636d21ca. Three planned identity transitions plus seven actual windows-sys dependency downgrades (errno, quinn-udp, rustix, socket2, tempfile, uds_windows, winapi-util). See security/evidence/t005b3-48461910393.json. Try Cargo conservative workspace update; if exact known drift repeats, use disposable baseline-derived seed changing only three source/checksum identities as input to actual non-locked Cargo metadata resolver, then locked offline fetch and metadata. Require byte-exact seed/lock, original package equality and all-target/explicit Windows/Linux metadata graph equality including aliases, dependency kinds and features. Seed is not a generated/accepted lock without Cargo evidence. No committed lock/manifest/policy change. Full jobs still gated on both preflights; tiny-skia 0.14.1 exact notice remains provisional. No merge.

T006.1: [run 48462527671](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48462527671) at 8b651e2: both preflights PASS; independently reassembled and SHA-256 verified all 13 exports from all four jobs, byte-identical across OS/phases. Exact 579-package candidate lock (982f589e...8d3), metadata all-targets 579/Windows 357/Linux 413, no unexpected graph delta, strict audit and both deny modes PASS on both OS. Actual Windows portable/installer and Linux headless/desktop package log checks PASS; CPU executable replacement/Fira present, old icon absent. Both candidates then FAIL with E0463 for iced_core/iced_graphics: Rust 1.100.1 Cargo JSON points to per-unit build directories, but direct rustc searches legacy release/deps only. Fix renderer link inputs using actual reported library directories, exact unique rlibs and a response file; preflight exercises real legacy/split layout with transitive negative control. [Evidence](security/evidence/t006-48462527671.json). Current continuation: T006_1_WAITING_EXACT_HEAD_RENDERER_REGRESSION_CI. No package artifacts uploaded; no independent binary execution. CPU/GPU rasterization, Linux Wayland smoke, exact tiny-skia 0.14.1 archive revision/notice and human review remain pending; do not start permanent T007 staging, modify PR #5, merge or release. No production Cargo.lock, manifest or policy change.

T006.2: exact technical head 8920ec5 passed 3/3 workflows (48472047064, 48472047065, 48472047152), 8/8 jobs, both regression layouts, 140 glyph rasterizations, package log checks and Linux Wayland smoke. Independently rehashed all 13 exports from all four icon jobs. Found [Iced 0.14.1 release commit df71aa9](https://github.com/iced-rs/iced/commit/df71aa93b9750b20f45dcc4b2137c6c15488e3ee) dated 2026-09-06: all 11 original tiny-skia Rust sources, original manifest and retained MIT notice match independently fetched release bytes. Archive-declared 0ecf606... still unavailable (404/422); distinguish revisions. Added archive-to-release content guard and negative controls before patching, retaining provisional promotion status. [Evidence](security/evidence/t0062-48472047064.json); [promotion readiness](specs/003-deterministic-icon-font/promotion-readiness.md). Checkpoint: T006_2_WAITING_CONTENT_GUARD_CI_AND_HUMAN_REVIEW. T007 blocked pending fresh exact-head CI, human acceptance of alternate evidence or exact publisher proof, and reviewed attribution. No production lock, manifest, policy or PR #5 change; no merge/release.

T006.2c: at 9e5e666, both provenance preflights 148921766228/148921766591 PASS including release-content source/manifest/MIT and negative controls; baseline Rust/Security PASS (6/8 jobs total at observation, full candidates 148922558812/148922558877 pending). Independent artwork review: all 7 SVG and 7 metadata Git blobs match pinned Lucide; initial Lucide fork 433bbae and Feather b15b4a7 share the entire source tree d5c5bae1..., including all seven ancestral SVGs and exact 2017 MIT notice. Retain original Feather MIT and both historical 2020 ISC notices in addition to existing three, pin the expanded provenance and exact six-notice inventory, and carry through real candidate packaging/installer. [Evidence](security/evidence/t0062c-feather-ancestry.json). Checkpoint T006_2C_WAITING_HISTORICAL_NOTICE_EXACT_HEAD_CI_AND_HUMAN_DECISION. New head must pass CI; preserve human acceptance requirement for unresolved archive SHA, reviewed attribution and no release authorization. No production lock, manifest, policy or PR #5 change; no merge/release.

T006.2c.3 technical acceptance: [3fbd4b5](https://github.com/learn-rust-with-me/ai-book-translator-rust/commit/3fbd4b5a8d79845f9edcfd1a14d0dc76022c2eaf) passed 7/7 workflows, 15/15 jobs (48480295446/505/485/481/510/436/434; complete IDs in evidence). Rehashed all 13 exports across four icon jobs; exact graph 579, lock 982f589e..., font ac2231ef..., historical notice guard and tiny-skia guard pass. All six pinned notices verified in both Linux packages, Windows ZIP and actual installed payload via reviewed package verifier; Inno compression log lists all six plus README/provenance. 140 icon rasterizations, 208 Crossfont Vietnamese checks, Wayland, strict security and vendor/GPU integrity pass. No uploaded candidate artifacts; no independent package execution or hardware UAT claimed. [Final technical evidence](security/evidence/t0062c3-48480295446.json); [unsigned human decision](specs/003-deterministic-icon-font/promotion-readiness.md). Checkpoint: T006_2C3_TECHNICAL_PASS_WAITING_EXPLICIT_HUMAN_ACCEPTANCE. T007 remains blocked: accept/reject alternate release-content evidence for unresolved archive revision and historical notice review explicitly, scope T007 isolated staging only. No production lock, manifest, policy, PR #5, merge or release change in this documentation update.

## T007 — permanent icon integration (2026-12-10)
Project-owner explicit Human Acceptance at technical head 3fbd4b5: source-content equivalence and historical attribution accepted for isolated T007 staging only. [Decision](security/evidence/t007-human-acceptance.json). Actual archive-declared SHA remains unresolved; no master merge, release or T008 waiver. Branch `integration/t007-permanent-icon-vendor` from 6a87603 (documentation-only child of reviewed head). T007A implements read-only cross-OS exact materialization from real Cargo candidate, verifies original graph/manifest projection, six notices and all vendor bytes, exports source-only handoff; package/installer wiring included. [Integration plan](specs/003-deterministic-icon-font/t007-integration.md). Checkpoint: T007A_WAITING_EXACT_MATERIALIZATION_CI. No permanent path vendor/lock imported yet; T007B must compare and import all files atomically with reviewed legacy guard migrations, then rerun full committed CI.

T007A regression: run 48488233996 at 05ae900 passed both jobs, but exact handoff rejected: 103/106 export headers match; the remaining three files (.gitattributes, Inno installer, package verifier) differ solely by CRLF checkout conversion (230 bytes total). [Evidence](security/evidence/t007a-materialization-48488233996.json). Fix exporter to use canonical tracked Git blobs for these three inputs, require identical fresh exports. Vendor bytes, lock and manifest pins unchanged. No permanent import from mismatched handoff.

T007A.2/T007B: corrected materialization [48488603832](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48488603832) at 1d0af48 passed both jobs 148953612895/148953612384. Independently reconstructed and SHA-256/Git-blob verified all 106 source exports from both job logs (92 vendor files); independently reconstructed exact 1,235,116-byte source bundle SHA-256 20843f51...60b3. All 106 staged Git tree blobs/modes/sizes match the verified index. Atomic import on `integration/t007-permanent-icon-vendor`: actual Cargo-resolved 146828-byte lock, three reviewed path vendors, six notices and actual installer/package wiring. Migrate baseline GUI/license guards via exact reverse projection, validate committed Cargo metadata fingerprints, retain original policy and application source, verify actual embedded new/Fira bytes and old font absence, add committed CPU/GPU renderer fixture CI. [Evidence](security/evidence/t007b-materialization-and-import.json), [exact index](security/evidence/t007a-verified-materialization-index.json). No merge/release or T008 waiver. Checkpoint: T007B_WAITING_FULL_COMMITTED_EXACT_HEAD_CI. Committed-source CI not yet accepted.

T007B.2 at d63df93: all 13 committed workflows finished, 8 PASS/5 FAIL; 13/20 jobs pass. All seven failures share `AssertionError: all-targets` after 92-file icon and 52-file GUI byte guards: five old workflows supplied default-features metadata to the exact all-features fingerprint. Actual committed renderer jobs pass all three approved metadata hashes and 140 rasterizations, four binaries preserve Fira/new icon and exclude original font; actual packaging/installer and six notices PASS; strict security, native PDF/OCR, portal and Secret Service PASS. Independent baseline lock/manifest byte reconstruction confirms exactly three registry-to-path transitions and no other delta, unchanged deny.toml. [Evidence](security/evidence/t007b2-d63df93-ci.json). Fix scope routing with distinct default/all-features metadata, real negative control for default input and GPU feature separation; preserve every prior default GUI assertion and full graph pin. Shared committed guard changes now trigger all relevant committed gates on push/PR. Checkpoint T007B2_WAITING_METADATA_SCOPE_REMEDIATION_EXACT_HEAD_CI. No Cargo lock/manifest/vendor/app/policy edits, merge, release or T008 waiver.

T007B.2c FINAL COMMITTED ACCEPTANCE: exact technical head [0d05066](https://github.com/learn-rust-with-me/ai-book-translator-rust/commit/0d050665cf3e7da0fa24d29d60d3946114b359cb), 13/13 workflows and 20/20 jobs PASS, all first attempts and actual run SHA/branch verified; all logs reviewed. Seven previously failing jobs now reject default metadata (551 nodes, 54ca8e9e...) as all-features and accept original 579-node pin (938c7c5f...); all exact platform fingerprints 579/357/413 preserved. 92 icon + 52 existing GUI vendor files, 140 icon rasterizations, 208 Vietnamese Crossfont checks, native Wayland main + five decoration surfaces, TTC, CPU/GPU separation, scoped license controls (4/4/4/0 expected exits), strict security, four packages/six notices and installed payload, PDF/OCR, portal and Secret Service PASS. No uploaded package artifacts or hardware UAT claimed; ignored tests not counted as executed. [Evidence](security/evidence/t007b2c-0d05066-ci.json). T007B accepted; T007C proposed-merge validation pending. Read-only comparison at acceptance: master 3b4b54e is ancestor (77 ahead/0 behind at tested head; compare returned 300 files, full tree review required); open PR #5 head 784c0f2 is ancestor (12 ahead/0 behind), no change to PR. Checkpoint: T007B_ACCEPTED_T007C_PROPOSED_MERGE_VALIDATION_PENDING. No merge master, release, or T008 waiver. This evidence/documentation-only follow-up does not claim fresh exact-head CI on its own commit.

## T007C — isolated proposed-merge validation
Frozen master `3b4b54ef90cd16ca46dd31fe813fd8fe8564f9ff`, open PR #5 head `784c0f2a89648747fb2613ddecf6f28fa3193eeb`, source `00b38f16d64737476b5c3d2764373d96bcc61448`. Exhaustive non-truncated Git tree comparison: master 44 files, PR5 323, T007 472; 460 master-to-source changes (429 add/30 modify/1 remove), 174 PR5-to-T007 (149 add/25 modify/0 remove); complete linear 78-commit chain (65+13). No additional T007 app/test edits, unexpected T007 scope paths, mode changes or policy change; all 106 materialized file identities independently matched tree index. [Full evidence](security/evidence/t007c-full-tree-and-history-review.json). Created isolated [validation candidate 904fe94](https://github.com/learn-rust-with-me/ai-book-translator-rust/commit/904fe94cbcd6cdc07852601a943e3ad8c55b496e) on `validation/t007c-proposed-merge`: first parent frozen master, second frozen T007, tree byte-identical to source. 13 applicable committed workflows triggered; historical probes excluded by their original branch/manual scopes. CI pending; no real master merge, PR #5 mutation or release. [T008 operator handoff](specs/003-deterministic-icon-font/t008-operator-uat.md) prepared, all actual operator/review gates unexecuted. Checkpoint: T007C_WAITING_PROPOSED_MERGE_EXACT_HEAD_CI. Full source/security human review and real future PR protection/merge SHA validation remain necessary; this is tree/commit/scope review, not line-by-line audit of inherited Phase 001/002.
