#![forbid(unsafe_code)]
use anyhow::{anyhow, bail, Context, Result};
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};
mod document;
mod extract;
mod leases;
mod ocr;
mod pdf;
pub mod quality;
mod workspace;
pub use leases::{MCP_TTL, WORKER_TTL};
pub mod backup;
pub mod deployment;
pub mod workers;
#[derive(Clone)]
pub struct Book {
    root: PathBuf,
    config: Value,
}
impl Book {
    pub fn open(root: &Path) -> Result<Self> {
        let root = root
            .canonicalize()
            .with_context(|| format!("Cannot open checkpoint {}", root.display()))?;
        let path = security_core::checked_file(&root, "config.json", false)?;
        let config = serde_json::from_slice(
            &security_core::bounded_read(&path, security_core::MAX_CONFIG).with_context(|| {
                format!(
                    "Cannot read checkpoint {}. Register a book first.",
                    path.display()
                )
            })?,
        )
        .with_context(|| format!("Invalid checkpoint {}", path.display()))?;
        Ok(Self {
            root: root.to_owned(),
            config,
        })
    }
    fn db(&self) -> Result<Connection> {
        for name in [
            "state.sqlite-wal",
            "state.sqlite-shm",
            "state.sqlite-journal",
        ] {
            security_core::checked_file(&self.root, name, true)?;
        }
        let db = Connection::open_with_flags(
            security_core::checked_file(&self.root, "state.sqlite", false)?,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE,
        )?;
        db.busy_timeout(Duration::from_secs(30))?;
        Ok(db)
    }
    pub fn init(root: &Path, source: &Path, font: &Path, glossary: Option<&Path>) -> Result<Self> {
        security_core::check_pdf(source)?;
        let font_bytes = security_core::bounded_read(font, security_core::MAX_FONT)?;
        pdf::check_font(&font_bytes)?;
        let glossary = match glossary {
            Some(p) => {
                String::from_utf8(security_core::bounded_read(p, security_core::MAX_GLOSSARY)?)?
            }
            None => String::new(),
        };
        if let Some(parent) = root.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent)?;
        }
        fs::create_dir(root)?;
        let result = (|| -> Result<Self> {
            let data = security_core::bounded_read(source, security_core::MAX_PDF)?;
            let book_id = format!("{:x}", Sha256::digest(&data));
            fs::write(root.join("source.pdf"), data)?;
            fs::write(root.join("font.ttf"), font_bytes)?;
            let extracted = extract::extract(&root.join("source.pdf"))?;
            let blocks = extracted.blocks;
            if blocks.is_empty() {
                bail!("No extractable text");
            }
            let index = json!({"schema_version":1,"source_sha256":book_id,"page_count":extracted.pages.len(),"pages":extracted.pages,"blocks":blocks.iter().enumerate().map(|(id,b)|b.metadata(id)).collect::<Vec<_>>()});
            let index_bytes = serde_json::to_vec(&index)?;
            if index_bytes.len() as u64 > document::MAX_INDEX_BYTES {
                bail!("Document index exceeds size limit");
            }
            let preserved = blocks.iter().filter(|b| b.preserve).count();
            let config = json!({"extraction":{"strategy":"structured_pdf_v1","document_index":"document.json","page_count":index["page_count"],"pdfium_pages":extracted.fallback_pages,"ocr_pages":extracted.ocr_pages,"blank_pages":extracted.blank_pages,"review_pages":extracted.review_pages,"preserved_blocks":preserved},"book_id":book_id,"source_name":source.file_name().map(|s|s.to_string_lossy().into_owned()).unwrap_or_else(||"source.pdf".into()),"glossary":glossary});
            let mut db = Connection::open(root.join("state.sqlite"))?;
            db.execute_batch("CREATE TABLE blocks(id INTEGER PRIMARY KEY,page INTEGER,kind TEXT,source TEXT,translation TEXT);")?;
            leases::ensure(&db)?;
            let tx = db.transaction()?;
            for (id, block) in blocks.iter().enumerate() {
                let translation = block.preserve.then_some(block.text.as_str());
                tx.execute(
                    "INSERT INTO blocks VALUES(?1,?2,?3,?4,?5)",
                    params![id as i64, block.page, block.kind, &block.text, translation],
                )?;
            }
            tx.commit()?;
            fs::write(root.join("document.json"), index_bytes)?;
            fs::write(
                root.join("config.json"),
                serde_json::to_vec_pretty(&config)?,
            )?;
            Self::open(root)
        })();
        if result.is_err() {
            let _ = fs::remove_dir_all(root);
        }
        result
    }
    pub fn root(&self) -> &Path {
        &self.root
    }
    pub fn progress(&self) -> Result<Value> {
        let (total, done): (i64, i64) =
            self.db()?
                .query_row("SELECT count(*),count(translation) FROM blocks", [], |r| {
                    Ok((r.get(0)?, r.get(1)?))
                })?;
        Ok(
            json!({"book_id":self.config["book_id"],"total":total,"completed":done,"remaining":total-done,"pdf_ready":security_core::checked_file(&self.root,"book_vi.pdf",true)?.is_file()}),
        )
    }
    /// Local diagnostic: metadata only, no book contents, secrets, or paths.
    pub fn pdf_report(&self) -> Result<Value> {
        let db = self.db()?;
        let mut q = db.prepare(
            "SELECT kind,count(*),count(translation) FROM blocks GROUP BY kind ORDER BY kind",
        )?;
        let kinds=q.query_map([],|r|Ok(json!({"kind":r.get::<_,String>(0)?,"total":r.get::<_,i64>(1)?,"saved":r.get::<_,i64>(2)?})))?.collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(
            json!({"book_id":self.config["book_id"],"extraction":self.config["extraction"],"kinds":kinds,"progress":self.progress()?,"review_required_for_ocr":true,"legacy_checkpoint":self.config["extraction"]["strategy"]!="structured_pdf_v1"}),
        )
    }
    pub fn next(&self, limit: i64) -> Result<Value> {
        let db = self.db()?;
        let mut s = db.prepare(
            "SELECT id,page,source FROM blocks WHERE translation IS NULL ORDER BY id LIMIT ?",
        )?;
        let rows=s.query_map([limit.clamp(1,8)],|r|Ok(json!({"id":r.get::<_,i64>(0)?,"page":r.get::<_,i64>(1)?,"source":r.get::<_,String>(2)?})))?.collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(
            json!({"book_id":self.config["book_id"],"glossary":quality::effective_glossary(&db,&self.config["glossary"])? ,"chunks":rows}),
        )
    }
    pub fn save(&self, book_id: &str, id: i64, text: &str) -> Result<Value> {
        self.save_inner(book_id, id, text, None, None)
    }
    fn save_inner(
        &self,
        book_id: &str,
        id: i64,
        text: &str,
        token: Option<&str>,
        prepared: Option<&quality::Prepared>,
    ) -> Result<Value> {
        if self.config["book_id"].as_str() != Some(book_id) {
            bail!("Wrong book ID");
        }
        if text.trim().is_empty() || text.chars().count() > 40000 {
            bail!("Invalid translation length");
        }
        let mut db = self.db()?;
        leases::ensure(&db)?;
        let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let (kind, source, old): (String, String, Option<String>) = tx.query_row(
            "SELECT kind,source,translation FROM blocks WHERE id=?",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?;
        leases::verify(&tx, id, token, old.is_some())?;
        if kind == "code" {
            bail!("Protected code");
        }
        if let Some(old) = old {
            if old == text {
                return Ok(json!({"saved":true,"duplicate":true}));
            }
            bail!("Already saved; refusing overwrite");
        }
        if text.trim().chars().count() < (source.trim().chars().count() / 5).max(1) {
            bail!("Translation suspiciously short");
        }
        quality::record(
            &tx,
            &self.config["glossary"],
            quality::RecordInput {
                book_id,
                id,
                kind: &kind,
                source: &source,
                text,
            },
            prepared,
        )?;
        tx.execute(
            "UPDATE blocks SET translation=? WHERE id=?",
            params![text, id],
        )?;
        tx.commit()?;
        Ok(json!({"saved":true,"chunk_id":id}))
    }
    pub fn build(&self) -> Result<Value> {
        let mut db = self.db()?;
        let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let pending: i64 = tx.query_row(
            "SELECT count(*) FROM blocks WHERE translation IS NULL",
            [],
            |r| r.get(0),
        )?;
        if pending != 0 {
            bail!("Incomplete book");
        }
        let out = security_core::checked_file(&self.root, "book_vi.pdf", true)?;
        if !out.exists() {
            let bytes: i64 = tx.query_row(
                "SELECT COALESCE(sum(length(CAST(translation AS BLOB))),0) FROM blocks",
                [],
                |r| r.get(0),
            )?;
            if bytes > 128 * 1024 * 1024 {
                bail!("Translation size exceeds 128 MiB output limit");
            }
            let mut s = tx.prepare("SELECT page,kind,translation FROM blocks ORDER BY id")?;
            let rows = s
                .query_map([], |r| {
                    Ok((
                        r.get::<_, u32>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                    ))
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            drop(s);
            if self.config["extraction"]["strategy"] == "structured_pdf_v1" {
                document::verify_index(
                    &self.root,
                    &tx,
                    self.config["book_id"].as_str().context("Missing book ID")?,
                )?;
            }
            for f in ["source.pdf", "font.ttf"] {
                security_core::checked_file(&self.root, f, false)?;
            }
            let src =
                security_core::bounded_read(&self.root.join("source.pdf"), security_core::MAX_PDF)?;
            if self.config["book_id"].as_str()
                != Some(format!("{:x}", Sha256::digest(&src)).as_str())
            {
                bail!("Source PDF hash differs from checkpoint; refusing export");
            }
            drop(src);
            pdf::render(&self.root, &rows)?;
        }
        tx.commit()?;
        Ok(json!({"pdf_ready":true,"filename":"book_vi.pdf"}))
    }
    pub fn call(&self, name: &str, a: &Value) -> Result<Value> {
        match name {
            "get_progress" => self.progress(),
            "get_next_chunks" => self.reserve(a["limit"].as_i64().unwrap_or(1), MCP_TTL),
            "save_translation" => self.save_leased(
                a["book_id"]
                    .as_str()
                    .ok_or_else(|| anyhow!("book_id required"))?,
                a["chunk_id"]
                    .as_i64()
                    .ok_or_else(|| anyhow!("chunk_id required"))?,
                a["lease_token"]
                    .as_str()
                    .ok_or_else(|| anyhow!("lease_token required"))?,
                a["translation"]
                    .as_str()
                    .ok_or_else(|| anyhow!("translation required"))?,
            ),
            "release_chunk" => self.release(
                a["book_id"]
                    .as_str()
                    .ok_or_else(|| anyhow!("book_id required"))?,
                a["chunk_id"]
                    .as_i64()
                    .ok_or_else(|| anyhow!("chunk_id required"))?,
                a["lease_token"]
                    .as_str()
                    .ok_or_else(|| anyhow!("lease_token required"))?,
            ),
            "build_pdf" => self.build(),
            _ => bail!("Unknown tool"),
        }
    }
}
