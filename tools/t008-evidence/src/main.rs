mod sha256;
mod host;
use std::{env, fs, io::{self, Write}, path::Path, process::{Command, ExitCode}};

const HEAD: &str = "904fe94cbcd6cdc07852601a943e3ad8c55b496e";
const TREE: &str = "b2157293aae2eee023c58316d17a7e4082747bd6";
const LOCK_SHA256: &str = "982f589e909363f90e2fb65506f854254fbf95fb5c9c7fc5cd2b13b00556d8d3";
const LOCK_BLOB: &str = "ae7aed1c2622d1ddb15f511473d44c7f08fab0aa";

fn git(root: &Path, args: &[&str]) -> Result<String, &'static str> {
    let output = Command::new("git")
        .arg("--no-optional-locks")
        .args(["-c", "core.fsmonitor=false", "-c", "core.untrackedCache=false"])
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|_| "git unavailable")?;
    if !output.status.success() {
        return Err("git check failed");
    }
    String::from_utf8(output.stdout)
        .map(|s| s.trim().to_owned())
        .map_err(|_| "invalid git output")
}

fn validate(head: &str, tree: &str, status: &str, lock: &str, prefix: &str) -> Result<(), &'static str> {
    if !prefix.is_empty() {
        return Err("candidate root required");
    }
    if head != HEAD {
        return Err("candidate SHA mismatch");
    }
    if tree != TREE {
        return Err("candidate tree mismatch");
    }
    if !status.is_empty() {
        return Err("tracked checkout not clean");
    }
    if lock != LOCK_BLOB {
        return Err("Cargo.lock blob mismatch");
    }
    Ok(())
}

fn preflight(root: &Path) -> Result<(), &'static str> {
    let metadata = fs::symlink_metadata(root.join("Cargo.lock")).map_err(|_| "missing lockfile")?;
    if !metadata.is_file() || metadata.file_type().is_symlink() || metadata.len() != 146828 {
        return Err("invalid lockfile");
    }
    let bytes = fs::read(root.join("Cargo.lock")).map_err(|_| "lock read failed")?;
    if bytes.len() != 146828 || sha256::hex(&bytes) != LOCK_SHA256 {
        return Err("Cargo.lock SHA-256 mismatch");
    }
    validate(
        &git(root, &["rev-parse", "HEAD"])?,
        &git(root, &["rev-parse", "HEAD^{tree}"])?,
        &git(root, &["status", "--porcelain=v1", "--untracked-files=no", "--ignore-submodules=none"])?,
        &git(root, &["hash-object", "--no-filters", "--", "Cargo.lock"])?,
        &git(root, &["rev-parse", "--show-prefix"])?,
    )
}

fn report(os: &str, arch: &str) -> Result<String, &'static str> {
    if !matches!(os, "windows" | "linux") || !matches!(arch, "x86_64" | "aarch64" | "x86" | "arm") {
        return Err("unsupported platform");
    }
    let mut cells = Vec::new();
    for platform in ["windows", "linux-desktop"] {
        for id in 1..=7 {
            cells.push(format!(
                r#"{{"platform":"{platform}","test_id":"UAT-{id:02}","status":"NOT_RUN"}}"#
            ));
        }
    }
    Ok(format!(
        r#"{{"schema":1,"task":"T008A.1b","status":"PREFLIGHT_VERIFIED_ONLY","candidate_sha":"{HEAD}","candidate_tree":"{TREE}","lock_git_blob":"{LOCK_BLOB}","lock_sha256":"{LOCK_SHA256}","os":"{os}","arch":"{arch}","desktop_verified":false,"physical_gpu_verified":false,"operator_matrix":[{}],"merge_authorized":false,"release_authorized":false}}"#,
        cells.join(",")
    ))
}

fn run() -> Result<(), &'static str> {
    let mut args = env::args_os().skip(1);
    let root = args.next().ok_or("usage: abt-t008-evidence CANDIDATE_ROOT")?;
    if args.next().is_some() {
        return Err("exactly one candidate root required");
    }
    preflight(Path::new(&root))?;
    let mut evidence = report(env::consts::OS, env::consts::ARCH)?;
    evidence.pop();
    evidence.push_str(",\"host_observation\":");
    evidence.push_str(&host::collect());
    evidence.push('}');
    preflight(Path::new(&root))?;
    writeln!(io::stdout().lock(), "{evidence}").map_err(|_| "write failed")
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("T008 preflight blocked: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_identity() {
        assert!(validate(HEAD, TREE, "", LOCK_BLOB, "").is_ok());
    }

    #[test]
    fn rejects_wrong_head() {
        assert!(validate("wrong", TREE, "", LOCK_BLOB, "").is_err());
    }

    #[test]
    fn rejects_wrong_tree() {
        assert!(validate(HEAD, "wrong", "", LOCK_BLOB, "").is_err());
    }

    #[test]
    fn rejects_dirty_checkout() {
        assert!(validate(HEAD, TREE, " M Cargo.lock", LOCK_BLOB, "").is_err());
    }

    #[test]
    fn rejects_wrong_lock_and_subdirectory() {
        assert!(validate(HEAD, TREE, "", "wrong", "").is_err());
        assert!(validate(HEAD, TREE, "", LOCK_BLOB, "subdir/").is_err());
    }

    #[test]
    fn no_automatic_operator_acceptance() {
        for os in ["windows", "linux"] {
            let json = report(os, "x86_64").unwrap();
            assert_eq!(json.matches("\"status\":\"NOT_RUN\"").count(), 14);
            assert!(!json.contains("\"PASS\""));
            assert!(json.contains("\"merge_authorized\":false"));
            assert!(json.contains("\"release_authorized\":false"));
        }
    }

    #[test]
    fn rejects_untrusted_platform_values() {
        assert!(report("linux\nprivate", "x86_64").is_err());
        assert!(report("linux", "\"private\"").is_err());
    }
}
