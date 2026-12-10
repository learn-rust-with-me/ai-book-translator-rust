# Verification and convergence
Baseline at b5a67a7:
- Native Windows 48103967033 job 147610530326: success; asset ID 281345329, size 3068321, SHA-256 0289ee5f6beaa001c1fa0fc96dfdbc2f0238cd4b1cfc72a75ac473fa191dfbe6. Both native tests passed, preview 1200x1697, backup/restore verified.
- Standard 48103988623: Windows and Ubuntu locked checks, strict Clippy, tests and build passed.
- Security 48103988331: audit/deny failed; Gitleaks passed.
- GPU probe 48098902451: cancelled, compilation skipped.

Candidate status: unverified until hosted runner output is available. No release readiness claim. Native pin is a compatibility check only.

SDD method: artifacts authored following GitHub Spec Kit's documented constitution/specify/plan/tasks/implement/converge sequence. The upstream CLI/integration was not installed or invoked in this environment. To use initialized Spec Kit later, select SPECIFY_FEATURE_DIRECTORY=specs/001-native-integrity; keep machine-local feature.json untracked.

## Candidate evidence (recorded in Phase 002)
- At 1436b7d, native Windows run 48217764185 job 148009878043 passed: two accepted metadata and ten rejected metadata/archive cases, exact PDFium pin, both native tests, 1200x1697 preview and backup/restore.
- Standard run 48217764096 passed Windows/Linux locked fmt/check/Clippy/test/build. Security run 48217764075: Gitleaks passed; audit/deny failed (13 denied warnings, including three newly observed yanked Serde packages).
- Native integrity acceptance met; release security gate remains open. See specs/002-dependency-remediation/verification.md. No merge or release.
