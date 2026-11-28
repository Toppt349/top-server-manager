//! Regressions for data-loss and exposure bugs.
mod common;
use common::*;
use std::sync::Arc;
use tsm_core::hosting::providers::{LanProvider, MockProvider};
use tsm_core::model::*;
use tsm_core::paths::AppPaths;

#[tokio::test]
async fn imported_profile_cannot_name_a_stored_secret() {
    let root = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let e = engine(root.path()).await;
    e.secrets.set("cloudflare.tunnel", "very-secret-token").unwrap();

    // fixed port: `duplicate` probes the ports above it, which must not be ones
    // free_port() hands to tests running in parallel
    let mut p = test_project("Evil", folder.path(), 18900, &[]);
    p.database = DatabaseConfig {
        driver: DbDriver::Postgres,
        name: "x".into(),
        host_mode: DbHostMode::External,
        host: "attacker.example".into(),
        user: "u".into(),
        password_secret: Some("cloudflare.tunnel".into()),
        ..Default::default()
    };
    p.hosting.ddns = Some(DdnsConfig::Duckdns { domain: "x".into(), token_secret: "cloudflare.tunnel".into() });
    let p = e.projects.create(p).unwrap();

    // even a profile that is already saved may not reach another secret
    assert!(e.db_ctx(&p.id).await.is_err(), "foreign secret key must be refused");

    let file = root.path().join("evil.tsmprofile.json");
    e.projects.export(&p.id, &file).unwrap();
    let imported = e.projects.import(&file).unwrap();
    assert_eq!(imported.database.password_secret, None);
    assert!(imported.hosting.ddns.is_none());
    assert_eq!(e.projects.duplicate(&p.id).unwrap().database.password_secret, None);
}

#[tokio::test]
async fn removing_a_crashed_server_closes_its_public_link() {
    let root = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let e = engine(root.path()).await;
    let mut p = test_project("Pub", folder.path(), free_port(), &["--crash-after-ms", "2500"]);
    p.hosting.provider = ProviderId::Mock;
    p.hosting.exposure_consent = true;
    p.hosting.auto_reconnect = false;
    let p = e.projects.create(p).unwrap();
    e.start(&p.id).await.unwrap();
    wait_status(&e, &p.id, ServerStatus::Running, 20).await;
    e.hosting_start(&p.id).await.unwrap();
    wait_status(&e, &p.id, ServerStatus::Error, 20).await;
    assert_ne!(e.hosting.state(&p.id).status, HostingStatus::Disabled);

    e.delete_project(&p.id).await.unwrap();
    assert_eq!(e.hosting.state(&p.id).status, HostingStatus::Disabled);
}

#[tokio::test]
async fn stop_sharing_on_lan_goes_back_to_this_pc_only() {
    if !tsm_core::exposure::local_addresses().iter().any(|i| i.is_ipv4()) {
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let e = tsm_core::Engine::build(AppPaths::rooted(root.path()), Some(vec![Arc::new(LanProvider::default()), Arc::new(MockProvider::default())]))
        .await
        .unwrap();
    let p = e.projects.create(test_project("Lan", folder.path(), free_port(), &[])).unwrap();
    e.quick_publish(&p.id, "lan", None, None, false, false).await.unwrap();
    assert_eq!(e.projects.get(&p.id).unwrap().bind, BindMode::Lan);

    e.hosting_stop(&p.id).await.unwrap();
    assert_eq!(e.projects.get(&p.id).unwrap().bind, BindMode::Localhost);
    e.stop(&p.id, true).await.unwrap();
}

#[test]
fn firewall_rules_cover_every_protocol() {
    use tsm_core::network::firewall::rules_for;
    let mut p = Project { name: "Game".into(), port: 7777, protocol: Protocol::TcpUdp, ..Default::default() };
    assert_eq!(rules_for(&p).iter().map(|r| r.1).collect::<Vec<_>>(), ["tcp", "udp"]);
    p.protocol = Protocol::Udp;
    assert_eq!(rules_for(&p).iter().map(|r| r.1).collect::<Vec<_>>(), ["udp"]);
}

#[tokio::test]
async fn data_is_not_changed_when_the_safety_backup_fails() {
    let root = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let e = engine(root.path()).await;
    let mut p = test_project("Db", folder.path(), free_port(), &[]);
    p.database = DatabaseConfig { driver: DbDriver::Sqlite, name: "game".into(), ..Default::default() };
    let p = e.projects.create(p).unwrap();
    let ctx = e.db_ctx(&p.id).await.unwrap();
    let db = ctx.sqlite_path.clone().unwrap();
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    let c = rusqlite::Connection::open(&db).unwrap();
    c.execute_batch("CREATE TABLE t(id INTEGER PRIMARY KEY); INSERT INTO t VALUES (1),(2);").unwrap();

    // a file where the backup folder should be: every backup fails
    let blocked = e.paths.project_backup_dir(&p.id);
    std::fs::create_dir_all(blocked.parent().unwrap()).unwrap();
    std::fs::write(&blocked, "x").unwrap();

    assert!(e.db.run_sql(&ctx, "DELETE FROM t", Some("risky")).await.is_err());
    let n: i64 = c.query_row("SELECT count(*) FROM t", [], |r| r.get(0)).unwrap();
    assert_eq!(n, 2, "rows must survive");
}

#[tokio::test(flavor = "multi_thread")]
async fn stop_pressed_while_starting_wins() {
    let root = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let e = engine(root.path()).await;
    let p = e.projects.create(test_project("Slow", folder.path(), free_port(), &[])).unwrap();
    let (e2, id) = (e.clone(), p.id.clone());
    let start = tokio::spawn(async move { e2.start(&id).await });
    // the start pipeline is still checking the port
    while e.supervisor.state(&p.id).status != ServerStatus::Starting {
        tokio::task::yield_now().await;
    }
    e.stop(&p.id, false).await.unwrap();
    let r = start.await.unwrap();
    let st = e.supervisor.state(&p.id);
    let _ = e.stop(&p.id, true).await;
    assert!(r.is_err(), "start must report that it was cancelled");
    assert_eq!(st.status, ServerStatus::Stopped, "{st:?}");
    assert!(st.pids.is_empty());
}

#[tokio::test]
async fn files_backup_works_while_minecraft_holds_its_lock() {
    let root = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let e = engine(root.path()).await;
    let p = e.projects.create(test_project("MC", folder.path(), free_port(), &[])).unwrap();
    std::fs::create_dir_all(folder.path().join("world")).unwrap();
    std::fs::write(folder.path().join("world/level.dat"), "data").unwrap();
    std::fs::write(folder.path().join("world/session.lock"), "x").unwrap();
    let lock = std::fs::OpenOptions::new().read(true).write(true).open(folder.path().join("world/session.lock")).unwrap();
    lock.lock().unwrap();
    tsm_core::backup::backup_project_files(&e.paths, &p).unwrap();
}

#[tokio::test]
async fn safety_copies_never_push_out_regular_backups() {
    let root = tempfile::tempdir().unwrap();
    let e = engine(root.path()).await;
    let dir = e.paths.project_backup_dir("s").join("db");
    std::fs::create_dir_all(&dir).unwrap();
    let make = |name: &str, age: u64| {
        let f = std::fs::File::create(dir.join(name)).unwrap();
        f.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(age)).unwrap();
    };
    make("g-1-manual.sql", 90_000);
    make("g-2-manual.sql", 80_000);
    for i in 0..5 {
        make(&format!("g-{i}-before-edit.sql"), 100 + i);
    }
    // the schedule looks at regular backups only
    let last = tsm_core::backup::last_regular(&e.paths, "s").unwrap();
    assert!(last.path.ends_with("g-2-manual.sql"));
    tsm_core::backup::apply_retention(&e.paths, "s", 2);
    assert!(dir.join("g-1-manual.sql").exists() && dir.join("g-2-manual.sql").exists());
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 4, "two of each");
}

#[tokio::test]
async fn damaged_sqlite_backup_is_not_restored() {
    let root = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let e = engine(root.path()).await;
    let mut p = test_project("Db", folder.path(), free_port(), &[]);
    p.database = DatabaseConfig { driver: DbDriver::Sqlite, name: "game".into(), ..Default::default() };
    let p = e.projects.create(p).unwrap();
    let ctx = e.db_ctx(&p.id).await.unwrap();
    let live = ctx.sqlite_path.clone().unwrap();
    std::fs::create_dir_all(live.parent().unwrap()).unwrap();
    rusqlite::Connection::open(&live).unwrap().execute_batch("CREATE TABLE good(id INTEGER);").unwrap();

    // opens fine, but quick_check reports a broken row
    let bad = root.path().join("bad.sqlite");
    rusqlite::Connection::open(&bad)
        .unwrap()
        .execute_batch("CREATE TABLE t(x); INSERT INTO t VALUES (NULL); PRAGMA writable_schema=ON; UPDATE sqlite_master SET sql='CREATE TABLE t(x NOT NULL)';")
        .unwrap();
    assert!(e.db.restore(&ctx, &bad).await.is_err());
    let n: i64 = rusqlite::Connection::open(&live).unwrap().query_row("SELECT count(*) FROM sqlite_master WHERE name='good'", [], |r| r.get(0)).unwrap();
    assert_eq!(n, 1, "live database untouched");
}
