#![forbid(unsafe_code)]

mod archive;
mod inventory;

use inventory::{digest, normalize_hash, Inventory, Kind, MAX_ARCHIVE};
use std::{
    env, fs,
    io::{Read, Write},
    path::Path,
    process::ExitCode,
};

type Result<T> = std::result::Result<T, &'static str>;
const CANDIDATE: &str = "904fe94cbcd6cdc07852601a943e3ad8c55b496e";

fn safe_metadata(path: &Path) -> Result<fs::Metadata> {
    let meta = fs::symlink_metadata(path).map_err(|_| "input metadata unavailable")?;
    if meta.file_type().is_symlink() {
        return Err("link rejected");
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return Err("reparse point rejected");
        }
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if meta.is_file() && meta.nlink() != 1 {
            return Err("hardlinked input rejected");
        }
    }
    Ok(meta)
}

fn read_archive(path: &Path, expected: &str) -> Result<Vec<u8>> {
    let expected = normalize_hash(expected)?;
    let meta = safe_metadata(path)?;
    if !meta.is_file() || meta.len() == 0 || meta.len() > MAX_ARCHIVE {
        return Err("archive size or type rejected");
    }
    let file = fs::File::open(path).map_err(|_| "archive open failed")?;
    let mut bytes = Vec::new();
    file.take(MAX_ARCHIVE + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "archive read failed")?;
    if bytes.len() as u64 != meta.len() || digest(&bytes) != expected {
        return Err("archive SHA-256 or size mismatch");
    }
    Ok(bytes)
}

fn walk(root: &Path, prefix: &str, inv: &mut Inventory) -> Result<()> {
    for item in fs::read_dir(root).map_err(|_| "directory read failed")? {
        let item = item.map_err(|_| "directory entry failed")?;
        let filename = item.file_name();
        let filename = filename.to_str().ok_or("non-UTF8 name")?;
        let name = if prefix.is_empty() {
            filename.to_owned()
        } else {
            format!("{prefix}/{filename}")
        };
        let path = item.path();
        let meta = safe_metadata(&path)?;
        if meta.is_dir() {
            let entry = inv.begin(&name, true, 0, false)?;
            let mut empty: &[u8] = &[];
            inv.consume(&entry, &mut empty, Some(0))?;
            walk(&path, &name, inv)?;
        } else if meta.is_file() {
            let entry = inv.begin(&name, false, meta.len(), false)?;
            let mut file = fs::File::open(path).map_err(|_| "payload open failed")?;
            inv.consume(&entry, &mut file, None)?;
            if file.read(&mut [0]).map_err(|_| "payload read failed")? != 0 {
                return Err("payload grew during read");
            }
        } else {
            return Err("special filesystem entry rejected");
        }
    }
    Ok(())
}

fn output(status: &str, kind: &str, archive_hash: Option<&str>, count: usize) -> Result<()> {
    let hash = archive_hash.map_or("null".to_owned(), |s| format!("\"{s}\""));
    writeln!(
        std::io::stdout().lock(),
        "{{\"schema\":1,\"status\":\"{status}\",\"kind\":\"{kind}\",\"candidate\":\"{CANDIDATE}\",\"archive_sha256\":{hash},\"file_count\":{count},\"operator_uat_executed\":0,\"merge_authorized\":false,\"release_authorized\":false}}"
    )
    .map_err(|_| "report write failed")
}

fn arg_text(arg: &std::ffi::OsStr) -> Result<&str> {
    arg.to_str().ok_or("invalid argument")
}

fn run() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.len() < 3 || args.len() > 6 {
        return Err("usage: see tools/t008-package-verifier/README.md");
    }
    let command = arg_text(&args[0])?;
    let path = Path::new(&args[1]);
    if command == "installer-hash" {
        if args.len() != 3 {
            return Err("installer-hash requires file and SHA-256");
        }
        let bytes = read_archive(path, arg_text(&args[2])?)?;
        if !bytes.starts_with(b"MZ") {
            return Err("installer executable signature rejected");
        }
        return output("INSTALLER_HASH_ONLY", command, Some(&digest(&bytes)), 0);
    }
    let kind = Kind::parse(command)?;
    if kind == Kind::Installed {
        if args.len() != 6 || !safe_metadata(path)?.is_dir() {
            return Err("installed-payload requires directory and four hashes");
        }
        let hashes = args[2..]
            .iter()
            .map(|s| arg_text(s))
            .collect::<Result<Vec<_>>>()?;
        let mut inv = Inventory::expected(kind, &hashes)?;
        walk(path, "", &mut inv)?;
        return output(
            "STATIC_INSTALLED_PAYLOAD_ONLY",
            command,
            None,
            inv.finish()?,
        );
    }
    let hashes = args[3..]
        .iter()
        .map(|s| arg_text(s))
        .collect::<Result<Vec<_>>>()?;
    let mut inv = Inventory::expected(kind, &hashes)?;
    let bytes = read_archive(path, arg_text(&args[2])?)?;
    match kind {
        Kind::Windows => archive::zip(&bytes, &mut inv)?,
        Kind::Headless | Kind::Desktop => archive::tgz(&bytes, &mut inv)?,
        Kind::Installed => return Err("invalid archive kind"),
    }
    output(
        "STATIC_ARCHIVE_VERIFIED_ONLY",
        command,
        Some(&digest(&bytes)),
        inv.finish()?,
    )
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!("ABT package verification rejected: {reason}");
            ExitCode::FAILURE
        }
    }
}
