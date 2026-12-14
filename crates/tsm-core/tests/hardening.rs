//! Regressions from the security audit.

use tsm_core::model::*;
use tsm_core::project::ProjectManager;

fn site(dir: &std::path::Path) -> Project {
    Project { name: "s".into(), folder: dir.to_path_buf(), port: 8765, kind: ServerKind::StaticWebsite, ..Default::default() }
}

#[test]
fn settings_cannot_inject_into_hosts_or_leave_the_folder() {
    let tmp = tempfile::tempdir().unwrap();
    let m = ProjectManager::load(tmp.path().join("projects.json")).unwrap();
    for bad in ["google.com", "a.test\r\n6.6.6.6 bank.com", "a.test {\n}"] {
        assert!(m.validate(&Project { local_domain: Some(bad.into()), ..site(tmp.path()) }, None).is_err(), "{bad:?}");
    }
    for bad in ["..", "public/../..", r"C:\Windows", "/Users", r"\\srv\share", "C:x", "a\"\nrespond 200"] {
        assert!(m.validate(&Project { web_root: bad.into(), ..site(tmp.path()) }, None).is_err(), "{bad:?}");
    }
    for ok in ["", "public", "./public", "web/public", "โฟลเดอร์ เว็บ"] {
        m.validate(&Project { web_root: ok.into(), local_domain: Some("shop.test".into()), ..site(tmp.path()) }, None).expect(ok);
    }
}

#[test]
fn imported_profile_stays_private() {
    let tmp = tempfile::tempdir().unwrap();
    let m = ProjectManager::load(tmp.path().join("projects.json")).unwrap();
    let mut p = Project { bind: BindMode::Lan, internal: true, auto_start: true, local_domain: Some("shop.test".into()), ..site(tmp.path()) };
    p.hosting.exposure_consent = true;
    let file = tmp.path().join("x.tsmprofile.json");
    std::fs::write(&file, serde_json::json!({ "format": "tsm-profile/2", "exported_at": "", "project": p }).to_string()).unwrap();
    let got = m.import(&file).unwrap();
    assert_eq!(got.bind, BindMode::Localhost);
    assert!(!got.internal && !got.auto_start && !got.hosting.exposure_consent);
    assert_eq!(got.local_domain, None);
}

#[test]
fn sql_scripts_cannot_create_files_through_sqlite() {
    let tmp = tempfile::tempdir().unwrap();
    let db = tmp.path().join("site.sqlite");
    let evil = tmp.path().join("evil.php");
    let at = evil.display().to_string().replace('\\', "/");
    for sql in [
        format!("COMMIT; ATTACH DATABASE '{at}' AS e; CREATE TABLE e.t(x); BEGIN;"),
        format!("ATTACH '{at}' AS e; CREATE TABLE e.t(x);"),
        format!("COMMIT; VACUUM INTO '{at}'; BEGIN;"),
    ] {
        let script = tmp.path().join("s.sql");
        std::fs::write(&script, &sql).unwrap();
        assert!(tsm_core::database::sqlite::import_sql(&db, &script).is_err(), "{sql}");
        assert!(!evil.exists(), "{sql}");
    }
    // our own backup still works (it uses VACUUM INTO)
    tsm_core::database::sqlite::backup(&db, &tmp.path().join("b.sqlite")).unwrap();
}
