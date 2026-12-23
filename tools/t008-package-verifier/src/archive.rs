//! Strict, read-only ZIP32 and single-member gzip/tar subset for the frozen packagers.
//! No extraction, link following, external commands or payload execution.

use crate::{
    inventory::{binary, Inventory, MAX_ENTRY},
    Result,
};
use flate2::bufread::{DeflateDecoder, GzDecoder};
use std::{io::Read, str};

fn range(bytes: &[u8], start: usize, count: usize) -> Result<&[u8]> {
    let end = start.checked_add(count).ok_or("archive offset overflow")?;
    bytes.get(start..end).ok_or("archive range out of bounds")
}

fn u16le(bytes: &[u8], start: usize) -> Result<u16> {
    Ok(u16::from_le_bytes(
        range(bytes, start, 2)?
            .try_into()
            .map_err(|_| "ZIP field")?,
    ))
}

fn u32le(bytes: &[u8], start: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(
        range(bytes, start, 4)?
            .try_into()
            .map_err(|_| "ZIP field")?,
    ))
}

fn extras(mut bytes: &[u8]) -> Result<()> {
    let mut seen = Vec::new();
    while !bytes.is_empty() {
        let tag = u16le(bytes, 0)?;
        let size = usize::from(u16le(bytes, 2)?);
        if !matches!(tag, 0x5455 | 0x000a | 0x7875) || seen.contains(&tag) {
            return Err("unsupported or duplicate ZIP extra field");
        }
        seen.push(tag);
        range(bytes, 4, size)?;
        bytes = &bytes[4 + size..];
    }
    Ok(())
}

pub fn zip(bytes: &[u8], inv: &mut Inventory) -> Result<()> {
    let end = bytes.len().checked_sub(22).ok_or("short ZIP")?;
    let eocd = range(bytes, end, 22)?;
    if u32le(eocd, 0)? != 0x06054b50
        || u16le(eocd, 4)? != 0
        || u16le(eocd, 6)? != 0
        || u16le(eocd, 20)? != 0
    {
        return Err("unsupported ZIP end record");
    }
    let count = usize::from(u16le(eocd, 10)?);
    if count == 0 || count > 128 || usize::from(u16le(eocd, 8)?) != count {
        return Err("invalid ZIP entry count");
    }
    let central_start = u32le(eocd, 16)? as usize;
    let central_size = u32le(eocd, 12)? as usize;
    if central_start.checked_add(central_size) != Some(end) {
        return Err("ZIP central directory mismatch");
    }
    let mut pos = central_start;
    let mut spans = Vec::new();
    for _ in 0..count {
        let c = range(bytes, pos, 46)?;
        let flags = u16le(c, 8)?;
        let method = u16le(c, 10)?;
        let crc = u32le(c, 16)?;
        let compressed = u32le(c, 20)? as usize;
        let size = u64::from(u32le(c, 24)?);
        let name_len = usize::from(u16le(c, 28)?);
        let extra_len = usize::from(u16le(c, 30)?);
        let ext = u32le(c, 38)?;
        let local = u32le(c, 42)? as usize;
        if u32le(c, 0)? != 0x02014b50
            || u16le(c, 6)? > 20
            || flags & !0x080e != 0
            || !matches!(method, 0 | 8)
            || size > MAX_ENTRY
            || name_len == 0
            || name_len > 201
            || u16le(c, 32)? != 0
            || u16le(c, 34)? != 0
            || ext & 0x408 != 0
        {
            return Err("unsupported ZIP entry");
        }
        let name_bytes = range(bytes, pos + 46, name_len)?;
        let name = str::from_utf8(name_bytes).map_err(|_| "invalid ZIP name")?;
        extras(range(bytes, pos + 46 + name_len, extra_len)?)?;
        pos = pos
            .checked_add(46 + name_len + extra_len)
            .ok_or("ZIP position overflow")?;
        if pos > end {
            return Err("ZIP central directory overrun");
        }
        let dir = name.ends_with('/');
        let mode = ext >> 16;
        let ty = mode & 0o170000;
        if mode & 0o7000 != 0
            || (ty != 0 && ty != if dir { 0o040000 } else { 0o100000 })
            || (!dir && ext & 0x10 != 0)
        {
            return Err("ZIP link or special entry");
        }

        let h = range(bytes, local, 30)?;
        let local_name_len = usize::from(u16le(h, 26)?);
        let local_extra_len = usize::from(u16le(h, 28)?);
        if local >= central_start
            || u32le(h, 0)? != 0x04034b50
            || u16le(h, 4)? != u16le(c, 6)?
            || u16le(h, 6)? != flags
            || u16le(h, 8)? != method
            || local_name_len != name_len
        {
            return Err("ZIP local/central header mismatch");
        }
        if range(bytes, local + 30, name_len)? != name_bytes {
            return Err("ZIP local/central path mismatch");
        }
        extras(range(bytes, local + 30 + name_len, local_extra_len)?)?;
        let start = local
            .checked_add(30 + name_len + local_extra_len)
            .ok_or("ZIP local offset overflow")?;
        let data_end = start.checked_add(compressed).ok_or("ZIP size overflow")?;
        if data_end > central_start {
            return Err("ZIP payload overlaps central directory");
        }
        let mut span_end = data_end;
        let actual_fields = [u32le(h, 14)?, u32le(h, 18)?, u32le(h, 22)?];
        let expected_fields = [crc, compressed as u32, size as u32];
        if flags & 8 != 0 {
            if actual_fields
                .iter()
                .zip(expected_fields)
                .any(|(a, b)| *a != 0 && *a != b)
            {
                return Err("ZIP local descriptor fields mismatch");
            }
            if u32le(bytes, span_end)? == 0x08074b50 {
                span_end += 4;
            }
            if [
                u32le(bytes, span_end)?,
                u32le(bytes, span_end + 4)?,
                u32le(bytes, span_end + 8)?,
            ] != expected_fields
            {
                return Err("ZIP descriptor mismatch");
            }
            span_end += 12;
        } else if actual_fields != expected_fields {
            return Err("ZIP local size or CRC mismatch");
        }
        if span_end > central_start {
            return Err("ZIP span out of bounds");
        }
        spans.push((local, span_end));
        let entry = inv.begin(name, dir, size, false)?;
        let data = range(bytes, start, compressed)?;
        match method {
            0 => {
                if compressed as u64 != size {
                    return Err("ZIP stored size mismatch");
                }
                let mut stored = data;
                inv.consume(&entry, &mut stored, Some(crc))?;
            }
            8 => {
                let mut decoder = DeflateDecoder::new(data);
                inv.consume(&entry, &mut decoder, Some(crc))?;
                if decoder.read(&mut [0]).map_err(|_| "deflate error")? != 0
                    || decoder.total_in() != compressed as u64
                {
                    return Err("ZIP deflate size or trailing data mismatch");
                }
            }
            _ => return Err("unsupported ZIP method"),
        }
    }
    if pos != end {
        return Err("ZIP central directory length mismatch");
    }
    spans.sort_unstable();
    let mut expected_start = 0;
    for (start, end) in spans {
        if start != expected_start || end <= start {
            return Err("ZIP overlap, hidden record or gap");
        }
        expected_start = end;
    }
    if expected_start != central_start {
        return Err("ZIP hidden local data");
    }
    Ok(())
}

fn octal(field: &[u8]) -> Result<u64> {
    let value = str::from_utf8(field)
        .map_err(|_| "invalid TAR number")?
        .trim_matches([' ', '\0']);
    if value.is_empty() || !value.bytes().all(|c| (b'0'..=b'7').contains(&c)) {
        return Err("unsupported TAR number");
    }
    u64::from_str_radix(value, 8).map_err(|_| "TAR number overflow")
}

fn cstr(field: &[u8]) -> Result<&str> {
    let end = field.iter().position(|b| *b == 0).unwrap_or(field.len());
    if field[end..].iter().any(|b| *b != 0) {
        return Err("ambiguous TAR string");
    }
    str::from_utf8(&field[..end]).map_err(|_| "invalid TAR string")
}

pub fn tgz(bytes: &[u8], inv: &mut Inventory) -> Result<()> {
    let mut decoder = GzDecoder::new(bytes);
    loop {
        let mut header = [0u8; 512];
        decoder
            .read_exact(&mut header)
            .map_err(|_| "truncated TAR header")?;
        if header.iter().all(|b| *b == 0) {
            decoder
                .read_exact(&mut header)
                .map_err(|_| "missing TAR end marker")?;
            if header.iter().any(|b| *b != 0) {
                return Err("invalid TAR end marker");
            }
            let mut tail = 0usize;
            let mut buf = [0u8; 8192];
            loop {
                let n = decoder.read(&mut buf).map_err(|_| "gzip checksum error")?;
                if n == 0 {
                    break;
                }
                tail += n;
                if tail > 1024 * 1024 || buf[..n].iter().any(|b| *b != 0) {
                    return Err("invalid TAR trailing data");
                }
            }
            if !tail.is_multiple_of(512) || !decoder.get_ref().is_empty() {
                return Err("unexpected gzip member or TAR padding");
            }
            break;
        }
        let sum: u64 = header
            .iter()
            .enumerate()
            .map(|(i, b)| {
                if (148..156).contains(&i) {
                    32
                } else {
                    u64::from(*b)
                }
            })
            .sum();
        let mode = octal(&header[100..108])?;
        let size = octal(&header[124..136])?;
        let posix = &header[257..265] == b"ustar\x0000";
        let gnu = &header[257..265] == b"ustar  \0";
        if sum != octal(&header[148..156])?
            || (!posix && !gnu)
            || mode & 0o7000 != 0
            || size > MAX_ENTRY
            || !cstr(&header[157..257])?.is_empty()
        {
            return Err("invalid TAR header");
        }
        let dir = match header[156] {
            0 | b'0' => false,
            b'5' => true,
            _ => return Err("TAR link, extension or special entry"),
        };
        let raw = cstr(&header[..100])?;
        let name = if posix {
            let prefix = cstr(&header[345..500])?;
            if prefix.is_empty() {
                raw.to_owned()
            } else {
                format!("{prefix}/{raw}")
            }
        } else {
            raw.to_owned()
        };
        let entry = inv.begin(&name, dir, size, true)?;
        if !dir && binary(&entry.name) && mode & 0o111 == 0 {
            return Err("missing TAR executable permission");
        }
        inv.consume(&entry, &mut decoder, None)?;
        let padding = ((512 - size % 512) % 512) as usize;
        let mut buf = [0u8; 512];
        decoder
            .read_exact(&mut buf[..padding])
            .map_err(|_| "truncated TAR padding")?;
        if buf[..padding].iter().any(|b| *b != 0) {
            return Err("nonzero TAR padding");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::{canonical, digest, normalize_hash, Kind};
    use flate2::{write::GzEncoder, Compression};
    use std::io::Write;

    fn zip_one(name: &str, payload: &[u8], ext: u32) -> Vec<u8> {
        let crc = crc32fast::hash(payload);
        let size = payload.len() as u32;
        let mut a = Vec::new();
        a.extend(0x04034b50u32.to_le_bytes());
        for x in [20u16, 0, 0, 0, 0] {
            a.extend(x.to_le_bytes());
        }
        for x in [crc, size, size] {
            a.extend(x.to_le_bytes());
        }
        a.extend((name.len() as u16).to_le_bytes());
        a.extend(0u16.to_le_bytes());
        a.extend(name.as_bytes());
        a.extend(payload);
        let start = a.len() as u32;
        a.extend(0x02014b50u32.to_le_bytes());
        for x in [20u16, 20, 0, 0, 0, 0] {
            a.extend(x.to_le_bytes());
        }
        for x in [crc, size, size] {
            a.extend(x.to_le_bytes());
        }
        for x in [name.len() as u16, 0, 0, 0, 0] {
            a.extend(x.to_le_bytes());
        }
        a.extend(ext.to_le_bytes());
        a.extend(0u32.to_le_bytes());
        a.extend(name.as_bytes());
        let length = a.len() as u32 - start;
        a.extend(0x06054b50u32.to_le_bytes());
        for x in [0u16, 0, 1, 1] {
            a.extend(x.to_le_bytes());
        }
        a.extend(length.to_le_bytes());
        a.extend(start.to_le_bytes());
        a.extend(0u16.to_le_bytes());
        a
    }

    fn tar_one(name: &str, payload: &[u8], ty: u8) -> Vec<u8> {
        let mut h = [0u8; 512];
        h[..name.len()].copy_from_slice(name.as_bytes());
        h[100..108].copy_from_slice(b"0000644\0");
        h[124..136].copy_from_slice(format!("{:011o}\0", payload.len()).as_bytes());
        h[148..156].fill(b' ');
        h[156] = ty;
        h[257..265].copy_from_slice(b"ustar\x0000");
        let sum: u32 = h.iter().map(|b| u32::from(*b)).sum();
        h[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(&h).unwrap();
        encoder.write_all(payload).unwrap();
        encoder
            .write_all(&vec![0; (512 - payload.len() % 512) % 512 + 1024])
            .unwrap();
        encoder.finish().unwrap()
    }

    #[test]
    fn known_sha256() {
        assert_eq!(
            digest(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert!(normalize_hash("not a hash").is_err());
    }

    #[test]
    fn expected_counts() {
        let h = digest(b"test");
        for (kind, n) in [
            (Kind::Headless, 1),
            (Kind::Desktop, 2),
            (Kind::Windows, 2),
            (Kind::Installed, 4),
        ] {
            assert!(Inventory::expected(kind, &vec![h.as_str(); n]).is_ok());
        }
    }

    #[test]
    fn rejects_paths() {
        for name in [
            "../a.txt",
            "/a.txt",
            "C:/a.txt",
            "a\\b",
            "a//b",
            "a/./b",
            "NUL.txt",
            "a.txt:stream",
            "a.",
        ] {
            assert!(canonical(name, false, false).is_err(), "{name}");
        }
        assert_eq!(canonical("./a.txt", false, true).unwrap(), "a.txt");
    }

    #[test]
    fn zip_valid() {
        let mut inv = Inventory::fixture();
        zip(&zip_one("a.txt", b"abc", 0), &mut inv).unwrap();
        assert_eq!(inv.finish().unwrap(), 1);
    }

    #[test]
    fn zip_rejects_extra_wrong_and_link() {
        for (name, data, ext) in [
            ("../a.txt", b"abc", 0),
            ("extra.txt", b"abc", 0),
            ("a.txt", b"xyz", 0),
            ("a.txt", b"abc", 0o120777 << 16),
        ] {
            assert!(zip(&zip_one(name, data, ext), &mut Inventory::fixture()).is_err());
        }
    }

    #[test]
    fn zip_rejects_crc_and_header_mismatch() {
        let mut a = zip_one("a.txt", b"abc", 0);
        a[35] ^= 1;
        assert!(zip(&a, &mut Inventory::fixture()).is_err());
        let mut a = zip_one("a.txt", b"abc", 0);
        a[30] = b'b';
        assert!(zip(&a, &mut Inventory::fixture()).is_err());
    }

    #[test]
    fn zip_rejects_truncation_and_trailing() {
        let mut a = zip_one("a.txt", b"abc", 0);
        for len in [0, 20, 35, a.len() - 1] {
            assert!(zip(&a[..len], &mut Inventory::fixture()).is_err());
        }
        a.push(0);
        assert!(zip(&a, &mut Inventory::fixture()).is_err());
    }

    #[test]
    fn tar_valid() {
        let mut inv = Inventory::fixture();
        tgz(&tar_one("./a.txt", b"abc", b'0'), &mut inv).unwrap();
        assert_eq!(inv.finish().unwrap(), 1);
    }

    #[test]
    fn tar_rejects_links_extensions_and_traversal() {
        for ty in *b"12346xLS" {
            assert!(tgz(&tar_one("a.txt", b"abc", ty), &mut Inventory::fixture()).is_err());
        }
        assert!(tgz(
            &tar_one("../a.txt", b"abc", b'0'),
            &mut Inventory::fixture()
        )
        .is_err());
    }

    #[test]
    fn tar_rejects_bad_content_and_extra_member() {
        assert!(tgz(&tar_one("a.txt", b"xyz", b'0'), &mut Inventory::fixture()).is_err());
        let mut a = tar_one("a.txt", b"abc", b'0');
        a.extend(tar_one("a.txt", b"abc", b'0'));
        assert!(tgz(&a, &mut Inventory::fixture()).is_err());
    }

    #[test]
    fn rejects_duplicates_limits_and_missing() {
        let mut inv = Inventory::fixture();
        inv.begin("a.txt", false, 3, false).unwrap();
        assert!(inv.begin("a.txt", false, 3, false).is_err());
        assert!(inv.finish().is_err());
        assert!(Inventory::fixture()
            .begin("a.txt", false, MAX_ENTRY + 1, false)
            .is_err());
        assert!(Inventory::fixture()
            .begin("unknown", true, 0, false)
            .is_err());
    }
}
