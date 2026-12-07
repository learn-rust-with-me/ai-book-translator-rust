//! Local book library, with read-only progress and cached first-page previews.
//! No network calls, Python, or AI credentials are required by this module.
use super::{backend_command, Progress};
use pdfium_render::prelude::*;
use rusqlite::{Connection, OpenFlags};
use sha2::{Digest, Sha256};
use std::{collections::{BTreeMap, BTreeSet, VecDeque}, fs, io::{self, Read}, path::{Path, PathBuf}, time::Duration};

pub const PAGE_SIZE: usize = 12;
pub const COVER_WIDTH: i32 = 360;
pub const COVER_HEIGHT: i32 = 520;
const COVER: &str = "cover-v1.png";

#[derive(Debug, Clone)]
pub struct Entry {
    pub key: String,
    pub title: String,
    pub directory: PathBuf,
    pub cover: Option<PathBuf>,
    pub progress: Result<Progress, String>,
}
impl Entry {
    pub fn pdf(&self, translated: bool) -> PathBuf {
        self.directory.join(if translated { "book_vi.pdf" } else { "source.pdf" })
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Filter { #[default] All, Pending, Complete, Error }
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
        f.write_str(match self { Self::All=>"Tất cả", Self::Pending=>"Chưa có PDF", Self::Complete=>"Đã xuất PDF", Self::Error=>"Lỗi checkpoint" })
    }
}
#[derive(Default)]
pub struct Catalog {
    pub parent: PathBuf,
    pub items: Vec<Entry>,
    pub selected: BTreeSet<String>,
    pub query: String,
    pub filter: Filter,
    pub page: usize,
    pub scanning: bool,
    pub generation: u64,
    pub scan_error: Option<String>,
    pub cover_busy: bool,
    pub cover_errors: BTreeMap<String,String>,
    pub importing: bool,
    pub import_summary: String,
    pub import_errors: Vec<String>,
    pub batch: VecDeque<String>,
    pub batch_running: bool,
    pub worker_errors: BTreeMap<String,String>,
}
impl Catalog {
    pub fn set_parent(&mut self, parent: PathBuf) {
        if self.parent != parent {
            self.parent = parent;
            self.generation=self.generation.wrapping_add(1);
            self.items.clear(); self.selected.clear(); self.page=0;
            self.cover_errors.clear(); self.worker_errors.clear(); self.scan_error=None;
            self.import_summary.clear(); self.import_errors.clear();
            // Keep outstanding task flags until their result arrives; stale results are ignored.
        }
    }
    pub fn filtered(&self) -> Vec<&Entry> {
        let query=self.query.trim().to_lowercase();
        self.items.iter().filter(|e| self.filter.matches(e) && (query.is_empty() || e.title.to_lowercase().contains(&query) || e.key.to_lowercase().contains(&query))).collect()
    }
    pub fn page_count(&self) -> usize { ((self.filtered().len()+PAGE_SIZE-1)/PAGE_SIZE).max(1) }
    pub fn visible(&self) -> Vec<&Entry> { self.filtered().into_iter().skip(self.page*PAGE_SIZE).take(PAGE_SIZE).collect() }
    pub fn clamp_page(&mut self) { self.page=self.page.min(self.page_count()-1); }
    pub fn select_filtered(&mut self) { let keys:Vec<_>=self.filtered().into_iter().map(|e|e.key.clone()).collect(); self.selected.extend(keys); }
    pub fn ready_selection(&self) -> Vec<String> {
        self.items.iter().filter(|e|self.selected.contains(&e.key)&&e.progress.as_ref().is_ok_and(|p|p.total>0&&!p.pdf_ready)).map(|e|e.key.clone()).collect()
    }
    pub fn accept_scan(&mut self, mut entries: Vec<Entry>) {
        for entry in &mut entries {if entry.cover.is_none(){let cached=entry.directory.join(COVER);if cached.is_file(){entry.cover=Some(cached);}}}
        let present:BTreeSet<_>=entries.iter().map(|e|e.key.clone()).collect();
        self.selected.retain(|k|present.contains(k));
        self.cover_errors.retain(|k,_|present.contains(k));
        self.worker_errors.retain(|k,_|present.contains(k));
        self.items=entries; self.scan_error=None; self.clamp_page();
    }
}
fn checkpoint_progress(dir: &Path) -> Result<Progress,String> {
    let db=Connection::open_with_flags(dir.join("state.sqlite"),OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(|e|e.to_string())?;
    db.busy_timeout(Duration::from_millis(300)).map_err(|e|e.to_string())?;
    let (total, completed):(u64,u64)=db.query_row("SELECT count(*),count(translation) FROM blocks",[],|r|Ok((r.get(0)?,r.get(1)?))).map_err(|e|e.to_string())?;
    Ok(Progress {total, completed, remaining:total.saturating_sub(completed), pdf_ready:dir.join("book_vi.pdf").is_file()})
}
pub fn scan(parent: &Path) -> Result<Vec<Entry>,String> {
    let dirs=match fs::read_dir(parent) { Ok(v)=>v, Err(e) if e.kind()==io::ErrorKind::NotFound=>return Ok(Vec::new()), Err(e)=>return Err(format!("{}: {e}",parent.display())) };
    let mut result=Vec::new();
    for item in dirs {
        let item=item.map_err(|e|e.to_string())?;
        if !item.file_type().map_err(|e|e.to_string())?.is_dir(){continue;}
        let dir=item.path(); let config=dir.join("config.json");
        if !config.is_file(){continue;}
        let key=item.file_name().to_string_lossy().into_owned();
        let meta=fs::read(&config).map_err(|e|e.to_string()).and_then(|b|serde_json::from_slice::<serde_json::Value>(&b).map_err(|e|e.to_string()));
        let title=meta.as_ref().ok().and_then(|v|v["source_name"].as_str()).filter(|s|!s.trim().is_empty()).map(|s|s.strip_suffix(".pdf").or_else(||s.strip_suffix(".PDF")).unwrap_or(s).to_owned()).unwrap_or_else(||key.clone());
        let progress=meta.and_then(|v|{if v["book_id"].as_str().filter(|s|!s.is_empty()).is_none(){Err("config.json thiếu book_id".into())}else{checkpoint_progress(&dir)}});
        let cover=dir.join(COVER);
        result.push(Entry{key,title,directory:dir,cover:cover.is_file().then_some(cover),progress});
    }
    result.sort_by(|a,b|a.title.to_lowercase().cmp(&b.title.to_lowercase()).then(a.key.cmp(&b.key)));
    Ok(result)
}

/// Resolve PDFium only from an explicitly configured library, a trusted installation
/// directory, or the OS library search path. No automatic DLL download.
fn pdfium(root:&Path)->Result<Pdfium,String>{
    if let Some(path)=std::env::var_os("BOOK_PDFIUM_LIBRARY") {
        let path=PathBuf::from(path);
        if !path.is_absolute() || !path.is_file(){return Err("BOOK_PDFIUM_LIBRARY must name an existing absolute library path".into());}
        return Pdfium::bind_to_library(&path).map(Pdfium::new).map_err(|e|format!("PDFium {}: {e:?}",path.display()));
    }
    let exe=std::env::current_exe().ok().and_then(|v|v.parent().map(Path::to_path_buf));
    for dir in [Some(root.join("native")),exe].into_iter().flatten(){
        let path=Pdfium::pdfium_platform_library_name_at_path(&dir);
        if path.is_file(){return Pdfium::bind_to_library(&path).map(Pdfium::new).map_err(|e|format!("PDFium {}: {e:?}",path.display()));}
    }
    Pdfium::bind_to_system_library().map(Pdfium::new).map_err(|e|format!("PDFium chưa được cài hoặc không tương thích. Xem README (native/): {e:?}"))
}
/// Render only the first page. The cached PNG stays beside the immutable source PDF.
/// All work is called from a single blocking task at a time.
pub fn render_covers(root:&Path, requests: Vec<(String,PathBuf)>) -> Vec<(String,Result<PathBuf,String>)> {
    let pdfium=pdfium(root);
    requests.into_iter().map(|(key,dir)|{
        let result=(|| {
            let out=dir.join(COVER); if out.is_file(){return Ok(out);}
            let pdfium=pdfium.as_ref().map_err(Clone::clone)?;
            let doc=pdfium.load_pdf_from_file(&dir.join("source.pdf"),None).map_err(|e|format!("PDF: {e:?}"))?;
            let page=doc.pages().get(0).map_err(|e|format!("Trang bìa: {e:?}"))?;
            let bmp=page.render_with_config(&PdfRenderConfig::new().set_target_width(COVER_WIDTH as _).set_maximum_height(COVER_HEIGHT as _)).map_err(|e|format!("Render: {e:?}"))?;
            // Unique temporary filename avoids incomplete cache reads.
            let tmp=dir.join(format!(".cover-{}.tmp",std::process::id()));
            let r=bmp.as_image().save_with_format(&tmp,image::ImageFormat::Png).map_err(|e|e.to_string()).and_then(|_|fs::rename(&tmp,&out).map_err(|e|e.to_string()));
            if let Err(e)=r {let _=fs::remove_file(&tmp);if !out.is_file(){return Err(e);}}
            Ok(out)
        })(); (key,result)
    }).collect()
}
fn digest(path:&Path)->Result<String,String>{let mut f=fs::File::open(path).map_err(|e|e.to_string())?;let mut h=Sha256::new();let mut buf=[0u8;65536];loop{let n=f.read(&mut buf).map_err(|e|e.to_string())?;if n==0{break;}h.update(&buf[..n]);}Ok(format!("{:x}",h.finalize()))}
fn slug(path:&Path)->String{
    let name=path.file_stem().unwrap_or_default().to_string_lossy();
    let s:String=name.chars().map(|c|if c.is_ascii_alphanumeric(){c.to_ascii_lowercase()}else{'-'}).take(50).collect();
    let s=s.trim_matches('-');if s.is_empty(){"book".into()}else{s.into()}
}
#[derive(Debug, Clone, Default)]
pub struct ImportReport { pub added:Vec<String>, pub existing:Vec<String>, pub errors:Vec<String> }
pub fn import_many(root:&Path,parent:&Path,backend:&str,font:&Path,files:Vec<PathBuf>)->Result<ImportReport,String>{
    if !font.is_file(){return Err(format!("Không tìm thấy font: {}",font.display()));}
    backend_command(root,backend)?;
    fs::create_dir_all(parent).map_err(|e|e.to_string())?;
    let mut by_hash=BTreeMap::new();
    for e in scan(parent)? {if let Ok(bytes)=fs::read(e.directory.join("config.json")){if let Ok(v)=serde_json::from_slice::<serde_json::Value>(&bytes){if let Some(id)=v["book_id"].as_str(){by_hash.insert(id.to_owned(),e.key);}}}}
    let mut report=ImportReport::default();
    for source in files {
        let r=(||->Result<(String,bool),String>{
            if !source.is_file() || !source.extension().is_some_and(|x|x.to_string_lossy().eq_ignore_ascii_case("pdf")){return Err("Không phải file PDF".into());}
            let id=digest(&source)?;
            if let Some(key)=by_hash.get(&id){return Ok((key.clone(),false));}
            let base=format!("{}-{}",slug(&source),&id[..12]);
            let mut key=base.clone();let mut n=2;
            while parent.join(&key).exists(){key=format!("{base}-{n}");n+=1;}
            let mut cmd=backend_command(root,backend)?;
            cmd.arg("--work").arg(parent.join(&key)).arg("init").arg("--input").arg(&source).arg("--font").arg(font);
            let glossary=root.join("glossary.example.txt");if glossary.is_file(){cmd.arg("--glossary").arg(glossary);}
            let out=cmd.output().map_err(|e|e.to_string())?;
            if !out.status.success(){return Err(String::from_utf8_lossy(&out.stderr).trim().to_owned());}
            by_hash.insert(id,key.clone());Ok((key,true))
        })();
        match r{Ok((key,true))=>report.added.push(key),Ok((key,false))=>{if !report.existing.contains(&key)&&!report.added.contains(&key){report.existing.push(key);}},Err(e)=>report.errors.push(format!("{}: {e}",source.display()))}
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn progress_is_read_only_and_legacy_compatible(){
        let parent=std::env::temp_dir().join(format!("translator-catalog-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        let dir=parent.join("legacy");fs::create_dir_all(&dir).unwrap();fs::write(dir.join("config.json"),r#"{"book_id":"legacy","glossary":""}"#).unwrap();
        let db=Connection::open(dir.join("state.sqlite")).unwrap();db.execute_batch("CREATE TABLE blocks(translation TEXT);INSERT INTO blocks VALUES('vi'),(NULL),(NULL);").unwrap();drop(db);
        let e=scan(&parent).unwrap();assert_eq!(e[0].title,"legacy");let p=e[0].progress.as_ref().unwrap();assert_eq!((p.completed,p.remaining),(1,2));assert!(!p.pdf_ready);
        let mut catalog=Catalog::default();catalog.accept_scan(e);catalog.select_filtered();assert_eq!(catalog.ready_selection(),vec!["legacy".to_string()]);
        fs::remove_file(dir.join("state.sqlite")).unwrap();let e=scan(&parent).unwrap();assert!(e[0].progress.is_err());assert!(!dir.join("state.sqlite").exists());fs::remove_dir_all(parent).unwrap();
    }
    #[test] fn selection_and_pagination(){
        let entry=|i:usize|Entry{key:format!("book-{i:02}"),title:format!("Book {i:02}"),directory:PathBuf::from(format!("missing-{i}")),cover:None,progress:Ok(Progress{total:10,completed:if i==0{10}else{3},remaining:if i==0{0}else{7},pdf_ready:i==0})};
        let mut c=Catalog::default();c.accept_scan((0..25).map(entry).collect());assert_eq!(c.page_count(),3);c.select_filtered();assert_eq!(c.selected.len(),25);assert_eq!(c.ready_selection().len(),24);c.filter=Filter::Complete;c.clamp_page();assert_eq!(c.visible().len(),1);assert_eq!(c.selected.len(),25);c.query="not present".into();assert!(c.visible().is_empty());c.set_parent(PathBuf::from("another-library"));assert!(c.selected.is_empty());
    }
    #[test] fn duplicate_file_reuses_checkpoint(){
        let root=std::env::temp_dir().join(format!("translator-import-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        let parent=root.join("work");let existing=parent.join("old");fs::create_dir_all(&existing).unwrap();let input=root.join("duplicate.pdf");fs::write(&input,b"fixture").unwrap();let font=root.join("font.ttf");fs::write(&font,b"fixture").unwrap();let id=digest(&input).unwrap();fs::write(existing.join("config.json"),serde_json::to_vec(&serde_json::json!({"book_id":id})).unwrap()).unwrap();let executable=std::env::current_exe().unwrap().display().to_string();let report=import_many(&root,&parent,&executable,&font,vec![input]).unwrap();assert!(report.added.is_empty());assert_eq!(report.existing,vec!["old".to_string()]);assert!(report.errors.is_empty());assert_eq!(fs::read_dir(&parent).unwrap().count(),1);fs::remove_dir_all(root).unwrap();
    }
    #[test] fn slug_safe(){assert_eq!(slug(Path::new("a b.PDF")),"a-b");assert_eq!(slug(Path::new("中文.pdf")),"book");}
    #[test] fn missing_library_is_empty(){assert!(scan(&std::env::temp_dir().join(format!("not-created-catalog-{}",std::process::id()))).unwrap().is_empty());}
}
