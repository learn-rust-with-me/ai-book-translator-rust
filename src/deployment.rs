//! Local diagnostics and opt-in host-memory admission. No network or secret lookup.
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use std::{path::Path, time::Duration};
use sysinfo::System;

#[derive(Debug, Clone, Copy)]
pub struct HostSample {
    pub cpu_percent: Option<f32>,
    pub total_bytes: u64,
    pub available_bytes: u64,
}
/// Sample twice: CPU utilization is a time delta, not an instantaneous reading.
pub fn host_sample() -> HostSample {
    let mut sys = System::new();
    sys.refresh_cpu_usage();
    std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL.max(Duration::from_millis(250)));
    sys.refresh_cpu_usage();
    sys.refresh_memory();
    let cpu = sys.global_cpu_usage();
    HostSample {
        cpu_percent: (sysinfo::IS_SUPPORTED_SYSTEM && !sys.cpus().is_empty() && cpu.is_finite())
            .then(|| cpu.clamp(0.0, 100.0)),
        total_bytes: sys.total_memory(),
        available_bytes: sys.available_memory(),
    }
}
pub fn min_available_mib() -> Result<u64> {
    let Some(raw) = std::env::var_os("BOOK_MIN_AVAILABLE_MIB") else {
        return Ok(0);
    };
    let n: u64 = raw
        .to_str()
        .context("BOOK_MIN_AVAILABLE_MIB must be a number")?
        .parse()
        .context("BOOK_MIN_AVAILABLE_MIB must be an integer in MiB")?;
    if n > 1_048_576 {
        bail!("BOOK_MIN_AVAILABLE_MIB exceeds supported range");
    }
    Ok(n)
}
/// Host-wide advisory guard, not a hard process limit or cgroup measurement.
pub fn memory_ready() -> Result<bool> {
    let floor = min_available_mib()?;
    if floor == 0 {
        return Ok(true);
    }
    let mut sys = System::new();
    sys.refresh_memory();
    if sys.total_memory() == 0 {
        bail!("Cannot measure host memory with admission enabled");
    }
    Ok(sys.available_memory() >= floor * 1024 * 1024)
}
pub fn require_memory() -> Result<()> {
    if !memory_ready()? {
        bail!("Host memory below configured BOOK_MIN_AVAILABLE_MIB; free memory and resume");
    }
    Ok(())
}
pub fn doctor(work: &Path) -> Value {
    let s = host_sample();
    let pdfium = match crate::extract::bind_pdfium() {
        Ok(_) => json!({"status":"library_loaded","note":"ABI/render smoke test still required"}),
        Err(e) => json!({"status":"unavailable","detail":e.to_string()}),
    };
    let ocr = match crate::ocr::OcrConfig::from_env() {
        Ok(Some(cfg)) => match cfg.probe() {
            Ok(langs) => json!({"status":"languages_available","languages":langs}),
            Err(e) => json!({"status":"unavailable","detail":e.to_string()}),
        },
        Ok(None) => {
            json!({"status":"not_configured","note":"Set BOOK_OCR_EXECUTABLE to a trusted absolute path"})
        }
        Err(e) => json!({"status":"invalid_configuration","detail":e.to_string()}),
    };
    let root = work
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    // Do not create a library, modify a checkpoint, contact a provider or print secret values.
    json!({"version":env!("CARGO_PKG_VERSION"),"os":std::env::consts::OS,"arch":std::env::consts::ARCH,
        "host":{"cpu_percent":s.cpu_percent,"total_bytes":s.total_bytes,"available_bytes":s.available_bytes},
        "memory_admission_mib":min_available_mib().ok(),"memory_admission_ready":memory_ready().ok(),
        "pdfium":pdfium,"ocr":ocr,"library_exists":root.is_dir(),"checkpoint_exists":work.join("config.json").is_file(),
        "network_checked":false,"secrets_checked":false})
}

/// Synthetic disk-backed SQLite workload, NOT a PDF/OCR/provider benchmark.
pub fn benchmark_checkpoint(pages: u32, blocks_per_page: u32) -> Result<Value> {
    use rusqlite::{params, Connection, TransactionBehavior};
    use std::time::Instant;
    let chunks = pages
        .checked_mul(blocks_per_page)
        .context("Benchmark size overflow")?;
    if pages == 0 || blocks_per_page == 0 || pages > 5000 || chunks > 10000 {
        bail!("Benchmark supports 1..5000 synthetic pages and at most 10000 blocks")
    }
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("bench.sqlite");
    let mut db = Connection::open(&path)?;
    db.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL; CREATE TABLE blocks(id INTEGER PRIMARY KEY,page INTEGER,kind TEXT,source TEXT,translation TEXT);")?;
    let start = Instant::now();
    let tx = db.transaction()?;
    {
        let mut insert = tx.prepare("INSERT INTO blocks VALUES(?1,?2,'text',?3,NULL)")?;
        let text = "Synthetic technical paragraph. ".repeat(30);
        for id in 0..chunks {
            insert.execute(params![id, id / blocks_per_page, &text])?;
        }
    }
    tx.commit()?;
    let insert_ms = start.elapsed().as_secs_f64() * 1000.0;
    let start = Instant::now();
    let target = "Ban dich thu nghiem. ".repeat(30);
    for id in 0..chunks {
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "UPDATE blocks SET translation=?1 WHERE id=?2 AND translation IS NULL",
            params![&target, id],
        )?;
        tx.commit()?;
    }
    let save_ms = start.elapsed().as_secs_f64() * 1000.0;
    let start = Instant::now();
    let mut done = 0i64;
    for _ in 0..50 {
        done = db.query_row("SELECT count(translation) FROM blocks", [], |r| r.get(0))?;
    }
    let reads_ms = start.elapsed().as_secs_f64() * 1000.0;
    let integrity: String = db.query_row("PRAGMA quick_check(1)", [], |r| r.get(0))?;
    if done != i64::from(chunks) || integrity != "ok" {
        bail!("Synthetic benchmark integrity failure")
    }
    db.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;
    drop(db);
    Ok(
        json!({"kind":"synthetic_sqlite_not_pdf_or_ai","pages":pages,"blocks":chunks,"insert_ms":insert_ms,"per_chunk_commit_total_ms":save_ms,"mean_commit_ms":save_ms/f64::from(chunks),"progress_reads":50,"progress_reads_total_ms":reads_ms,"database_bytes":std::fs::metadata(path)?.len(),"integrity":integrity}),
    )
}
