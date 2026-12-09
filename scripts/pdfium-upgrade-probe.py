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

# 0.9 initializes process-global bindings exactly once. Preserve the existing
# trusted path selection and make the app own that single lifetime.
path = root / "src/extract.rs"
text = path.read_text(encoding="utf-8")
old_bind = "pub(crate) fn bind_pdfium() -> Result<Pdfium> {\n    if let Some(path) = std::env::var_os(\"BOOK_PDFIUM_LIBRARY\") {\n        let path = PathBuf::from(path);\n        if !path.is_absolute() || !path.is_file() {\n            bail!(\"BOOK_PDFIUM_LIBRARY must point to an existing absolute DLL/shared library path: {}\", path.display());\n        }\n        return Pdfium::bind_to_library(&path)\n            .map(Pdfium::new)\n            .map_err(|e| anyhow!(\"Cannot load PDFium {}: {e:?}\", path.display()));\n    }\n    let mut dirs = Vec::new();\n    if let Some(root) = std::env::var_os(\"BOOK_TRANSLATOR_ROOT\") {\n        dirs.push(PathBuf::from(root).join(\"native\"));\n    }\n    if let Ok(cwd) = std::env::current_dir() {\n        dirs.push(cwd.join(\"native\"));\n    }\n    if let Ok(exe) = std::env::current_exe() {\n        if let Some(parent) = exe.parent() {\n            dirs.push(parent.to_owned());\n            dirs.push(parent.join(\"native\"));\n        }\n    }\n    for dir in dirs {\n        let path = Pdfium::pdfium_platform_library_name_at_path(&dir);\n        if path.is_file() {\n            return Pdfium::bind_to_library(&path)\n                .map(Pdfium::new)\n                .map_err(|e| anyhow!(\"Cannot load PDFium {}: {e:?}\", path.display()));\n        }\n    }\n    bail!(\"PDFium unavailable. Install matching PDFium in native/ or set BOOK_PDFIUM_LIBRARY to an absolute trusted library. System DLL search disabled.\")\n}\n"
new_bind = "fn resolve_pdfium_path() -> Result<PathBuf> {\n    if let Some(path) = std::env::var_os(\"BOOK_PDFIUM_LIBRARY\") {\n        let path = PathBuf::from(path);\n        if !path.is_absolute() || !path.is_file() {\n            bail!(\"BOOK_PDFIUM_LIBRARY must point to an existing absolute DLL/shared library path: {}\", path.display());\n        }\n        return Ok(path);\n    }\n    let mut dirs = Vec::new();\n    if let Some(root) = std::env::var_os(\"BOOK_TRANSLATOR_ROOT\") {\n        dirs.push(PathBuf::from(root).join(\"native\"));\n    }\n    if let Ok(cwd) = std::env::current_dir() {\n        dirs.push(cwd.join(\"native\"));\n    }\n    if let Ok(exe) = std::env::current_exe() {\n        if let Some(parent) = exe.parent() {\n            dirs.push(parent.to_owned());\n            dirs.push(parent.join(\"native\"));\n        }\n    }\n    for dir in dirs {\n        let path = Pdfium::pdfium_platform_library_name_at_path(&dir);\n        if path.is_file() {\n            return Ok(path);\n        }\n    }\n    bail!(\"PDFium unavailable. Install matching PDFium in native/ or set BOOK_PDFIUM_LIBRARY to an absolute trusted library. System DLL search disabled.\")\n}\n\n/// PDFium 0.9 uses process-global bindings. Keep one initialized handle alive\n/// for the lifetime of the process; serialize initialization and never switch\n/// libraries or silently fall back to a system DLL after configuration changes.\nstatic PDFIUM_RUNTIME: std::sync::OnceLock<(PathBuf, Pdfium)> = std::sync::OnceLock::new();\nstatic PDFIUM_INIT: std::sync::Mutex<()> = std::sync::Mutex::new(());\n\nfn bind_pdfium_at(path: &Path) -> Result<&'static Pdfium> {\n    if !path.is_file() {\n        bail!(\"PDFium library path is not an existing file: {}\", path.display());\n    }\n    let path = path\n        .canonicalize()\n        .with_context(|| format!(\"Cannot resolve PDFium library {}\", path.display()))?;\n    let _guard = PDFIUM_INIT\n        .lock()\n        .map_err(|_| anyhow!(\"PDFium initialization lock poisoned\"))?;\n    if let Some((loaded, pdfium)) = PDFIUM_RUNTIME.get() {\n        if loaded != &path {\n            bail!(\"PDFium library already initialized from a different path; restart the process\");\n        }\n        return Ok(pdfium);\n    }\n    let bindings = Pdfium::bind_to_library(&path)\n        .map_err(|e| anyhow!(\"Cannot load PDFium {}: {e:?}\", path.display()))?;\n    let pdfium = Pdfium::new(bindings);\n    PDFIUM_RUNTIME\n        .set((path, pdfium))\n        .map_err(|_| anyhow!(\"PDFium runtime unexpectedly initialized\"))?;\n    let (_, pdfium) = PDFIUM_RUNTIME\n        .get()\n        .context(\"PDFium runtime initialization failed\")?;\n    Ok(pdfium)\n}\n\npub(crate) fn bind_pdfium() -> Result<&'static Pdfium> {\n    let path = resolve_pdfium_path()?;\n    bind_pdfium_at(&path)\n}\n"
assert text.count(old_bind) == 1, "unexpected binding implementation"
patched = text.replace(old_bind, new_bind)
test_marker = "    #[test]\n    #[ignore = \"requires native PDFium and a local CMap regression fixture\"]"
new_tests = "    #[test]\n    fn missing_pdfium_path_is_rejected_without_initialization() {\n        let temp = tempfile::tempdir().unwrap();\n        assert!(bind_pdfium_at(&temp.path().join(\"missing-native-library\")).is_err());\n    }\n\n    #[test]\n    #[ignore = \"requires trusted PDFium and a local scanned PDF\"]\n    fn pdfium_binding_lifecycle() {\n        let temp = tempfile::tempdir().unwrap();\n        let missing = temp.path().join(\"missing-native-library\");\n        assert!(bind_pdfium_at(&missing).is_err());\n\n        // Concurrent callers must receive the same initialized handle; never\n        // race a second call to Pdfium::new. No concurrent document mutations.\n        let handles = std::thread::scope(|scope| {\n            let threads: Vec<_> = (0..4)\n                .map(|_| scope.spawn(|| bind_pdfium().unwrap()))\n                .collect();\n            threads\n                .into_iter()\n                .map(|t| t.join().unwrap())\n                .collect::<Vec<_>>()\n        });\n        let pdfium = handles[0];\n        assert!(handles.iter().all(|p| std::ptr::eq(*p, pdfium)));\n        let source = PathBuf::from(std::env::var_os(\"BOOK_TEST_SCAN\").expect(\"Set BOOK_TEST_SCAN\"));\n        for _ in 0..3 {\n            let current = bind_pdfium().unwrap();\n            assert!(std::ptr::eq(current, pdfium));\n            let doc = current.load_pdf_from_file(&source, None).unwrap();\n            assert_eq!(doc.pages().len(), 2);\n        }\n\n        // A different existing path must be rejected before the native loader\n        // sees it, even though the runtime is already available.\n        let other = temp.path().join(\"different-native-library\");\n        std::fs::write(&other, b\"not a native library\").unwrap();\n        let error = match bind_pdfium_at(&other) {\n            Ok(_) => panic!(\"switch must fail\"),\n            Err(error) => error,\n        };\n        assert!(error.to_string().contains(\"different path\"));\n        assert!(bind_pdfium_at(&missing).is_err());\n        assert!(std::ptr::eq(bind_pdfium().unwrap(), pdfium));\n        println!(\"ABT-PDFIUM-LIFECYCLE-PASS: concurrent init, repeated reads and rejected path changes\");\n    }\n\n"
assert patched.count(test_marker) == 1
patched = patched.replace(test_marker, new_tests + test_marker)
path.write_text(patched, encoding="utf-8", newline="\n")
print("ABT-PDFIUM-LIFECYCLE-PATCH", hashlib.sha256(text.encode()).hexdigest(), hashlib.sha256(patched.encode()).hexdigest())
