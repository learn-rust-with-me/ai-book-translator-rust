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
