#![forbid(unsafe_code)]
// Linked by rustc against the actual candidate cargo compiler-artifact rlibs,
// without adding any dependency or workspace member to the resolved graph.
use iced_core::{text::Renderer, Font};
use iced_graphics::text::{cosmic_text, font_system};
use cosmic_text::{Attrs, Buffer, Family, Metrics, Shaping, SwashCache};

const CODES: [char; 7] = ['\u{e800}', '\u{e801}', '\u{e802}', '\u{e803}', '\u{e804}', '\u{e805}', '\u{f00c}'];

fn renderer<R: Renderer<Font=Font>>() {
    assert_eq!(R::ICON_FONT, Font::with_name("ABT UI Icons"));
    assert_eq!([R::ARROW_DOWN_ICON,R::ICED_LOGO,R::SCROLL_UP_ICON,
        R::SCROLL_DOWN_ICON,R::SCROLL_LEFT_ICON,R::SCROLL_RIGHT_ICON,R::CHECKMARK_ICON], CODES);
}

fn main() {
    renderer::<iced_tiny_skia::Renderer>();
    #[cfg(abt_gpu)]
    renderer::<iced_wgpu::Renderer>();
    let args: Vec<_> = std::env::args_os().collect();
    assert_eq!(args.len(),2);
    let bytes = std::fs::read(&args[1]).unwrap();
    assert!(bytes.len() < 128*1024);
    let mut guard = font_system().write().unwrap();
    let system = guard.raw();
    let id = system.db().query(&cosmic_text::fontdb::Query {
        families: &[cosmic_text::fontdb::Family::Name("ABT UI Icons")],
        ..Default::default()
    }).expect("replacement family is loaded");
    assert!(system.db().with_face_data(id, |data,index| data==bytes.as_slice() && index==0).unwrap());
    let mut cache = SwashCache::new();
    for size in [12.0,16.0,24.0,32.0,48.0] {
        for (i, code) in CODES.iter().enumerate() {
            let text=code.to_string();
            let mut buffer=Buffer::new(system,Metrics::new(size,size*1.5));
            buffer.set_size(system,Some(256.0),Some(128.0));
            buffer.set_text(system,&text,&Attrs::new().family(Family::Name("ABT UI Icons")),
                            Shaping::Advanced,None);
            buffer.shape_until_scroll(system,false);
            let glyphs:Vec<_>=buffer.layout_runs().flat_map(|run|run.glyphs.iter()).collect();
            assert_eq!(glyphs.len(),1);
            let g=glyphs[0];
            assert_eq!(g.font_id,id,"unexpected fallback for {code}");
            assert_eq!(usize::from(g.glyph_id),i+1);
            let image=cache.get_image_uncached(system,g.physical((0.0,0.0),1.0).cache_key)
                .expect("icon rasterization");
            assert!(image.placement.width>0 && image.placement.height>0 && image.data.iter().any(|&b|b>0));
        }
    }
    println!("ABT-ICON-RENDERER-GLYPHS-PASS 35 size/codepoint rasterizations gpu={}",cfg!(abt_gpu));
}
