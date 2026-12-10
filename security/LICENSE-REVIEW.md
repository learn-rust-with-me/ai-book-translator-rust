# T090 — License review and owner decision

Status: `SCOPED_POLICY_CI_PASS — DISTRIBUTION_REVIEW_PENDING` (2026-12-09). This is an internal development policy, not a grant of copyright permission or a release authorization.

## Confirmed baseline

Commit `18910cb286e04fbed97880eca58897847139d97f`: 9/10 workflows passed. Security run [48276764161](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48276764161) job 148208447398 passed strict Cargo Audit, Cargo Deny advisories/bans/sources; failed only licenses. Gitleaks passed.

The repository is public, and root/first-party manifests have no project license. Cargo Deny reported three unlicensed crates in its selected graph: ai-book-translator, security-core, task-scheduler. The workspace also includes translator-desktop and iced-design-framework, without explicit licenses. Public GitHub visibility is not an open-source license. Do not invent a copyright holder, assign MIT/Apache, change visibility or claim that public distribution is authorized.

## Third-party finding

`webpki-roots 1.0.12` declares CDLA-Permissive-2.0. It is selected via reqwest/hyper-rustls. Retain actual Mozilla/CCADB roots and TLS verification. Section 2.1 of CDLA requires the agreement text with shared data. Exact upstream text is retained in `third-party-notices/webpki-roots-1.0.12/CDLA-Permissive-2.0.txt`; the development package scripts carry the notice, including installer entries. This only covers the identified CDLA finding, not a complete software/native SBOM or notice audit.

## Previously proposed narrow policy (historical decision options)

Option A — personal/unpublished Rust workspace (recommended if there is no intent to publish first-party crates): mark exactly five current workspace packages `publish = false`. Use Cargo Deny's `licenses.private.ignore = true` only for these unpublished workspace members, with no ignored registries or sources. This does not grant any new license rights or change repository visibility. It does intentionally remove first-party license checking for unpublished workspace members; if approved, keep the exact membership constraint and separate review for future distribution. Public source visibility alone does not imply permission to redistribute. Owner must confirm whether any first-party crate is intended for independent publication.

Option B — explicit project license: owner selects an SPDX expression (for example MIT, Apache-2.0, or MIT OR Apache-2.0), confirms rights to license all first-party material, and approves the exact notices. Apply only after that decision; do not use the unpublished option to avoid review for intended public distribution.

For either option, separately request approval for exactly `webpki-roots@=1.0.12` to use CDLA-Permissive-2.0. Do not put CDLA in the global allowlist or change the advisory ignore list. Review any future version/checksum independently. Preserve the notice in distributions. Do not approve other crate licenses by implication.

## Candidate verification

A separate read-only CI experiment reproduces existing committed lock/graph, proves baseline four license errors, changes only temporary first-party publish metadata, tests unpublished-only policy still rejects the CDLA dependency, then tests one exact-version CDLA allowance. A wrong-version exception must still reject the package. All changes are restored; original deny.toml, manifest bytes and lockfile are unchanged. Strict Security Gates continue to fail until actual owner decisions are implemented and revalidated. A successful probe is evidence of policy mechanics only.

Sources: https://embarkstudios.github.io/cargo-deny/checks/licenses/cfg.html ; https://doc.rust-lang.org/cargo/reference/manifest.html#the-publish-field ; https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/licensing-a-repository ; https://cdla.dev/permissive-2.0/ ; https://github.com/rustls/webpki-roots/tree/b5d2438fce188490ae60193c187a3b0b02f61d54 .

## T092 implementation on the development branch

The user's T092 continuation specifies the unpublished five-workspace-member option and a license allowance confined to webpki-roots 1.0.12 with the retained notice. Implement that scope only. All five first-party manifests add `publish = false`; no first-party SPDX license, copyright grant, repository visibility or publication rights are changed. `deny.toml` adds `licenses.private.ignore = true` and the exact package spec `webpki-roots@1.0.12` (cargo-deny 0.22.3 documented exact syntax; `@=1.0.12` is not the documented form). No global allowlist or advisory/bans/source/other license configuration changes. The active guard compares the original manifest/policy Git blobs after removing the exact authorized delta, constrains the workspace membership, rejects extra exception files, checks the locked archive and exact notice, and tests negative controls using temporary configs without modifying tracked files. Original proposal run 48279654500 verified the archive/license (2371 bytes SHA-256 e271993808fec50ab29350b39539cdec611a9103f827e0aa26d61da70e2d33f8) and graph but failed because `-c` means color, not config. Corrected invocation uses `--color never --config <path>`; actual regression and full security gates remain pending. Keep original backend policy check and also run `cargo deny --locked --workspace --all-features check` to cover GUI and optional GPU. Do not merge or release on an unverified policy. Real package build/installer and complete third-party/native notice review, actual visual GUI/IME/hardware GPU, and other release gates are still separate.

Exact tool reference: https://github.com/EmbarkStudios/cargo-deny/blob/0.22.3/src/cargo-deny/main.rs and https://github.com/EmbarkStudios/cargo-deny/blob/0.22.3/docs/src/checks/cfg.md .

## T092B actual committed policy acceptance

Source `d00b9b2d23ae4937d07a53b3e01499bc942ddb7f`: [48281341463](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48281341463) regression PASS (baseline four errors, unpublished-only rejection, wrong-version rejection, exact-version success, all-workspace/all-features licenses OK). [48281341474](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48281341474) strict audit PASS and both full policy commands report advisories/bans/licenses/sources OK; scope/notice/unchanged-file checks PASS and Gitleaks PASS. The four original license blockers are resolved for the reviewed development policy. No new exceptions or license rights. Duplicate-version and unused-allowance warnings in Cargo Deny remain non-blocking under the existing policy. Actual Windows installer/portable/Linux package execution and complete third-party/native notice inventory remain unverified, and this does not authorize public distribution. Integration documentation does not modify the tested policy or lock.
