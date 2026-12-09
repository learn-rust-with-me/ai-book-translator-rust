# T090 — License review and owner decision

Status: `PENDING_OWNER_LICENSE_DECISION` (2026-12-09). This is a technical review, not a grant of copyright permission or an approval of the candidate policy.

## Confirmed baseline

Commit `18910cb286e04fbed97880eca58897847139d97f`: 9/10 workflows passed. Security run [48276764161](https://github.com/learn-rust-with-me/ai-book-translator-rust/actions/runs/48276764161) job 148208447398 passed strict Cargo Audit, Cargo Deny advisories/bans/sources; failed only licenses. Gitleaks passed.

The repository is public, and root/first-party manifests have no project license. Cargo Deny reported three unlicensed crates in its selected graph: ai-book-translator, security-core, task-scheduler. The workspace also includes translator-desktop and iced-design-framework, without explicit licenses. Public GitHub visibility is not an open-source license. Do not invent a copyright holder, assign MIT/Apache, change visibility or claim that public distribution is authorized.

## Third-party finding

`webpki-roots 1.0.12` declares CDLA-Permissive-2.0. It is selected via reqwest/hyper-rustls. Retain actual Mozilla/CCADB roots and TLS verification. Section 2.1 of CDLA requires the agreement text with shared data. Exact upstream text is retained in `third-party-notices/webpki-roots-1.0.12/CDLA-Permissive-2.0.txt`; the development package scripts carry the notice, including installer entries. This only covers the identified CDLA finding, not a complete software/native SBOM or notice audit.

## Proposed narrow policy (not active)

Option A — personal/unpublished Rust workspace (recommended if there is no intent to publish first-party crates): mark exactly five current workspace packages `publish = false`. Use Cargo Deny's `licenses.private.ignore = true` only for these unpublished workspace members, with no ignored registries or sources. This does not grant any new license rights or change repository visibility. It does intentionally remove first-party license checking for unpublished workspace members; if approved, keep the exact membership constraint and separate review for future distribution. Public source visibility alone does not imply permission to redistribute. Owner must confirm whether any first-party crate is intended for independent publication.

Option B — explicit project license: owner selects an SPDX expression (for example MIT, Apache-2.0, or MIT OR Apache-2.0), confirms rights to license all first-party material, and approves the exact notices. Apply only after that decision; do not use the unpublished option to avoid review for intended public distribution.

For either option, separately request approval for exactly `webpki-roots@=1.0.12` to use CDLA-Permissive-2.0. Do not put CDLA in the global allowlist or change the advisory ignore list. Review any future version/checksum independently. Preserve the notice in distributions. Do not approve other crate licenses by implication.

## Candidate verification

A separate read-only CI experiment reproduces existing committed lock/graph, proves baseline four license errors, changes only temporary first-party publish metadata, tests unpublished-only policy still rejects the CDLA dependency, then tests one exact-version CDLA allowance. A wrong-version exception must still reject the package. All changes are restored; original deny.toml, manifest bytes and lockfile are unchanged. Strict Security Gates continue to fail until actual owner decisions are implemented and revalidated. A successful probe is evidence of policy mechanics only.

Sources: https://embarkstudios.github.io/cargo-deny/checks/licenses/cfg.html ; https://doc.rust-lang.org/cargo/reference/manifest.html#the-publish-field ; https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/licensing-a-repository ; https://cdla.dev/permissive-2.0/ ; https://github.com/rustls/webpki-roots/tree/b5d2438fce188490ae60193c187a3b0b02f61d54 .
