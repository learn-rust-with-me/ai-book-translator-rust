//! Local book library, with read-only progress and cached first-page previews.
//! No network calls, Python, or AI credentials are required by this module.
use super::{backend_command, Progress};
use rusqlite::{Connection, OpenFlags};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{self, Read},
    path::{Path, PathBuf},
    time::Duration,
};

pub const PAGE_SIZE: usize = 12;
const COVER: &str = "cover-v1.png";

#[derive(Debug, Clone)]
pub struct Entry {
    pub book_id: Option<String>,
    pub added: Option<std::time::SystemTime>,
    pub analysis: Option<ExtractionSummary>,
    pub quality: Option<QualitySummary>,
    pub key: String,
    pub title: String,
    pub directory: PathBuf,
    pub cover: Option<PathBuf>,
    pub progress: Result<Progress, String>,
}
#[derive(Debug, Clone)]
pub struct ExtractionSummary {
    pub pages: u64,
    pub ocr: usize,
    pub review: usize,
    pub preserved: u64,
}
fn analysis(v: &serde_json::Value) -> Option<ExtractionSummary> {
    let e = &v["extraction"];
    if e["strategy"] != "structured_pdf_v1" {
        return None;
    }
    Some(ExtractionSummary {
        pages: e["page_count"].as_u64()?,
        ocr: e["ocr_pages"].as_array()?.len(),
        review: e["review_pages"].as_array()?.len(),
        preserved: e["preserved_blocks"].as_u64()?,
    })
}
#[derive(Debug, Clone)]
pub struct QualitySummary {
    pub checked: u64,
    pub flagged: u64,
    pub reused: u64,
}
fn quality_summary(db: &Connection) -> Option<QualitySummary> {
    db.query_row("SELECT count(*),count(CASE WHEN warning_count>0 THEN 1 END),count(CASE WHEN method='memory' THEN 1 END) FROM quality_records",[],|r|Ok(QualitySummary{checked:r.get(0)?,flagged:r.get(1)?,reused:r.get(2)?})).ok()
}
impl Entry {
    pub fn pdf(&self, translated: bool) -> PathBuf {
        self.directory.join(if translated {
            "book_vi.pdf"
        } else {
            "source.pdf"
        })
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Filter {
    #[default]
    All,
    Pending,
    Complete,
    Error,
}
impl Filter {
    pub const ALL: [Self; 4] = [Self::All, Self::Pending, Self::Complete, Self::Error];
    fn matches(self, e: &Entry) -> bool {
        match self {
            Self::All => true,
            Self::Pending => e.progress.as_ref().is_ok_and(|p| !p.pdf_ready),
            Self::Complete => e.progress.as_ref().is_ok_and(|p| p.pdf_ready),
            Self::Error => e.progress.is_err(),
        }
    }
}
impl std::fmt::Display for Filter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::All => "Tất cả",
            Self::Pending => "Chưa xuất",
            Self::Complete => "Đã xuất PDF",
            Self::Error => "Lỗi",
        })
    }
}
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    #[default]
    Recent,
    Title,
    Progress,
}
impl Sort {
    pub const OPTIONS: [Self; 3] = [Self::Recent, Self::Title, Self::Progress];
}
impl std::fmt::Display for Sort {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Recent => "Gần đây",
            Self::Title => "Tên A–Z",
            Self::Progress => "Tiến độ",
        })
    }
}

#[derive(Default)]
pub struct Catalog {
    pub sort: Sort,
    pub parent: PathBuf,
    pub items: Vec<Entry>,
    pub selected: BTreeSet<String>,
    pub query: String,
    pub filter: Filter,
    pub page: usize,
    pub scanning: bool,
    has_snapshot: bool,
    pub generation: u64,
    pub scan_error: Option<String>,
    pub cover_busy: bool,
    pub cover_errors: BTreeMap<String, String>,
    pub importing: bool,
    pub import_summary: String,
    pub import_errors: Vec<String>,
}

pub struct PageView<'a> {
    pub matches: usize,
    pub pages: usize,
    pub entries: Vec<&'a Entry>,
}

impl Catalog {
    pub fn loading(&self) -> bool {
        self.scanning && !self.has_snapshot && self.scan_error.is_none()
    }

    pub fn set_parent(&mut self, parent: PathBuf) {
        if self.parent != parent {
            self.parent = parent;
            self.generation = self.generation.wrapping_add(1);
            self.has_snapshot = false;
            self.items.clear();
            self.selected.clear();
            self.page = 0;
            self.cover_errors.clear();
            self.scan_error = None;
            self.import_summary.clear();
            self.import_errors.clear();
            // Keep outstanding task flags until their result arrives; stale results are ignored.
        }
    }
    fn matching(&self) -> impl Iterator<Item = &Entry> {
        let query = self.query.trim().to_lowercase();
        self.items.iter().filter(move |e| {
            self.filter.matches(e)
                && (query.is_empty()
                    || e.title.to_lowercase().contains(&query)
                    || e.key.to_lowercase().contains(&query))
        })
    }
    // The tab count, page controls and tiles share one filter and sort pass.
    pub fn page_view(&self) -> PageView<'_> {
        let mut entries: Vec<_> = self.matching().collect();
        // Scan order is alphabetical. Sorting the view must not reorder batch jobs.
        match self.sort {
            Sort::Title => (),
            Sort::Recent => entries.sort_by_key(|e| std::cmp::Reverse(e.added)),
            Sort::Progress => entries.sort_by_key(|e| {
                std::cmp::Reverse(
                    e.progress
                        .as_ref()
                        .ok()
                        .filter(|p| p.total > 0)
                        .map(|p| (p.completed as u128 * 10000) / p.total as u128),
                )
            }),
        }
        let matches = entries.len();
        let pages = matches.div_ceil(PAGE_SIZE).max(1);
        let start = self.page.min(pages - 1) * PAGE_SIZE;
        PageView {
            matches,
            pages,
            entries: entries.into_iter().skip(start).take(PAGE_SIZE).collect(),
        }
    }
    pub fn clamp_page(&mut self) {
        if self.page > 0 {
            self.page = self
                .page
                .min(self.matching().count().saturating_sub(1) / PAGE_SIZE);
        }
    }
    pub fn select_filtered(&mut self) {
        let keys: Vec<_> = self.matching().map(|e| e.key.clone()).collect();
        self.selected.extend(keys);
    }
    pub fn ready_selection(&self) -> impl Iterator<Item = &String> {
        self.items
            .iter()
            .filter(|e| {
                self.selected.contains(&e.key)
                    && e.progress
                        .as_ref()
                        .is_ok_and(|p| p.total > 0 && !p.pdf_ready)
            })
            .map(|e| &e.key)
    }
    pub fn accept_scan(&mut self, entries: Vec<Entry>) {
        // Filesystem checks belong to scan/render_covers on the blocking pool.
        if !self.selected.is_empty() || !self.cover_errors.is_empty() {
            let present: BTreeSet<_> = entries.iter().map(|e| &e.key).collect();
            self.selected.retain(|k| present.contains(k));
            self.cover_errors.retain(|k, _| present.contains(k));
        }
        self.items = entries;
        self.has_snapshot = true;
        self.scan_error = None;
        self.clamp_page();
    }
}
fn checkpoint_summary(dir: &Path) -> Result<(Progress, Option<QualitySummary>), String> {
    for f in [
        "state.sqlite-wal",
        "state.sqlite-shm",
        "state.sqlite-journal",
    ] {
        security_core::checked_file(dir, f, true).map_err(|e| e.to_string())?;
    }
    let mut db = Connection::open_with_flags(
        security_core::checked_file(dir, "state.sqlite", false).map_err(|e| e.to_string())?,
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .map_err(|e| e.to_string())?;
    db.busy_timeout(Duration::from_millis(300))
        .map_err(|e| e.to_string())?;
    // Read both counts from one SQLite snapshot, even during an MCP save.
    let snapshot = db.transaction().map_err(|e| e.to_string())?;
    let (total, completed): (u64, u64) = snapshot
        .query_row("SELECT count(*),count(translation) FROM blocks", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .map_err(|e| e.to_string())?;
    let quality = quality_summary(&snapshot); // Older checkpoints may lack QA.
    snapshot.commit().map_err(|e| e.to_string())?;
    let progress = Progress {
        total,
        completed,
        remaining: total.saturating_sub(completed),
        pdf_ready: security_core::checked_file(dir, "book_vi.pdf", true)
            .map_err(|e| e.to_string())?
            .is_file(),
    };
    Ok((progress, quality))
}
pub fn scan(parent: &Path) -> Result<Vec<Entry>, String> {
    let dirs = match fs::read_dir(parent) {
        Ok(v) => v,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("{}: {e}", parent.display())),
    };
    let mut result = Vec::new();
    for item in dirs {
        let item = item.map_err(|e| e.to_string())?;
        if !item.file_type().map_err(|e| e.to_string())?.is_dir() {
            continue;
        }
        let key = item.file_name().to_string_lossy().into_owned();
        let Ok(dir) = security_core::direct_book(parent, &key) else {
            continue;
        };
        let config = dir.join("config.json");
        let meta = security_core::bounded_read(&config, security_core::MAX_CONFIG)
            .map_err(|e| e.to_string())
            .and_then(|b| {
                serde_json::from_slice::<serde_json::Value>(&b).map_err(|e| e.to_string())
            });
        let title = meta
            .as_ref()
            .ok()
            .and_then(|v| v["source_name"].as_str())
            .filter(|s| !s.trim().is_empty())
            .map(|s| {
                s.strip_suffix(".pdf")
                    .or_else(|| s.strip_suffix(".PDF"))
                    .unwrap_or(s)
                    .to_owned()
            })
            .unwrap_or_else(|| key.clone());
        let analysis = meta.as_ref().ok().and_then(analysis);
        let book_id = meta
            .as_ref()
            .ok()
            .and_then(|v| v["book_id"].as_str())
            .map(str::to_owned);
        let summary = meta.and_then(|v| {
            if v["book_id"].as_str().filter(|s| !s.is_empty()).is_none() {
                Err("config.json thiếu book_id".into())
            } else {
                checkpoint_summary(&dir)
            }
        });
        let cover = security_core::checked_file(&dir, COVER, false).ok();
        let (progress, quality) = match summary {
            Ok((progress, quality)) => (Ok(progress), quality),
            Err(error) => (Err(error), None),
        };
        result.push(Entry {
            book_id,
            added: fs::symlink_metadata(&config)
                .and_then(|m| m.modified())
                .ok(),
            key,
            title,
            directory: dir,
            cover,
            progress,
            analysis,
            quality,
        });
    }
    result.sort_by_cached_key(|e| (e.title.to_lowercase(), e.key.clone()));
    Ok(result)
}

/// Cover rendering is delegated to the backend's bounded PDF worker.
pub fn render_covers(
    root: &Path,
    backend: &str,
    requests: Vec<(String, PathBuf)>,
) -> Vec<(String, Result<PathBuf, String>)> {
    requests
        .into_iter()
        .map(|(key, dir)| {
            let result = (|| -> Result<PathBuf, String> {
                let out =
                    security_core::checked_file(&dir, COVER, true).map_err(|e| e.to_string())?;
                if out.is_file() {
                    return Ok(out);
                }
                let mut cmd = backend_command(root, backend)?;
                let result = cmd
                    .arg("--work")
                    .arg(&dir)
                    .arg("cover")
                    .output()
                    .map_err(|e| e.to_string())?;
                if !result.status.success() {
                    return Err(String::from_utf8_lossy(&result.stderr)
                        .chars()
                        .take(4096)
                        .collect());
                }
                security_core::checked_file(&dir, COVER, false).map_err(|e| e.to_string())
            })();
            (key, result)
        })
        .collect()
}
fn digest(path: &Path) -> Result<String, String> {
    let mut f = fs::File::open(path).map_err(|e| e.to_string())?;
    let mut h = Sha256::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(format!("{:x}", h.finalize()))
}
fn slug(path: &Path) -> String {
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    let s: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .take(50)
        .collect();
    let s = s.trim_matches('-');
    if s.is_empty() {
        "book".into()
    } else {
        s.into()
    }
}
#[derive(Debug, Clone, Default)]
pub struct ImportReport {
    pub added: Vec<String>,
    pub existing: Vec<String>,
    pub errors: Vec<String>,
}
pub fn import_many(
    root: &Path,
    parent: &Path,
    backend: &str,
    font: &Path,
    files: Vec<PathBuf>,
) -> Result<ImportReport, String> {
    if !font.is_file() {
        return Err(format!("Không tìm thấy font: {}", font.display()));
    }
    backend_command(root, backend)?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let mut by_hash = BTreeMap::new();
    for e in scan(parent)? {
        if let Ok(bytes) = fs::read(e.directory.join("config.json")) {
            if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&bytes) {
                if let Some(id) = v["book_id"].as_str() {
                    by_hash.insert(id.to_owned(), e.key);
                }
            }
        }
    }
    let mut report = ImportReport::default();
    for source in files {
        let r = (|| -> Result<(String, bool), String> {
            if !source.is_file()
                || !source
                    .extension()
                    .is_some_and(|x| x.to_string_lossy().eq_ignore_ascii_case("pdf"))
            {
                return Err("Không phải file PDF".into());
            }
            if fs::metadata(&source).map_err(|e| e.to_string())?.len() > security_core::MAX_PDF {
                return Err("PDF exceeds 256 MiB".into());
            }
            let id = digest(&source)?;
            if let Some(key) = by_hash.get(&id) {
                return Ok((key.clone(), false));
            }
            let base = format!("{}-{}", slug(&source), &id[..12]);
            let mut key = base.clone();
            let mut n = 2;
            while parent.join(&key).exists() {
                key = format!("{base}-{n}");
                n += 1;
            }
            let mut cmd = backend_command(root, backend)?;
            cmd.arg("--work")
                .arg(parent.join(&key))
                .arg("init")
                .arg("--input")
                .arg(&source)
                .arg("--font")
                .arg(font);
            let glossary = root.join("glossary.example.txt");
            if glossary.is_file() {
                cmd.arg("--glossary").arg(glossary);
            }
            let out = cmd.output().map_err(|e| e.to_string())?;
            if !out.status.success() {
                return Err(String::from_utf8_lossy(&out.stderr).trim().to_owned());
            }
            by_hash.insert(id, key.clone());
            Ok((key, true))
        })();
        match r {
            Ok((key, true)) => report.added.push(key),
            Ok((key, false)) => {
                if !report.existing.contains(&key) && !report.added.contains(&key) {
                    report.existing.push(key);
                }
            }
            Err(e) => report.errors.push(format!("{}: {e}", source.display())),
        }
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn progress_is_read_only_and_legacy_compatible() {
        let parent = std::env::temp_dir().join(format!(
            "translator-catalog-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let dir = parent.join("legacy");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("config.json"),
            r#"{"book_id":"legacy","glossary":""}"#,
        )
        .unwrap();
        let db = Connection::open(dir.join("state.sqlite")).unwrap();
        db.execute_batch(
            "CREATE TABLE blocks(translation TEXT);INSERT INTO blocks VALUES('vi'),(NULL),(NULL);",
        )
        .unwrap();
        drop(db);
        let e = scan(&parent).unwrap();
        assert_eq!(e[0].title, "legacy");
        assert!(e[0].quality.is_none());
        let p = e[0].progress.as_ref().unwrap();
        assert_eq!((p.completed, p.remaining), (1, 2));
        assert!(!p.pdf_ready);
        let mut catalog = Catalog::default();
        catalog.accept_scan(e);
        catalog.select_filtered();
        assert!(catalog.ready_selection().eq(["legacy"]));
        fs::remove_file(dir.join("state.sqlite")).unwrap();
        let e = scan(&parent).unwrap();
        assert!(e[0].progress.is_err());
        assert!(!dir.join("state.sqlite").exists());
        fs::remove_dir_all(parent).unwrap();
    }
    #[test]
    fn scan_reads_committed_progress_and_qa_without_writing() {
        let parent = tempfile::tempdir().unwrap();
        let dir = parent.path().join("demo");
        fs::create_dir(&dir).unwrap();
        let config = dir.join("config.json");
        fs::write(&config, r#"{"book_id":"demo"}"#).unwrap();
        let path = dir.join("state.sqlite");
        let db = Connection::open(&path).unwrap();
        db.execute_batch(
            "CREATE TABLE blocks(translation TEXT);
             INSERT INTO blocks VALUES ('vi'), (NULL);
             CREATE TABLE quality_records(warning_count INTEGER, method TEXT);
             INSERT INTO quality_records VALUES (1, 'external');",
        )
        .unwrap();
        let original = fs::read(&path).unwrap();
        let read = || scan(parent.path()).unwrap().pop().unwrap();
        let first = read();
        let qa = first.quality.unwrap();
        assert_eq!((qa.checked, qa.flagged, qa.reused), (1, 1, 0));
        assert_eq!(fs::read(&path).unwrap(), original);
        db.execute_batch(
            "BEGIN IMMEDIATE;
             UPDATE blocks SET translation='vi' WHERE translation IS NULL;
             INSERT INTO quality_records VALUES (0, 'memory');",
        )
        .unwrap();
        let during = read();
        assert_eq!(during.progress.unwrap().completed, 1);
        assert_eq!(during.quality.unwrap().checked, 1);
        db.execute_batch("COMMIT").unwrap();
        let after = read();
        let p = after.progress.unwrap();
        let qa = after.quality.unwrap();
        assert_eq!((p.completed, p.remaining, p.pdf_ready), (2, 0, false));
        assert_eq!((qa.checked, qa.flagged, qa.reused), (2, 1, 1));
        fs::write(config, "{}").unwrap();
        let invalid = read();
        assert!(invalid.progress.is_err() && invalid.quality.is_none());
    }

    #[test]
    fn invalid_checkpoint_sidecar_rejects_both_snapshots() {
        let dir = tempfile::tempdir().unwrap();
        let db = Connection::open(dir.path().join("state.sqlite")).unwrap();
        db.execute_batch("CREATE TABLE blocks(translation TEXT)")
            .unwrap();
        fs::create_dir(dir.path().join("state.sqlite-wal")).unwrap();
        assert!(checkpoint_summary(dir.path()).is_err());
    }
    #[test]
    fn selection_and_pagination() {
        let entry = |i: usize| Entry {
            book_id: None,
            added: std::time::UNIX_EPOCH.checked_add(Duration::from_secs(i as u64)),
            analysis: None,
            quality: None,
            key: format!("book-{i:02}"),
            title: format!("Book {i:02}"),
            directory: PathBuf::from(format!("missing-{i}")),
            cover: None,
            progress: Ok(Progress {
                total: 10,
                completed: if i == 0 { 10 } else { 3 },
                remaining: if i == 0 { 0 } else { 7 },
                pdf_ready: i == 0,
            }),
        };
        let mut c = Catalog::default();
        c.accept_scan((0..25).map(entry).collect());
        let first = c.page_view();
        assert_eq!(
            (first.matches, first.pages, first.entries.len()),
            (25, 3, PAGE_SIZE)
        );
        assert_eq!(first.entries[0].key, "book-24");
        c.page = 2;
        assert_eq!(c.page_view().entries.len(), 1);
        c.page = 0;
        c.sort = Sort::Progress;
        assert_eq!(c.page_view().entries[0].key, "book-00");
        c.select_filtered();
        assert_eq!(c.ready_selection().next().unwrap(), "book-01");
        c.sort = Sort::Title;
        assert_eq!(c.page_view().entries[1].key, "book-01");
        assert_eq!(c.selected.len(), 25);
        assert_eq!(c.ready_selection().count(), 24);
        c.page = usize::MAX;
        c.filter = Filter::Complete;
        c.clamp_page();
        assert_eq!(c.page, 0);
        assert_eq!(c.page_view().entries.len(), 1);
        assert_eq!(c.selected.len(), 25);
        c.query = "not present".into();
        let empty = c.page_view();
        assert_eq!((empty.matches, empty.pages), (0, 1));
        assert!(empty.entries.is_empty());
        c.set_parent(PathBuf::from("another-library"));
        assert!(c.selected.is_empty());
    }
    #[test]
    fn duplicate_file_reuses_checkpoint() {
        let root = std::env::temp_dir().join(format!(
            "translator-import-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let parent = root.join("work");
        let existing = parent.join("old");
        fs::create_dir_all(&existing).unwrap();
        let input = root.join("duplicate.pdf");
        fs::write(&input, b"fixture").unwrap();
        let font = root.join("font.ttf");
        fs::write(&font, b"fixture").unwrap();
        let id = digest(&input).unwrap();
        fs::write(
            existing.join("config.json"),
            serde_json::to_vec(&serde_json::json!({"book_id":id})).unwrap(),
        )
        .unwrap();
        let executable = std::env::current_exe().unwrap().display().to_string();
        let report = import_many(&root, &parent, &executable, &font, vec![input]).unwrap();
        assert!(report.added.is_empty());
        assert_eq!(report.existing, vec!["old".to_string()]);
        assert!(report.errors.is_empty());
        assert_eq!(fs::read_dir(&parent).unwrap().count(), 1);
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn slug_safe() {
        assert_eq!(slug(Path::new("a b.PDF")), "a-b");
        assert_eq!(slug(Path::new("中文.pdf")), "book");
    }
    #[test]
    fn missing_library_is_empty() {
        assert!(scan(
            &std::env::temp_dir().join(format!("not-created-catalog-{}", std::process::id()))
        )
        .unwrap()
        .is_empty());
    }

    #[test]
    fn background_scan_keeps_the_empty_state_until_the_library_changes() {
        let mut c = Catalog::default();
        c.set_parent("first".into());
        c.scanning = true;
        assert!(c.loading());
        c.scanning = false;
        c.accept_scan(Vec::new());
        c.scanning = true;
        assert!(!c.loading());
        c.set_parent("second".into());
        assert!(c.loading());
        c.scan_error = Some("unavailable".into());
        assert!(!c.loading());
    }
}
