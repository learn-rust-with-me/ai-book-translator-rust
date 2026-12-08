//! Offline, per-book checkpoint snapshots. Never restore over an existing checkpoint.
//! Filesystem and SQLite are not a common atomic transaction: stop all writers first.
use anyhow::{bail, Context, Result};
use rusqlite::{Connection, OpenFlags};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    time::Duration,
};

const MIB: u64 = 1024 * 1024;
const MAX_FILE: u64 = 1024 * MIB;
const MAX_TOTAL: u64 = 4096 * MIB;
const MANIFEST: &str = "backup-manifest.json";
const REQUIRED: [&str; 4] = ["source.pdf", "font.ttf", "state.sqlite", "config.json"];
const OPTIONAL: [&str; 3] = ["document.json", "cover-v1.png", "book_vi.pdf"];
fn archive(name: &str) -> bool {
    name.strip_prefix("book_vi-archive-")
        .and_then(|s| s.strip_suffix(".pdf"))
        .is_some_and(|s| uuid::Uuid::parse_str(s).is_ok())
}
fn allowed(name: &str) -> bool {
    REQUIRED.contains(&name) || OPTIONAL.contains(&name) || archive(name)
}
fn digest(path: &Path) -> Result<(u64, String)> {
    let mut f = File::open(path)?;
    if !f.metadata()?.is_file() || f.metadata()?.len() > MAX_FILE {
        bail!("Snapshot file exceeds 1 GiB or is not regular")
    }
    let mut h = Sha256::new();
    let mut n = 0u64;
    let mut buf = [0u8; 64 * 1024];
    loop {
        let k = f.read(&mut buf)?;
        if k == 0 {
            break;
        }
        n += k as u64;
        if n > MAX_FILE {
            bail!("Snapshot file exceeds 1 GiB")
        }
        h.update(&buf[..k]);
    }
    Ok((n, format!("{:x}", h.finalize())))
}
fn destination(path: &Path, source: &Path) -> Result<(PathBuf, PathBuf)> {
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .context("Invalid destination name")?;
    if !security_core::safe_book_key(name) {
        bail!("Unsafe destination name")
    }
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
        .canonicalize()
        .context("Destination parent must exist")?;
    let dest = parent.join(name);
    if dest.starts_with(source) || fs::symlink_metadata(&dest).is_ok() {
        bail!("Destination already exists or is inside source")
    }
    Ok((parent, dest))
}
fn copy_checked(src: &Path, dst: &Path) -> Result<(u64, String)> {
    let (n, h) = digest(src)?;
    let mut input = File::open(src)?.take(MAX_FILE + 1);
    let mut out = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(dst)?;
    if std::io::copy(&mut input, &mut out)? != n {
        bail!("Source changed during snapshot")
    };
    out.flush()?;
    out.sync_all()?;
    drop(out);
    let actual = digest(dst)?;
    if actual != (n, h.clone()) {
        bail!("Snapshot checksum mismatch")
    };
    Ok((n, h))
}
fn db_check(path: &Path) -> Result<()> {
    let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    db.busy_timeout(Duration::from_secs(2))?;
    db.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA query_only=ON;")?;
    let ok: String = db.query_row("PRAGMA quick_check(1)", [], |r| r.get(0))?;
    if ok != "ok" {
        bail!("SQLite quick_check failed")
    }
    let n:i64=db.query_row("SELECT count(*) FROM blocks WHERE id IS NOT NULL AND page IS NOT NULL AND kind IS NOT NULL AND source IS NOT NULL",[],|r|r.get(0))?;
    let total: i64 = db.query_row("SELECT count(*) FROM blocks", [], |r| r.get(0))?;
    if n != total || total == 0 {
        bail!("Invalid blocks table")
    };
    let _: i64 = db.query_row("SELECT count(translation) FROM blocks", [], |r| r.get(0))?;
    Ok(())
}
fn validate_book(dir: &Path) -> Result<String> {
    let cfg = security_core::checked_file(dir, "config.json", false)?;
    let v: Value = serde_json::from_slice(&security_core::bounded_read(
        &cfg,
        security_core::MAX_CONFIG,
    )?)?;
    let id = v["book_id"].as_str().context("Missing book ID")?;
    let src = security_core::checked_file(dir, "source.pdf", false)?;
    security_core::check_pdf(&src)?;
    if digest(&src)?.1 != id {
        bail!("Source PDF hash does not match checkpoint")
    }
    if v["extraction"]["strategy"] == "structured_pdf_v1" {
        security_core::checked_file(dir, "document.json", false)?;
    }
    let font = security_core::checked_file(dir, "font.ttf", false)?;
    if fs::metadata(font)?.len() > security_core::MAX_FONT {
        bail!("Font too large")
    }
    let db = security_core::checked_file(dir, "state.sqlite", false)?;
    if fs::metadata(&db)?.len() > MAX_FILE {
        bail!("Database exceeds snapshot limit")
    }
    db_check(&db)?;
    Ok(id.to_owned())
}
fn publish(stage: tempfile::TempDir, dest: &Path) -> Result<()> {
    // The destination is an explicitly selected new local path. Check again just before publish.
    if fs::symlink_metadata(dest).is_ok() {
        bail!("Destination appeared; refusing overwrite")
    }
    fs::rename(stage.path(), dest).context("Cannot publish snapshot")?;
    Ok(())
}
fn total_add(total: &mut u64, n: u64) -> Result<()> {
    *total = total.checked_add(n).context("Snapshot size overflow")?;
    if *total > MAX_TOTAL {
        bail!("Snapshot exceeds 4 GiB")
    };
    Ok(())
}
fn sidecars(dir: &Path) -> Result<()> {
    for n in [
        "state.sqlite-wal",
        "state.sqlite-shm",
        "state.sqlite-journal",
    ] {
        security_core::checked_file(dir, n, true)?;
    }
    Ok(())
}

pub fn create(work: &Path, dest: &Path, confirmed: bool) -> Result<Value> {
    if !confirmed {
        bail!("Stop GUI, MCP and all workers; pass --confirm-offline")
    }
    let source = work.canonicalize()?;
    sidecars(&source)?;
    let id = validate_book(&source)?;
    let (parent, dest) = destination(dest, &source)?;
    let stage = tempfile::Builder::new()
        .prefix(".book-backup-")
        .tempdir_in(&parent)?;
    let mut names = BTreeSet::new();
    for n in REQUIRED {
        names.insert(n.to_owned());
    }
    for n in OPTIONAL {
        if security_core::checked_file(&source, n, true)?.is_file() {
            names.insert(n.to_owned());
        }
    }
    for entry in fs::read_dir(&source)? {
        let e = entry?;
        if let Some(n) = e.file_name().to_str() {
            if archive(n) {
                names.insert(n.to_owned());
            }
        }
    }
    if names.len() > 256 {
        bail!("Too many snapshot files; archive old exports separately")
    }
    let mut total = 0;
    let mut files = Vec::new();
    for name in names {
        let from = security_core::checked_file(&source, &name, false)?;
        let to = stage.path().join(&name);
        let (n, h) = if name == "state.sqlite" {
            // VACUUM INTO captures committed WAL content; do not copy a live SQLite file blindly.
            let db = Connection::open_with_flags(&from, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
            db.busy_timeout(Duration::from_secs(2))?;
            if fs::metadata(&from)?.len() > MAX_FILE {
                bail!("Database exceeds snapshot limit")
            }
            db.execute_batch("PRAGMA trusted_schema=OFF;")?;
            db.execute(
                "VACUUM INTO ?1",
                [to.to_str().context("Snapshot requires a Unicode path")?],
            )?;
            db_check(&to)?;
            fs::OpenOptions::new().write(true).open(&to)?.sync_all()?;
            digest(&to)?
        } else {
            copy_checked(&from, &to)?
        };
        total_add(&mut total, n)?;
        files.push(json!({"name":name,"bytes":n,"sha256":h}));
    }
    if validate_book(stage.path())? != id {
        bail!("Snapshot identity changed")
    }
    let manifest = json!({"format":1,"book_id":id,"files":files,"total_bytes":total});
    let mut mf = File::create(stage.path().join(MANIFEST))?;
    mf.write_all(&serde_json::to_vec_pretty(&manifest)?)?;
    mf.sync_all()?;
    drop(mf);
    publish(stage, &dest)?;
    Ok(
        json!({"created":true,"book_id":id,"files":manifest["files"].as_array().map(Vec::len),"bytes":total}),
    )
}

pub fn restore(snapshot: &Path, dest: &Path, confirmed: bool) -> Result<Value> {
    if !confirmed {
        bail!("Stop GUI, MCP and all workers; pass --confirm-offline")
    }
    let source = snapshot.canonicalize()?;
    let manifest: Value = serde_json::from_slice(&security_core::bounded_read(
        &security_core::checked_file(&source, MANIFEST, false)?,
        MIB,
    )?)?;
    if manifest["format"] != 1 {
        bail!("Unsupported backup format")
    };
    let id = manifest["book_id"]
        .as_str()
        .context("Missing backup identity")?;
    let files = manifest["files"].as_array().context("Invalid manifest")?;
    if files.len() > 256 {
        bail!("Too many files")
    }
    let (parent, dest) = destination(dest, &source)?;
    let stage = tempfile::Builder::new()
        .prefix(".book-restore-")
        .tempdir_in(&parent)?;
    let mut total = 0;
    let mut seen = BTreeSet::new();
    for f in files {
        let name = f["name"].as_str().context("Missing filename")?;
        if !allowed(name) || !seen.insert(name) {
            bail!("Unexpected or duplicate snapshot filename")
        }
        let n = f["bytes"].as_u64().context("Missing size")?;
        if n > MAX_FILE {
            bail!("Snapshot file too large")
        };
        total_add(&mut total, n)?;
        let from = security_core::checked_file(&source, name, false)?;
        let actual = copy_checked(&from, &stage.path().join(name))?;
        if actual.0 != n || Some(actual.1.as_str()) != f["sha256"].as_str() {
            bail!("Snapshot checksum mismatch for {name}")
        }
    }
    if !REQUIRED.iter().all(|n| seen.contains(n)) || manifest["total_bytes"].as_u64() != Some(total)
    {
        bail!("Incomplete snapshot manifest")
    }
    if validate_book(stage.path())? != id {
        bail!("Restored checkpoint identity mismatch")
    }
    // No job queue, secret store, configuration or external executable is restored.
    publish(stage, &dest)?;
    Ok(json!({"restored":true,"book_id":id,"bytes":total,"scheduler_restored":false}))
}
