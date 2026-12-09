//! Run native PDF operations in a separate process, with a wall-clock timeout
//! and a reduced environment. This is crash isolation, not an OS sandbox.
use crate::Book;
use anyhow::{bail, Context, Result};
use serde_json::Value;
use std::{
    ffi::{OsStr, OsString},
    path::Path,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

fn call(work: &Path, args: &[OsString], timeout: Duration) -> Result<Value> {
    crate::deployment::require_memory()?;
    let dir = tempfile::tempdir()?;
    let stdout = dir.path().join("out");
    let stderr = dir.path().join("err");
    let mut cmd = Command::new(std::env::current_exe()?);
    // Preserve only operating-system launch essentials and explicitly configured DLL location.
    cmd.env_clear();
    for k in [
        "SystemRoot",
        "WINDIR",
        "SYSTEMDRIVE",
        "TEMP",
        "TMP",
        "TMPDIR",
        "LANG",
        "LC_ALL",
        "BOOK_TRANSLATOR_ROOT",
        "BOOK_PDFIUM_LIBRARY",
        "BOOK_OCR_EXECUTABLE",
        "BOOK_OCR_LANG",
        "BOOK_OCR_TESSDATA",
    ] {
        if let Some(v) = std::env::var_os(k) {
            cmd.env(k, v);
        }
    }
    cmd.arg("--work")
        .arg(work)
        .args(args)
        .stdin(Stdio::null())
        .stdout(std::fs::File::create(&stdout)?)
        .stderr(std::fs::File::create(&stderr)?);
    let mut child = cmd.spawn().context("Cannot launch PDF worker")?;
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) => {}
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(e.into());
            }
        }
        let oversized = [&stdout, &stderr]
            .iter()
            .any(|p| std::fs::metadata(p).is_ok_and(|m| m.len() > 1024 * 1024));
        if start.elapsed() > timeout || oversized {
            let _ = child.kill();
            let _ = child.wait();
            bail!("PDF worker exceeded time or output limit; no successful result published");
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    if !status.success() {
        let data = security_core::bounded_read(&stderr, 1024 * 1024).unwrap_or_default();
        let text = String::from_utf8_lossy(&data);
        let detail: String = text
            .chars()
            .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
            .take(4096)
            .collect();
        bail!("PDF worker failed ({status}): {detail}");
    }
    serde_json::from_slice(&security_core::bounded_read(&stdout, 1024 * 1024)?)
        .context("Invalid PDF worker result")
}
fn args(values: &[&OsStr]) -> Vec<OsString> {
    values.iter().map(|s| s.to_os_string()).collect()
}
pub fn init(root: &Path, source: &Path, font: &Path, glossary: Option<&Path>) -> Result<Value> {
    if root.exists() {
        bail!("Checkpoint exists; choose a new directory");
    }
    let parent = root
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    std::fs::create_dir_all(parent)?;
    let stage = tempfile::Builder::new()
        .prefix(".pdf-import-")
        .tempdir_in(parent)?;
    let work = stage.path().join("book");
    let mut a = args(&[
        OsStr::new("internal-init"),
        OsStr::new("--input"),
        source.as_os_str(),
        OsStr::new("--font"),
        font.as_os_str(),
    ]);
    if let Some(p) = glossary {
        a.extend(args(&[OsStr::new("--glossary"), p.as_os_str()]));
    }
    let seconds = if std::env::var_os("BOOK_OCR_EXECUTABLE").is_some() {
        3600
    } else {
        300
    };
    call(&work, &a, Duration::from_secs(seconds))?;
    if root.exists() {
        bail!("Checkpoint appeared during import; refusing replacement");
    }
    std::fs::rename(&work, root).context("Cannot publish completed checkpoint")?;
    Book::open(root)?.progress()
}
pub fn build(root: &Path) -> Result<Value> {
    call(root, &["internal-build".into()], Duration::from_secs(300))
}
pub fn cover(root: &Path) -> Result<Value> {
    call(root, &["internal-cover".into()], Duration::from_secs(45))
}
pub fn render_cover(root: &Path) -> Result<Value> {
    use pdfium_render::prelude::*;
    let source = security_core::checked_file(root, "source.pdf", false)?;
    security_core::check_pdf(&source)?;
    let out = security_core::checked_file(root, "cover-v1.png", true)?;
    if out.is_file() {
        return Ok(serde_json::json!({"cover_ready":true}));
    }
    let pdfium = crate::extract::bind_pdfium()?;
    let doc = pdfium
        .load_pdf_from_file(&source, None)
        .map_err(|e| anyhow::anyhow!("PDFium: {e:?}"))?;
    let page = doc
        .pages()
        .get(0)
        .map_err(|e| anyhow::anyhow!("PDFium cover: {e:?}"))?;
    let bitmap = page
        .render_with_config(
            &PdfRenderConfig::new()
                .set_target_width(360)
                .set_maximum_height(520),
        )
        .map_err(|e| anyhow::anyhow!("PDFium render: {e:?}"))?;
    let tmp = tempfile::NamedTempFile::new_in(root)?;
    bitmap
        .as_image()
        .map_err(|e| anyhow::anyhow!("PDFium bitmap conversion: {e:?}"))?
        .save_with_format(tmp.path(), image::ImageFormat::Png)?;
    match tmp.persist_noclobber(&out) {
        Ok(_) => {}
        Err(e) if e.error.kind() == std::io::ErrorKind::AlreadyExists => {
            security_core::checked_file(root, "cover-v1.png", false)?;
        }
        Err(e) => return Err(e.error.into()),
    }
    Ok(serde_json::json!({"cover_ready":true}))
}

/// Local viewer only: the caller owns the temporary output directory. No MCP tool.
pub fn preview(root: &Path, page: u32, translated: bool, output: &Path) -> Result<Value> {
    if page == 0 {
        bail!("Page numbers start at 1")
    }
    let output = if output.is_absolute() {
        output.to_path_buf()
    } else {
        std::env::current_dir()?.join(output)
    };
    let mut a = vec![
        "internal-preview".into(),
        "--page".into(),
        page.to_string().into(),
        "--output".into(),
        output.into_os_string(),
    ];
    if translated {
        a.push("--translated".into());
    }
    call(root, &a, Duration::from_secs(45))
}
pub fn render_preview(root: &Path, page: u32, translated: bool, output: &Path) -> Result<Value> {
    use pdfium_render::prelude::*;
    let b = Book::open(root)?;
    let mut db = b.db()?;
    let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let filename = if translated {
        "book_vi.pdf"
    } else {
        "source.pdf"
    };
    let input = security_core::checked_file(b.root(), filename, false)?;
    security_core::check_pdf(&input)?;
    // Use a fixed page image size and never overwrite an existing file.
    let pdfium = crate::extract::bind_pdfium()?;
    let doc = pdfium
        .load_pdf_from_file(&input, None)
        .map_err(|e| anyhow::anyhow!("PDFium preview: {e:?}"))?;
    let pages = u32::try_from(doc.pages().len()).context("Invalid PDFium page count")?;
    if page == 0 || page > pages {
        bail!("Page {page} outside 1..={pages}")
    }
    let p = doc
        .pages()
        .get((page - 1).try_into()?)
        .map_err(|e| anyhow::anyhow!("PDFium page: {e:?}"))?;
    let bitmap = p
        .render_with_config(
            &PdfRenderConfig::new()
                .set_target_width(1200)
                .set_maximum_height(1800),
        )
        .map_err(|e| anyhow::anyhow!("PDFium preview render: {e:?}"))?;
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .context("Preview requires output directory")?;
    let tmp = tempfile::NamedTempFile::new_in(parent)?;
    bitmap
        .as_image()
        .map_err(|e| anyhow::anyhow!("PDFium bitmap conversion: {e:?}"))?
        .save_with_format(tmp.path(), image::ImageFormat::Png)?;
    tmp.persist_noclobber(output).map_err(|e| e.error)?;
    tx.commit()?;
    Ok(serde_json::json!({"page":page,"pages":pages,"translated":translated}))
}
