//! Optional local OCR. Use a trusted, explicitly selected Tesseract executable.
//! No shell, network or AI credentials; TSV provides line geometry and confidence.
use anyhow::{anyhow, bail, Context, Result};
use pdfium_render::prelude::*;
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    path::PathBuf,
    process::{Command, Stdio},
    time::{Duration, Instant},
};
pub(crate) const PAGE_TIMEOUT: Duration = Duration::from_secs(45);
const MAX_TSV: u64 = 8 * 1024 * 1024;
pub(crate) struct OcrConfig {
    executable: PathBuf,
    language: String,
    data: Option<PathBuf>,
}
pub(crate) struct OcrPage {
    pub text: String,
    pub geometry: Value,
    pub low_confidence: bool,
}
impl OcrConfig {
    pub fn from_env() -> Result<Option<Self>> {
        let Some(executable) = std::env::var_os("BOOK_OCR_EXECUTABLE") else {
            return Ok(None);
        };
        let executable = PathBuf::from(executable);
        if !executable.is_absolute() || !executable.is_file() {
            bail!("BOOK_OCR_EXECUTABLE must be an absolute path to a trusted Tesseract executable");
        }
        let language = std::env::var("BOOK_OCR_LANG").unwrap_or_else(|_| "eng".into());
        if language.len() > 64
            || language
                .split('+')
                .any(|s| s.is_empty() || !s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'))
        {
            bail!("Invalid BOOK_OCR_LANG (example eng or eng+vie)");
        }
        let data = std::env::var_os("BOOK_OCR_TESSDATA").map(PathBuf::from);
        if data
            .as_ref()
            .is_some_and(|p| !p.is_absolute() || !p.is_dir())
        {
            bail!("BOOK_OCR_TESSDATA must be an absolute directory");
        }
        Ok(Some(Self {
            executable,
            language,
            data,
        }))
    }
    pub(crate) fn probe(&self) -> Result<Vec<String>> {
        let dir = tempfile::tempdir()?;
        let out = dir.path().join("langs");
        let err = dir.path().join("err");
        let mut cmd = Command::new(&self.executable);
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
        ] {
            if let Some(v) = std::env::var_os(k) {
                cmd.env(k, v);
            }
        }
        cmd.current_dir(dir.path()).arg("--list-langs");
        if let Some(data) = &self.data {
            cmd.arg("--tessdata-dir").arg(data);
        }
        let mut child = cmd
            .stdin(Stdio::null())
            .stdout(std::fs::File::create(&out)?)
            .stderr(std::fs::File::create(&err)?)
            .spawn()
            .context("Cannot launch Tesseract language check")?;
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
            if start.elapsed() > Duration::from_secs(10)
                || [&out, &err]
                    .iter()
                    .any(|p| std::fs::metadata(p).is_ok_and(|m| m.len() > 65536))
            {
                let _ = child.kill();
                let _ = child.wait();
                bail!("Tesseract language check exceeded limit");
            }
            std::thread::sleep(Duration::from_millis(50));
        };
        if !status.success() {
            bail!("Tesseract language check failed");
        }
        let raw = String::from_utf8(security_core::bounded_read(&out, 65536)?)?;
        let langs: Vec<String> = raw
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'))
            .map(str::to_owned)
            .collect();
        if !self
            .language
            .split('+')
            .all(|l| langs.iter().any(|v| v == l))
        {
            bail!("Configured OCR languages not all installed");
        }
        Ok(langs)
    }
    pub fn recognize(&self, page: &PdfPage<'_>) -> Result<OcrPage> {
        let dir = tempfile::tempdir()?;
        let png = dir.path().join("page.png");
        let output = dir.path().join("result");
        let tsv = output.with_extension("tsv");
        let err = dir.path().join("err");
        // Limit bitmap to 2200 x 3200 (about 7 MP); no full book in RAM.
        let bitmap = page
            .render_with_config(
                &PdfRenderConfig::new()
                    .set_target_width(2200)
                    .set_maximum_height(3200),
            )
            .map_err(|e| anyhow!("PDFium OCR rendering: {e:?}"))?;
        let image = bitmap
            .as_image()
            .map_err(|e| anyhow!("PDFium OCR bitmap conversion: {e:?}"))?;
        let (width, height) = (image.width(), image.height());
        image.save_with_format(&png, image::ImageFormat::Png)?;
        drop(image);
        drop(bitmap);
        let mut cmd = Command::new(&self.executable);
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
        ] {
            if let Some(v) = std::env::var_os(k) {
                cmd.env(k, v);
            }
        }
        cmd.env("OMP_THREAD_LIMIT", "1")
            .current_dir(dir.path())
            .arg(&png)
            .arg(&output)
            .arg("-l")
            .arg(&self.language)
            .args(["--psm", "3"]);
        if let Some(data) = &self.data {
            cmd.arg("--tessdata-dir").arg(data);
        }
        cmd.arg("tsv")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(std::fs::File::create(&err)?);
        let mut child = cmd.spawn().context("Cannot launch Tesseract")?;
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
            if start.elapsed() > PAGE_TIMEOUT
                || std::fs::metadata(&tsv).is_ok_and(|m| m.len() > MAX_TSV)
                || std::fs::metadata(&err).is_ok_and(|m| m.len() > 65536)
            {
                let _ = child.kill();
                let _ = child.wait();
                bail!("OCR page exceeded time or output limit");
            }
            std::thread::sleep(Duration::from_millis(100));
        };
        if !status.success() {
            bail!("Tesseract failed ({status}); check installed language data and executable");
        }
        let content = String::from_utf8(security_core::bounded_read(&tsv, MAX_TSV)?)?;
        parse_tsv(&content, width, height)
    }
}
#[derive(Default)]
struct Line {
    words: Vec<String>,
    rect: Option<[u32; 4]>,
    conf: f64,
    count: u32,
}
fn parse_tsv(raw: &str, width: u32, height: u32) -> Result<OcrPage> {
    let mut lines: BTreeMap<(u32, u32, u32), Line> = BTreeMap::new();
    let mut rows = raw.lines();
    if !rows
        .next()
        .is_some_and(|x| x.starts_with("level\tpage_num\tblock_num\t"))
    {
        bail!("Invalid OCR TSV header");
    }
    for row in rows {
        let f: Vec<_> = row.splitn(12, '\t').collect();
        if f.len() != 12 {
            bail!("Malformed OCR TSV row");
        }
        if f[0] != "5" || f[11].trim().is_empty() {
            continue;
        }
        if f[1] != "1" {
            bail!("Unexpected OCR page number");
        }
        let n = |i: usize| -> Result<u32> { Ok(f[i].parse()?) };
        let key = (n(2)?, n(3)?, n(4)?);
        let (x, y, w, h) = (n(6)?, n(7)?, n(8)?, n(9)?);
        let r = x.checked_add(w).context("OCR coordinate overflow")?;
        let b = y.checked_add(h).context("OCR coordinate overflow")?;
        if r > width || b > height {
            bail!("OCR coordinate outside bitmap");
        }
        let confidence: f64 = f[10].parse()?;
        if !confidence.is_finite() || !(0.0..=100.0).contains(&confidence) {
            bail!("Invalid OCR confidence");
        }
        let line = lines.entry(key).or_default();
        let old = line.rect.unwrap_or([x, y, r, b]);
        line.rect = Some([old[0].min(x), old[1].min(y), old[2].max(r), old[3].max(b)]);
        line.words.push(f[11].to_owned());
        line.conf += confidence;
        line.count += 1;
        if lines.len() > 10_000 {
            bail!("OCR line count exceeds limit");
        }
    }
    if lines.is_empty() {
        bail!("OCR returned no readable words; inspect blank/image-only page manually");
    }
    let mut text = String::new();
    let mut geometry = Vec::new();
    let mut low = false;
    let mut prev = None;
    for ((block, para, line_number), line) in lines {
        if !text.is_empty() {
            text.push('\n');
            if prev != Some((block, para)) {
                text.push('\n');
            }
        }
        prev = Some((block, para));
        text.push_str(&line.words.join(" "));
        let confidence = line.conf / f64::from(line.count);
        low |= confidence < 80.0;
        geometry.push(json!({"block":block,"paragraph":para,"line":line_number,"bbox_xyxy_px":line.rect,"mean_confidence":confidence}));
    }
    Ok(OcrPage {
        text,
        geometry: json!({"width_px":width,"height_px":height,"lines":geometry}),
        low_confidence: low,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    const HEAD:&str="level\tpage_num\tblock_num\tpar_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext\n";
    #[test]
    fn parse_geometry() {
        let t=format!("{HEAD}5\t1\t1\t1\t1\t1\t10\t20\t20\t10\t96\tHello\n5\t1\t1\t1\t1\t2\t35\t20\t20\t10\t60\tworld\n");
        let p = parse_tsv(&t, 100, 100).unwrap();
        assert_eq!(p.text, "Hello world");
        assert!(p.low_confidence);
        assert_eq!(
            p.geometry["lines"][0]["bbox_xyxy_px"],
            json!([10, 20, 55, 30])
        );
    }
    #[test]
    fn reject_empty_and_bad_geometry() {
        assert!(parse_tsv(HEAD, 100, 100).is_err());
        let t = format!("{HEAD}5\t1\t1\t1\t1\t1\t99\t0\t10\t10\t99\tText\n");
        assert!(parse_tsv(&t, 100, 100).is_err());
    }
}
