//! Folders and single files with HTML pages of any name become websites.
mod common;
use common::*;
use tsm_core::model::*;

fn site(files: &[&str]) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    for f in files {
        let p = d.path().join(f);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, "<h1>hi</h1>").unwrap();
    }
    d
}

#[tokio::test]
async fn html_pages_of_any_name_are_detected() {
    let root = tempfile::tempdir().unwrap();
    let e = engine(root.path()).await;
    let check = |files: &[&str], web_root: &str, index: &str| {
        let d = site(files);
        let r = e.inspect_folder(d.path());
        assert_eq!(r.kind, Some(ServerKind::StaticWebsite), "{files:?}: {:?}", r.notes);
        assert_eq!((r.web_root.as_str(), r.index_file.as_str()), (web_root, index), "{files:?}");
    };
    check(&["index.html", "app.js"], "", "");
    check(&["Index.HTM"], "", "index.htm");
    check(&["dist/index.html"], "dist", "");
    check(&["about.html", "home.html"], "", "home.html");
    check(&["หน้า ของฉัน.html"], "", "หน้า ของฉัน.html");
}

#[tokio::test]
async fn a_single_file_can_be_picked() {
    let root = tempfile::tempdir().unwrap();
    let e = engine(root.path()).await;
    let d = site(&["index.html", "my page.html"]);
    let p = e.create_from_folder(d.path().join("my page.html"), None).unwrap();
    assert_eq!(p.kind, ServerKind::StaticWebsite);
    assert_eq!(p.folder, d.path());
    assert_eq!(p.index_file, "my page.html");
    assert!(e.inspect_folder(d.path()).already_added.is_some());

    for name in ["../x.html", "a\".html", "{env.X}.html", "x.php"] {
        let mut bad = p.clone();
        bad.index_file = name.into();
        assert!(e.projects.update(bad).is_err(), "{name}");
    }
}

#[test]
fn personal_folders_are_refused() {
    use tsm_core::html::is_personal_folder;
    assert!(is_personal_folder(std::path::Path::new("D:\\")));
    for d in [dirs::home_dir(), dirs::download_dir(), dirs::desktop_dir()].into_iter().flatten() {
        assert!(is_personal_folder(&d), "{d:?}");
        assert!(!is_personal_folder(&d.join("my-site")));
    }
}
