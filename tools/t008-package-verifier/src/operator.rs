#![forbid(unsafe_code)]

// Reuse the exact archive parser and inventory of the accepted verifier.
// This companion never extracts or executes a package.
mod archive;
mod inventory;

use inventory::{digest, normalize_hash, Inventory, Kind, MAX_ARCHIVE, MAX_ENTRY};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::{Read, Write},
    path::{Component, Path},
    process::{Command, ExitCode},
};

type Result<T> = std::result::Result<T, &'static str>;
const CANDIDATE: &str = "904fe94cbcd6cdc07852601a943e3ad8c55b496e";
const TREE: &str = "b2157293aae2eee023c58316d17a7e4082747bd6";
const LOCK: &str = "982f589e909363f90e2fb65506f854254fbf95fb5c9c7fc5cd2b13b00556d8d3";
const VERIFIER: &str = "8ed787260774975d0de6f1e261f852d63546778f";
const MAX_RECORD: u64 = 4096;
const HEADER: &str = "ABT-OPERATOR-BUILD-1";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Package {
    WindowsZip,
    WindowsSetup,
    Headless,
    Desktop,
}

impl Package {
    fn parse(value: &str) -> Result<Self> {
        match value {
            "windows-portable" => Ok(Self::WindowsZip),
            "windows-installer" => Ok(Self::WindowsSetup),
            "linux-headless" => Ok(Self::Headless),
            "linux-desktop" => Ok(Self::Desktop),
            _ => Err("unsupported package kind"),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::WindowsZip => "windows-portable",
            Self::WindowsSetup => "windows-installer",
            Self::Headless => "linux-headless",
            Self::Desktop => "linux-desktop",
        }
    }

    fn filename(self) -> &'static str {
        match self {
            Self::WindowsZip => "AI-Book-Translator-0.9.5-win-x64-portable.zip",
            Self::WindowsSetup => "AI-Book-Translator-0.9.5-win-x64-setup.exe",
            Self::Headless => "AI-Book-Translator-0.9.5-linux-headless-x86_64.tar.gz",
            Self::Desktop => "AI-Book-Translator-0.9.5-linux-desktop-x86_64.tar.gz",
        }
    }

    fn windows(self) -> bool {
        matches!(self, Self::WindowsZip | Self::WindowsSetup)
    }

    fn build_files(self) -> (&'static str, Option<&'static str>) {
        if self.windows() {
            (
                "target/x86_64-pc-windows-msvc/release/ai-book-translator.exe",
                Some("target/x86_64-pc-windows-msvc/release/translator-desktop.exe"),
            )
        } else {
            (
                "target/release/ai-book-translator",
                if self == Self::Desktop {
                    Some("target/release/translator-desktop")
                } else {
                    None
                },
            )
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Record {
    kind: Package,
    size: u64,
    archive: String,
    cli: String,
    desktop: Option<String>,
}

impl Record {
    fn encode(&self) -> String {
        format!(
            "{HEADER}\ncandidate={CANDIDATE}\ntree={TREE}\nverifier={VERIFIER}\nkind={}\nsize={}\nsha256={}\ncli_sha256={}\ndesktop_sha256={}\n",
            self.kind.name(),
            self.size,
            self.archive,
            self.cli,
            self.desktop.as_deref().unwrap_or("-")
        )
    }

    fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.len() as u64 > MAX_RECORD {
            return Err("record size limit");
        }
        let text = std::str::from_utf8(bytes).map_err(|_| "invalid record encoding")?;
        let fields: Vec<_> = text.lines().collect();
        if fields.len() != 9
            || fields[0] != HEADER
            || fields[1] != format!("candidate={CANDIDATE}")
            || fields[2] != format!("tree={TREE}")
            || fields[3] != format!("verifier={VERIFIER}")
        {
            return Err("record identity or field count mismatch");
        }
        let kind = Package::parse(field(fields[4], "kind=")?)?;
        let size = field(fields[5], "size=")?
            .parse::<u64>()
            .map_err(|_| "invalid record size")?;
        if size == 0 || size > MAX_ARCHIVE {
            return Err("record package size limit");
        }
        let archive = normalize_hash(field(fields[6], "sha256=")?)?;
        let cli = normalize_hash(field(fields[7], "cli_sha256=")?)?;
        let value = field(fields[8], "desktop_sha256=")?;
        let desktop = if kind == Package::Headless && value == "-" {
            None
        } else if kind != Package::Headless {
            Some(normalize_hash(value)?)
        } else {
            return Err("unexpected desktop hash");
        };
        let record = Self {
            kind,
            size,
            archive,
            cli,
            desktop,
        };
        if record.encode().as_bytes() != bytes {
            return Err("noncanonical build record");
        }
        Ok(record)
    }
}

fn field<'a>(line: &'a str, prefix: &str) -> Result<&'a str> {
    line.strip_prefix(prefix).ok_or("missing record field")
}

fn metadata(path: &Path) -> Result<fs::Metadata> {
    let meta = fs::symlink_metadata(path).map_err(|_| "metadata unavailable")?;
    if meta.file_type().is_symlink() {
        return Err("symlink rejected");
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return Err("reparse point rejected");
        }
    }
    Ok(meta)
}

fn path_guard(path: &Path) -> Result<()> {
    for component in path.components() {
        if component == Component::ParentDir {
            return Err("parent traversal rejected");
        }
        #[cfg(windows)]
        if let Component::Normal(name) = component {
            let name = name.to_str().ok_or("invalid Windows path")?;
            if name.contains(':') || name.ends_with(['.', ' ']) {
                return Err("ambiguous Windows path");
            }
        }
    }
    for parent in path.ancestors().skip(1) {
        if !parent.as_os_str().is_empty() && !metadata(parent)?.is_dir() {
            return Err("unsafe parent directory");
        }
    }
    Ok(())
}

fn regular(path: &Path, limit: u64, trusted_build: bool) -> Result<fs::Metadata> {
    path_guard(path)?;
    let meta = metadata(path)?;
    if !meta.is_file() || meta.len() == 0 || meta.len() > limit {
        return Err("file type or size rejected");
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if !trusted_build && meta.nlink() != 1 {
            return Err("hardlinked input rejected");
        }
    }
    // Stable safe Rust does not expose Windows link count. The operator must
    // independently establish ordinary local copies before extraction/execution.
    #[cfg(not(unix))]
    let _ = trusted_build;
    Ok(meta)
}

fn common_metadata_matches(before: &fs::Metadata, after: &fs::Metadata) -> bool {
    before.len() == after.len() && before.modified().ok() == after.modified().ok()
}

#[cfg(unix)]
fn unchanged(before: &fs::Metadata, after: &fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    common_metadata_matches(before, after)
        && before.dev() == after.dev()
        && before.ino() == after.ino()
        && before.nlink() == after.nlink()
}

#[cfg(not(unix))]
fn unchanged(before: &fs::Metadata, after: &fs::Metadata) -> bool {
    common_metadata_matches(before, after)
}

fn scan(path: &Path, limit: u64, trusted_build: bool) -> Result<(u64, String)> {
    let before = regular(path, limit, trusted_build)?;
    let mut file = fs::File::open(path).map_err(|_| "open failed")?;
    if !unchanged(
        &before,
        &file.metadata().map_err(|_| "handle metadata failed")?,
    ) {
        return Err("file changed before read");
    }
    let mut sha = Sha256::new();
    let mut size = 0u64;
    let mut buffer = [0u8; 65536];
    let mut bounded = (&mut file).take(limit + 1);
    loop {
        let n = bounded.read(&mut buffer).map_err(|_| "read failed")?;
        if n == 0 {
            break;
        }
        size += n as u64;
        sha.update(&buffer[..n]);
    }
    if size != before.len()
        || !unchanged(
            &before,
            &file.metadata().map_err(|_| "handle metadata failed")?,
        )
        || !unchanged(&before, &regular(path, limit, trusted_build)?)
    {
        return Err("file changed during read");
    }
    Ok((size, format!("{:x}", sha.finalize())))
}

fn bytes(path: &Path, limit: u64) -> Result<Vec<u8>> {
    let before = regular(path, limit, false)?;
    let mut file = fs::File::open(path).map_err(|_| "open failed")?;
    if !unchanged(
        &before,
        &file.metadata().map_err(|_| "handle metadata failed")?,
    ) {
        return Err("file changed before read");
    }
    let mut data = Vec::new();
    (&mut file)
        .take(limit + 1)
        .read_to_end(&mut data)
        .map_err(|_| "read failed")?;
    if data.len() as u64 != before.len()
        || !unchanged(
            &before,
            &file.metadata().map_err(|_| "handle metadata failed")?,
        )
        || !unchanged(&before, &regular(path, limit, false)?)
    {
        return Err("file changed during read");
    }
    Ok(data)
}

fn git(root: &Path, args: &[&str]) -> Result<String> {
    // Only fixed read-only Git commands in a trusted operator checkout.
    let output = Command::new("git")
        .arg("--no-optional-locks")
        .args([
            "-c",
            "core.fsmonitor=false",
            "-c",
            "core.untrackedCache=false",
        ])
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|_| "git unavailable")?;
    if !output.status.success() || output.stdout.len() > 65536 {
        return Err("git preflight failed");
    }
    String::from_utf8(output.stdout)
        .map(|s| s.trim().to_owned())
        .map_err(|_| "invalid git output")
}

fn preflight(root: &Path) -> Result<()> {
    path_guard(root)?;
    if !metadata(root)?.is_dir()
        || !git(root, &["rev-parse", "--show-prefix"])?.is_empty()
        || git(root, &["rev-parse", "HEAD"])? != CANDIDATE
        || git(root, &["rev-parse", "HEAD^{tree}"])? != TREE
        || !git(
            root,
            &[
                "status",
                "--porcelain=v1",
                "--untracked-files=no",
                "--ignore-submodules=none",
            ],
        )?
        .is_empty()
        || scan(&root.join("Cargo.lock"), 146828, false)? != (146828, LOCK.to_owned())
    {
        return Err("frozen checkout preflight rejected");
    }
    Ok(())
}

fn capture(kind: Package, root: &Path, record_path: &Path) -> Result<Record> {
    if env::consts::ARCH != "x86_64"
        || (kind.windows() && env::consts::OS != "windows")
        || (!kind.windows() && env::consts::OS != "linux")
    {
        return Err("capture requires matching build platform");
    }
    preflight(root)?;
    let (cli_path, desktop_path) = kind.build_files();
    let (_, cli) = scan(&root.join(cli_path), MAX_ENTRY, true)?;
    let desktop = desktop_path
        .map(|path| scan(&root.join(path), MAX_ENTRY, true).map(|(_, sha)| sha))
        .transpose()?;
    let (size, archive) = scan(&root.join("dist").join(kind.filename()), MAX_ARCHIVE, false)?;
    if !kind.windows() {
        let sidecar = bytes(
            &root
                .join("dist")
                .join(format!("{}.sha256", kind.filename())),
            MAX_RECORD,
        )?;
        if sidecar != format!("{archive}  dist/{}\n", kind.filename()).as_bytes() {
            return Err("packager sidecar mismatch");
        }
    }
    preflight(root)?;
    let record = Record {
        kind,
        size,
        archive,
        cli,
        desktop,
    };
    path_guard(record_path)?;
    // Never overwrite an earlier observation. A partial failed write is not
    // a valid record; do not delete other files or retry automatically.
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(record_path)
        .map_err(|_| "new record creation failed")?;
    file.write_all(record.encode().as_bytes())
        .and_then(|()| file.sync_all())
        .map_err(|_| "record write failed")?;
    Ok(record)
}

fn package_identity(record: &Record, size: u64, hash: &str) -> Result<()> {
    if record.size != size || record.archive != hash {
        return Err("package size or SHA-256 mismatch");
    }
    Ok(())
}

fn static_check(record: &Record, data: &[u8]) -> Result<usize> {
    package_identity(record, data.len() as u64, &digest(data))?;
    if record.kind == Package::WindowsSetup {
        return if data.starts_with(b"MZ") {
            Ok(0)
        } else {
            Err("installer signature rejected")
        };
    }
    let kind = Kind::parse(record.kind.name())?;
    let mut hashes = vec![record.cli.as_str()];
    if let Some(desktop) = &record.desktop {
        hashes.push(desktop);
    }
    let mut inv = Inventory::expected(kind, &hashes)?;
    match kind {
        Kind::Windows => archive::zip(data, &mut inv)?,
        Kind::Headless | Kind::Desktop => archive::tgz(data, &mut inv)?,
        Kind::Installed => return Err("unsupported archive mode"),
    }
    inv.finish()
}

fn wrong_hash(hash: &str) -> String {
    let mut result = hash.to_owned();
    let replacement = if hash.starts_with('0') { "1" } else { "0" };
    result.replace_range(..1, replacement);
    result
}

fn inspect(record: &Record, path: &Path) -> Result<(usize, usize)> {
    if path.file_name().and_then(|name| name.to_str()) != Some(record.kind.filename()) {
        return Err("package filename mismatch");
    }
    let data = bytes(path, MAX_ARCHIVE)?;
    let count = static_check(record, &data)?;
    let mut bad = record.clone();
    bad.archive = wrong_hash(&record.archive);
    if static_check(&bad, &data).is_ok() {
        return Err("wrong package hash control accepted");
    }
    let mut controls = 1;
    if record.kind != Package::WindowsSetup {
        bad = record.clone();
        bad.cli = wrong_hash(&record.cli);
        if static_check(&bad, &data).is_ok() {
            return Err("wrong executable hash control accepted");
        }
        controls += 1;
    }
    Ok((count, controls))
}

fn observation(
    record: &Record,
    record_hash: &str,
    status: &str,
    count: usize,
    controls: usize,
) -> String {
    let desktop = record
        .desktop
        .as_ref()
        .map_or("null".to_owned(), |hash| format!("\"{hash}\""));
    format!(
        "{{\"schema\":1,\"scope\":\"OPERATOR_TOOL_OBSERVATION_ONLY\",\"status\":\"{status}\",\"candidate\":\"{CANDIDATE}\",\"verifier_core\":\"{VERIFIER}\",\"kind\":\"{}\",\"package_name\":\"{}\",\"record_sha256\":\"{record_hash}\",\"size\":{},\"package_sha256\":\"{}\",\"cli_sha256\":\"{}\",\"desktop_sha256\":{desktop},\"file_count\":{count},\"negative_controls\":{controls},\"os\":\"{}\",\"architecture\":\"{}\",\"operator_package_status\":\"NOT_RUN\",\"operator_uat_executed\":0,\"merge_authorized\":false,\"release_authorized\":false}}",
        record.kind.name(),
        record.kind.filename(),
        record.size,
        record.archive,
        record.cli,
        env::consts::OS,
        env::consts::ARCH
    )
}

fn run() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let command = args.first().and_then(|arg| arg.to_str());
    let report = match (command, args.len()) {
        (Some("preflight"), 2) => {
            preflight(Path::new(&args[1]))?;
            format!("{{\"schema\":1,\"status\":\"PREFLIGHT_ONLY\",\"candidate\":\"{CANDIDATE}\",\"operator_uat_executed\":0,\"merge_authorized\":false,\"release_authorized\":false}}")
        }
        (Some("capture"), 4) => {
            let kind = Package::parse(args[1].to_str().ok_or("invalid kind")?)?;
            let record = capture(kind, Path::new(&args[2]), Path::new(&args[3]))?;
            observation(&record, &digest(record.encode().as_bytes()), "BUILD_DIGESTS_CAPTURED_ONLY", 0, 0)
        }
        (Some("inspect"), 4) => {
            let trusted = normalize_hash(args[2].to_str().ok_or("invalid record hash")?)?;
            let raw = bytes(Path::new(&args[1]), MAX_RECORD)?;
            if digest(&raw) != trusted {
                return Err("trusted record SHA-256 mismatch");
            }
            let record = Record::parse(&raw)?;
            let (count, controls) = inspect(&record, Path::new(&args[3]))?;
            let status = if record.kind == Package::WindowsSetup {
                "INSTALLER_HASH_ONLY"
            } else {
                "STATIC_ARCHIVE_VERIFIED_ONLY"
            };
            observation(&record, &trusted, status, count, controls)
        }
        _ => return Err("usage: preflight ROOT | capture KIND ROOT NEW_RECORD | inspect RECORD TRUSTED_RECORD_SHA256 PACKAGE"),
    };
    writeln!(std::io::stdout().lock(), "{report}").map_err(|_| "report write failed")
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!("ABT operator package blocked: {reason}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(kind: Package) -> Record {
        Record {
            kind,
            size: 3,
            archive: digest(b"abc"),
            cli: digest(b"cli"),
            desktop: if kind == Package::Headless {
                None
            } else {
                Some(digest(b"gui"))
            },
        }
    }

    #[test]
    fn canonical_records_roundtrip() {
        for kind in [
            Package::Headless,
            Package::Desktop,
            Package::WindowsZip,
            Package::WindowsSetup,
        ] {
            let record = sample(kind);
            assert_eq!(Record::parse(record.encode().as_bytes()).unwrap(), record);
        }
    }

    #[test]
    fn malformed_records_fail_closed() {
        let valid = sample(Package::Headless).encode();
        for invalid in [
            valid.replace(CANDIDATE, "wrong"),
            valid.replace("size=3", "size=0"),
            valid.replace("size=3", "size=536870913"),
            valid.replace("size=3", "size=03"),
            valid.replace("kind=linux-headless", "kind=installed-payload"),
            valid.replace(
                "desktop_sha256=-",
                &format!("desktop_sha256={}", digest(b"x")),
            ),
            valid.replace('\n', "\r\n"),
            format!("{valid}extra=field\n"),
            valid.trim_end().to_owned(),
        ] {
            assert!(Record::parse(invalid.as_bytes()).is_err());
        }
        assert!(Record::parse(&vec![b'a'; MAX_RECORD as usize + 1]).is_err());
    }

    #[test]
    fn identity_and_installer_scope() {
        let mut record = sample(Package::WindowsSetup);
        let data = b"MZx";
        record.archive = digest(data);
        assert_eq!(static_check(&record, data).unwrap(), 0);
        assert!(static_check(&record, b"MZy").is_err());
        assert!(static_check(&record, b"MZxx").is_err());
        record.archive = digest(b"abc");
        assert!(static_check(&record, b"abc").is_err());
        assert_ne!(wrong_hash(&record.archive), record.archive);
    }

    #[test]
    fn no_automatic_acceptance() {
        let record = sample(Package::Desktop);
        let report = observation(
            &record,
            &digest(record.encode().as_bytes()),
            "STATIC_ARCHIVE_VERIFIED_ONLY",
            31,
            2,
        );
        assert!(report.contains("\"operator_package_status\":\"NOT_RUN\""));
        assert!(report.contains("\"operator_uat_executed\":0"));
        assert!(report.contains("\"merge_authorized\":false"));
        assert!(report.contains("\"release_authorized\":false"));
        assert!(!report.contains("\"PASS\""));
    }
}
