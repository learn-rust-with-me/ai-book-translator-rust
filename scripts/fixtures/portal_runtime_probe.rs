//! CI-only protocol fixture for the real RFD and Mundy candidate libraries.
use iced::futures::StreamExt;
use mundy::{ColorScheme, Interest, Preferences};
use rfd::AsyncFileDialog;
use std::path::PathBuf;

fn main() {
    assert_eq!(std::env::var("ABT_ISOLATED_PORTAL_TEST").as_deref(), Ok("1"));
    let root = PathBuf::from(std::env::var_os("ABT_PORTAL_ROOT").unwrap()).join("files");
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        let dialog = || AsyncFileDialog::new().set_directory(&root);
        let one = dialog()
            .set_title("ABT pick one")
            .add_filter("PDF", &["pdf"])
            .pick_file()
            .await
            .expect("single pick returned no file");
        assert_eq!(one.path(), root.join("first book.pdf"));
        let multi = dialog()
            .set_title("ABT pick multiple")
            .add_filter("PDF", &["pdf"])
            .pick_files()
            .await
            .expect("multi pick returned no files");
        let paths: Vec<_> = multi.iter().map(|f| f.path().to_path_buf()).collect();
        assert_eq!(paths, vec![root.join("first book.pdf"), root.join("sách thử.pdf")]);
        let folder = dialog().set_title("ABT pick folder").pick_folder().await.unwrap();
        assert_eq!(folder.path(), root.join("selected folder"));
        let saved = dialog()
            .set_title("ABT save")
            .set_file_name("translated book.pdf")
            .add_filter("PDF", &["pdf"])
            .save_file()
            .await
            .unwrap();
        assert_eq!(saved.path(), root.join("translated book.pdf"));
        assert!(!saved.path().exists(), "dialog must not write the target");
        assert!(dialog().set_title("ABT cancel").pick_file().await.is_none());
        println!("ABT-RFD-PROTOCOL-PASS: single, multi, folder, save, cancel and UTF-8 paths");

        let mut prefs = Box::pin(Preferences::stream(Interest::ColorScheme));
        let first = prefs.next().await.expect("initial theme missing");
        assert_eq!(first.color_scheme, ColorScheme::Dark);
        let changed = prefs.next().await.expect("theme update missing");
        assert_eq!(changed.color_scheme, ColorScheme::Light);
        println!("ABT-MUNDY-PROTOCOL-PASS: initial nested dark variant and light change");
    });
}
