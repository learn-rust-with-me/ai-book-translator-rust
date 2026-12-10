// Shared compatibility fixture: executed against baseline and candidate on
// the same runner/font. Never use a private book or user-provided font here.
#[cfg(test)]
mod font_parser_compatibility_tests {
    use super::*;
    use sha2::{Digest, Sha256};

    #[test]
    fn rejects_empty_and_invalid_font_data() {
        assert!(check_font(b"").is_err());
        assert!(check_font(b"not a TrueType font").is_err());
        assert!(check_font(&[0; 256]).is_err());
    }

    #[test]
    #[ignore = "requires the trusted native CI BOOK_TEST_FONT"]
    fn font_parser_compatibility() {
        let path = std::path::PathBuf::from(
            std::env::var_os("BOOK_TEST_FONT").expect("Set BOOK_TEST_FONT"),
        );
        let bytes = security_core::bounded_read(&path, security_core::MAX_FONT).unwrap();
        check_font(&bytes).unwrap();
        assert!(check_font(&bytes[..bytes.len().min(16)]).is_err());
        let face = Face::parse(&bytes, 0).map_err(|_| anyhow!("Invalid font")).unwrap();
        let vietnamese: String = (0x1EA0..=0x1EF9).map(|n| char::from_u32(n).unwrap()).collect();
        let corpus = format!(
            "Tiếng Việt: ăâđêôơư ĂÂĐÊÔƠƯ ÀÁẢÃẠ ỲÝỶỸỴ {vietnamese}\nBản dịch tiếng Việt - Trang gốc 123\n    let x = vec![1, 2, 3]; // giữ mã Rust\n"
        );
        let mut gids = BTreeMap::new();
        let mut glyphs = Vec::new();
        for c in corpus.chars().filter(|c| *c != '\n') {
            let id = face.glyph_index(c).unwrap_or_else(|| panic!("missing glyph {c:?}"));
            let width = face.glyph_hor_advance(id).unwrap();
            assert_ne!(id.0, 0);
            gids.entry(id.0).or_insert(c);
            glyphs.push((u32::from(c), id.0, width));
        }
        assert!(face.glyph_index('\u{10ffff}').is_none());
        let bbox = face.global_bounding_box();
        let wraps = (
            wrap(&corpus, &face, 11.0, 485.0, false).unwrap(),
            wrap(&corpus, &face, 9.0, 485.0, true).unwrap(),
            wrap(&corpus, &face, 11.0, 61.0, false).unwrap(),
            wrap("    fn test() {\n\tlet a = 42;\n}", &face, 9.0, 65.0, true).unwrap(),
        );
        let mut doc = Document::with_version("1.5");
        let font_id = font(&mut doc, &bytes, &face, &gids).unwrap();
        assert!(doc.objects.contains_key(&font_id));
        assert!(doc.objects.values().any(|o| matches!(o, Object::Stream(s) if s.content == bytes)));
        // Object order is deterministic (BTreeMap). Includes descriptor, widths,
        // ToUnicode CMap, CID mapping and exact original FontFile2 stream bytes.
        let objects = format!("{:?}", doc.objects);
        let font_hash = format!("{:x}", Sha256::digest(&bytes));
        let pdf_hash = format!("{:x}", Sha256::digest(objects.as_bytes()));
        let evidence = serde_json::json!({
            "font_sha256": font_hash,
            "units": face.units_per_em(),
            "bounds": [bbox.x_min, bbox.y_min, bbox.x_max, bbox.y_max],
            "ascent": face.ascender(),
            "descent": face.descender(),
            "glyphs": glyphs,
            "wraps": wraps,
            "pdf_font_objects_sha256": pdf_hash
        });
        let encoded = serde_json::to_vec(&evidence).unwrap();
        println!("ABT-FONT-FINGERPRINT {:x}", Sha256::digest(&encoded));
        println!("ABT-FONT-COVERAGE {} glyphs, embedded font {}", gids.len(), font_hash);
    }
}
