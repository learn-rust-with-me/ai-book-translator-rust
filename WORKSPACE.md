# Professional Workspace v0.9.0

Development candidate built from v0.8.5. Rust/Iced native GUI, local database, PDFium process boundary. No Python runtime or new third-party library families. The desktop now links the existing backend library for local editor operations, and reuses the backend executable for native PDF rendering/export.

## Quick start (Windows)

1. Close the previous GUI, scheduler, CLI translation and MCP. Back up the whole work directory and configuration files. Do not overwrite the backup with the new project.
2. Extract the new ZIP to a separate directory. Restore work and the trusted matching PDFium 7350 DLL to native/pdfium.dll. Keep your current OCR configuration if applicable.
3. In the new project root, run `cargo generate-lockfile`, `cargo fmt --all`, `cargo check --workspace --locked`, `cargo test --workspace --locked`, `cargo build --workspace --locked` and `cargo run -p translator-desktop --locked` sequentially. This source release has not been compiled in its packaging environment.
4. Alt+2 -> choose an existing book -> "Mo khong gian hieu dinh" (the actual UI labels use Vietnamese diacritics). Alt+9 returns to the workspace.
5. Choose the original or translated PDF. The translated PDF must already have been exported. Navigate by page number or previous/next. For the selected block, use the source-page button; output pages are not one-to-one with source pages.
6. Filter blocks: all, saved, pending, QA warnings, no historical QA. Select a block, compare English and Vietnamese, edit only an existing translation, save or discard. Protected code and pending blocks are read-only here.
7. A revision preserves old and new text in SQLite. Restore a prior version into the draft, then explicitly save it as a new revision. Editing never silently replaces an existing PDF: an old current export is archived and the book must be exported again. Close a PDF in other applications if Windows prevents renaming it.
8. Open Glossary Editor to edit the global snapshot and book terms as `English = Vietnamese` (one per line). This is a per-book snapshot, not a live global dictionary. Reload the selected block to re-evaluate warnings. Historical QA filter results remain recorded-at-save, not a full new audit.
9. Select "Xuat lai PDF" after saving all drafts and completing the book. The existing output engine still includes original pages followed by translated pages. Earlier completed jobs are historical and not rewritten; use current PDF readiness in the library to see whether the latest translation needs exporting.

## Native preview

`cargo run -p ai-book-translator -- --work work/my-book preview-page --page 1 --output preview.png`

Add `--translated` for the current translated PDF. Output path must not already exist; this is local CLI only. The desktop uses a temporary directory, reads the PNG into memory, and deletes the temporary file. Each request runs in an isolated PDFium child, with 45 s wall time and 1200 x 1800 maximum target dimensions. PDF input limit remains 256 MiB, so very large output PDFs may be rejected for preview. This is crash isolation, not an OS sandbox. PDFium is not bundled. Viewer is raster-only: no native text selection, zoom, continuous scroll, page search, link navigation or dual PDF panes in this version.

## Revision integrity

- Local edits go through `Book::revise_translation`; the MCP tool set and direct AI save rules remain unchanged.
- The optimistic token hashes chunk ID, latest revision ID and saved text, so ABA edits invalidate old tokens. Validate book identity before saving.
- Check for active pending leases within an immediate SQLite transaction. Stop all external workers before editing; the lease check does not guarantee an unrelated process is stopped between requests. The GUI also blocks writes while its managed scheduler/MCP is active.
- Reject protected code, pending chunks, empty/oversized or suspiciously short text, wrong identity and strict-inline failures. The old worker token is deleted after editing. QA, revision history and the text update commit together. Edited records are `external`, not eligible as provider memory seeds; already reused translations are not automatically rewritten.
- Move `book_vi.pdf` to a unique `book_vi-archive-<uuid>.pdf` before commit. A failed rename rolls back the SQLite transaction. A crash or commit failure after rename can leave an extra archive and no current PDF (safe to rebuild), rather than a stale current PDF after a committed revision. File and SQLite changes are not a single atomic transaction. Keep backups and manage archived PDF disk usage manually.
- History stores document text locally (128 MiB history text limit per book); no extra cloud calls. Drafts are memory-only, preserved while switching sidebar pages, and must be saved before app exit. Switching blocks/books requires saving or discarding drafts.
- All editor paths are checked against the selected library and book identity. Local CLI preview accepts an explicit output path but never overwrites an existing path. No new remote MCP tool is exposed.

## Metrics and limits

The editor displays durable HTTP-attempt counters for the matching book identity from the currently loaded scheduler job list. It does not count all direct CLI/MCP requests, and is not token usage, billing or an estimate of USD cost. No automatic Review Agent, model routing, model discovery or per-model price catalog. Existing provider configuration is retained. This release prioritizes local review and document viewing. Native compilation, GUI, accessibility, end-to-end provider and PDF export validation remain release gates.

## Scrolling long translations and glossaries

The translation field and both glossary fields display whole lines and split leftover space between the top and bottom margins. Iced measures one extra logical pixel in the scrolling workspace to clip glyphs that extend beyond their line. Long words wrap visually. These layout changes leave the draft text, edit permissions, lease checks and save path unchanged.

A Linux software-rendering check compared incremental frames with full redraws using synthetic Vietnamese text at 100%, 125%, 150% and 200% scale. It covered both field heights, short drafts, wrapped text and long strings without spaces. Recheck after changes to the font or Iced layout rules, especially if a parent constrains the field to its exact visible height. Windows, GPU rendering and live IME composition remain unverified.

## Tests

`cargo test -p ai-book-translator --test workspace_review --locked`

Four Rust tests cover optimistic edits/ABA/history, old PDF preservation and re-export requirement, strict-inline/lease/code protections, glossary conflict and QA filters, memory origin and token invalidation. They use synthetic checkpoints, not real PDF rendering or AI. The packaging environment ran SQLite statements and archive rename separately; Rust tests are not yet executed. See security/WORKSPACE-REPORT.md.
