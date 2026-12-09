"""Disposable first-party font parser migration. Run only in a CI checkout."""
import os
import pathlib
import sys
import tomllib

assert os.environ.get("GITHUB_ACTIONS") == "true"
root = pathlib.Path.cwd()
assert root == pathlib.Path(os.environ["GITHUB_WORKSPACE"]).resolve()
temp = pathlib.Path(os.environ["RUNNER_TEMP"])
src = root / "src/pdf.rs"
manifest = root / "Cargo.toml"
lock = root / "Cargo.lock"
before = temp / "abt-font-before.lock"
fixture = (root / "scripts/fixtures/pdf_font_compatibility.rs").read_text(encoding="utf-8")
mode = sys.argv[1]
if mode == "baseline":
    assert not before.exists()
    before.write_bytes(lock.read_bytes())
    old = src.read_text(encoding="utf-8")
    assert "use ttf_parser::{Face, GlyphId};" in old
    assert "mod font_parser_compatibility_tests" not in old
    (temp / "abt-font-before.rs").write_text(old, encoding="utf-8", newline="\n")
    src.write_text(old + "\n" + fixture, encoding="utf-8", newline="\n")
elif mode == "candidate":
    assert lock.read_bytes() == before.read_bytes()
    old = (temp / "abt-font-before.rs").read_text(encoding="utf-8")
    assert src.read_text(encoding="utf-8") == old + "\n" + fixture
    text = manifest.read_text(encoding="utf-8")
    expected = tomllib.loads(text)
    assert expected["dependencies"]["ttf-parser"] == "0.25"
    assert "skrifa" not in expected["dependencies"]
    expected["dependencies"].pop("ttf-parser")
    expected["dependencies"]["skrifa"] = "=0.44.0"
    new = text.replace('ttf-parser = "0.25"', 'skrifa = "=0.44.0"')
    assert tomllib.loads(new) == expected
    manifest.write_text(new, encoding="utf-8", newline="\n")
    adapter = "use skrifa::{\n    charmap::Charmap,\n    instance::{LocationRef, Size},\n    metrics::GlyphMetrics,\n    raw::TableProvider,\n    FontRef, MetadataProvider,\n};\n\n#[derive(Clone, Copy)]\nstruct PdfGlyphId(u16);\n\n#[derive(Clone, Copy)]\nstruct PdfFontBounds {\n    x_min: i16,\n    y_min: i16,\n    x_max: i16,\n    y_max: i16,\n}\n\n/// Fontations-backed metrics in unscaled design units. The PDF encoder uses\n/// 16-bit TrueType glyph IDs and embeds the original font bytes, not outlines\n/// reconstructed by a new parser. Do not substitute .notdef for missing text.\nstruct PdfFont<'a> {\n    charmap: Charmap<'a>,\n    glyph_metrics: GlyphMetrics<'a>,\n    units: u16,\n    count: u16,\n    bounds: PdfFontBounds,\n    ascender: i16,\n    descender: i16,\n}\n\nimpl<'a> PdfFont<'a> {\n    fn parse(bytes: &'a [u8]) -> Result<Self> {\n        let font = FontRef::from_index(bytes, 0).map_err(|_| anyhow!(\"Invalid font\"))?;\n        let head = font.head().map_err(|_| anyhow!(\"Invalid font head\"))?;\n        font.hhea().map_err(|_| anyhow!(\"Invalid font horizontal header\"))?;\n        font.maxp().map_err(|_| anyhow!(\"Invalid font glyph count\"))?;\n        font.cmap().map_err(|_| anyhow!(\"Invalid font cmap\"))?;\n        font.hmtx().map_err(|_| anyhow!(\"Invalid font horizontal metrics\"))?;\n        if font.glyf().is_err() {\n            bail!(\"TrueType outlines required; use a TTF font\");\n        }\n        let units = head.units_per_em();\n        if !(16..=16384).contains(&units) {\n            bail!(\"Invalid font units per em\");\n        }\n        let metrics = font.metrics(Size::unscaled(), LocationRef::default());\n        if metrics.units_per_em != units || metrics.glyph_count == 0 {\n            bail!(\"Invalid font metrics\");\n        }\n        fn signed_metric(value: f32) -> Result<i16> {\n            if !value.is_finite()\n                || value < f32::from(i16::MIN)\n                || value > f32::from(i16::MAX)\n                || value.fract() != 0.0\n            {\n                bail!(\"Invalid integral font metric\");\n            }\n            Ok(value as i16)\n        }\n        let bounds = PdfFontBounds {\n            x_min: head.x_min(),\n            y_min: head.y_min(),\n            x_max: head.x_max(),\n            y_max: head.y_max(),\n        };\n        if bounds.x_min > bounds.x_max || bounds.y_min > bounds.y_max {\n            bail!(\"Invalid font bounding box\");\n        }\n        Ok(Self {\n            charmap: font.charmap(),\n            glyph_metrics: font.glyph_metrics(Size::unscaled(), LocationRef::default()),\n            units,\n            count: metrics.glyph_count,\n            bounds,\n            ascender: signed_metric(metrics.ascent)?,\n            descender: signed_metric(metrics.descent)?,\n        })\n    }\n\n    fn units_per_em(&self) -> u16 {\n        self.units\n    }\n\n    fn global_bounding_box(&self) -> PdfFontBounds {\n        self.bounds\n    }\n\n    fn ascender(&self) -> i16 {\n        self.ascender\n    }\n\n    fn descender(&self) -> i16 {\n        self.descender\n    }\n\n    fn glyph_index(&self, c: char) -> Option<PdfGlyphId> {\n        let id = u16::try_from(self.charmap.map(c)?.to_u32()).ok()?;\n        (id != 0 && id < self.count).then_some(PdfGlyphId(id))\n    }\n\n    fn glyph_hor_advance(&self, glyph: PdfGlyphId) -> Option<u16> {\n        if glyph.0 >= self.count {\n            return None;\n        }\n        let width = self\n            .glyph_metrics\n            .advance_width(skrifa::GlyphId::new(u32::from(glyph.0)))?;\n        (width.is_finite()\n            && width >= 0.0\n            && width <= f32::from(u16::MAX)\n            && width.fract() == 0.0)\n            .then_some(width as u16)\n    }\n}\n"
    assert old.count("use ttf_parser::{Face, GlyphId};") == 1
    patched = old.replace("use ttf_parser::{Face, GlyphId};", adapter.rstrip())
    # Preserve all existing PDF writing, CMap, wrapping and original-page logic.
    old_check = """    let f = Face::parse(bytes, 0).map_err(|_| anyhow!("Invalid font"))?;
    if f.tables().glyf.is_none() {
        bail!("TrueType outlines required; use a TTF font");
    }"""
    assert patched.count(old_check) == 1
    patched = patched.replace(old_check, "    let f = PdfFont::parse(bytes)?;")
    old_parse = 'Face::parse(&bytes, 0).map_err(|_| anyhow!("Invalid font"))?'
    assert patched.count(old_parse) == 1
    patched = patched.replace(old_parse, "PdfFont::parse(&bytes)?")
    assert patched.count("face: &Face<'_>") == 2
    patched = patched.replace("face: &Face<'_>", "face: &PdfFont<'_>")
    assert patched.count("face.glyph_hor_advance(GlyphId(*gid)).unwrap_or(units)") == 1
    patched = patched.replace(
        "face.glyph_hor_advance(GlyphId(*gid)).unwrap_or(units)",
        'face.glyph_hor_advance(PdfGlyphId(*gid)).ok_or_else(|| anyhow!("Invalid glyph advance"))?',
    )
    assert patched.count("face.glyph_hor_advance(gid).unwrap_or(face.units_per_em())") == 1
    patched = patched.replace(
        "face.glyph_hor_advance(gid).unwrap_or(face.units_per_em())",
        'face.glyph_hor_advance(gid).ok_or_else(|| anyhow!("Invalid glyph advance"))?',
    )
    fixture = fixture.replace('Face::parse(&bytes, 0).map_err(|_| anyhow!("Invalid font")).unwrap()', "PdfFont::parse(&bytes).unwrap()")
    assert "Face::parse" not in fixture and "ttf_parser::" not in patched
    src.write_text(patched + "\n" + fixture, encoding="utf-8", newline="\n")
else:
    raise SystemExit("expected baseline or candidate")
