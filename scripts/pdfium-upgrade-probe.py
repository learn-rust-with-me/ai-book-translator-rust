"""CI-only, disposable PDFium wrapper upgrade candidate. Never run against a user's working copy."""
import hashlib
import os
import pathlib
import tomllib

assert os.environ.get("GITHUB_ACTIONS") == "true", "CI runner only"
root = pathlib.Path.cwd()
assert root == pathlib.Path(os.environ["GITHUB_WORKSPACE"]).resolve()
manifest = root / "Cargo.toml"
old = manifest.read_text(encoding="utf-8")
before = tomllib.loads(old)
assert before["dependencies"]["pdfium-render"] == "=0.8.36"
line = 'pdfium-render = "=0.8.36"'
replacement = 'pdfium-render = { version = "=0.9.7", default-features = false, features = ["pdfium_7350", "image_025", "thread_safe"] }'
assert old.count(line) == 1
new = old.replace(line, replacement)
before["dependencies"]["pdfium-render"] = {
    "version": "=0.9.7",
    "default-features": False,
    "features": ["pdfium_7350", "image_025", "thread_safe"],
}
assert tomllib.loads(new) == before
lock = root / "Cargo.lock"
baseline = pathlib.Path(os.environ["RUNNER_TEMP"]) / "abt-pdfium-before.lock"
assert not baseline.exists()
baseline.write_bytes(lock.read_bytes())
manifest.write_text(new, encoding="utf-8", newline="\n")
# 0.9 exposes a fallible bitmap conversion. Preserve existing limits and fail
# closed on conversion error; never fabricate a preview or an OCR image.
for filename, old_text, new_text, count in (
    ("src/ocr.rs", "let image = bitmap.as_image();", 'let image = bitmap.as_image().map_err(|e| anyhow!("PDFium OCR bitmap conversion: {e:?}"))?;', 1),
    ("src/workers.rs", ".as_image()\n        .save_with_format", '.as_image()\n        .map_err(|e| anyhow::anyhow!("PDFium bitmap conversion: {e:?}"))?\n        .save_with_format', 2),
):
    path = root / filename
    text = path.read_text(encoding="utf-8")
    assert text.count(old_text) == count, filename
    patched = text.replace(old_text, new_text)
    path.write_text(patched, encoding="utf-8", newline="\n")
    print("ABT-PDFIUM-SOURCE-PATCH", filename, hashlib.sha256(text.encode()).hexdigest(), hashlib.sha256(patched.encode()).hexdigest())

# PdfPageIndex is now signed. Reject negative/out-of-range counts instead of
# using an unchecked cast or bypassing the source page-count consistency check.
for filename, old_text, new_text in (
    ("src/extract.rs", "if usize::from(p.pages().len()) != page_map.len() {", 'let page_count = usize::try_from(p.pages().len()).context("Invalid PDFium page count")?;\n        if page_count != page_map.len() {'),
    ("src/workers.rs", "let pages = u32::from(doc.pages().len());", 'let pages = u32::try_from(doc.pages().len()).context("Invalid PDFium page count")?;'),
):
    path = root / filename
    text = path.read_text(encoding="utf-8")
    assert text.count(old_text) == 1, filename
    patched = text.replace(old_text, new_text)
    path.write_text(patched, encoding="utf-8", newline="\n")
    print("ABT-PDFIUM-PAGE-COUNT-PATCH", filename, hashlib.sha256(text.encode()).hexdigest(), hashlib.sha256(patched.encode()).hexdigest())
