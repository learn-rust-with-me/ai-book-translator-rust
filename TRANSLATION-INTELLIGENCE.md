# Translation Intelligence — v0.8.5 development candidate

## Scope

The original `blocks` schema, block identifiers, source PDFs, leases, scheduler jobs and export format are unchanged. Existing checkpoints are migrated lazily by adding `translation_policy` and `quality_records` to each `state.sqlite`. All translations still use the original lease-checked, no-overwrite transaction. QA metadata and the translation commit together. Previously saved blocks are not retranslated or deemed reviewed automatically.

## Defaults and configuration

Quality checks are recorded for new direct-provider and MCP saves. `memory`, `context`, and `strict_inline` default to false. Set them explicitly for a given checkpoint; stop or pause all jobs and MCP first. A policy write is rejected while an unexpired lease exists on any pending block. The configuration is per book, read per chunk, not immutable for the whole scheduler job.

```powershell
cargo run -p ai-book-translator -- --work work/my-book quality-config
cargo run -p ai-book-translator -- --work work/my-book quality-config --memory true --context true --strict-inline true
cargo run -p ai-book-translator -- --work work/my-book quality-config --global-glossary glossary.global.example.txt --book-glossary glossary.book.example.txt
cargo run -p ai-book-translator -- --work work/my-book quality-report --limit 100
cargo run -p ai-book-translator -- --work work/my-book quality-inspect --chunk 0
```

`quality-config` without options reports policy and term counts. `--context false` disables additional context. Import an empty UTF-8 file to clear the global or book override. Imports are snapshots, not live links to a shared file; repeat the global import for each book. Each override accepts at most 512 terms and 32 KiB of UTF-8 input, `English = Vietnamese` per line, `#` comments; duplicate normalized keys are rejected. Combined structured glossary maximum is 512 terms. Match English terms case-insensitively; book-specific overrides global overrides import-time glossary. Legacy raw glossary remains untouched when overrides are absent; legacy malformed/non-pair entries are not structured terms, and only non-pair notes survive a merge. Never put credentials in glossary files. Existing translations and cache records are not changed by policy edits.

## Exact translation memory

Only when enabled, direct providers may reuse a prior provider-generated translation in the same book with exact source and block kind, identical policy/glossary fingerprint, prompt version, provider/model/endpoint fingerprint and exact context payload. The candidate must have no recorded deterministic warnings and be revalidated during save. No fuzzy matches, cross-book memory, reuse of externally saved or pre-v0.8.5 blocks, or semantic guarantee. Repeated text can have distinct meaning even with these constraints: keep memory off for contextual content where reuse is inappropriate. Model IDs do not prove immutable model weights. Turn on memory before starting translation to populate eligible records. A memory hit consumes a scheduler chunk attempt but makes no provider HTTP request; the existing request-budget gate conservatively stops the job when the request ceiling is reached even if a later block might hit memory. It is not a token or monetary budget.

## Context and segmentation

When context is enabled for direct providers, only the immediately preceding saved prose/list/heading/caption block on the same or previous page is used, at most 600 Unicode characters from its source and 600 from its translation. Context is sent as separate untrusted JSON data; the system prompt asks the model to translate only the current source. No chapter summary or retrieval system yet. In cloud or remote Ollama mode, context adds document text to outbound requests; enable it only with explicit consent. Existing cloud consent, endpoint policy and request-budget checks still apply. MCP receives the effective glossary but not the direct-provider context or memory. New imports prefer sentence/word boundaries for long prose near the 3,000-character cap; exceptionally long unbroken spans may still be split. Existing books are not resegmented.

## Deterministic quality checks

| Warning ID | Meaning |
|---|---|
| inline_code_missing | Missing balanced single-backtick span from source; strict mode rejects save |
| number_review | ASCII digit-run multiplicities changed; may be legitimate localization |
| glossary_review | A matching source glossary term lacks its expected target phrase |
| structure_review | Table/formula/code candidate requires review |
| unchanged_prose | At least eight words remain exactly unchanged |
| short_translation_review | Translation has less than half the source character count |
| protected_code_changed | Only in inspect: saved protected fenced code differs from source |

Other than the optional inline gate, checks are advisory. Existing minimum-length and protected-code safeguards still apply. No silent retry or extra paid review calls. A failed strict save rolls back QA and translation together, and the runner follows its existing error handling. Rule-based checks do not prove completeness, semantic accuracy, natural Vietnamese, code preservation outside explicit spans, or OCR correctness. A translation with warnings can still be exported; examine the report before using the result. QA records reflect policy at save time. `quality-inspect` rechecks a saved block under current policy without editing it or granting it memory eligibility. `quality-report` returns metadata, flags, page number (1-based), chunk ID (0-based), and counts of legacy-unreviewed blocks. It is local-only, not an MCP tool. No source, translation, credential or raw provider response is printed by these commands. Limit caps warning details at 1,000 rows; summary counts cover the full checkpoint.

## Iced UI

Library overview and cards show QA-recorded, flagged, cache-hit and legacy-unreviewed counts where available. The desktop opens SQLite read-only and treats a missing/unavailable QA table as unavailable rather than clean. Policy/glossary edits and detailed reports use CLI in this candidate. A native editor and interactive review workflow are planned for v0.9.0.

## Not implemented

No second LLM review agent, fuzzy/cross-book memory, autonomous model routing, token/USD accounting, full chapter context, visual glossary editor, full-layout reconstruction or native accessibility certification. Never automatically route local material to a different/cloud provider. No build, Cargo test, or native integration claim is made without running them.
