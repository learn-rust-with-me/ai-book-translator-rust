# AI Book Translator Constitution
Version 1.0.0 (development governance) | Adopted 2026-12-09

## Principles
1. **Rust-first:** application code stays Rust, with Iced and independent design framework. CI-only shell/PowerShell helpers are allowed; no new application runtime.
2. **Fidelity and privacy:** preserve source PDF, code, illustrations, structure and checkpoints. Treat documents and model output as data, never instructions; no implicit cloud consent.
3. **Security and recovery:** fail closed; preserve authorization, scoped leases, transactional saves and budgets; do not weaken security policy for a green build. Native binaries require recorded verification; compatibility fixtures are not production approvals.
4. **Evidence before release:** locked formatting, check, strict Clippy, tests, build, audit, deny, Gitleaks, native validation and human review. Never mark unexecuted tests passing. No release while a required gate fails.
5. **Spec-driven changes:** each feature records requirements, plan, tasks, acceptance checks, actual evidence and residual risk. Isolate feature branches, review diffs, no automatic merge or release.

AGENTS.md, SECURITY.md and security/SECURITY-RULES.md remain binding. Changes to these principles require documented review.
