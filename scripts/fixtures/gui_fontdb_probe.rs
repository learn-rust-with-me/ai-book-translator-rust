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
    let ttc_font = security_core::bounded_read(&root.join(filenames[0]), security_core::MAX_FONT).unwrap();
    check_ttc(&ttc_font);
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

// Construct a small TTC using a trusted runner TTF. Table offsets in TTC
// are absolute from the start of the collection, unlike standalone fonts.
fn collection(font: &[u8], count: usize, version2: bool, distinct: bool) -> Vec<u8> {
    assert!(count > 0 && count <= 257);
    let mut result = vec![0; 12 + 4 * count + if version2 { 12 } else { 0 }];
    result[..4].copy_from_slice(b"ttcf");
    let version: u32 = if version2 { 0x0002_0000 } else { 0x0001_0000 };
    result[4..8].copy_from_slice(&version.to_be_bytes());
    result[8..12].copy_from_slice(&u32::try_from(count).unwrap().to_be_bytes());
    let tables = usize::from(u16::from_be_bytes(font[4..6].try_into().unwrap()));
    assert!(12 + tables * 16 <= font.len());
    let mut start = 0usize;
    for index in 0..count {
        if index == 0 || distinct {
            while result.len() % 4 != 0 {
                result.push(0);
            }
            start = result.len();
            result.extend_from_slice(font);
            for i in 0..tables {
                let field = 12 + 16 * i + 8;
                let offset = u32::from_be_bytes(font[field..field + 4].try_into().unwrap());
                let absolute = offset.checked_add(u32::try_from(start).unwrap()).unwrap();
                result[start + field..start + field + 4]
                    .copy_from_slice(&absolute.to_be_bytes());
            }
        }
        let field = 12 + 4 * index;
        result[field..field + 4].copy_from_slice(&u32::try_from(start).unwrap().to_be_bytes());
    }
    result
}

fn check_collection(data: &[u8], expected: usize, label: &str) {
    let mut memory = Database::new();
    memory.load_font_data(data.to_vec());
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("synthetic.ttc");
    std::fs::write(&path, data).unwrap();
    let mut file = Database::new();
    file.load_font_file(&path).unwrap();
    for (name, db) in [("memory", &memory), ("file", &file)] {
        let mut indices: Vec<_> = db.faces().map(|f| f.index).collect();
        indices.sort_unstable();
        assert_eq!(
            indices,
            (0..u32::try_from(expected).unwrap()).collect::<Vec<_>>(),
            "{label}: {name}"
        );
    }
}

fn check_ttc(font: &[u8]) {
    for version2 in [false, true] {
        let valid = collection(font, 2, version2, true);
        check_collection(&valid, 2, "valid two-face TTC");
    }
    if std::env::var("ABT_FONTDB_TTC_BOUNDS").as_deref() != Ok("1") {
        return;
    }
    // At the cap, exercise all iterations using shared synthetic offsets.
    // The over-limit test is bounded even if the guard is accidentally absent.
    check_collection(&collection(font, 256, false, false), 256, "at cap");
    check_collection(&collection(font, 257, false, false), 0, "over cap");
    let mut zero = b"ttcf\x00\x01\x00\x00\x00\x00\x00\x00".to_vec();
    check_collection(&zero, 0, "zero faces");
    zero[7] = 1;
    check_collection(&zero, 0, "invalid version");
    check_collection(b"ttcf\x00\x01\x00\x00\x00\x00\x00\x04", 0, "truncated offsets");
    check_collection(b"ttcf\x00\x02\x00\x00\x00\x00\x00\x01\x00\x00\x00\x10", 0, "truncated v2 header");
    let mut bad = collection(font, 2, false, true);
    bad[16..20].copy_from_slice(&u32::MAX.to_be_bytes());
    check_collection(&bad, 0, "reject collection before partial insertion");
    let mut inside_header = collection(font, 2, false, true);
    inside_header[16..20].copy_from_slice(&4u32.to_be_bytes());
    check_collection(&inside_header, 0, "offset inside TTC header");
    let mut wrong_version = collection(font, 2, false, true);
    wrong_version[4..8].copy_from_slice(&3u32.to_be_bytes());
    check_collection(&wrong_version, 0, "unsupported TTC version");
    println!("ABT-FONTDB-TTC-BOUNDS-PASS memory/file, v1/v2, 256/257, invalid headers and offsets");
}
