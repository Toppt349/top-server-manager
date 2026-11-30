//! A web server left running by an older app (or older rules) must be noticed.
mod common;
use common::*;
use tsm_core::model::*;

#[tokio::test]
async fn outdated_web_server_rules_are_detected() {
    let root = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let e = engine(root.path()).await;
    let mut p = test_project("Site", folder.path(), free_port(), &[]);
    p.kind = ServerKind::StaticWebsite;
    p.apache_compat = true;
    let p = e.projects.create(p).unwrap();
    let mut rec = tsm_core::process::ProcessRecord {
        project_id: p.id.clone(),
        unit: "caddy".into(),
        pid: 1,
        created: 1,
        exe: "caddy.exe".into(),
        job_name: None,
        log_file: root.path().join("x.log"),
        started_at: String::new(),
        app_version: env!("CARGO_PKG_VERSION").into(),
    };
    let dir = e.paths.generated_dir().join(&p.id);
    std::fs::create_dir_all(&dir).unwrap();
    assert!(e.rules_outdated(&p, &rec), "no Caddyfile to compare with");

    // what a running PHP site has on disk, FastCGI port included
    let extras = tsm_core::launcher::extras_for(&p, &e.paths, &mut vec![]);
    std::fs::write(dir.join("Caddyfile"), tsm_core::launcher::caddyfile_ext(&p, Some(9123), &extras)).unwrap();
    assert!(!e.rules_outdated(&p, &rec));

    rec.app_version = String::new(); // started by 2.0.7 or older
    assert!(e.rules_outdated(&p, &rec));
    rec.app_version = env!("CARGO_PKG_VERSION").into();

    std::fs::write(folder.path().join(".htaccess"), "RedirectMatch 403 /private\n").unwrap();
    assert!(e.rules_outdated(&p, &rec), ".htaccess changed since the start");
}
