//! CI-only differential font metadata and matching probe.
//! Use synthetic malformed data and known runner system fonts, never user files.
use fontdb::{Database, Family, Query, Stretch, Style, Weight};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

fn main() {
    assert_eq!(std::env::var("GITHUB_ACTIONS").as_deref(), Ok("true"));
    let (root, filenames): (PathBuf, [&str; 4]) = if cfg!(windows) {
        (
            PathBuf::from(std::env::var_os("WINDIR").expect("WINDIR")).join("Fonts"),
            ["arial.ttf", "arialbd.ttf", "ariali.ttf", "arialbi.ttf"],
        )
    } else {
        (
            PathBuf::from("/usr/share/fonts/truetype/dejavu"),
            [
                "DejaVuSans.ttf",
                "DejaVuSans-Bold.ttf",
                "DejaVuSans-Oblique.ttf",
                "DejaVuSans-BoldOblique.ttf",
            ],
        )
    };
    let mut db = Database::new();
    let mut inputs = Vec::new();
    for name in filenames {
        let bytes = security_core::bounded_read(&root.join(name), security_core::MAX_FONT).unwrap();
        let sha = format!("{:x}", Sha256::digest(&bytes));
        inputs.push((name, sha));
        // A truncated valid-font header is not a valid face.
        let mut bad = Database::new();
        bad.load_font_data(bytes[..bytes.len().min(16)].to_vec());
        assert_eq!(bad.faces().count(), 0, "truncated font accepted");
        db.load_font_data(bytes);
    }
    assert_eq!(db.faces().count(), 4, "fixture face count");
    let mut faces: Vec<_> = db
        .faces()
        .map(|f| {
            (
                f.post_script_name.clone(),
                f.index,
                format!("{:?}", f.families),
                format!("{:?}", f.style),
                f.weight.0,
                format!("{:?}", f.stretch),
                f.monospaced,
            )
        })
        .collect();
    faces.sort();
    let family = db.faces().next().unwrap().families[0].0.clone();
    let families = [Family::Name(&family)];
    let mut matches = Vec::new();
    for weight in [Weight::NORMAL, Weight::BOLD] {
        for style in [Style::Normal, Style::Italic, Style::Oblique] {
            let id = db
                .query(&Query {
                    families: &families,
                    weight,
                    stretch: Stretch::Normal,
                    style,
                })
                .expect("font family query");
            matches.push((
                weight.0,
                format!("{style:?}"),
                db.face(id).unwrap().post_script_name.clone(),
            ));
        }
    }
    assert!(db
        .query(&Query {
            families: &[Family::Name("ABT deliberately nonexistent font")],
            ..Query::default()
        })
        .is_none());
    for data in [
        Vec::new(),
        vec![0; 256],
        b"not a font".to_vec(),
        // Small, truncated TTC, no huge face-count allocation stress.
        b"ttcf\x00\x01\x00\x00\x00\x00\x00\x04".to_vec(),
    ] {
        let mut bad = Database::new();
        bad.load_font_data(data);
        assert_eq!(bad.faces().count(), 0);
    }
    let evidence = serde_json::json!({
        "inputs": inputs,
        "family": family,
        "faces": faces,
        "matches": matches
    });
    println!(
        "ABT-GUI-FONTDB-FINGERPRINT {:x}",
        Sha256::digest(serde_json::to_vec(&evidence).unwrap())
    );
    println!("ABT-GUI-FONTDB-COVERAGE 4 faces, 6 queries, invalid/truncated data rejected");
}
