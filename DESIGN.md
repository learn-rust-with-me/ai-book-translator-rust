# Translator Professional desktop

The Rust desktop opens **Thư viện sách** by default. Build with `cargo build --workspace --locked` so the native backend and desktop are available together. Start the desktop with `cargo run --locked -p translator-desktop`. The current layout uses the workspace's Iced 0.14 runtime and the shared design framework. Earlier version notes below document previous layouts.

## Library and editing

- Use **Thêm PDF** to import files. The featured book follows the running job recorded in the queue, then the selected checkpoint, then a recent unfinished or recently configured book. **Gần đây** uses the checkpoint configuration modification time. Sorting and filtering only change the view. The batch action retains the checkpoint order and still needs explicit confirmation through the start button.
- Select a cover for details, QA and OCR metadata, local files, checkpoint selection and editing. **Chọn** enables selection across pages. Advanced settings include the checkpoint, backend, output font and single-file registration. Missing covers show a placeholder.
- **Tổng quan** keeps the saved section order. **Hàng đợi** separates active tasks from history and expands each job to show its budgets and reported usage. PDF availability comes from the checkpoint. A stored running state alone cannot establish that a worker is alive.
- **Hiệu đính** opens the first block of the filtered page. Arrows move within the page. Use **Danh sách khối** for filters and pagination. Compare source and translation side by side, inspect the source page, edit terms and open revision history. Save or discard drafts before changing books or blocks.
- **Ctrl+K** opens quick commands. **Esc** closes the dialog. **Alt+1…9** opens Tổng quan, Thư viện sách, Cấu hình AI, Kết nối MCP, Giao diện, Trợ giúp, Bảo mật, Hàng đợi and Hiệu đính respectively. **F1** opens help and **F5** refreshes the current checkpoint.

## Layout and local settings

The default viewport is 1280 × 850 logical pixels. Below 1000 px wide the 218 px sidebar becomes a 72 px rail. The grid has 3–6 columns, with a list alternative. The minimum window is 960 × 600. Source text and the featured title use Georgia on Windows and DejaVu Serif elsewhere, with system font fallback.

Choose system, light or dark mode and a jade, indigo or clay accent under **Giao diện**. Local `reader-settings.json` holds only mode, accent, compact sidebar and list preference. The reader accepts at most 4096 bytes and falls back to defaults on invalid input. Writes replace the settings file via a temporary file. Existing imported themes and dashboard layouts remain separate. See [contrast checks](designs/CONTRAST-REPORT.md).

## Change review and residual risk

The shell, library, queue, editor and theme changes use existing action handlers. Library startup scans local checkpoints and schedules missing covers through the existing backend. Queue rows require both book key and identity to show progress. The editor retains draft checks and uses the same lease and revision checks on save. Opening details, changing preferences and choosing a sort order grant no provider permissions. No storage migration, provider, PDF parser, MCP tool or scheduler change is required.

Local screenshots use synthetic fixtures and exercise normal and minimum window layouts. Real PDFium import/export, provider calls, OAuth, Linux desktop rendering, screen readers and high-DPI input still require separate validation. A concurrent change on disk can leave a displayed checkpoint snapshot stale until refresh. The backend remains responsible for checking the current book and completion state before writing.

---

# Historical design notes

# Addendum v0.7.5 — Durable Job Manager

New navigation destination **Hàng đợi (Alt+8)**. Display persisted job ID, book key, provider/model, textual state, actual checkpoint progress, chunk-attempt and HTTP-attempt budgets. Running is a stored state and not proof that a process is alive. Distinguish queued, paused, failed, cancelled, limited and completed. Use existing Professional tokens and shared action widgets; do not introduce a parallel theme engine. 20 jobs per page, active first, latest terminal history within the 1200-record list. Controls: start/recover, pause all, pause/resume/cancel per job, apply stored settings with fresh data consent. Explain that pause is cooperative and cancellation preserves translations. Retain existing library thumbnails and theme switching. Do not indicate USD spend, ETA, or completed PDF without actual evidence. Native keyboard, layout and accessibility checks remain pending.

---

# Addendum v0.7.0 — Security Center

The current desktop uses the existing Translator Professional design tokens and all previous themes. Security Center (Alt+7) is a new navigation destination. Show actual connection mode and pending/verified status in text, a Test MCP button, OS keyring instructions, cloud-consent status and an explicitly unverified audit gate. Keep the existing 44px action sizes, text labels, contrast rules and scrollable navigation. The cloud consent checkbox is session-only and reset when the provider/model changes; remote Ollama permission is reset when its URL changes. Never present successful security certification merely because a control is configured. Keyboard and native accessibility still require runtime testing.

---

# Translator Professional — Design System

**Product:** AI Book Translator · **Version:** 0.6.1 · **Platform:** native desktop, Rust Iced 0.13.1 · **Language:** Vietnamese-first, English technical identifiers.

## 1. Design direction and method

A document-production workspace for long-running book translation: calm, technical, clear, dependable. Users manage PDF files, AI providers, saved checkpoints and secure MCP connections. The central task is understanding what is saved, what remains, and the next safe action, not maximizing decorative elements.

Method adapted from the public UI/UX Pro Max workflow: identify product, audience, platform and visual direction; establish a reusable token system; design focused flows and stateful components; review accessibility and platform-specific behavior. The upstream skill and search script were not available locally and the attempt to fetch the repository failed (network/DNS). This is a manually designed adaptation of its published workflow, not an output generated by running its search engine. Iced is implemented directly against 0.13.1 rather than a web stack.

Suggested reproducible search when the upstream CLI is installed on a development machine:

```bash
python3 .agents/skills/ui-ux-pro-max/scripts/search.py "desktop document translation productivity dashboard" --design-system -p "AI Book Translator" -f markdown
python3 .agents/skills/ui-ux-pro-max/scripts/search.py "focus not obscured keyboard navigation" --domain ux
python3 .agents/skills/ui-ux-pro-max/scripts/search.py "form errors clear status" --domain ux
```

Adjust the path for your installation. These are optional design-time commands; neither the Rust build nor the app requires Python.

## 2. Information architecture

| Screen | Main responsibility | Primary action |
|---|---|---|
| Tổng quan | Current book, saved/pending chunks, connection summaries, export status | Register book or configure AI; stop a running worker |
| Thư viện sách | Select existing checkpoint, register source PDF, set font/backend | Đăng ký sách |
| Cấu hình AI | Workspace MCP, Ollama, OpenAI, Gemini, Claude; conditional fields and credential presence | Bắt đầu dịch (direct providers) or Thiết lập MCP |
| Kết nối MCP | Local server, port, copy local URL, HTTPS tunnel, OAuth, retry, diagnostics | Start MCP, then start tunnel after guards pass |
| Giao diện | Built-in and runtime custom themes, import/export, basic editor, layout order | Import theme / choose theme |
| Trợ giúp | Quick start, keyboard commands, Agent Instructions | Copy Agent Instructions |

Default workflow: register/open book → choose AI → for direct provider start worker, for Workspace configure secure MCP and an Agent → monitor SQLite checkpoints → export only when complete. The dashboard has no fabricated progress or estimated completion time. Unknown progress is shown as an em dash; completed counts refer to saved chunks, not physical pages. “MCP local responded” and “public HTTPS verified” are separate from OAuth authentication and from active translation.

## 3. Desktop layout

- Reference viewport: 1280 × 850 logical pixels. Minimum supported window: 960 × 600 (verify at actual DPI). Left sidebar 232px, main padding 24px, card padding 20px. Main content scrolls; a persistent command bar sits above it, not on top of focusable content. Notices are in the scrollable content rather than an overlay. Navigation resets the scroll position.
- Six labelled navigation buttons in a fixed order; shortcut hints Alt+1 through Alt+6. Main heading 32px; section headings 20px; normal copy 16px; supporting labels 14px; large metrics 32px, percentage 40px. Use system sans serif with semibold headings and monospace for values and URLs; no runtime font downloads. Test Vietnamese IME, glyph coverage and line breaks on Windows and Linux.
- Dashboard: book selection, full-width progress card, three metric cards, adjacent MCP and HTTPS summaries, PDF output. Preserve the user's existing four-section dashboard ordering. Main workflow forms are on separate pages, with helper text directly below the relevant control.
- Use whitespace, borders, text and restrained blue as the primary hierarchy. No gratuitous animation, charts, gradients or illustrative icons. Keep the existing runtime theme selector; Professional is the default on fresh installs, and previously persisted themes remain selected.

## 4. Design tokens

`design-tokens.json` is the canonical runtime-compatible schema v1. It can be imported into v0.6.0; in v0.6.1 the built-in Professional preset reads it at compile time. For a custom version, copy the JSON and change `name` before import. `designs/desktop-ui-tokens.json` is a supplementary compile-time token set for richer semantic states, control dimensions and layout. It is not part of the older runtime import schema.

| Role | Token | Usage |
|---|---|---|
| Canvas | #F4F7FB | Main window |
| Surface / input | #FFFFFF | Panels, forms |
| Ink | #172338 | Body, headings |
| Muted | #475569 | Hints, secondary text, placeholders |
| Primary | #1D4ED8 | Selected navigation, main action, progress |
| Primary hover / pressed | #1E40AF / #1E3A8A | Pointer states |
| Control border | #748298 | Input and secondary button boundaries |
| Decorative divider | #D9E1EA | Non-essential panel borders only |
| Focus | #1D4ED8 | 3px input focus border |
| Success | #166534 on #ECF8EF | Confirmed states, explicit text |
| Warning | #854D0E on #FFF6DB | Missing credential, OAuth pending |
| Error | #B42318 on #FDECEA | Errors and destructive intent |
| Disabled | #475569 on #E8EDF4 | Unavailable action; explain reason nearby |

Spacing: 4, 8, 12, 16, 20, 24, 32px. Card radius 12px; input/button radius 8px. Flat elevation. The UI token file also defines a 44px button height and 12px progress-bar height. Base token gap controls theme-specific panel spacing. Custom themes keep their own styles, but are not covered by Professional's contrast assessment.

## 5. Components and interaction rules

- **Button:** blue/white primary, outlined secondary, red outlined stop action; distinct hover and pressed states. Disabled buttons do not emit a message. Use short visible verbs. Actions that stop processes retain committed checkpoint data. The command bar provides a keyboard equivalent to pointer-only Iced controls.
- **Text input:** label above, 12px padding, meaningful helper below, dark placeholder, visible 3px focus border. Read-only when a worker or config operation locks a field. No input for raw API keys; use environment variables and show only presence, not authentication success.
- **Pick list:** visible label, readable selection, full width, explicit field border. Locked configurations show the current value rather than an editable selector. Use existing Iced menu behavior; audit actual menu focus and selection with keyboard/assistive technology.
- **Progress:** use exact saved chunks / total chunks from SQLite; show remaining count and numerical percentage plus bar. No progress bar for unknown total. Distinguish running local worker from MCP availability. Do not equate a health response with successful OAuth sign-in.
- **Status:** text labels plus semantic color. Errors include a message; sensitive tokens are never shown. Public URL copy and tunnel launch remain guarded by existing checks. Local-only mode must not expose the books publicly.
- **AI settings:** show model, local base URL only for Ollama, test chunk limit and key environment-variable presence for cloud providers. Warn that cloud translation sends book text to the selected provider. Keep old provider state and checkpoints; no automatic provider fallback.
- **Keyboard alternatives:** Tab/Shift+Tab via Iced focus operations, Ctrl+K focuses the persistent command input, Alt+1…6 navigate, F1 help, F5 refresh. Internal commands support selecting books, choosing provider/theme, starting/stopping tasks, testing/copying URLs, exporting, form field values, and theme radius/spacing. This is not a shell. Check that every command and button uses the same state guard. Do not type secrets into this field.

## 6. Accessibility targets (WCAG 2.2 A/AA, adapted for native software)

WCAG is a web standard. WCAG2ICT supplies informative guidance for native software; the following table is an engineering checklist, not a conformance certificate. The scope is the **Professional** preset, not all custom themes, external OAuth browser flows, PDF accessibility tagging, or the operating system's file dialog.

| Criterion | Implementation / test | Current evidence |
|---|---|---|
| 1.4.1 Use of Color | Labels, counts, explicit states; color supplementary | Code review |
| 1.4.3 Contrast (Minimum) | Normal text ≥4.5:1; apply even to headings | Token calculation passed, render audit pending |
| 1.4.11 Non-text Contrast | Important input borders, focus and progress fill ≥3:1 | Token calculation passed, widgets/render pending |
| 1.4.4 Resize Text; 1.4.10 Reflow | Scrollable panes, fluid main width, OS scaling | Test at 100/125/150/200%; minimum-window restriction may affect reflow; not verified |
| 2.1.1 Keyboard; 2.1.2 No Keyboard Trap | Tab operations, shortcuts, command alternatives | Implemented source, keyboard/IME/dialog test pending |
| 2.4.3 Focus Order; 2.4.7 Focus Visible | Logical page order, 3px input focus border | Input styling implemented, native controls need verification |
| 2.4.11 Focus Not Obscured (Minimum) | Non-overlapping command area, scrollable body | Verify focus scrolls into view; Iced focus operation alone may not ensure it |
| 2.5.8 Target Size (Minimum) | Major buttons 44 logical pixels, input padding 12px, spacing | Design target exceeds 24 CSS px reference; OS/native widget size and slider/menu audit pending |
| 3.2.3 Consistent Navigation | Six fixed labelled sections | Code review |
| 3.3.1 Error Identification; 3.3.2 Labels or Instructions | Field labels, helpers, validation of chunk limit, state-dependent actions | Code review, runtime test pending |
| 4.1.2 Name, Role, Value; 4.1.3 Status Messages | Native controls, textual states | Screen-reader semantics and announcements not verified; requires NVDA/Narrator and platform accessibility tree audit |

No claim of WCAG 2.2 AA conformance is made. Key limitations are Iced 0.13.1 keyboard/accessibility support, untested focus behavior, default native dropdown/slider rendering, and OS text scaling. Actual screen-reader support cannot be inferred from the presence of text labels.

## 7. Implementation and maintenance

- `crates/iced-design-framework/src/professional.rs`: read the two JSON token files, native styles, contrast unit tests.
- `desktop/src/ui.rs`: six presentation views and shared availability predicates.
- `desktop/src/commands.rs`: keyboard command routing (no shell execution).
- `desktop/src/main.rs`: existing App/Message/Update state, UI integration, keyboard subscription, window settings.
- `designs/CONTRAST-REPORT.md`: measured token pairs. `designs/preview.html`: static browser representation using sample data, not a screenshot of the Iced app.
- Existing backend source remains unchanged. No change to SQLite schema or provider adapters. Existing themes remain available. Built-in Professional updates require rebuilding; imported JSON themes can change at runtime within the existing schema.

## 8. Acceptance and QA

Build `cargo check --workspace`, `cargo test --workspace`, `cargo build --workspace`, then `cargo run -p translator-desktop`. Inspect at default and minimum window size; test OS scaling, long Vietnamese strings and filenames, empty library, invalid port/credentials, running/stopped worker, HTTP 429, OAuth pending, complete/incomplete export, existing theme migration and theme switch during MCP. Run a keyboard-only workflow (including dialog cancel, command fallback and Tab/Shift+Tab) and validate accessibility tree, announcements and visible focus with NVDA/Narrator. Use a synthetic PDF, not confidential data, for any public tunnel tests. The environment used to produce this package does not have Cargo or a native graphical build, so those tests are outstanding.

## References

- UI/UX Pro Max: https://github.com/nextlevelbuilder/ui-ux-pro-max-skill (published workflow; CLI not run).
- WCAG 2.2: https://www.w3.org/TR/WCAG22/ ; non-web interpretation: https://www.w3.org/TR/wcag2ict/ .
- Iced 0.13.1 API and source: https://docs.rs/crate/iced/0.13.1 ; https://github.com/iced-rs/iced/tree/0.13.1 .

## 9. Runtime design tokens (schema v1)

```design-tokens
{
  "schema_version": 1,
  "name": "Translator Professional",
  "background": "#F4F7FB",
  "surface": "#FFFFFF",
  "ink": "#172338",
  "primary": "#1D4ED8",
  "success": "#166534",
  "danger": "#B42318",
  "border": "#748298",
  "input": "#FFFFFF",
  "button_ink": "#FFFFFF",
  "card_radius": 12,
  "button_radius": 8,
  "input_radius": 8,
  "border_width": 1,
  "gap": 16,
  "heading_size": 32,
  "shadow": false,
  "headline_font": "system",
  "body_font": "system",
  "mono_font": "monospace"
}
```


## v0.6.2 — Book Library / cover grid

- Library opens from Alt+2. Summary counts, batch PDF registration, explicit file-name search and status filter; wrapping grid with 12 cards per page. Preserve selection across filters/pages; display count. Separate selected-for-batch and active-checkpoint states.
- A card displays rendered first PDF page (local cache), original filename or legacy key, named phase, numeric percent, counts, progress bar and text-labelled open/selection controls. Missing covers use a text placeholder, not a fabricated cover. Keep source aspect ratio (Contain).
- New tokens in `designs/desktop-ui-tokens.json`: `library_cover_width` 132, `library_cover_height` 188, `library_cover_area` 208, `library_card_padding` 16, `library_card_width` 272, `library_grid_gap` 12. Theme controls remain shared.
- Target: text labels independent of color, 44px action heights, clear errors, keyboard commands, no animated progress. No native accessibility conformance claim before runtime testing.
- Empty/loading/error states separate; progress read from SQLite in background; cover rendering separate, bounded, no network; queue one book at a time.

## v0.8.0 — Book library extraction indicators

Use existing typography, spacing and semantic warning color. Each newly indexed book card exposes page count, OCR page count, preserved blocks and a textual review warning. A local button opens document.json; do not auto-open it or upload it. Old checkpoints show no new indicators. OCR configuration is displayed as environment configured/not configured, not as a verified connection or successful result.

## v0.8.5 library QA metadata

Read-only per-book and library-wide counters: QA-recorded chunks, flagged chunks, exact-memory hits, historical unreviewed chunks. Warning labels use existing design tokens and are text-labeled (not color-only). Missing QA data is not a successful review. Detailed reports and policy configuration are CLI-only in this release; GUI editing belongs to the next release. No new claim of WCAG conformance without native testing.

## v0.9.0 Professional Workspace
Navigation Alt+9; each book card opens its local workspace. A page preview uses a fixed 520 logical pixel viewport; a paired English source / Vietnamese editor uses 300px height; glossary editors use 180px. Values in designs/desktop-ui-tokens.json (`workspace_preview_height`, `workspace_editor_height`, `workspace_glossary_height`). Use shared panel, heading and action components, typography tokens and visible focus border. Explicit Save/Discard, text-labelled status and paged block/revision lists. Avoid claiming native accessibility conformance until tested.

## v0.9.5 System Monitor and usage
Dashboard adds a panel using existing `heading`, `body`, `muted`, `panel` and progress-height design token. Show measured CPU percentage and available/total RAM with numeric text, never color alone. Missing measurements display explicit unavailable state. Jobs show reported response coverage and token categories, not inferred billing. No changes to design-token palette/schema. Keyboard navigation and existing themes unchanged.
