//! Transactional reservation for pending blocks. Old checkpoint schemas migrate in place.
use crate::Book;
use anyhow::{bail, Context, Result};
use rusqlite::{params, Connection, Transaction, TransactionBehavior};
use serde_json::{json, Value};
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

pub const MCP_TTL: i64 = 15 * 60;
pub const WORKER_TTL: i64 = 60 * 60;
pub(crate) fn ensure(db: &Connection) -> Result<()> {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS block_leases(\
        chunk_id INTEGER PRIMARY KEY, token TEXT NOT NULL, expires INTEGER NOT NULL,\
        FOREIGN KEY(chunk_id) REFERENCES blocks(id));",
    )?;
    Ok(())
}
fn now() -> Result<i64> {
    Ok(SystemTime::now()
        .duration_since(UNIX_EPOCH)?
        .as_secs()
        .try_into()?)
}
impl Book {
    pub fn reserve(&self, limit: i64, ttl: i64) -> Result<Value> {
        if !(1..=8).contains(&limit) || !(1..=WORKER_TTL).contains(&ttl) {
            bail!("Invalid reservation parameters");
        }
        let mut db = self.db()?;
        ensure(&db)?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let time = now()?;
        let mut statement = tx.prepare("SELECT b.id,b.page,b.source FROM blocks b LEFT JOIN block_leases l ON l.chunk_id=b.id WHERE b.translation IS NULL AND (l.chunk_id IS NULL OR l.expires<=?1) ORDER BY b.id LIMIT ?2")?;
        let pending = statement
            .query_map(params![time, limit], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, String>(2)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        drop(statement);
        let mut chunks = Vec::new();
        for (id, page, source) in pending {
            let token = Uuid::new_v4().to_string();
            tx.execute("INSERT INTO block_leases(chunk_id,token,expires) VALUES(?1,?2,?3) ON CONFLICT(chunk_id) DO UPDATE SET token=excluded.token,expires=excluded.expires",params![id,token,time+ttl])?;
            chunks.push(json!({"id":id,"page":page,"source":source,"lease_token":token,"lease_expires_at":time+ttl}));
        }
        let glossary = crate::quality::effective_glossary(&tx, &self.config["glossary"])?;
        tx.commit()?;
        Ok(json!({"book_id":self.config["book_id"],"glossary":glossary,"chunks":chunks}))
    }
    pub fn save_leased(&self, book_id: &str, id: i64, token: &str, text: &str) -> Result<Value> {
        self.save_inner(book_id, id, text, Some(token), None)
    }
    pub fn release(&self, book_id: &str, id: i64, token: &str) -> Result<Value> {
        if self.config["book_id"].as_str() != Some(book_id) {
            bail!("Wrong book ID");
        }
        let db = self.db()?;
        ensure(&db)?;
        let n=db.execute("DELETE FROM block_leases WHERE chunk_id=?1 AND token=?2 AND EXISTS(SELECT 1 FROM blocks WHERE id=?1 AND translation IS NULL)",params![id,token])?;
        Ok(json!({"released":n==1}))
    }
    /// Local owner only; stop every worker and MCP before using. Never exposed as a tool.
    pub fn reset_leases(&self) -> Result<Value> {
        let db = self.db()?;
        ensure(&db)?;
        let n=db.execute("DELETE FROM block_leases WHERE chunk_id IN (SELECT id FROM blocks WHERE translation IS NULL)",[])?;
        Ok(json!({"released":n}))
    }
}
pub(crate) fn verify(
    tx: &Transaction<'_>,
    id: i64,
    token: Option<&str>,
    already_saved: bool,
) -> Result<()> {
    let mut stmt = tx.prepare("SELECT token,expires FROM block_leases WHERE chunk_id=?1")?;
    let mut rows = stmt.query([id])?;
    let lease = match rows.next()? {
        Some(r) => Some((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)),
        None => None,
    };
    match (token, lease) {
        (Some(provided), Some((actual, expires)))
            if provided == actual && (already_saved || expires > now()?) =>
        {
            Ok(())
        }
        (Some(_), _) => bail!("Missing, wrong or expired lease; reserve this chunk again"),
        (None, Some((_, expires))) if expires > now()? || already_saved => {
            bail!("Chunk belongs to a leased worker")
        }
        (None, _) => Ok(()),
    }
}
