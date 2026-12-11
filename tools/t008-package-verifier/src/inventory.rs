use crate::Result;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::Read,
};

pub const MAX_ARCHIVE: u64 = 512 * 1024 * 1024;
pub const MAX_ENTRY: u64 = 256 * 1024 * 1024;
const MAX_ENTRIES: usize = 128;
const PINS: &str = include_str!("../pins.tsv");

pub fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub fn normalize_hash(value: &str) -> Result<String> {
    if value.len() != 64 || !value.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("invalid expected SHA-256");
    }
    Ok(value.to_ascii_lowercase())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    Windows,
    Headless,
    Desktop,
    Installed,
}

impl Kind {
    pub fn parse(s: &str) -> Result<Self> {
        match s {
            "windows-portable" => Ok(Self::Windows),
            "linux-headless" => Ok(Self::Headless),
            "linux-desktop" => Ok(Self::Desktop),
            "installed-payload" => Ok(Self::Installed),
            _ => Err("unsupported package kind"),
        }
    }

    fn windows(self) -> bool {
        matches!(self, Self::Windows | Self::Installed)
    }
}

pub struct Entry {
    pub name: String,
    pub dir: bool,
    pub size: u64,
}

pub fn canonical(raw: &str, dir: bool, tar: bool) -> Result<String> {
    let name = if tar {
        raw.strip_prefix("./").unwrap_or(raw)
    } else {
        raw
    };
    let name = if dir {
        name.strip_suffix('/').unwrap_or(name)
    } else {
        name
    };
    if name.is_empty() && dir && tar && raw == "./" {
        return Ok(String::new());
    }
    if name.is_empty() || name.len() > 200 {
        return Err("invalid archive path");
    }
    for part in name.split('/') {
        if part.is_empty()
            || part == "."
            || part == ".."
            || part.ends_with('.')
            || !part
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        {
            return Err("unsafe archive path");
        }
        let stem = part.split('.').next().unwrap_or("").to_ascii_uppercase();
        if matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || (stem.len() == 4
                && (stem.starts_with("COM") || stem.starts_with("LPT"))
                && stem.as_bytes()[3].is_ascii_digit())
        {
            return Err("reserved device path");
        }
    }
    Ok(name.to_owned())
}

pub fn binary(name: &str) -> bool {
    matches!(name, "ai-book-translator" | "translator-desktop")
        || name.ends_with(".exe")
}

pub struct Inventory {
    expected: BTreeMap<String, Vec<String>>,
    seen: BTreeSet<String>,
    files: usize,
    total: u64,
}

impl Inventory {
    fn new(expected: BTreeMap<String, Vec<String>>) -> Self {
        Self {
            expected,
            seen: BTreeSet::new(),
            files: 0,
            total: 0,
        }
    }

    pub fn expected(kind: Kind, hashes: &[&str]) -> Result<Self> {
        let binary_names: &[&str] = match kind {
            Kind::Windows => &["ai-book-translator.exe", "translator-desktop.exe"],
            Kind::Headless => &["ai-book-translator"],
            Kind::Desktop => &["ai-book-translator", "translator-desktop"],
            Kind::Installed => &[
                "ai-book-translator.exe",
                "translator-desktop.exe",
                "unins000.exe",
                "unins000.dat",
            ],
        };
        if hashes.len() != binary_names.len() {
            return Err("wrong number of trusted binary hashes");
        }
        let mut expected = BTreeMap::new();
        for line in PINS.lines() {
            let fields: Vec<_> = line.split('\t').collect();
            if fields.len() != 4 {
                return Err("invalid compiled source pins");
            }
            if kind.windows() && fields[0] == "ai-book-translator.service" {
                continue;
            }
            let mut digests = vec![normalize_hash(fields[1])?];
            if kind.windows() && fields[2] != "-" {
                digests.push(normalize_hash(fields[2])?);
            }
            if expected.insert(fields[0].to_owned(), digests).is_some() {
                return Err("duplicate compiled pin");
            }
        }
        for (name, hash) in binary_names.iter().zip(hashes) {
            expected.insert((*name).to_owned(), vec![normalize_hash(hash)?]);
        }
        let (marker, contents) = if kind == Kind::Installed {
            ("installed.marker", "installed")
        } else {
            ("portable.marker", "portable")
        };
        let mut marker_hashes = vec![digest(format!("{contents}\n").as_bytes())];
        if kind.windows() {
            marker_hashes.push(digest(format!("{contents}\r\n").as_bytes()));
        }
        expected.insert(marker.to_owned(), marker_hashes);
        let count = match kind {
            Kind::Windows | Kind::Headless => 30,
            Kind::Desktop => 31,
            Kind::Installed => 32,
        };
        if expected.len() != count {
            return Err("compiled inventory count mismatch");
        }
        Ok(Self::new(expected))
    }

    pub fn begin(&mut self, raw: &str, dir: bool, size: u64, tar: bool) -> Result<Entry> {
        let name = canonical(raw, dir, tar)?;
        if self.seen.len() >= MAX_ENTRIES || !self.seen.insert(name.to_ascii_lowercase()) {
            return Err("too many or duplicate archive entries");
        }
        if dir {
            if size != 0
                || (!name.is_empty()
                    && !self
                        .expected
                        .keys()
                        .any(|p| p.starts_with(&format!("{name}/"))))
            {
                return Err("unexpected directory");
            }
        } else {
            if !self.expected.contains_key(&name) {
                return Err("unexpected file");
            }
            if size == 0 || size > MAX_ENTRY {
                return Err("file size limit");
            }
            self.total = self.total.checked_add(size).ok_or("size overflow")?;
            if self.total > MAX_ARCHIVE {
                return Err("total expanded size limit");
            }
        }
        Ok(Entry { name, dir, size })
    }

    pub fn consume(
        &mut self,
        entry: &Entry,
        reader: &mut impl Read,
        crc: Option<u32>,
    ) -> Result<()> {
        let mut sha = Sha256::new();
        let mut crc_hasher = crc32fast::Hasher::new();
        let mut remaining = entry.size;
        let mut buffer = [0u8; 65536];
        let mut magic = Vec::new();
        while remaining > 0 {
            let n = remaining.min(buffer.len() as u64) as usize;
            reader
                .read_exact(&mut buffer[..n])
                .map_err(|_| "truncated or invalid payload")?;
            if magic.is_empty() {
                magic.extend_from_slice(&buffer[..n.min(4)]);
            }
            sha.update(&buffer[..n]);
            crc_hasher.update(&buffer[..n]);
            remaining -= n as u64;
        }
        if crc.is_some_and(|expected| expected != crc_hasher.finalize()) {
            return Err("ZIP CRC mismatch");
        }
        if entry.dir {
            return Ok(());
        }
        let hashes = self.expected.get(&entry.name).ok_or("unexpected file")?;
        let hash = format!("{:x}", sha.finalize());
        if !hashes.contains(&hash) {
            return Err("file SHA-256 mismatch");
        }
        if binary(&entry.name) {
            let signature: &[u8] = if entry.name.ends_with(".exe") {
                b"MZ"
            } else {
                b"\x7fELF"
            };
            if !magic.starts_with(signature) {
                return Err("executable signature rejected");
            }
        }
        self.files += 1;
        Ok(())
    }

    pub fn finish(self) -> Result<usize> {
        if self.files != self.expected.len() {
            return Err("missing required files");
        }
        Ok(self.files)
    }

    #[cfg(test)]
    pub fn fixture() -> Self {
        Self::new(BTreeMap::from([("a.txt".to_owned(), vec![digest(b"abc")])]))
    }
}
