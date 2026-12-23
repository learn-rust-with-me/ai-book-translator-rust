# Desktop artwork

These local assets come from the approved Book Translator design. The Rust desktop embeds them at compile time. Book covers are rendered separately from the user's PDFs.

- `lake-light.png` and `lake-dark.png` are the two landscapes behind the featured book.
- `mark-light.png` and `mark-dark.png` are the sidebar marks.
- `symbols.a8` stores one 48 × 48 alpha mask per icon, in the order of the `Icon` enum in `desktop/src/ui/art.rs`. Each row has 48 bytes, left to right, starting at the top. A value of 0 is transparent and 255 is opaque. There is no header or padding. The renderer applies theme colors and caches the resulting handles.

Keep the icon order and the mask file in sync. The byte count is checked at compile time and tests check that every glyph has ink and transparency.
