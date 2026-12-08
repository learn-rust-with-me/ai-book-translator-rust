//! Versioned document index. The authoritative source text remains in SQLite.
//! Native text order is extractor order; kinds are deliberately conservative.
use anyhow::{bail, Result};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

pub(crate) const MAX_BLOCKS: usize = 100_000;
pub(crate) const MAX_INDEX_BYTES: u64 = 32 * 1024 * 1024;
#[derive(Clone, Debug)]
pub(crate) struct Block {
    pub page: u32, // zero-based, same as legacy checkpoints
    pub kind: &'static str,
    pub text: String,
    pub preserve: bool,
    pub review: bool,
}
impl Block {
    pub fn metadata(&self, id: usize) -> Value {
        json!({"id":id,"page":self.page+1,"kind":self.kind,"preserved":self.preserve,
            "review_recommended":self.review,"source_sha256":format!("{:x}",Sha256::digest(self.text.as_bytes()))})
    }
}
fn classify(line: &str) -> &'static str {
    let s = line.trim();
    let lower = s.to_lowercase();
    if ["figure ", "fig. ", "table ", "listing ", "algorithm "]
        .iter()
        .any(|p| lower.starts_with(*p))
    {
        return "caption";
    }
    if [
        "chapter ",
        "appendix ",
        "preface",
        "acknowledgments",
        "bibliography",
        "contents",
    ]
    .iter()
    .any(|p| lower == *p || (p.ends_with(' ') && lower.starts_with(*p)))
        || s.starts_with("# ")
        || s.starts_with("## ")
    {
        return "heading";
    }
    if s.starts_with("- ") || s.starts_with("• ") || s.starts_with("* ") {
        return "list";
    }
    if s.matches('|').count() >= 2 || line.matches('\t').count() >= 2 {
        return "table_candidate";
    }
    if [
        "fn ", "pub fn ", "let ", "def ", "class ", "import ", "#include", "SELECT ", "cargo ",
        "$ ",
    ]
    .iter()
    .any(|p| s.starts_with(*p))
        || s.ends_with(";") && (s.contains('(') || s.contains('='))
        || s == "{"
        || s == "}"
    {
        return "code_candidate";
    }
    if s.starts_with("$$")
        || s.starts_with("\\[")
        || (s.contains('=') && (s.contains('∑') || s.contains('∫') || s.contains('√')))
    {
        return "formula_candidate";
    }
    "text"
}
/// Prefer sentence/word boundaries for long prose while keeping every character.
/// A hard cap remains necessary for unbroken words or exceptionally long inline code.
fn prose_parts(chars: &[char]) -> Vec<String> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut in_code = false;
    while start < chars.len() {
        let end = (start + 3000).min(chars.len());
        let mut chosen = end;
        if end < chars.len() {
            let mut state = in_code;
            let mut word = None;
            let mut sentence = None;
            for i in start..end {
                if chars[i] == '`' {
                    state = !state;
                }
                if !state && i >= start + 1500 && chars[i].is_whitespace() {
                    word = Some(i + 1);
                    if i > start && matches!(chars[i - 1], '.' | '!' | '?') {
                        sentence = Some(i + 1);
                    }
                }
            }
            chosen = sentence.or(word).unwrap_or(end);
        }
        for c in &chars[start..chosen] {
            if *c == '`' {
                in_code = !in_code;
            }
        }
        out.push(chars[start..chosen].iter().collect());
        start = chosen;
    }
    out
}
/// Keep every nonblank line in order. Pack adjacent prose lines up to 3000 characters.
/// Only explicitly fenced native code is auto-preserved. Heuristic candidates are
/// translated with the usual preservation prompt and flagged for human review.
pub(crate) fn segment(page: u32, text: &str, native: bool, blocks: &mut Vec<Block>) -> Result<()> {
    fn push(
        page: u32,
        kind: &'static str,
        text: &str,
        preserve: bool,
        review: bool,
        out: &mut Vec<Block>,
    ) -> Result<()> {
        if text.trim().is_empty() {
            return Ok(());
        }
        let chars: Vec<char> = text.chars().collect();
        let parts: Vec<String> = if kind == "text" && !preserve {
            prose_parts(&chars)
        } else {
            chars
                .chunks(3000)
                .map(|chunk| chunk.iter().collect())
                .collect()
        };
        for part in parts {
            if out.len() >= MAX_BLOCKS {
                bail!("Document block count exceeds limit");
            }
            // Do not emit whitespace-only chunks (they cannot be translated).
            if !preserve && part.trim().is_empty() {
                continue;
            }
            out.push(Block {
                page,
                kind,
                text: part,
                preserve,
                review,
            });
        }
        Ok(())
    }
    fn flush(page: u32, p: &mut String, native: bool, blocks: &mut Vec<Block>) -> Result<()> {
        push(page, "text", p, false, !native, blocks)?;
        p.clear();
        Ok(())
    }
    let mut prose = String::new();
    let lines: Vec<&str> = text.split('\n').collect();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim();
        if native && trimmed.starts_with("```") && trimmed.len() >= 3 {
            // An unmatched fence is not grounds to skip the rest of a page.
            if let Some(end) = (i + 1..lines.len()).find(|&j| lines[j].trim() == "```") {
                let language = trimmed.trim_start_matches('`').trim().to_ascii_lowercase();
                let explicit = [
                    "rust",
                    "rs",
                    "c",
                    "cpp",
                    "c++",
                    "csharp",
                    "cs",
                    "java",
                    "javascript",
                    "js",
                    "typescript",
                    "ts",
                    "python",
                    "py",
                    "go",
                    "ruby",
                    "bash",
                    "sh",
                    "shell",
                    "powershell",
                    "sql",
                    "json",
                    "toml",
                    "yaml",
                    "xml",
                    "html",
                    "css",
                ]
                .contains(&language.as_str());
                let looks_like_code = language.is_empty()
                    && lines[i + 1..end]
                        .iter()
                        .any(|l| classify(l) == "code_candidate");
                if explicit || looks_like_code {
                    flush(page, &mut prose, native, blocks)?;
                    push(
                        page,
                        "code",
                        &lines[i..=end].join("\n"),
                        true,
                        false,
                        blocks,
                    )?;
                    i = end + 1;
                    continue;
                }
            }
        }
        if trimmed.is_empty() {
            flush(page, &mut prose, native, blocks)?;
            i += 1;
            continue;
        }
        let kind = classify(line);
        if kind != "text" {
            flush(page, &mut prose, native, blocks)?;
            push(
                page,
                kind,
                line,
                false,
                !native || kind.ends_with("_candidate"),
                blocks,
            )?;
        } else {
            if !prose.is_empty() && prose.chars().count() + 1 + line.chars().count() > 3000 {
                flush(page, &mut prose, native, blocks)?;
            }
            if !prose.is_empty() {
                prose.push('\n');
            }
            prose.push_str(line);
        }
        i += 1;
    }
    flush(page, &mut prose, native, blocks)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserves_fenced_code_and_marks_candidates() {
        let mut b = vec![];
        segment(0,"Chapter 1\nA paragraph.\nSecond line.\n```rust\nlet x = 1;\n```\nFigure 1. Example\nfn main() {}",true,&mut b).unwrap();
        assert_eq!(
            b.iter().map(|x| x.kind).collect::<Vec<_>>(),
            vec!["heading", "text", "code", "caption", "code_candidate"]
        );
        assert_eq!(b[2].text, "```rust\nlet x = 1;\n```");
        assert!(b[2].preserve);
        assert!(!b[4].preserve && b[4].review);
    }
    #[test]
    fn ocr_never_auto_preserves() {
        let mut b = vec![];
        segment(1, "```\nlet x=1;\n```", false, &mut b).unwrap();
        assert!(b.iter().all(|x| !x.preserve && x.review));
    }
    #[test]
    fn long_unicode_is_not_lost() {
        let s = "ế".repeat(6001);
        let mut b = vec![];
        segment(2, &s, true, &mut b).unwrap();
        assert_eq!(b.iter().map(|x| x.text.as_str()).collect::<String>(), s);
        assert!(b.iter().all(|x| x.text.chars().count() <= 3000));
    }
    #[test]
    fn fenced_prose_is_not_skipped() {
        let mut b = vec![];
        segment(
            0,
            "```text\nA paragraph must be translated.\n```",
            true,
            &mut b,
        )
        .unwrap();
        assert!(b.iter().all(|x| !x.preserve));
    }
    #[test]
    fn long_prose_prefers_boundaries() {
        let s = "A thread is useful. ".repeat(200);
        let c = s.chars().collect::<Vec<_>>();
        let p = prose_parts(&c);
        assert_eq!(p.concat(), s);
        assert!(p.iter().all(|x| x.chars().count() <= 3000));
        assert!(p[0].ends_with(". "));
    }
    #[test]
    fn unmatched_fence_does_not_skip() {
        let mut b = vec![];
        segment(0, "```\nProse follows.", true, &mut b).unwrap();
        assert!(b.iter().all(|x| !x.preserve));
    }
}
/// Check every recorded block before rendering. Legacy checkpoints bypass this
/// because they predate the index. The source PDF itself is hashed by Book::build.
pub(crate) fn verify_index(
    root: &std::path::Path,
    db: &rusqlite::Transaction<'_>,
    book_id: &str,
) -> Result<()> {
    let path = security_core::checked_file(root, "document.json", false)?;
    let v: Value = serde_json::from_slice(&security_core::bounded_read(&path, MAX_INDEX_BYTES)?)?;
    if v["schema_version"] != 1 || v["source_sha256"] != book_id {
        bail!("Document index identity mismatch");
    }
    let pages = v["pages"]
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("Missing page index"))?;
    let blocks = v["blocks"]
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("Missing block index"))?;
    if pages.len() > security_core::MAX_PAGES
        || v["page_count"].as_u64() != Some(pages.len() as u64)
        || blocks.len() > MAX_BLOCKS
    {
        bail!("Invalid document index size");
    }
    let mut next = 0usize;
    for (i, p) in pages.iter().enumerate() {
        let count = p["block_count"]
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
            .ok_or_else(|| anyhow::anyhow!("Invalid page block count"))?;
        if p["page"].as_u64() != Some(i as u64 + 1)
            || p["block_start"].as_u64() != Some(next as u64)
            || (count == 0 && p["method"] != "structural_blank")
        {
            bail!("Invalid page coverage");
        }
        let end = next
            .checked_add(count)
            .filter(|n| *n <= blocks.len())
            .ok_or_else(|| anyhow::anyhow!("Invalid block range"))?;
        if blocks[next..end]
            .iter()
            .any(|b| b["page"].as_u64() != Some(i as u64 + 1))
        {
            bail!("Block page coverage mismatch");
        }
        next = end;
    }
    if next != blocks.len() {
        bail!("Unindexed blocks");
    }
    let mut q = db.prepare("SELECT id,page,kind,source,translation FROM blocks ORDER BY id")?;
    let mut rows = q.query([])?;
    let mut i = 0;
    while let Some(row) = rows.next()? {
        let b = blocks
            .get(i)
            .ok_or_else(|| anyhow::anyhow!("Unexpected checkpoint block"))?;
        let (id, page, kind, source, translation): (i64, i64, String, String, String) = (
            row.get(0)?,
            row.get(1)?,
            row.get(2)?,
            row.get(3)?,
            row.get(4)?,
        );
        if b["id"].as_i64() != Some(id)
            || id != i as i64
            || b["page"].as_i64() != page.checked_add(1)
            || b["kind"].as_str() != Some(kind.as_str())
            || b["source_sha256"] != format!("{:x}", Sha256::digest(source.as_bytes()))
        {
            bail!("Block index mismatch at {id}");
        }
        if b["preserved"] == true && (kind != "code" || translation != source) {
            bail!("Protected code changed at block {id}");
        }
        if kind == "code" && b["preserved"] != true {
            bail!("Missing code preservation flag");
        }
        i += 1;
    }
    if i != blocks.len() {
        bail!("Missing checkpoint block");
    }
    Ok(())
}
#[cfg(test)]
mod index_tests {
    use super::*;
    #[test]
    fn rejects_changed_protected_code() {
        let t = tempfile::tempdir().unwrap();
        let mut db = rusqlite::Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE blocks(id INTEGER PRIMARY KEY,page INTEGER,kind TEXT,source TEXT,translation TEXT);INSERT INTO blocks VALUES(0,0,'code','```x```','```x```');").unwrap();
        let b = Block {
            page: 0,
            kind: "code",
            text: "```x```".into(),
            preserve: true,
            review: false,
        };
        let v = json!({"schema_version":1,"source_sha256":"fixture","page_count":1,"pages":[{"page":1,"block_start":0,"block_count":1,"method":"lopdf"}],"blocks":[b.metadata(0)]});
        std::fs::write(t.path().join("document.json"), v.to_string()).unwrap();
        let tx = db.transaction().unwrap();
        assert!(verify_index(t.path(), &tx, "fixture").is_ok());
        tx.execute("UPDATE blocks SET translation='changed'", [])
            .unwrap();
        assert!(verify_index(t.path(), &tx, "fixture").is_err());
    }
}
