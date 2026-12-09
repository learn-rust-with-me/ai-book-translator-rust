//! Isolated Linux CI-only test of the verified upstream CSD title renderer.
//! This example uses trusted runner fonts, not book data or real user settings.
#![forbid(unsafe_code)]

use crossfont::{BitmapBuffer, FontDesc, GlyphKey, Rasterize, Rasterizer, Size, Slant, Style, Weight};
use sha2::{Digest, Sha256};
use tiny_skia::{Color, Pixmap};

#[path = "abt_csd_title_probe_support/mod.rs"]
mod title;

fn fingerprint(pixmap: &Pixmap) -> (u32, u32, String) {
    let (w, h) = (pixmap.width(), pixmap.height());
    assert!((1..=4096).contains(&w) && (1..=256).contains(&h));
    assert_eq!(pixmap.data().len(), (w as usize) * (h as usize) * 4);
    assert!(pixmap.data().chunks_exact(4).any(|p| p[3] > 0));
    (w, h, format!("{:x}", Sha256::digest(pixmap.data())))
}

fn main() {
    assert_eq!(std::env::var("GITHUB_ACTIONS").as_deref(), Ok("true"));
    let mut rasterizer = Rasterizer::new().unwrap();
    let mut count = 0;
    for scale in [1.0, 2.0] {
        let size = Size::new(12.0 * scale);
        let desc = FontDesc::new("DejaVu Sans", Style::Description {
            slant: Slant::Normal,
            weight: Weight::Normal,
        });
        let font_key = rasterizer.load_font(&desc, size).unwrap();
        let letters = ('\u{1ea0}'..='\u{1ef9}').chain("ĂăÂâÊêÔôƠơƯưĐđ".chars());
        for character in letters {
            let glyph = rasterizer.get_glyph(GlyphKey { character, font_key, size })
                .unwrap_or_else(|err| panic!("required glyph U+{:04X}: {err}", character as u32));
            assert_eq!(glyph.character, character);
            assert!((1..=256).contains(&glyph.width) && (1..=256).contains(&glyph.height));
            let pixels = (glyph.width as usize) * (glyph.height as usize);
            let (bytes, channels) = match &glyph.buffer {
                BitmapBuffer::Rgb(v) => (v, 3),
                BitmapBuffer::Rgba(v) => (v, 4),
            };
            assert_eq!(bytes.len(), pixels * channels);
            assert!(bytes.iter().any(|&b| b != 0));
            assert!(glyph.advance.0 > 0);
            count += 1;
        }
        let metrics = rasterizer.metrics(font_key, size).unwrap();
        assert!(metrics.line_height.is_finite() && metrics.line_height > 0.0);
        assert!(metrics.average_advance.is_finite() && metrics.average_advance > 0.0);
    }
    assert_eq!(count, 208);
    println!("ABT-CROSSFONT-VIETNAMESE-GLYPHS-PASS {count}");

    let mut title = title::crossfont_renderer::CrossfontTitleText::new(
        Color::from_rgba8(20, 20, 20, 255),
    ).unwrap();
    title.update_title("AI Book Translator");
    let ascii = fingerprint(title.pixmap().unwrap());
    title.update_title("Dịch sách tiếng Việt — Nguyễn");
    let vi = fingerprint(title.pixmap().unwrap());
    assert_ne!(ascii.2, vi.2);
    title.update_scale(2);
    let scaled = fingerprint(title.pixmap().unwrap());
    assert!(scaled.0 > vi.0 && scaled.1 > vi.1);
    title.update_color(Color::from_rgba8(170, 40, 40, 255));
    let colored = fingerprint(title.pixmap().unwrap());
    assert_eq!((colored.0, colored.1), (scaled.0, scaled.1));
    assert_ne!(colored.2, scaled.2);
    title.update_title("");
    assert!(title.pixmap().is_none());
    println!("ABT-CROSSFONT-CSD-PIXMAP-PASS {:?} {:?} {:?} {:?}", ascii, vi, scaled, colored);
}
