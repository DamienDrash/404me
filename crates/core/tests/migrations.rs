//! Release criterion A4: an old database opens with the current code without data loss.
//!
//! Old databases are built at runtime from the real migration SQL (`store::MIGRATIONS`)
//! exactly as an older release left them (SQLCipher key, WAL, `PRAGMA user_version`),
//! so no binary fixture has to track SQLCipher or key format changes.
//! All data below is fake.
//!
//! Adding a migration? `every_migration_is_covered` fails until you
//!  1. add checks for the new version to `assert_current_schema_features`,
//!  2. add data that only exists from the new version on (if any) to the fill helpers,
//!  3. bump `COVERED_SCHEMA_VERSION`.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};

use rusqlite::Connection;
use rusqlite::types::ValueRef;
use sha2::{Digest, Sha256};

use four04me_core::Engine;
use four04me_core::Error;
use four04me_core::catalog::Catalog;
use four04me_core::engine::CreateOptions;
use four04me_core::paths::Paths;
use four04me_core::store::{MIGRATIONS, SCHEMA_VERSION, Store};

/// Highest schema version whose specifics this file checks. Bump only together with
/// new checks in `assert_current_schema_features`.
const COVERED_SCHEMA_VERSION: i64 = 3;

const KEY: [u8; 32] = [0x42; 32];
const WRONG_KEY: [u8; 32] = [0x24; 32];

// ------------------------------------------------------------------ helpers

fn raw(path: &Path, key: &[u8; 32]) -> Connection {
    let c = Connection::open(path).unwrap();
    c.pragma_update(None, "key", format!("x'{}'", hex::encode(key)))
        .unwrap();
    c
}

fn user_version(path: &Path) -> i64 {
    raw(path, &KEY)
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .unwrap()
}

/// Create a database at schema `version` the way the release with that schema did.
fn build_at(path: &Path, version: i64) {
    let c = raw(path, &KEY);
    c.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;")
        .unwrap();
    for sql in &MIGRATIONS[..version as usize] {
        c.execute_batch(sql).unwrap();
    }
    c.pragma_update(None, "user_version", version).unwrap();
}

const EML_SENT: &[u8] = b"From: Erika Mustermann <erika@example.org>\r\nTo: datenschutz@beispiel.example\r\n\
Subject: Widerspruch und L\xc3\xb6schung [404ME-TEST0001]\r\nMessage-ID: <test-0001@404me.invalid>\r\n\r\n\
Sehr geehrte Damen und Herren,\r\n...\r\n";
/// Binary content (not UTF-8) as a scanned letter would be.
const SCAN: &[u8] = &[0x25, 0x50, 0x44, 0x46, 0x2d, 0x00, 0xff, 0xfe, 0x80, 0x0a, 0x00, 0x01];

/// Realistic (fake) data in every v1 table, inserted with v1 columns only and in the
/// text formats v1 wrote. Legacy evidence lives as plain files below `evidence/`.
fn fill_v1(path: &Path, root: &Path) {
    let c = raw(path, &KEY);
    c.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    // Older profile shape without language / letter_language / agent (serde defaults).
    let p1 = r#"{"id":"p-0001","full_name":"Erika Mustermann","address":"Musterstr. 1, 12345 Köln","previous_addresses":["Altweg 2, 50667 Köln"],"emails":["erika@example.org"],"phones":["+49 221 0000000"],"birthdate":"1970-01-01","country":"de","region":"nw"}"#;
    let p2 = r#"{"id":"p-0002","full_name":"Max Mustermann","address":"Beispielweg 3, 10115 Berlin","previous_addresses":[],"emails":["max@example.org"],"phones":[],"birthdate":null,"country":"de","region":"be","language":"en","letter_language":"de","agent":{"name":"Verein Beispiel e.V.","address":"Vereinsweg 9, 10115 Berlin","email":"hilfe@verein.example"}}"#;
    c.execute(
        "INSERT INTO profiles(id, data, created_at) VALUES ('p-0001', ?1, '2026-08-01T09:00:00+00:00'),
                                                          ('p-0002', ?2, '2026-08-02T09:00:00.123456789+00:00')",
        [p1, p2],
    )
    .unwrap();
    c.execute_batch(
        r#"
INSERT INTO requests(id, reference, profile_id, broker_id, kind, channel, status, subject, body, recipient,
  created_at, sent_at, message_id, deadline_at, extended_until, parent_id, status_changed_at) VALUES
 ('r-0001','404ME-TEST0001','p-0001','beispiel-adress','bundle','smtp','sent',
  'Widerspruch und Löschung [404ME-TEST0001]', 'Sehr geehrte Damen und Herren,
nach Art. 21 Abs. 2 DSGVO …', 'datenschutz@beispiel.example',
  '2026-09-01T08:00:00+00:00','2026-09-01T08:30:00.5+00:00','<test-0001@404me.invalid>',
  '2026-10-01T08:30:00+00:00',NULL,NULL,'2026-09-01T08:30:00.5+00:00'),
 ('r-0002','404ME-TEST0002','p-0001','beispiel-adress','reminder','draft','sent',
  'Erinnerung [404ME-TEST0001]','Erinnerung an unser Schreiben vom 01.09.2026.','datenschutz@beispiel.example',
  '2026-10-10T08:00:00+00:00','2026-10-10T09:00:00+00:00',NULL,NULL,NULL,'r-0001','2026-10-10T09:00:00+00:00'),
 ('r-0003','404ME-TEST0003','p-0002','beispiel-auskunft','access','letter','completed',
  'Auskunft nach Art. 15 DSGVO','Bitte erteilen Sie Auskunft …',NULL,
  '2026-07-01T08:00:00+00:00','2026-07-02T08:00:00+00:00',NULL,'2026-08-02T08:00:00+00:00',
  '2026-10-02T08:00:00+00:00',NULL,'2026-09-15T12:00:00+00:00'),
 ('r-0004','404ME-TEST0004','p-0002','beispiel-adress','bundle','draft','draft',
  'Widerspruch [404ME-TEST0004]','Entwurf','datenschutz@beispiel.example',
  '2026-11-01T08:00:00+00:00',NULL,NULL,NULL,NULL,NULL,'2026-11-01T08:00:00+00:00');
INSERT INTO events(request_id, at, kind, payload) VALUES
 ('r-0001','2026-09-01T08:00:00+00:00','created','{"kind":"bundle"}'),
 ('r-0001','2026-09-01T08:30:00+00:00','sent','{"channel":"smtp","to":"datenschutz@beispiel.example"}'),
 ('r-0001','2026-09-20T10:00:00+00:00','note','{"text":"Telefonat – Rückruf zugesagt ✓"}'),
 ('r-0003','2026-08-10T10:00:00+00:00','extended','{"until":"2026-10-02T08:00:00+00:00"}'),
 ('r-0003','2026-09-15T12:00:00+00:00','status','{"from":"sent","to":"completed"}'),
 ('r-0004','2026-11-01T08:00:00+00:00','created','{}');
INSERT INTO findings(id, profile_id, broker_id, at, url, snippet_hash, after_request_id) VALUES
 ('f-0001','p-0001','beispiel-adress','2026-11-20T07:00:00+00:00','https://beispiel.example/person/123','ab12cd34','r-0001'),
 ('f-0002','p-0002','beispiel-auskunft','2026-06-01T07:00:00+00:00','https://auskunft.example/?q=max',
  'ef56ab78',NULL);
INSERT INTO settings(key, value) VALUES
 ('mail','{"from_name":"Erika Mustermann","from_email":"erika@example.org","smtp_host":"smtp.example.org","smtp_port":587,"smtp_security":"starttls","username":"erika@example.org","imap_host":"imap.example.org","imap_port":993,"max_per_hour":20}'),
 ('imap-seen','[101,102]'),
 ('search-last:beispiel-adress','2026-11-20T07:00:00+00:00');
"#,
    )
    .unwrap();
    // v1 evidence: metadata in the database, content as a file at evidence/<path>.
    for (id, req, kind, rel, bytes, at) in [
        (
            "e-0001",
            "r-0001",
            "mail_sent",
            "r-0001/404ME-TEST0001.eml",
            EML_SENT,
            "2026-09-01T08:30:01+00:00",
        ),
        (
            "e-0002",
            "r-0003",
            "letter_scan",
            "r-0003/scan.pdf",
            SCAN,
            "2026-09-15T12:00:00+00:00",
        ),
    ] {
        let file = root.join("evidence").join(rel);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, bytes).unwrap();
        c.execute(
            "INSERT INTO evidence(id, request_id, kind, path, sha256, at) VALUES (?1,?2,?3,?4,?5,?6)",
            [id, req, kind, rel, &hex::encode(Sha256::digest(bytes)), at],
        )
        .unwrap();
    }
}

type Table = (Vec<String>, Vec<Vec<String>>);

/// Every user table: column names and all rows (by rowid) with exact, typed values.
fn dump(path: &Path) -> BTreeMap<String, Table> {
    let c = raw(path, &KEY);
    let names: Vec<String> = c
        .prepare("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    let mut out = BTreeMap::new();
    for t in names {
        let mut st = c.prepare(&format!("SELECT * FROM \"{t}\" ORDER BY rowid")).unwrap();
        let cols: Vec<String> = st.column_names().map(|s| s.to_string()).collect();
        let n = cols.len();
        let rows = st
            .query_map([], |r| {
                (0..n)
                    .map(|i| {
                        Ok(match r.get_ref(i)? {
                            ValueRef::Null => "NULL".to_string(),
                            ValueRef::Integer(v) => format!("i:{v}"),
                            ValueRef::Real(v) => format!("r:{v}"),
                            ValueRef::Text(v) => format!("t:{}", String::from_utf8_lossy(v)),
                            ValueRef::Blob(v) => format!("b:{}", hex::encode(v)),
                        })
                    })
                    .collect::<rusqlite::Result<Vec<_>>>()
            })
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        out.insert(t, (cols, rows));
    }
    out
}

/// Every row of `before` must exist unchanged in `after` (projected to the old columns).
/// With `allow_new_rows`, `after` may have more rows appended (normal use since).
fn assert_rows_kept(before: &BTreeMap<String, Table>, after: &BTreeMap<String, Table>, allow_new_rows: bool) {
    for (table, (cols, rows)) in before {
        let (acols, arows) = after
            .get(table)
            .unwrap_or_else(|| panic!("table {table} disappeared during migration"));
        let idx: Vec<usize> = cols
            .iter()
            .map(|c| {
                acols
                    .iter()
                    .position(|a| a == c)
                    .unwrap_or_else(|| panic!("column {table}.{c} disappeared during migration"))
            })
            .collect();
        let keep = if allow_new_rows {
            rows.len().min(arows.len())
        } else {
            arows.len()
        };
        let projected: Vec<Vec<String>> = arows[..keep]
            .iter()
            .map(|r| idx.iter().map(|&i| r[i].clone()).collect())
            .collect();
        assert_eq!(&projected, rows, "rows of table {table} changed during migration");
    }
}

fn assert_no_data_loss(before: &BTreeMap<String, Table>, after: &BTreeMap<String, Table>) {
    assert_rows_kept(before, after, false);
}

/// Logical schema: columns (name, type, notnull, default, pk) and indexes per table.
fn schema(path: &Path) -> Vec<String> {
    let c = raw(path, &KEY);
    let mut out = Vec::new();
    let tables: Vec<String> = c
        .prepare("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    for t in tables {
        let mut st = c.prepare(&format!("PRAGMA table_info(\"{t}\")")).unwrap();
        let cols = st
            .query_map([], |r| {
                Ok(format!(
                    "{t}.{} {} notnull={} default={:?} pk={}",
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, i64>(3)?,
                    r.get::<_, Option<String>>(4)?,
                    r.get::<_, i64>(5)?
                ))
            })
            .unwrap();
        for col in cols {
            out.push(col.unwrap());
        }
    }
    let mut st = c
        .prepare("SELECT name, tbl_name, sql FROM sqlite_master WHERE type='index' ORDER BY name")
        .unwrap();
    for i in st
        .query_map([], |r| {
            Ok(format!(
                "index {} on {}: {:?}",
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<String>>(2)?
            ))
        })
        .unwrap()
    {
        out.push(i.unwrap());
    }
    out
}

/// Version-specific checks of the newest schema. Extend when adding a migration.
fn assert_current_schema_features(path: &Path) {
    let s = schema(path);
    // v2: evidence content inside the encrypted database.
    assert!(
        s.iter().any(|c| c.starts_with("evidence.data BLOB")),
        "v2 column evidence.data missing: {s:#?}"
    );
    // v3: data leaks per person and whom to write to about a leak.
    for col in [
        "leaks.id TEXT",
        "leaks.profile_id TEXT notnull=1",
        "leaks.breach TEXT notnull=1",
        "leaks.data TEXT notnull=1",
        "leaks.found_at TEXT notnull=1",
        "leak_controllers.breach TEXT",
        "leak_controllers.data TEXT notnull=1",
    ] {
        assert!(s.iter().any(|c| c.starts_with(col)), "v3 column {col} missing: {s:#?}");
    }
}

fn catalog() -> Catalog {
    Catalog::load_dir(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/catalog")).unwrap()
}

fn engine_at(root: &Path) -> Engine {
    let paths = Paths::at(root.to_path_buf());
    let store = Store::open(&paths.db(), &KEY).unwrap();
    Engine::with_parts(store, catalog(), paths).unwrap()
}

fn file_hashes(dir: &Path) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for e in std::fs::read_dir(dir).unwrap() {
        let e = e.unwrap();
        if e.file_type().unwrap().is_file() {
            out.insert(
                e.file_name().to_string_lossy().to_string(),
                hex::encode(Sha256::digest(std::fs::read(e.path()).unwrap())),
            );
        }
    }
    out
}

// ------------------------------------------------------------------ tests

#[test]
fn every_migration_is_covered() {
    assert_eq!(
        MIGRATIONS.len() as i64,
        SCHEMA_VERSION,
        "SCHEMA_VERSION must equal the number of entries in store::MIGRATIONS"
    );
    assert_eq!(
        SCHEMA_VERSION, COVERED_SCHEMA_VERSION,
        "store.rs is at schema v{SCHEMA_VERSION} but tests/migrations.rs only covers up to v{COVERED_SCHEMA_VERSION}: \
         add checks for the new migration to `assert_current_schema_features` (and data for new tables/columns), \
         then bump COVERED_SCHEMA_VERSION"
    );
}

#[test]
fn v1_database_upgrades_without_data_loss() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let db = Paths::at(root.to_path_buf()).db();
    build_at(&db, 1);
    fill_v1(&db, root);
    let before = dump(&db);
    assert_eq!(user_version(&db), 1);

    let e = engine_at(root);

    // Migrated to the newest version, identical schema to a fresh install.
    assert_eq!(user_version(&db), SCHEMA_VERSION);
    assert_current_schema_features(&db);
    let fresh = dir.path().join("fresh.db");
    drop(Store::open(&fresh, &KEY).unwrap());
    assert_eq!(
        schema(&db),
        schema(&fresh),
        "upgraded schema differs from a fresh install"
    );

    // Every row unchanged; new columns are empty for old rows.
    let after = dump(&db);
    assert_no_data_loss(&before, &after);
    let (cols, rows) = &after["evidence"];
    let data = cols.iter().position(|c| c == "data").unwrap();
    assert!(rows.iter().all(|r| r[data] == "NULL"));

    // Typed reads work on old rows.
    let profiles = e.store.profiles().unwrap();
    assert_eq!(profiles.len(), 2);
    assert_eq!(profiles[0].full_name, "Erika Mustermann");
    assert_eq!(
        profiles[0].language, "de",
        "serde default for profiles written before `language`"
    );
    assert_eq!(profiles[1].agent.as_ref().unwrap().name, "Verein Beispiel e.V.");
    assert_eq!(e.store.requests().unwrap().len(), 4);
    let r1 = e.store.request("404ME-TEST0001").unwrap();
    assert_eq!(r1.message_id.as_deref(), Some("<test-0001@404me.invalid>"));
    assert_eq!(r1.sent_at.unwrap().to_rfc3339(), "2026-09-01T08:30:00.500+00:00");
    assert_eq!(
        e.store.by_message_id("<test-0001@404me.invalid>").unwrap().unwrap().id,
        "r-0001"
    );
    assert_eq!(e.store.children("r-0001").unwrap().len(), 1);
    let ev = e.store.events("r-0001").unwrap();
    assert_eq!(ev.len(), 3);
    assert_eq!(ev[2].payload["text"], "Telefonat – Rückruf zugesagt ✓");
    assert_eq!(
        e.store.findings("p-0001", "beispiel-adress").unwrap()[0]
            .after_request_id
            .as_deref(),
        Some("r-0001")
    );
    assert_eq!(e.store.findings("p-0002", "beispiel-auskunft").unwrap().len(), 1);
    assert_eq!(e.mail_config().unwrap().unwrap().smtp_host, "smtp.example.org");

    // Legacy evidence (files) still readable and intact after the v2 change.
    for (req, expected) in [("r-0001", EML_SENT), ("r-0003", SCAN)] {
        let items = e.store.evidence(req).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(e.store.evidence_data(&items[0].id).unwrap(), None);
        let bytes = e.evidence_bytes(&items[0]).unwrap();
        assert_eq!(bytes, expected);
        assert_eq!(hex::encode(Sha256::digest(&bytes)), items[0].sha256);
    }

    // Normal operations on the upgraded database.
    let s = e.summaries(None, "de").unwrap();
    assert_eq!(s.len(), 3, "primary cases r-0001, r-0003, r-0004");
    assert!(s.iter().any(|c| c.case.id == "r-0001" && c.due.is_some()));
    let new = e
        .create_request("p-0001", "beispiel-auskunft", &CreateOptions::default())
        .unwrap();
    assert_eq!(e.summaries(None, "de").unwrap().len(), 4);
    assert!(new.body.len() > 10);
    // Mixed evidence: legacy file + new in-database item in one dossier.
    let added = e
        .attach_file("r-0001", "mail_received", "reply.eml", b"From: x\r\n\r\nOK")
        .unwrap();
    assert_eq!(
        e.store.evidence_data(&added.id).unwrap().as_deref(),
        Some(&b"From: x\r\n\r\nOK"[..])
    );
    let zip_path = e.export_dossier("r-0001").unwrap();
    let mut zip = zip::ZipArchive::new(std::fs::File::open(zip_path).unwrap()).unwrap();
    let mut got = Vec::new();
    zip.by_name("evidence/404ME-TEST0001.eml")
        .unwrap()
        .read_to_end(&mut got)
        .unwrap();
    assert_eq!(got, EML_SENT);
    assert!(zip.by_name("evidence/reply.eml").is_ok());

    // v3: leaks can be recorded for people created before leaks existed, and go with them.
    std::fs::write(
        root.join("breaches.json"),
        r#"{"fetched_at":"2026-12-01T00:00:00Z","breaches":[{"Name":"Adobe","Title":"Adobe","Domain":"adobe.com",
        "BreachDate":"2013-10-04","AddedDate":"2013-12-04T00:00:00Z","PwnCount":1,"Description":"",
        "DataClasses":["Email addresses","Passwords"],"IsVerified":true}]}"#,
    )
    .unwrap();
    let found = e.check_leaks_by_domain("p-0002", &["adobe.com".into()]).unwrap();
    assert_eq!(found.found.len(), 1);
    assert_eq!(e.leak_views(Some("p-0002"), "de").unwrap()[0].title, "Adobe");
    drop(e);

    // Still opens after the session (and old rows are still there).
    assert_rows_kept(&before, &dump(&db), true);
    drop(engine_at(root));
}

#[test]
fn every_older_version_upgrades() {
    for v in 0..SCHEMA_VERSION {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("404me.db");
        build_at(&db, v);
        if v >= 1 {
            fill_v1(&db, dir.path());
        }
        let before = dump(&db);
        drop(Store::open(&db, &KEY).unwrap_or_else(|e| panic!("v{v} database does not open: {}", e.kind())));
        assert_eq!(
            user_version(&db),
            SCHEMA_VERSION,
            "v{v} not migrated to the newest version"
        );
        assert_current_schema_features(&db);
        assert_no_data_loss(&before, &dump(&db));
    }
}

#[test]
fn opening_a_current_database_is_a_no_op() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("404me.db");
    build_at(&db, 1);
    fill_v1(&db, dir.path());
    drop(Store::open(&db, &KEY).unwrap());
    let (schema1, data1) = (schema(&db), dump(&db));
    for _ in 0..2 {
        drop(Store::open(&db, &KEY).unwrap());
        assert_eq!(user_version(&db), SCHEMA_VERSION);
        assert_eq!(schema(&db), schema1);
        assert_eq!(dump(&db), data1);
    }
}

#[test]
fn wrong_key_fails_cleanly_and_leaves_file_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("404me.db");
    // An old (v1) database: a wrong key must not start the migration either.
    build_at(&db, 1);
    fill_v1(&db, dir.path());
    let before_files = file_hashes(dir.path());
    let before = dump(&db);

    let err = Store::open(&db, &WRONG_KEY).err().expect("wrong key must fail");
    assert!(matches!(err, Error::Secret(_)), "unexpected error kind: {}", err.kind());
    assert_eq!(file_hashes(dir.path()), before_files, "files changed by a failed open");

    assert_eq!(user_version(&db), 1);
    assert_eq!(dump(&db), before);
    drop(Store::open(&db, &KEY).unwrap());
    assert_eq!(user_version(&db), SCHEMA_VERSION);
}

#[test]
fn newer_database_is_refused_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("404me.db");
    build_at(&db, SCHEMA_VERSION);
    raw(&db, &KEY)
        .pragma_update(None, "user_version", SCHEMA_VERSION + 1)
        .unwrap();
    let before = dump(&db);
    let err = Store::open(&db, &KEY).err().expect("newer schema must be refused");
    assert!(
        matches!(err, Error::Invalid(_)),
        "unexpected error kind: {}",
        err.kind()
    );
    assert_eq!(user_version(&db), SCHEMA_VERSION + 1);
    assert_eq!(dump(&db), before);
}
