//! Shared input and credential boundaries. No unsafe code or plaintext secret store.
#![forbid(unsafe_code)]
use anyhow::{bail, Context, Result};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::Command,
};
use zeroize::Zeroizing;

pub const MAX_PDF: u64 = 256 * 1024 * 1024;
pub const MAX_FONT: u64 = 32 * 1024 * 1024;
pub const MAX_CONFIG: u64 = 1024 * 1024;
pub const MAX_GLOSSARY: u64 = 256 * 1024;
pub const MAX_PAGES: usize = 5000;
pub const MAX_TEXT: usize = 64 * 1024 * 1024;
pub const MAX_REQUEST: usize = 512 * 1024;
pub const MAX_RESPONSE: usize = 4 * 1024 * 1024;
pub const SECRET_NAMES: [&str; 6] = [
    "OPENAI_API_KEY",
    "GEMINI_API_KEY",
    "ANTHROPIC_API_KEY",
    "BOOK_OAUTH_CLIENT_SECRET",
    "NGROK_AUTHTOKEN",
    "TUNNEL_TOKEN",
];

pub fn allowed_secret(name: &str) -> Result<()> {
    if !SECRET_NAMES.contains(&name) {
        bail!("Unknown credential name");
    }
    Ok(())
}
#[cfg(target_os = "linux")]
use keyring_core as keyring;

#[cfg(any(windows, target_os = "macos"))]
fn entry(name: &str) -> Result<keyring::Entry> {
    allowed_secret(name)?;
    keyring::Entry::new("AI Book Translator", name)
        .map_err(|_| anyhow::anyhow!("OS credential store unavailable"))
}

#[cfg(target_os = "linux")]
fn entry(name: &str) -> Result<keyring::Entry> {
    use keyring_core::api::CredentialStoreApi;
    allowed_secret(name)?;
    let store = dbus_secret_service_keyring_store::store::Store::new()
        .map_err(|_| anyhow::anyhow!("OS credential store unavailable"))?;
    store
        .build("AI Book Translator", name, None)
        .map_err(|_| anyhow::anyhow!("OS credential store unavailable"))
}
/// Explicit environment overrides OS keyring. Never fall back to a disk or mock store.
pub fn secret(name: &str) -> Result<Zeroizing<String>> {
    allowed_secret(name)?;
    if let Ok(s) = std::env::var(name) {
        if s.trim().is_empty() {
            bail!("Empty credential: {name}");
        }
        return Ok(Zeroizing::new(s));
    }
    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    {
        let value =
            Zeroizing::new(entry(name)?.get_password().map_err(|_| {
                anyhow::anyhow!("Missing {name} or OS credential store unavailable")
            })?);
        if value.trim().is_empty() {
            bail!("Empty credential: {name}");
        }
        Ok(value)
    }
    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    bail!("Set {name} in environment; no native credential store on this target")
}
pub fn store_secret(name: &str, value: &str) -> Result<()> {
    allowed_secret(name)?;
    if value.trim().is_empty()
        || value.len() > 4096
        || value.chars().any(|c| matches!(c, '\r' | '\n' | '\0'))
    {
        bail!("Invalid credential length or format");
    }
    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    return entry(name)?
        .set_password(value)
        .map_err(|_| anyhow::anyhow!("Cannot store credential in OS keyring"));
    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    bail!("Native credential store unsupported")
}
pub fn delete_secret(name: &str) -> Result<()> {
    allowed_secret(name)?;
    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    return match entry(name)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(_) => bail!("Cannot delete OS credential"),
    };
    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    bail!("Native credential store unsupported")
}
/// Remove known credentials from a child; re-add only the explicitly needed one.
pub fn strip_secrets(command: &mut Command) {
    for key in SECRET_NAMES {
        command.env_remove(key);
    }
    for key in [
        "OPENAI_ADMIN_KEY",
        "AWS_SECRET_ACCESS_KEY",
        "AWS_SESSION_TOKEN",
        "GITHUB_TOKEN",
        "GH_TOKEN",
    ] {
        command.env_remove(key);
    }
}
pub fn safe_book_key(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= 128
        && key != "."
        && key != ".."
        && !key.ends_with('.')
        && !key.ends_with(' ')
        && !key.starts_with('.')
        && !key.chars().any(|c| {
            c.is_control() || matches!(c, '/' | '\\' | ':' | '<' | '>' | '"' | '|' | '?' | '*')
        })
        && !matches!(
            key.split('.')
                .next()
                .unwrap_or("")
                .to_ascii_uppercase()
                .as_str(),
            "CON"
                | "PRN"
                | "AUX"
                | "NUL"
                | "COM1"
                | "COM2"
                | "COM3"
                | "COM4"
                | "COM5"
                | "COM6"
                | "COM7"
                | "COM8"
                | "COM9"
                | "LPT1"
                | "LPT2"
                | "LPT3"
                | "LPT4"
                | "LPT5"
                | "LPT6"
                | "LPT7"
                | "LPT8"
                | "LPT9"
        )
}
#[cfg(windows)]
fn is_link(meta: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    meta.file_type().is_symlink() || meta.file_attributes() & 0x400 != 0
}
#[cfg(not(windows))]
fn is_link(meta: &fs::Metadata) -> bool {
    meta.file_type().is_symlink()
}
pub fn direct_book(root: &Path, key: &str) -> Result<PathBuf> {
    if !safe_book_key(key) {
        bail!("Invalid book key");
    }
    let root = root.canonicalize()?;
    let path = root.join(key);
    let meta = fs::symlink_metadata(&path).context("Unknown book")?;
    if is_link(&meta) || !meta.is_dir() {
        bail!("Invalid book directory");
    }
    let path = path.canonicalize()?;
    if path.parent() != Some(root.as_path()) {
        bail!("Book outside library");
    }
    checked_file(&path, "config.json", false)?;
    Ok(path)
}
/// Fixed filenames only. Reject links/reparse points, including optional output files.
pub fn checked_file(root: &Path, name: &str, optional: bool) -> Result<PathBuf> {
    if !safe_book_key(name) {
        bail!("Invalid filename");
    }
    let root = root.canonicalize()?;
    let path = root.join(name);
    match fs::symlink_metadata(&path) {
        Ok(meta) => {
            if is_link(&meta) || !meta.is_file() {
                bail!("Unsafe checkpoint file: {name}");
            }
            match path.canonicalize() {
                Ok(resolved) if resolved.parent() == Some(root.as_path()) => {}
                Err(e) if optional && e.kind() == std::io::ErrorKind::NotFound => {}
                _ => bail!("Unsafe checkpoint path: {name}"),
            }
        }
        Err(e) if optional && e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e).with_context(|| format!("Missing checkpoint file: {name}")),
    }
    Ok(path)
}
pub fn bounded_read(path: &Path, max: u64) -> Result<Vec<u8>> {
    let f = fs::File::open(path)?;
    if !f.metadata()?.is_file() || f.metadata()?.len() > max {
        bail!("File exceeds size limit or is not regular");
    }
    let mut data = Vec::new();
    f.take(max + 1).read_to_end(&mut data)?;
    if data.len() as u64 > max {
        bail!("File exceeds size limit");
    }
    Ok(data)
}
pub fn check_pdf(path: &Path) -> Result<()> {
    let mut f = fs::File::open(path)?;
    let m = f.metadata()?;
    if !m.is_file() || m.len() > MAX_PDF {
        bail!("PDF must be a regular file of at most 256 MiB");
    }
    let mut buf = [0u8; 1024];
    let n = f.read(&mut buf)?;
    if !buf[..n].windows(5).any(|w| w == b"%PDF-") {
        bail!("Invalid PDF signature");
    }
    Ok(())
}
/// Local AI can use loopback only by default. A remote server must be selected explicitly.
pub fn ollama_url(raw: &str, remote: bool) -> Result<url::Url> {
    let u = url::Url::parse(raw).context("Invalid Ollama endpoint")?;
    if !matches!(u.scheme(), "http" | "https")
        || u.host_str().is_none()
        || !u.username().is_empty()
        || u.password().is_some()
        || u.query().is_some()
        || u.fragment().is_some()
        || u.path() != "/"
    {
        bail!("Ollama URL must be a base HTTP(S) origin without credentials");
    }
    let local = match u.host() {
        Some(url::Host::Ipv4(ip)) => ip.is_loopback(),
        Some(url::Host::Ipv6(ip)) => ip.is_loopback(),
        _ => false,
    };
    if !local && !remote {
        bail!("Remote Ollama requires explicit --allow-remote-ollama (or use SSH forwarding to 127.0.0.1)");
    }
    if !local && u.scheme() != "https" {
        bail!("Remote Ollama requires HTTPS; use SSH forwarding for plain HTTP");
    }
    Ok(u)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keys() {
        for k in [
            "../x", "a/b", "a\\b", "C:x", ".", "..", "CON", "nul.txt", "foo.", "foo\n",
        ] {
            assert!(!safe_book_key(k));
        }
        assert!(safe_book_key("book-01"));
    }
    #[test]
    fn endpoints() {
        assert!(ollama_url("http://127.0.0.1:11434", false).is_ok());
        for u in [
            "http://169.254.169.254",
            "http://localhost.evil.test",
            "http://u:p@127.0.0.1",
            "http://127.0.0.1/x",
            "http://localhost:11434",
        ] {
            assert!(ollama_url(u, false).is_err());
        }
        assert!(ollama_url("https://ai.example.com", true).is_ok());
    }
    #[test]
    fn names() {
        assert!(allowed_secret("OPENAI_API_KEY").is_ok());
        assert!(allowed_secret("PATH").is_err());
    }
}
