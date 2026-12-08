//! Local-only editor. Never expose these mutations through MCP.
use crate::{leases, quality, Book};
use anyhow::{bail, Context, Result};
use rusqlite::{params, Connection, TransactionBehavior};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

fn schema(db: &Connection) -> Result<()> {
    db.execute_batch(include_str!("revisions.sql"))?;
    quality::schema(db)?;
    Ok(())
}
fn revision_token(id: i64, version: i64, text: &str) -> String {
    format!(
        "{:x}",
        Sha256::digest(json!([id, version, text]).to_string().as_bytes())
    )
}
impl Book {
    /// Paged, bounded summaries; source and target full text only on selection.
    pub fn workspace_blocks(&self, filter: &str, offset: i64) -> Result<Value> {
        if !(0..=10_000_000).contains(&offset) {
            bail!("Invalid block offset")
        }
        let mut db = self.db()?;
        schema(&db)?;
        let tx = db.transaction()?;
        let predicate = match filter {
            "all" => "1=1",
            "saved" => "b.translation IS NOT NULL",
            "pending" => "b.translation IS NULL",
            "flagged" => "q.warning_count>0",
            "unchecked" => "b.translation IS NOT NULL AND b.kind<>'code' AND q.chunk_id IS NULL",
            _ => bail!("Invalid workspace filter"),
        };
        let from = format!(
            " FROM blocks b LEFT JOIN quality_records q ON q.chunk_id=b.id WHERE {predicate}"
        );
        let total: i64 = tx.query_row(&format!("SELECT count(*){from}"), [], |r| r.get(0))?;
        let offset = offset.min(total.saturating_sub(1) / 12 * 12);
        let mut s=tx.prepare(&format!("SELECT b.id,b.page,b.kind,substr(b.source,1,100),b.translation IS NOT NULL,q.warning_count{from} ORDER BY b.id LIMIT 12 OFFSET ?1"))?;
        let rows=s.query_map([offset],|r|Ok(json!({"id":r.get::<_,i64>(0)?,"page":r.get::<_,i64>(1)?+1,"kind":r.get::<_,String>(2)?,"excerpt":r.get::<_,String>(3)?,"saved":r.get::<_,bool>(4)?,"warning_count":r.get::<_,Option<i64>>(5)?})))?.collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(json!({"total":total,"offset":offset,"blocks":rows}))
    }
    pub fn workspace_block(&self, id: i64) -> Result<Value> {
        let mut db = self.db()?;
        schema(&db)?;
        let tx = db.transaction()?;
        let (page,kind,source,translation,version):(i64,String,String,Option<String>,i64)=tx.query_row("SELECT page,kind,source,translation,COALESCE((SELECT max(id) FROM translation_revisions WHERE chunk_id=b.id),0) FROM blocks b WHERE id=?1",[id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)))?;
        let token = translation
            .as_deref()
            .map(|s| revision_token(id, version, s));
        let warnings = translation
            .as_deref()
            .map(|t| quality::review_warnings(&tx, &self.config["glossary"], &kind, &source, t))
            .transpose()?;
        Ok(
            json!({"book_id":self.config["book_id"],"id":id,"page":page+1,"kind":kind,"source":source,"translation":translation,"token":token,"warnings":warnings,"revision_id":version,"editable":token.is_some()&&kind!="code"}),
        )
    }
    pub fn workspace_history(&self, id: i64, offset: i64) -> Result<Value> {
        if !(0..=100_000).contains(&offset) {
            bail!("Invalid history offset")
        }
        let db = self.db()?;
        schema(&db)?;
        let mut s=db.prepare("SELECT id,previous_text,revised_text,archived_pdf,created FROM translation_revisions WHERE chunk_id=?1 ORDER BY id DESC LIMIT 5 OFFSET ?2")?;
        let rows=s.query_map(params![id,offset],|r|Ok(json!({"revision_id":r.get::<_,i64>(0)?,"previous_text":r.get::<_,String>(1)?,"revised_text":r.get::<_,String>(2)?,"archived_pdf":r.get::<_,Option<String>>(3)?,"created":r.get::<_,i64>(4)?})))?.collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(json!({"chunk_id":id,"offset":offset,"revisions":rows}))
    }
    /// Explicit local revision: optimistic concurrency, immutable source, QA and history in one transaction.
    /// Archive a previously exported PDF *before* committing. A crash can leave an archived but
    /// still-valid old version; it cannot leave an old PDF advertised as current after a committed edit.
    pub fn revise_translation(
        &self,
        book_id: &str,
        id: i64,
        expected: &str,
        text: &str,
    ) -> Result<Value> {
        if self.config["book_id"].as_str() != Some(book_id) {
            bail!("Wrong book ID")
        }
        if text.trim().is_empty() || text.chars().count() > 40000 || text.contains('\0') {
            bail!("Invalid translation length or characters")
        }
        let mut db = self.db()?;
        schema(&db)?;
        leases::ensure(&db)?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let active:i64=tx.query_row("SELECT count(*) FROM block_leases l JOIN blocks b ON b.id=l.chunk_id WHERE b.translation IS NULL AND l.expires>unixepoch()",[],|r|r.get(0))?;
        if active != 0 {
            bail!("Active leases: stop workers and MCP before editing")
        }
        let (kind,source,old,version):(String,String,Option<String>,i64)=tx.query_row("SELECT kind,source,translation,COALESCE((SELECT max(id) FROM translation_revisions WHERE chunk_id=b.id),0) FROM blocks b WHERE id=?1",[id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)))?;
        if kind == "code" {
            bail!("Protected code cannot be revised")
        }
        let old = old.context("Only saved translations can be revised")?;
        if revision_token(id, version, &old) != expected {
            bail!("Revision conflict: reload this block before saving")
        }
        if text == old {
            return Ok(json!({"changed":false,"chunk_id":id}));
        }
        if text.trim().chars().count() < (source.trim().chars().count() / 5).max(1) {
            bail!("Translation suspiciously short")
        }
        let bytes:i64=tx.query_row("SELECT COALESCE(sum(length(CAST(previous_text AS BLOB))+length(CAST(revised_text AS BLOB))),0) FROM translation_revisions",[],|r|r.get(0))?;
        if bytes.saturating_add((old.len() + text.len()) as i64) > 128 * 1024 * 1024 {
            bail!("Revision history size limit reached; preserve backup and contact maintainer")
        }
        // A manually edited provider record must not seed the automatic translation memory.
        tx.execute("DELETE FROM quality_records WHERE chunk_id=?1", [id])?;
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
            None,
        )?;
        let current = security_core::checked_file(self.root(), "book_vi.pdf", true)?;
        let archive = if current.is_file() {
            Some(format!("book_vi-archive-{}.pdf", uuid::Uuid::new_v4()))
        } else {
            None
        };
        tx.execute("INSERT INTO translation_revisions(chunk_id,previous_text,revised_text,archived_pdf) VALUES(?1,?2,?3,?4)",params![id,&old,text,&archive])?;
        let revision = tx.last_insert_rowid();
        tx.execute(
            "UPDATE blocks SET translation=?1 WHERE id=?2",
            params![text, id],
        )?;
        // Old worker tokens must not be accepted as idempotent saves after a manual revision.
        tx.execute("DELETE FROM block_leases WHERE chunk_id=?1", [id])?;
        if let Some(name) = &archive {
            let target = security_core::checked_file(self.root(), name, true)?;
            if target.exists() {
                bail!("Archive name already exists")
            }
            std::fs::rename(&current, &target)
                .context("Cannot archive old PDF; close it and retry")?;
        }
        tx.commit()?;
        Ok(
            json!({"changed":true,"chunk_id":id,"revision_id":revision,"archived_pdf":archive,"pdf_needs_rebuild":true}),
        )
    }
}
