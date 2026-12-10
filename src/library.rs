use ai_book_translator::Book;
use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
#[derive(Clone)]
pub struct Library {
    pub root: PathBuf,
}
impl Library {
    pub fn new(work: PathBuf) -> Result<Self> {
        let root = work
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."))
            .to_path_buf();
        std::fs::create_dir_all(&root)?;
        Ok(Self {
            root: root.canonicalize()?,
        })
    }
    pub fn resolve(&self, key: &str) -> Result<PathBuf> {
        security_core::direct_book(&self.root, key)
    }
    pub fn list(&self) -> Result<Value> {
        let mut rows = Vec::new();
        for e in std::fs::read_dir(&self.root)? {
            let e = e?;
            if !e.file_type()?.is_dir() {
                continue;
            }
            let key = e.file_name().to_string_lossy().into_owned();
            if let Ok(p) = self.resolve(&key) {
                match Book::open(&p).and_then(|b| b.progress()) {
                    Ok(v) => rows.push(json!({"book_key":key,"progress":v})),
                    Err(_) => rows.push(json!({"book_key":key,"error":"Invalid checkpoint"})),
                }
            }
        }
        rows.sort_by_key(|v| v["book_key"].as_str().unwrap_or("").to_owned());
        Ok(json!({"books":rows}))
    }
    pub fn call(&self, name: &str, args: &Value) -> Result<Value> {
        if name == "list_books" {
            return self.list();
        }
        let key = args["book_key"]
            .as_str()
            .context("book_key required; call list_books first")?;
        let p = self.resolve(key)?;
        let mut v = if name == "build_pdf" {
            ai_book_translator::workers::build(&p)?
        } else {
            Book::open(&p)?.call(name, args)?
        };
        if let Some(o) = v.as_object_mut() {
            o.insert("book_key".into(), json!(key));
        }
        Ok(v)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_traversal() {
        let l = Library {
            root: std::env::temp_dir(),
        };
        for k in ["..", ".", "a/b", "a\\b", "C:x", ""] {
            assert!(l.resolve(k).is_err());
        }
    }
}
