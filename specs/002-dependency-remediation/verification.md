# Baseline and verification
At 1436b7d: standard run 48217764096 and native Windows 48217764185 passed; Gitleaks passed; dependency-policy job 148009877576 in run 48217764075 failed.
Audit: 13 denied warnings (9 unmaintained package-version instances, 1 unsound lru, 3 yanked Serde family); 638 lock entries.
- lru 0.16.4 <- cryoglyph 0.1.0 <- iced_wgpu 0.14.0. RustSec RUSTSEC-2026-0253: fix >=0.18.2.
- serde/serde_core/serde_derive 1.0.229 yanked.
- chrono 0.4.45 <- pdfium-render 0.8.36.
- paste 1.0.15 <- rav1e 0.8.1.
- ttf-parser 0.25.1 <- root, fontdb, owned_ttf_parser.
- zbus_names 3.0.0 and 4.3.5; zvariant 4.2.0 and 5.15.1; zvariant_derive 4.2.0 and 5.15.1 <- zbus family.
- Deny reports unlicensed internal ai-book-translator, security-core, task-scheduler and rejected webpki-roots 1.0.12 CDLA-Permissive-2.0, via reqwest/hyper-rustls. Owner review required. No license allowlist modification.
- GPU run 48098902451 cancelled during system package install; graph comparison and compile skipped.
Candidate execution pending. No dependency fix confirmed yet.

## Interim runner observation
- Run 48222127386 job 148024672928: Serde resolution, candidate lock export and Linux prerequisites steps passed. Candidate check/test in progress; audit pending.
- Run 48222127308 job 148024672951: archive verification, temporary lru resolution and CPU/GPU graph comparison steps passed. GPU compile in progress.
- At observation, both logs returned HTTP 404 BlobNotFound while jobs were running; no lock bytes imported, no final result claimed. No candidate lock or production dependency change made.
- Trace for additional candidate: image 0.25.10 -> ravif 0.13.0 -> rav1e 0.8.1 -> paste 1.0.15 (unmaintained). Add read-only codec probe to verify if Iced's image-without-codecs feature can prune this chain while retaining PNG. Native display validation remains required.

## Completed probes and Serde lock import
- Run 48222127386 job 148024672928: resolution, check and workspace tests passed; 79 non-ignored tests passed, 0 failed, 3 ignored. Audit intentionally failed with 10 denied warnings, down from 13. No yanked Serde finding. The emitted candidate is 163436 bytes, Git blob b04c244e7ef1e1d1afaeb60ea55846569d793689, SHA-256 20b0fee6f5cc237d26406101de3353076c6d3fdc80a4dba15d15eea26f2a13a6. Reconstructed exact bytes from runner markers; independently verified byte count and SHA-256, compared complete lock against baseline (only three Serde versions/checksums and serde_derive's link from already present syn 3.0.10 to already present syn 2.0.119 changed), and verified resulting Git blob SHA. Import actual lock, not handwritten. Current-head locked Windows/Linux and audit still required.
- Run 48222512586 job 148025989987 passed: 638 -> 588 packages (50 removed, no additions), paste/rav1e/ravif absent, JPEG/PNG features retained. Existing workspace tests passed. Original probe did not emit full lock; new workflow exports exact candidate lock and manifest on top of Serde import.
- Run 48222127308 passed: exact cryoglyph archive SHA-256 08bc795bdbccdbd461736fb163930a009da6597b226d6f6fce33e7a8eb6ec519, lru 0.18.5 temporary resolution, CPU/GPU graph and actual GPU compile succeeded. Permanent patch not yet committed. Prepare combined read-only candidate with exact archive, full original licenses, file inventory, only lru manifest change, stable relative vendor path, workspace exclusion, lock and source export and CPU/GPU compilation. Review before importing. No first-party license choice, advisory exception, production vendor code or release.
