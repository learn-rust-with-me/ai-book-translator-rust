//! Book-local translation policy, exact-match memory and deterministic QA.
//! No network calls, secret storage, or cross-book translation reuse here.
use crate::{leases, Book};
use anyhow::{bail, Context, Result};
use rusqlite::{params, Connection, OptionalExtension, Transaction, TransactionBehavior};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, path::Path};

const MAX_TERMS: usize = 512;
const MAX_GLOSSARY_BYTES: u64 = 32 * 1024;
const POLICY_VERSION: &str = "quality-v1";
const CONTEXT_CHARS: usize = 600;
type Terms = BTreeMap<String, String>;

fn hash(s: &str) -> String {
    format!("{:x}", Sha256::digest(s.as_bytes()))
}
pub(crate) fn schema(db: &Connection) -> Result<()> {
    db.execute_batch(include_str!("quality.sql"))?;
    Ok(())
}
#[derive(Debug, Default, Clone)]
struct Policy {
    memory: bool,
    context: bool,
    strict_inline: bool,
    global: Terms,
    book: Terms,
}
impl Policy {
    fn read(db: &Connection) -> Result<Self> {
        let row = db.query_row("SELECT memory,context,strict_inline,global_terms,book_terms FROM translation_policy WHERE id=1", [], |r| Ok((r.get::<_,bool>(0)?,r.get::<_,bool>(1)?,r.get::<_,bool>(2)?,r.get::<_,String>(3)?,r.get::<_,String>(4)?))).optional()?;
        if let Some((memory, context, strict_inline, g, b)) = row {
            if g.len() > MAX_GLOSSARY_BYTES as usize * 4
                || b.len() > MAX_GLOSSARY_BYTES as usize * 4
            {
                bail!("Invalid stored glossary size");
            }
            let global: Terms = serde_json::from_str(&g)?;
            let book: Terms = serde_json::from_str(&b)?;
            validate_terms(&global)?;
            validate_terms(&book)?;
            Ok(Self {
                memory,
                context,
                strict_inline,
                global,
                book,
            })
        } else {
            Ok(Self::default())
        }
    }
    fn view(&self) -> Value {
        json!({"memory":self.memory,"context":self.context,"strict_inline":self.strict_inline,"global_terms":self.global.len(),"book_terms":self.book.len()})
    }
    fn effective(&self, base: &Value) -> Result<(Value, Terms)> {
        let raw = base.as_str().unwrap_or("");
        let mut terms = parse_terms(raw, false)?;
        // The glossary captured at import is the default. Global snapshot overrides it;
        // explicit book terms override both. Preserve non-pair legacy notes in the prompt.
        terms.extend(self.global.clone());
        terms.extend(self.book.clone());
        if terms.len() > MAX_TERMS {
            bail!("Effective glossary exceeds 512 terms")
        }
        if self.global.is_empty() && self.book.is_empty() {
            return Ok((base.clone(), terms));
        }
        let notes = raw
            .lines()
            .filter(|s| !s.contains('='))
            .collect::<Vec<_>>()
            .join("\n");
        let text = terms
            .iter()
            .map(|(k, v)| format!("{k} = {v}"))
            .collect::<Vec<_>>()
            .join("\n");
        let merged = format!("{notes}\n{text}");
        if merged.len() > security_core::MAX_GLOSSARY as usize {
            bail!("Effective glossary too large")
        }
        Ok((json!(merged), terms))
    }
    fn fingerprint(&self, glossary: &Value) -> String {
        hash(
            &json!([
                POLICY_VERSION,
                self.memory,
                self.context,
                self.strict_inline,
                glossary
            ])
            .to_string(),
        )
    }
}
fn validate_terms(terms: &Terms) -> Result<()> {
    if terms.len() > MAX_TERMS
        || terms.iter().any(|(k, v)| {
            k.trim().is_empty()
                || v.trim().is_empty()
                || k.chars().count() > 128
                || v.chars().count() > 256
                || k.chars().chain(v.chars()).any(char::is_control)
        })
    {
        bail!("Invalid glossary term or value")
    }
    if serde_json::to_vec(terms)?.len() > MAX_GLOSSARY_BYTES as usize * 4 {
        bail!("Glossary too large")
    }
    Ok(())
}
fn parse_terms(text: &str, strict: bool) -> Result<Terms> {
    let mut out = Terms::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim().trim_start_matches('\u{feff}');
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            if strict {
                bail!("Glossary line {} must use English = Vietnamese", i + 1)
            } else {
                continue;
            }
        };
        let k = k.trim().to_lowercase();
        let v = v.trim().to_owned();
        if k.is_empty()
            || v.is_empty()
            || k.chars().count() > 128
            || v.chars().count() > 256
            || k.chars().chain(v.chars()).any(char::is_control)
        {
            if strict {
                bail!("Invalid glossary line {}", i + 1)
            } else {
                continue;
            }
        }
        if strict && out.contains_key(&k) {
            bail!("Duplicate glossary key at line {}", i + 1)
        }
        if !out.contains_key(&k) && out.len() >= MAX_TERMS {
            if strict {
                bail!("Glossary exceeds 512 terms")
            } else {
                continue;
            }
        }
        out.insert(k, v);
    }
    if strict {
        validate_terms(&out)?;
    }
    Ok(out)
}
fn import_terms(path: &Path) -> Result<Terms> {
    parse_terms(
        &String::from_utf8(security_core::bounded_read(path, MAX_GLOSSARY_BYTES)?)?,
        true,
    )
}
fn tail(s: &str) -> String {
    let mut v = s.chars().rev().take(CONTEXT_CHARS).collect::<Vec<_>>();
    v.reverse();
    v.into_iter().collect()
}
// Match complete alphanumeric terms, not substrings inside unrelated identifiers.
fn contains_term(hay: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return false;
    }
    hay.match_indices(needle).any(|(i, _)| {
        let l = hay[..i].chars().next_back();
        let r = hay[i + needle.len()..].chars().next();
        let first = needle.chars().next().unwrap();
        let last = needle.chars().next_back().unwrap();
        (!first.is_alphanumeric() || !l.is_some_and(|c| c.is_alphanumeric() || c == '_'))
            && (!last.is_alphanumeric() || !r.is_some_and(|c| c.is_alphanumeric() || c == '_'))
    })
}
fn inline(s: &str) -> BTreeMap<String, usize> {
    let mut out = BTreeMap::new();
    // Only balanced single-backtick spans on one line. Multi-backtick fences are handled by PDF engine.
    for line in s.lines() {
        if line.contains("``") {
            continue;
        }
        let fields = line.split('`').collect::<Vec<_>>();
        if fields.len() % 2 == 0 {
            continue;
        }
        for span in fields.iter().skip(1).step_by(2) {
            if !span.is_empty() {
                *out.entry((*span).to_owned()).or_insert(0) += 1;
            }
        }
    }
    out
}
fn numbers(s: &str) -> BTreeMap<String, usize> {
    // Compare digit-run multiplicities, not punctuation or localized numeric formatting. Advisory only.
    let mut out = BTreeMap::new();
    for n in s
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
    {
        *out.entry(n.to_owned()).or_insert(0) += 1;
    }
    out
}
fn warnings(kind: &str, source: &str, text: &str, terms: &Terms) -> Vec<&'static str> {
    let mut w = vec![];
    if kind.ends_with("_candidate") {
        w.push("structure_review")
    }
    let codes = inline(text);
    if inline(source)
        .iter()
        .any(|(k, n)| codes.get(k).copied().unwrap_or(0) < *n)
    {
        w.push("inline_code_missing")
    }
    if numbers(source) != numbers(text) {
        w.push("number_review")
    }
    let src = source.to_lowercase();
    let dst = text.to_lowercase();
    if terms
        .iter()
        .any(|(k, v)| contains_term(&src, k) && !contains_term(&dst, &v.to_lowercase()))
    {
        w.push("glossary_review")
    }
    if source.trim() == text.trim() && source.split_whitespace().count() >= 8 {
        w.push("unchanged_prose")
    }
    if text.trim().chars().count() * 2 < source.trim().chars().count() {
        w.push("short_translation_review")
    }
    w
}
/// Opaque provenance generated only from an active book lease. No model/API key stored.
pub struct Prepared {
    pub glossary: Value,
    pub context: Value,
    pub memory: Option<String>,
    id: i64,
    book_id: String,
    source_hash: String,
    policy_hash: String,
    profile_hash: String,
    memory_key: String,
    reused_from: Option<i64>,
}
impl Book {
    /// Update local policy only between active leases. Stop runners before editing.
    /// Import paths are explicit local user inputs; only parsed terms are stored.
    pub fn configure_quality(
        &self,
        memory: Option<bool>,
        context: Option<bool>,
        strict_inline: Option<bool>,
        global: Option<&Path>,
        book: Option<&Path>,
    ) -> Result<Value> {
        let g = global.map(import_terms).transpose()?;
        let b = book.map(import_terms).transpose()?;
        let mut db = self.db()?;
        schema(&db)?;
        leases::ensure(&db)?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut p = Policy::read(&tx)?;
        if memory.is_none()
            && context.is_none()
            && strict_inline.is_none()
            && g.is_none()
            && b.is_none()
        {
            return Ok(p.view());
        }
        let active:i64=tx.query_row("SELECT count(*) FROM block_leases l JOIN blocks b ON b.id=l.chunk_id WHERE b.translation IS NULL AND l.expires>unixepoch()",[],|r|r.get(0))?;
        if active != 0 {
            bail!("Active leases: pause workers before changing quality policy")
        }
        if let Some(v) = memory {
            p.memory = v
        }
        if let Some(v) = context {
            p.context = v
        }
        if let Some(v) = strict_inline {
            p.strict_inline = v
        }
        if let Some(v) = g {
            p.global = v
        }
        if let Some(v) = b {
            p.book = v
        }
        p.effective(&self.config["glossary"])?;
        tx.execute("INSERT INTO translation_policy VALUES(1,?1,?2,?3,?4,?5) ON CONFLICT(id) DO UPDATE SET memory=excluded.memory,context=excluded.context,strict_inline=excluded.strict_inline,global_terms=excluded.global_terms,book_terms=excluded.book_terms",params![p.memory,p.context,p.strict_inline,serde_json::to_string(&p.global)?,serde_json::to_string(&p.book)?])?;
        tx.commit()?;
        Ok(p.view())
    }
    pub fn prepare_translation(&self, id: i64, token: &str, profile: &str) -> Result<Prepared> {
        if profile.is_empty() || profile.len() > 4096 {
            bail!("Invalid translation profile")
        }
        let mut db = self.db()?;
        schema(&db)?;
        leases::ensure(&db)?;
        let tx = db.transaction()?;
        let (page, kind, source, old): (i64, String, String, Option<String>) = tx.query_row(
            "SELECT page,kind,source,translation FROM blocks WHERE id=?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )?;
        if old.is_some() {
            bail!("Chunk already saved")
        };
        leases::verify(&tx, id, Some(token), false)?;
        let p = Policy::read(&tx)?;
        let (glossary, _) = p.effective(&self.config["glossary"])?;
        let context = if p.context && id > 0 {
            let prior:Option<(String,String)>=tx.query_row("SELECT source,translation FROM blocks WHERE id=?1 AND page BETWEEN ?2 AND ?3 AND kind IN ('text','heading','caption','list') AND translation IS NOT NULL",params![id-1,page.saturating_sub(1),page],|r|Ok((r.get(0)?,r.get(1)?))).optional()?;
            prior.map(|(s,t)|json!({"previous_source_tail":tail(&s),"previous_translation_tail":tail(&t)})).unwrap_or(Value::Null)
        } else {
            Value::Null
        };
        let policy_hash = p.fingerprint(&glossary);
        let profile_hash = hash(profile);
        let source_hash = hash(&source);
        let memory_key = hash(
            &json!([
                POLICY_VERSION,
                source_hash,
                kind,
                policy_hash,
                profile_hash,
                context
            ])
            .to_string(),
        );
        let reused = if p.memory && matches!(kind.as_str(), "text" | "heading" | "caption" | "list")
        {
            tx.query_row("SELECT b.id,b.translation FROM quality_records q JOIN blocks b ON b.id=q.chunk_id WHERE q.memory_key=?1 AND q.method='provider' AND q.warning_count=0 AND b.source=?2 AND b.kind=?3 AND b.translation IS NOT NULL AND b.id<>?4 ORDER BY b.id LIMIT 1",params![memory_key,source,kind,id],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?))).optional()?
        } else {
            None
        };
        let book_id = self.config["book_id"]
            .as_str()
            .context("Missing book ID")?
            .to_owned();
        Ok(Prepared {
            glossary,
            context,
            memory: reused.as_ref().map(|(_, t)| t.clone()),
            id,
            book_id,
            source_hash,
            policy_hash,
            profile_hash,
            memory_key,
            reused_from: reused.map(|(i, _)| i),
        })
    }
    pub fn save_intelligent(
        &self,
        book_id: &str,
        id: i64,
        token: &str,
        text: &str,
        prepared: &Prepared,
    ) -> Result<Value> {
        self.save_inner(book_id, id, text, Some(token), Some(prepared))
    }
    /// Recheck a saved block using current policy. Never edits translation, provenance or memory.
    pub fn inspect_quality(&self, id: i64) -> Result<Value> {
        let mut db = self.db()?;
        schema(&db)?;
        let tx = db.transaction()?;
        let (page, kind, source, text): (i64, String, String, Option<String>) = tx.query_row(
            "SELECT page,kind,source,translation FROM blocks WHERE id=?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )?;
        let text = text.context("Chunk is not translated yet")?;
        let p = Policy::read(&tx)?;
        let (_, terms) = p.effective(&self.config["glossary"])?;
        let w = if kind == "code" {
            if source == text {
                vec![]
            } else {
                vec!["protected_code_changed"]
            }
        } else {
            warnings(&kind, &source, &text, &terms)
        };
        Ok(
            json!({"chunk_id":id,"page":page+1,"kind":kind,"warnings":w,"semantic_accuracy_verified":false,"read_only":true}),
        )
    }
    /// Metadata only. Historical translations without QA records are not treated as clean.
    pub fn quality_report(&self, limit: i64) -> Result<Value> {
        let mut db = self.db()?;
        schema(&db)?;
        let db = db.transaction()?;
        let p = Policy::read(&db)?;
        let (saved,preserved):(i64,i64)=db.query_row("SELECT count(translation),count(CASE WHEN kind='code' AND translation IS NOT NULL THEN 1 END) FROM blocks",[],|r|Ok((r.get(0)?,r.get(1)?)))?;
        let (reviewed,flagged,hits,provider):(i64,i64,i64,i64)=db.query_row("SELECT count(*),count(CASE WHEN warning_count>0 THEN 1 END),count(CASE WHEN method='memory' THEN 1 END),count(CASE WHEN method='provider' THEN 1 END) FROM quality_records",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)))?;
        let mut s=db.prepare("SELECT q.chunk_id,b.page,q.method,q.warnings FROM quality_records q JOIN blocks b ON b.id=q.chunk_id WHERE q.warning_count>0 ORDER BY q.chunk_id LIMIT ?1")?;
        let rows = s
            .query_map([limit.clamp(1, 1000)], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let mut details = Vec::new();
        for (id, page, method, w) in rows {
            details.push(json!({"chunk_id":id,"page":page+1,"method":method,"warnings":serde_json::from_str::<Value>(&w)?}))
        }
        let truncated = flagged > details.len() as i64;
        Ok(
            json!({"policy":p.view(),"saved":saved,"preserved_code":preserved,"qa_recorded":reviewed,"legacy_unreviewed":(saved-preserved-reviewed).max(0),"flagged":flagged,"memory_hits":hits,"provider_saves":provider,"warnings":details,"details_truncated":truncated,"semantic_accuracy_verified":false}),
        )
    }
}
pub(crate) fn review_warnings(
    db: &Connection,
    base: &Value,
    kind: &str,
    source: &str,
    text: &str,
) -> Result<Vec<&'static str>> {
    let p = Policy::read(db)?;
    let (_, terms) = p.effective(base)?;
    Ok(if kind == "code" {
        if source == text {
            vec![]
        } else {
            vec!["protected_code_changed"]
        }
    } else {
        warnings(kind, source, text, &terms)
    })
}
/// Local GUI only. Return editable glossary snapshots, not provider secrets.
impl Book {
    pub fn workspace_glossary(&self) -> Result<Value> {
        let db = self.db()?;
        schema(&db)?;
        let p = Policy::read(&db)?;
        let lines = |t: &Terms| {
            t.iter()
                .map(|(k, v)| format!("{k} = {v}"))
                .collect::<Vec<_>>()
                .join("\n")
        };
        Ok(
            json!({"global":lines(&p.global),"book":lines(&p.book),"effective":p.effective(&self.config["glossary"])?.0,"policy":p.view()}),
        )
    }
    pub fn workspace_set_glossary(
        &self,
        global: &str,
        book: &str,
        expected: &Value,
    ) -> Result<Value> {
        if global.len() > MAX_GLOSSARY_BYTES as usize || book.len() > MAX_GLOSSARY_BYTES as usize {
            bail!("Glossary too large")
        }
        let g = parse_terms(global, true)?;
        let b = parse_terms(book, true)?;
        let mut db = self.db()?;
        schema(&db)?;
        leases::ensure(&db)?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let active:i64=tx.query_row("SELECT count(*) FROM block_leases l JOIN blocks b ON b.id=l.chunk_id WHERE b.translation IS NULL AND l.expires>unixepoch()",[],|r|r.get(0))?;
        if active != 0 {
            bail!("Active leases: stop workers before changing glossary")
        }
        let mut p = Policy::read(&tx)?;
        let lines = |t: &Terms| {
            t.iter()
                .map(|(k, v)| format!("{k} = {v}"))
                .collect::<Vec<_>>()
                .join("\n")
        };
        if expected["global"].as_str() != Some(lines(&p.global).as_str())
            || expected["book"].as_str() != Some(lines(&p.book).as_str())
        {
            bail!("Glossary changed: reload before saving")
        }
        p.global = g;
        p.book = b;
        p.effective(&self.config["glossary"])?;
        tx.execute("INSERT INTO translation_policy VALUES(1,?1,?2,?3,?4,?5) ON CONFLICT(id) DO UPDATE SET global_terms=excluded.global_terms,book_terms=excluded.book_terms",params![p.memory,p.context,p.strict_inline,serde_json::to_string(&p.global)?,serde_json::to_string(&p.book)?])?;
        tx.commit()?;
        self.workspace_glossary()
    }
}
pub(crate) fn effective_glossary(db: &Connection, base: &Value) -> Result<Value> {
    schema(db)?;
    Ok(Policy::read(db)?.effective(base)?.0)
}
pub(crate) struct RecordInput<'a> {
    pub book_id: &'a str,
    pub id: i64,
    pub kind: &'a str,
    pub source: &'a str,
    pub text: &'a str,
}

pub(crate) fn record(
    tx: &Transaction<'_>,
    base: &Value,
    input: RecordInput<'_>,
    prepared: Option<&Prepared>,
) -> Result<()> {
    let RecordInput {
        book_id,
        id,
        kind,
        source,
        text,
    } = input;
    schema(tx)?;
    let p = Policy::read(tx)?;
    let (glossary, terms) = p.effective(base)?;
    let w = warnings(kind, source, text, &terms);
    if p.strict_inline && w.contains(&"inline_code_missing") {
        bail!("Quality gate: missing protected inline code")
    }
    let (method, profile, key, reuse) = if let Some(pre) = prepared {
        if pre.id != id
            || pre.book_id != book_id
            || pre.source_hash != hash(source)
            || pre.policy_hash != p.fingerprint(&glossary)
        {
            bail!("Translation preparation no longer matches chunk or policy")
        }
        if let Some(origin) = pre.reused_from {
            let valid:i64=tx.query_row("SELECT count(*) FROM quality_records q JOIN blocks b ON b.id=q.chunk_id WHERE b.id=?1 AND b.source=?2 AND b.kind=?3 AND b.translation=?4 AND q.memory_key=?5 AND q.method='provider' AND q.warning_count=0",params![origin,source,kind,text,pre.memory_key],|r|r.get(0))?;
            if valid != 1 || !w.is_empty() {
                bail!("Memory candidate no longer eligible")
            };
            (
                "memory",
                pre.profile_hash.as_str(),
                pre.memory_key.as_str(),
                Some(origin),
            )
        } else {
            (
                "provider",
                pre.profile_hash.as_str(),
                pre.memory_key.as_str(),
                None,
            )
        }
    } else {
        ("external", "", "", None)
    };
    tx.execute("INSERT INTO quality_records(chunk_id,method,profile_hash,memory_key,warning_count,warnings,reused_from) VALUES(?1,?2,?3,?4,?5,?6,?7)",params![id,method,profile,key,w.len() as i64,serde_json::to_string(&w)?,reuse])?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checks_are_advisory_and_inline_is_exact() {
        let terms = parse_terms("thread = luồng", true).unwrap();
        let w = warnings(
            "text",
            "Use `spawn()` for 42 thread items.",
            "Dùng 43 mục.",
            &terms,
        );
        assert!(
            w.contains(&"inline_code_missing")
                && w.contains(&"number_review")
                && w.contains(&"glossary_review")
        );
        assert!(warnings(
            "text",
            "Use `spawn()` for 42 thread items.",
            "Dùng `spawn()` cho 42 mục luồng.",
            &terms
        )
        .is_empty());
    }
    #[test]
    fn boundaries_and_duplicates() {
        assert!(!contains_term("threading", "thread"));
        assert!(contains_term("a thread, b", "thread"));
        assert!(parse_terms("A = x\na = y", true).is_err());
        assert!(parse_terms("malformed", true).is_err());
    }
    #[test]
    fn utf8_tail() {
        assert_eq!(tail(&"ế".repeat(701)).chars().count(), 600);
    }
}
