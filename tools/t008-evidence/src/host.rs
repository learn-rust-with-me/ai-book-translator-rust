use std::{process::{Command, Stdio}, time::{Duration, Instant}, thread, io::Read};

// Only fixed commands, no shell interpolation. Bound stdout and elapsed time.
fn probe(program: &str, args: &[&str]) -> Option<String> {
    let mut child = Command::new(program).args(args).stdin(Stdio::null())
        .stderr(Stdio::null()).stdout(Stdio::piped()).spawn().ok()?;
    let pipe = child.stdout.take()?;
    let reader = thread::spawn(move || {
        let mut bytes = Vec::new();
        pipe.take(8193).read_to_end(&mut bytes).ok()?;
        if bytes.len() > 8192 { return None; }
        String::from_utf8(bytes).ok()
    });
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() || !reader.is_finished() { return None; }
                return reader.join().ok().flatten();
            }
            Ok(None) if start.elapsed() < Duration::from_secs(5) => thread::sleep(Duration::from_millis(20)),
            _ => { let _ = child.kill(); let _ = child.wait(); return None; }
        }
    }
}

// Strict version alphabet: do not export paths, hostnames or arbitrary command output.
fn version(raw: &str) -> Option<String> {
    let value = raw.trim();
    if value.len() > 80 || value.is_empty() || !value.as_bytes()[0].is_ascii_digit()
        || !value.bytes().all(|b| b.is_ascii_alphanumeric() || b".-+_".contains(&b)) {
        return None;
    }
    Some(value.to_owned())
}
fn tool_version(raw: &str, name: &str) -> Option<String> {
    let mut words = raw.split_whitespace();
    if words.next()? != name { return None; }
    version(words.next()?)
}
fn json(value: Option<String>) -> String {
    match value { Some(v) => format!("\"{v}\""), None => "null".to_owned() }
}
pub fn collect() -> String {
    let rust = probe("rustc", &["--version"]).and_then(|s| tool_version(&s,"rustc"));
    let cargo = probe("cargo", &["--version"]).and_then(|s| tool_version(&s,"cargo"));
    #[cfg(target_os="linux")]
    let os_build = probe("uname", &["-r"]).and_then(|s| version(&s));
    #[cfg(target_os="windows")]
    let os_build = probe("powershell.exe", &["-NoProfile","-NonInteractive","-Command","[Environment]::OSVersion.Version.ToString()"]).and_then(|s| version(&s));
    #[cfg(not(any(target_os="linux",target_os="windows")))]
    let os_build: Option<String> = None;
    // GPU model/driver require operator-reviewed evidence. Never dump device IDs,
    // serials, raw WMI or PCI output automatically.
    format!(r#"{{"os_build":{},"rustc_version":{},"cargo_version":{},"gpu_model":null,"gpu_driver":null,"gpu_evidence_status":"OPERATOR_REQUIRED","physical_gpu_verified":false}}"#,json(os_build),json(rust),json(cargo))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn version_acceptance() {
        assert_eq!(version("10.0.26100\r\n").as_deref(),Some("10.0.26100"));
        assert_eq!(tool_version("rustc 1.90.0 (abc 2025-01-01)","rustc").as_deref(),Some("1.90.0"));
    }
    #[test] fn rejects_private_and_invalid_output() {
        for s in ["", "C:\\Users\\someone", "1.2\nsecret", "1.2\"","1.2/secret","hostname"] { assert!(version(s).is_none()); }
        assert!(tool_version("other 1.2","rustc").is_none());
    }
    #[test] fn null_is_explicit() { assert_eq!(json(None),"null"); }
}
