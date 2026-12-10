use anyhow::{anyhow, bail, Result};
use lopdf::{dictionary, Document, Object, ObjectId, Stream};
use skrifa::{
    charmap::Charmap,
    instance::{LocationRef, Size},
    metrics::GlyphMetrics,
    raw::TableProvider,
    FontRef, MetadataProvider,
};
use std::{collections::BTreeMap, path::Path};

#[derive(Clone, Copy)]
struct PdfGlyphId(u16);

#[derive(Clone, Copy)]
struct PdfFontBounds {
    x_min: i16,
    y_min: i16,
    x_max: i16,
    y_max: i16,
}

/// Fontations-backed metrics in unscaled design units. The PDF encoder uses
/// 16-bit TrueType glyph IDs and embeds the original font bytes, not outlines
/// reconstructed by a new parser. Do not substitute .notdef for missing text.
struct PdfFont<'a> {
    charmap: Charmap<'a>,
    glyph_metrics: GlyphMetrics<'a>,
    units: u16,
    count: u16,
    bounds: PdfFontBounds,
    ascender: i16,
    descender: i16,
}

impl<'a> PdfFont<'a> {
    fn parse(bytes: &'a [u8]) -> Result<Self> {
        let font = FontRef::from_index(bytes, 0).map_err(|_| anyhow!("Invalid font"))?;
        let head = font.head().map_err(|_| anyhow!("Invalid font head"))?;
        font.hhea()
            .map_err(|_| anyhow!("Invalid font horizontal header"))?;
        font.maxp()
            .map_err(|_| anyhow!("Invalid font glyph count"))?;
        font.cmap().map_err(|_| anyhow!("Invalid font cmap"))?;
        font.hmtx()
            .map_err(|_| anyhow!("Invalid font horizontal metrics"))?;
        if font.glyf().is_err() {
            bail!("TrueType outlines required; use a TTF font");
        }
        let units = head.units_per_em();
        if !(16..=16384).contains(&units) {
            bail!("Invalid font units per em");
        }
        let metrics = font.metrics(Size::unscaled(), LocationRef::default());
        if metrics.units_per_em != units || metrics.glyph_count == 0 {
            bail!("Invalid font metrics");
        }
        fn signed_metric(value: f32) -> Result<i16> {
            if !value.is_finite()
                || value < f32::from(i16::MIN)
                || value > f32::from(i16::MAX)
                || value.fract() != 0.0
            {
                bail!("Invalid integral font metric");
            }
            Ok(value as i16)
        }
        let bounds = PdfFontBounds {
            x_min: head.x_min(),
            y_min: head.y_min(),
            x_max: head.x_max(),
            y_max: head.y_max(),
        };
        if bounds.x_min > bounds.x_max || bounds.y_min > bounds.y_max {
            bail!("Invalid font bounding box");
        }
        Ok(Self {
            charmap: font.charmap(),
            glyph_metrics: font.glyph_metrics(Size::unscaled(), LocationRef::default()),
            units,
            count: metrics.glyph_count,
            bounds,
            ascender: signed_metric(metrics.ascent)?,
            descender: signed_metric(metrics.descent)?,
        })
    }

    fn units_per_em(&self) -> u16 {
        self.units
    }

    fn global_bounding_box(&self) -> PdfFontBounds {
        self.bounds
    }

    fn ascender(&self) -> i16 {
        self.ascender
    }

    fn descender(&self) -> i16 {
        self.descender
    }

    fn glyph_index(&self, c: char) -> Option<PdfGlyphId> {
        let id = u16::try_from(self.charmap.map(c)?.to_u32()).ok()?;
        (id != 0 && id < self.count).then_some(PdfGlyphId(id))
    }

    fn glyph_hor_advance(&self, glyph: PdfGlyphId) -> Option<u16> {
        if glyph.0 >= self.count {
            return None;
        }
        let width = self
            .glyph_metrics
            .advance_width(skrifa::GlyphId::new(u32::from(glyph.0)))?;
        (width.is_finite() && width >= 0.0 && width <= f32::from(u16::MAX) && width.fract() == 0.0)
            .then_some(width as u16)
    }
}
/// Conservative rejection of known executable actions/embedded content; not a complete sanitizer.
pub(crate) fn reject_active_content(doc: &Document) -> Result<()> {
    fn walk(o: &Object, depth: usize) -> Result<()> {
        if depth > 128 {
            bail!("PDF object nesting exceeds limit");
        }
        let dict = match o {
            Object::Dictionary(d) => Some(d),
            Object::Stream(s) => Some(&s.dict),
            Object::Array(a) => {
                for x in a {
                    walk(x, depth + 1)?;
                }
                None
            }
            _ => None,
        };
        if let Some(d) = dict {
            for (k, v) in d.iter() {
                if [
                    b"JS".as_slice(),
                    b"JavaScript",
                    b"EmbeddedFiles",
                    b"XFA",
                    b"RichMediaContent",
                    b"RichMediaSettings",
                ]
                .contains(&k.as_slice())
                {
                    bail!("PDF contains active content or embedded files; sanitize a copy before importing");
                }
                if k.as_slice() == b"S" || k.as_slice() == b"Subtype" || k.as_slice() == b"Type" {
                    if let Ok(n) = v.as_name() {
                        if [
                            b"JavaScript".as_slice(),
                            b"Launch",
                            b"SubmitForm",
                            b"ImportData",
                            b"GoToE",
                            b"RichMedia",
                            b"EmbeddedFile",
                            b"FileAttachment",
                            b"Movie",
                            b"Sound",
                            b"Rendition",
                            b"3D",
                        ]
                        .contains(&n)
                        {
                            bail!("PDF contains a restricted action or attachment; sanitize a copy first");
                        }
                    }
                }
                walk(v, depth + 1)?;
            }
        }
        Ok(())
    }
    for object in doc.objects.values() {
        walk(object, 0)?;
    }
    Ok(())
}
pub fn check_font(bytes: &[u8]) -> Result<()> {
    let f = PdfFont::parse(bytes)?;
    for c in "Tiếng Việt: ăâđêôơư Áấễộự".chars() {
        if f.glyph_index(c).is_none() {
            bail!("Font lacks Vietnamese glyph {c}");
        }
    }
    Ok(())
}
fn scaled(n: i32, units: u16) -> i64 {
    (n as f64 * 1000.0 / units as f64).round() as i64
}
fn number(n: i64) -> Object {
    Object::Integer(n)
}
fn font(
    doc: &mut Document,
    bytes: &[u8],
    face: &PdfFont<'_>,
    chars: &BTreeMap<u16, char>,
) -> Result<ObjectId> {
    let units = face.units_per_em();
    let file = doc.add_object(Stream::new(
        dictionary! {"Length1"=>bytes.len() as i64},
        bytes.to_vec(),
    ));
    let bbox = face.global_bounding_box();
    let desc=doc.add_object(dictionary!{"Type"=>"FontDescriptor","FontName"=>"BookVietnamese","Flags"=>32,"FontBBox"=>Object::Array([bbox.x_min,bbox.y_min,bbox.x_max,bbox.y_max].iter().map(|n|number(scaled(*n as i32,units))).collect()),"ItalicAngle"=>0,"Ascent"=>scaled(face.ascender() as i32,units),"Descent"=>scaled(face.descender() as i32,units),"CapHeight"=>scaled(face.ascender() as i32,units),"StemV"=>80,"FontFile2"=>file});
    let mut widths = Vec::new();
    for gid in chars.keys() {
        widths.push(number(*gid as i64));
        widths.push(Object::Array(vec![number(scaled(
            face.glyph_hor_advance(PdfGlyphId(*gid))
                .ok_or_else(|| anyhow!("Invalid glyph advance"))? as i32,
            units,
        ))]));
    }
    let cid=doc.add_object(dictionary!{"Type"=>"Font","Subtype"=>"CIDFontType2","BaseFont"=>"BookVietnamese","CIDSystemInfo"=>dictionary!{"Registry"=>Object::string_literal("Adobe"),"Ordering"=>Object::string_literal("Identity"),"Supplement"=>0},"FontDescriptor"=>desc,"CIDToGIDMap"=>"Identity","DW"=>1000,"W"=>Object::Array(widths)});
    let mut cmap=String::from("/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n/CMapName /BookUnicode def\n/CMapType 2 def\n1 begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n");
    let pairs: Vec<_> = chars.iter().collect();
    for group in pairs.chunks(100) {
        cmap += &format!("{} beginbfchar\n", group.len());
        for (gid, c) in group {
            let mut buf = [0u16; 2];
            let hex = c
                .encode_utf16(&mut buf)
                .iter()
                .map(|u| format!("{u:04X}"))
                .collect::<String>();
            cmap += &format!("<{gid:04X}> <{hex}>\n");
        }
        cmap += "endbfchar\n";
    }
    cmap += "endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend\n";
    let unicode = doc.add_object(Stream::new(dictionary! {}, cmap.into_bytes()));
    Ok(doc.add_object(dictionary!{"Type"=>"Font","Subtype"=>"Type0","BaseFont"=>"BookVietnamese","Encoding"=>"Identity-H","DescendantFonts"=>Object::Array(vec![cid.into()]),"ToUnicode"=>unicode}))
}
#[derive(Clone, Debug)]
struct RenderLine {
    text: String,
    size: f32,
    leading: f32,
    code: bool,
}
/// Word wrapping for prose, fixed visual column wrapping for protected code.
/// Keep indentation and never silently replace an unsupported glyph.
fn wrap(text: &str, face: &PdfFont<'_>, size: f32, max: f32, code: bool) -> Result<Vec<String>> {
    let mut out = Vec::new();
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    for line in normalized.split('\n') {
        let chars: Vec<char> = line.replace('\t', "    ").chars().collect();
        if chars.is_empty() {
            out.push(String::new());
            continue;
        }
        let mut start = 0;
        while start < chars.len() {
            let mut end = start;
            let mut width = 0.;
            let mut last_space = None;
            while end < chars.len() {
                let c = chars[end];
                let gid = face
                    .glyph_index(c)
                    .ok_or_else(|| anyhow!("Font lacks glyph {c:?}"))?;
                let w = face
                    .glyph_hor_advance(gid)
                    .ok_or_else(|| anyhow!("Invalid glyph advance"))?
                    as f32
                    * size
                    / face.units_per_em() as f32;
                if width + w > max && end > start {
                    break;
                }
                width += w;
                end += 1;
                if c.is_whitespace() {
                    last_space = Some(end);
                }
            }
            if !code && end < chars.len() {
                if let Some(space) = last_space.filter(|s| *s > start) {
                    end = space;
                }
            }
            out.push(chars[start..end].iter().collect());
            start = end;
        }
    }
    Ok(out)
}
fn utf16_title(text: &str) -> Object {
    let mut bytes = vec![0xfe, 0xff];
    for u in text.encode_utf16() {
        bytes.extend_from_slice(&u.to_be_bytes());
    }
    Object::String(bytes, lopdf::StringFormat::Hexadecimal)
}
/// Add one collapsed top-level translation group, leaving the original outline tree intact.
fn append_outline(doc: &mut Document, targets: &[(ObjectId, String)]) -> Result<()> {
    if targets.is_empty() {
        return Ok(());
    }
    let catalog = doc.trailer.get(b"Root")?.as_reference()?;
    let existing = doc
        .get_object(catalog)?
        .as_dict()?
        .get(b"Outlines")
        .ok()
        .cloned();
    let root = match existing {
        Some(o) => o.as_reference()?,
        None => {
            let root = doc.add_object(dictionary! {"Type"=>"Outlines","Count"=>0});
            doc.get_object_mut(catalog)?
                .as_dict_mut()?
                .set("Outlines", root);
            root
        }
    };
    let old_last = doc
        .get_object(root)?
        .as_dict()?
        .get(b"Last")
        .ok()
        .map(Object::as_reference)
        .transpose()?;
    let old_first = doc
        .get_object(root)?
        .as_dict()?
        .get(b"First")
        .ok()
        .map(Object::as_reference)
        .transpose()?;
    if old_first.is_some() != old_last.is_some() {
        bail!("Invalid original PDF outline tree");
    }
    let old_count = doc
        .get_object(root)?
        .as_dict()?
        .get(b"Count")
        .ok()
        .map(Object::as_i64)
        .transpose()?;
    let group = doc.new_object_id();
    let ids: Vec<_> = (0..targets.len()).map(|_| doc.new_object_id()).collect();
    for (i, (page, title)) in targets.iter().enumerate() {
        let mut item = dictionary! {"Title"=>utf16_title(title),"Parent"=>group,"Dest"=>Object::Array(vec![(*page).into(),Object::Name(b"Fit".to_vec())])};
        if i > 0 {
            item.set("Prev", ids[i - 1]);
        }
        if i + 1 < ids.len() {
            item.set("Next", ids[i + 1]);
        }
        doc.objects.insert(ids[i], Object::Dictionary(item));
    }
    let mut g = dictionary! {"Title"=>utf16_title("Bản dịch tiếng Việt"),"Parent"=>root,"First"=>ids[0],"Last"=>ids[ids.len()-1],"Count"=>-(ids.len() as i64),"Dest"=>Object::Array(vec![targets[0].0.into(),Object::Name(b"Fit".to_vec())])};
    if let Some(last) = old_last {
        g.set("Prev", last);
        doc.get_object_mut(last)?.as_dict_mut()?.set("Next", group);
    }
    doc.objects.insert(group, Object::Dictionary(g));
    let outline = doc.get_object_mut(root)?.as_dict_mut()?;
    if old_first.is_none() {
        outline.set("First", group);
    }
    outline.set("Last", group);
    // Count is optional; if absent in an existing nonempty outline, preserve its
    // absence rather than invent a visible-descendant count.
    if let Some(n) = old_count {
        outline.set(
            "Count",
            n.checked_add(1)
                .ok_or_else(|| anyhow!("Outline count overflow"))?,
        );
    } else if old_first.is_none() {
        outline.set("Count", 1);
    }
    Ok(())
}
fn page_groups(lines: Vec<RenderLine>) -> Vec<Vec<RenderLine>> {
    let mut pages = Vec::new();
    let mut current = Vec::new();
    let mut used = 0.0;
    for line in lines {
        if used + line.leading > 690. && !current.is_empty() {
            pages.push(std::mem::take(&mut current));
            used = 0.;
        }
        used += line.leading;
        current.push(line);
    }
    if !current.is_empty() {
        pages.push(current);
    }
    pages
}
pub fn render(root: &Path, rows: &[(u32, String, String)]) -> Result<()> {
    security_core::check_pdf(&root.join("source.pdf"))?;
    let mut doc = Document::load(root.join("source.pdf"))?;
    reject_active_content(&doc)?;
    let bytes = security_core::bounded_read(&root.join("font.ttf"), security_core::MAX_FONT)?;
    check_font(&bytes)?;
    let face = PdfFont::parse(&bytes)?;
    let original = doc.get_pages();
    let mut groups: BTreeMap<u32, Vec<RenderLine>> = BTreeMap::new();
    let mut headings = BTreeMap::new();
    for (p, kind, t) in rows {
        if !p
            .checked_add(1)
            .is_some_and(|number| original.contains_key(&number))
        {
            bail!("Translation block references nonexistent page");
        }
        let code = kind == "code" || kind == "code_candidate";
        let size = if kind == "heading" {
            14.
        } else if code {
            10.
        } else {
            11.
        };
        let leading = if kind == "heading" {
            21.
        } else if code {
            14.
        } else {
            16.
        };
        if kind == "heading" {
            headings.entry(*p).or_insert_with(|| {
                t.lines()
                    .next()
                    .unwrap_or("")
                    .chars()
                    .take(100)
                    .collect::<String>()
            });
        }
        let g = groups.entry(*p).or_default();
        for text in wrap(t, &face, size, 485., code)? {
            g.push(RenderLine {
                text,
                size,
                leading,
                code,
            });
        }
        g.push(RenderLine {
            text: String::new(),
            size: 11.,
            leading: 7.,
            code: false,
        });
    }
    let mut glyphs = BTreeMap::new();
    // Headers and footers use the same embedded font, including all digits.
    let labels = "Bản dịch tiếng Việt - Trang gốc / Phần 0123456789";
    for c in labels
        .chars()
        .chain(groups.values().flatten().flat_map(|l| l.text.chars()))
    {
        let id = face
            .glyph_index(c)
            .ok_or_else(|| anyhow!("Font lacks {c:?}"))?;
        glyphs.entry(id.0).or_insert(c);
    }
    let font = font(&mut doc, &bytes, &face, &glyphs)?;
    let encode = |s: &str| -> String {
        s.chars()
            .map(|c| format!("{:04X}", face.glyph_index(c).expect("glyph validated").0))
            .collect()
    };
    let mut targets = Vec::new();
    for (n, id) in original {
        let Some(lines) = groups.remove(&(n - 1)) else {
            continue;
        }; // structural blanks keep original only
        let parent = doc
            .get_object(id)?
            .as_dict()?
            .get(b"Parent")?
            .as_reference()?;
        let pages = page_groups(lines);
        let parts = pages.len();
        let mut new_pages = Vec::new();
        for (i, chunk) in pages.into_iter().enumerate() {
            let header = encode(&format!("Bản dịch tiếng Việt - Trang gốc {n}"));
            let footer = encode(&format!("Trang gốc {n} / Phần {}/{}", i + 1, parts));
            let mut content=format!("0.14 0.22 0.36 rg BT /FV 11 Tf 50 798 Td <{header}> Tj ET\n0.75 G 50 782 m 545 782 l S\n");
            let mut y = 759.;
            for line in chunk {
                if !line.text.is_empty() {
                    let hex = encode(&line.text);
                    if line.code {
                        content += &format!(
                            "0.94 0.95 0.97 rg 48 {} 499 {} re f\n",
                            y - 3.,
                            line.leading
                        );
                    }
                    content += &format!(
                        "0.08 0.12 0.19 rg BT /FV {} Tf 50 {} Td <{}> Tj ET\n",
                        line.size, y, hex
                    );
                }
                y -= line.leading;
            }
            content+=&format!("0.75 G 50 54 m 545 54 l S\n0.14 0.22 0.36 rg BT /FV 9 Tf 50 38 Td <{footer}> Tj ET\n");
            let stream = doc.add_object(Stream::new(dictionary! {}, content.into_bytes()));
            let page=doc.add_object(dictionary!{"Type"=>"Page","Parent"=>parent,"MediaBox"=>Object::Array(vec![0.into(),0.into(),595.into(),842.into()]),"Resources"=>dictionary!{"Font"=>dictionary!{"FV"=>font}},"Contents"=>stream});
            new_pages.push(page);
        }
        if let Some(&first) = new_pages.first() {
            let title = match headings.get(&(n - 1)) {
                Some(h) if !h.trim().is_empty() => format!("Trang gốc {n} - {h}"),
                _ => format!("Trang gốc {n}"),
            };
            targets.push((first, title));
        }
        let count = new_pages.len() as i64;
        let p = doc.get_object_mut(parent)?.as_dict_mut()?;
        let kids = p.get_mut(b"Kids")?.as_array_mut()?;
        let pos = kids
            .iter()
            .position(|x| x.as_reference().ok() == Some(id))
            .ok_or_else(|| anyhow!("Missing original page"))?;
        kids.splice(
            pos + 1..pos + 1,
            new_pages.into_iter().map(Object::Reference),
        );
        let mut ancestor = Some(parent);
        let mut visited = std::collections::BTreeSet::new();
        while let Some(a) = ancestor {
            if !visited.insert(a) || visited.len() > 256 {
                bail!("Invalid cyclic PDF page tree");
            }
            let d = doc.get_object_mut(a)?.as_dict_mut()?;
            let old = d.get(b"Count")?.as_i64()?;
            d.set(
                "Count",
                old.checked_add(count)
                    .ok_or_else(|| anyhow!("PDF page count overflow"))?,
            );
            ancestor = d.get(b"Parent").ok().and_then(|x| x.as_reference().ok());
        }
    }
    append_outline(&mut doc, &targets)?;
    let temp = tempfile::NamedTempFile::new_in(root)?;
    doc.save(temp.path())?;
    temp.persist_noclobber(root.join("book_vi.pdf"))
        .map_err(|e| e.error)?;
    Ok(())
}

#[cfg(test)]
mod security_tests {
    use super::*;
    #[test]
    fn rejects_javascript() {
        let mut d = Document::with_version("1.5");
        d.add_object(dictionary! {"S"=>"JavaScript","JS"=>Object::string_literal("sample")});
        assert!(reject_active_content(&d).is_err());
    }
    #[test]
    fn accepts_plain_dictionary() {
        let mut d = Document::with_version("1.5");
        d.add_object(dictionary! {"Type"=>"Page"});
        assert!(reject_active_content(&d).is_ok());
    }
}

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
        let face = PdfFont::parse(&bytes).unwrap();
        let vietnamese: String = (0x1EA0..=0x1EF9)
            .map(|n| char::from_u32(n).unwrap())
            .collect();
        let corpus = format!(
            "Tiếng Việt: ăâđêôơư ĂÂĐÊÔƠƯ ÀÁẢÃẠ ỲÝỶỸỴ {vietnamese}\nBản dịch tiếng Việt - Trang gốc 123\n    let x = vec![1, 2, 3]; // giữ mã Rust\n"
        );
        let mut gids = BTreeMap::new();
        let mut glyphs = Vec::new();
        for c in corpus.chars().filter(|c| *c != '\n') {
            let id = face
                .glyph_index(c)
                .unwrap_or_else(|| panic!("missing glyph {c:?}"));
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
        assert!(doc
            .objects
            .values()
            .any(|o| matches!(o, Object::Stream(s) if s.content == bytes)));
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
        println!(
            "ABT-FONT-COVERAGE {} glyphs, embedded font {}",
            gids.len(),
            font_hash
        );
    }
}
