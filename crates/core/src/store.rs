//! Encrypted local database (SQLite + SQLCipher).

use std::path::Path;

use chrono::{DateTime, Utc};
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};

use crate::error::{Error, Msg, Result};
use crate::leaks::{Controller, Leak};
use crate::model::{Channel, Profile, Request, RequestKind, Status};

/// Schema migrations in order: entry `i` takes the schema from version `i` to `i + 1`
/// (stored in `PRAGMA user_version`). Append only – never edit a released entry.
/// `tests/migrations.rs` must cover every entry; its guard test fails otherwise.
#[doc(hidden)]
pub const MIGRATIONS: &[&str] = &[MIGRATION_1, MIGRATION_2, MIGRATION_3];

/// Current schema version (= number of migrations).
pub const SCHEMA_VERSION: i64 = MIGRATIONS.len() as i64;

/// v3: data leaks that concern a person, and whom to write to about each leak.
const MIGRATION_3: &str = r#"
CREATE TABLE leaks (
  id TEXT PRIMARY KEY,
  profile_id TEXT NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
  breach TEXT NOT NULL,
  data TEXT NOT NULL,
  found_at TEXT NOT NULL,
  UNIQUE(profile_id, breach)
);
CREATE TABLE leak_controllers (
  breach TEXT PRIMARY KEY,
  data TEXT NOT NULL
);
"#;

/// v2: evidence content is stored inside the encrypted database.
const MIGRATION_2: &str = "ALTER TABLE evidence ADD COLUMN data BLOB;";

const MIGRATION_1: &str = r#"
CREATE TABLE profiles (
  id TEXT PRIMARY KEY,
  data TEXT NOT NULL,
  created_at TEXT NOT NULL
);
CREATE TABLE requests (
  id TEXT PRIMARY KEY,
  reference TEXT NOT NULL UNIQUE,
  profile_id TEXT NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
  broker_id TEXT NOT NULL,
  kind TEXT NOT NULL,
  channel TEXT NOT NULL,
  status TEXT NOT NULL,
  subject TEXT NOT NULL,
  body TEXT NOT NULL,
  recipient TEXT,
  created_at TEXT NOT NULL,
  sent_at TEXT,
  message_id TEXT,
  deadline_at TEXT,
  extended_until TEXT,
  parent_id TEXT REFERENCES requests(id) ON DELETE CASCADE,
  status_changed_at TEXT NOT NULL
);
CREATE INDEX requests_profile_broker ON requests(profile_id, broker_id);
CREATE INDEX requests_message_id ON requests(message_id);
CREATE TABLE events (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  request_id TEXT NOT NULL REFERENCES requests(id) ON DELETE CASCADE,
  at TEXT NOT NULL,
  kind TEXT NOT NULL,
  payload TEXT NOT NULL DEFAULT '{}'
);
CREATE INDEX events_request ON events(request_id);
CREATE TABLE evidence (
  id TEXT PRIMARY KEY,
  request_id TEXT NOT NULL REFERENCES requests(id) ON DELETE CASCADE,
  kind TEXT NOT NULL,
  path TEXT NOT NULL,
  sha256 TEXT NOT NULL,
  at TEXT NOT NULL
);
CREATE TABLE findings (
  id TEXT PRIMARY KEY,
  profile_id TEXT NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
  broker_id TEXT NOT NULL,
  at TEXT NOT NULL,
  url TEXT NOT NULL,
  snippet_hash TEXT NOT NULL,
  after_request_id TEXT
);
CREATE TABLE settings (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL
);
"#;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub id: i64,
    pub request_id: String,
    pub at: DateTime<Utc>,
    pub kind: String,
    pub payload: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Evidence {
    pub id: String,
    pub request_id: String,
    pub kind: String,
    pub path: String,
    pub sha256: String,
    pub at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Finding {
    pub id: String,
    pub profile_id: String,
    pub broker_id: String,
    pub at: DateTime<Utc>,
    pub url: String,
    pub snippet_hash: String,
    pub after_request_id: Option<String>,
}

pub struct Store {
    conn: Connection,
}

fn ts(d: &DateTime<Utc>) -> String {
    d.to_rfc3339()
}
fn parse_ts(s: &str) -> rusqlite::Result<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(s)
        .map(|d| d.with_timezone(&Utc))
        .map_err(|e| rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e)))
}
fn opt_ts(s: Option<String>) -> rusqlite::Result<Option<DateTime<Utc>>> {
    s.map(|s| parse_ts(&s)).transpose()
}
/// Owner read/write only (0600).
#[cfg(unix)]
fn restrict(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    Ok(())
}

fn conv<E: std::error::Error + Send + Sync + 'static>(e: E) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e))
}

impl Store {
    /// Open (or create) the database encrypted with a 32-byte key.
    pub fn open(path: &Path, key: &[u8; 32]) -> Result<Self> {
        // Owner-only, like the folders around it (0700): created as 0600, and an older
        // file created with the default 0644 is tightened on the next open.
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .mode(0o600)
                .open(path)?;
            restrict(path)?;
        }
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "key", format!("x'{}'", hex::encode(key)))?;
        // Fails here if the key is wrong.
        conn.query_row("SELECT count(*) FROM sqlite_master", [], |r| r.get::<_, i64>(0))
            .map_err(|_| Error::Secret("database key is wrong or database is corrupt".into()))?;
        let s = Self { conn };
        s.conn
            .execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL; PRAGMA secure_delete = ON;")?;
        s.migrate()?;
        // SQLite gives the WAL sidecars the database file's mode; tighten any left
        // over from a database that was still 0644.
        #[cfg(unix)]
        for suffix in ["-wal", "-shm", "-journal"] {
            let mut side = path.as_os_str().to_owned();
            side.push(suffix);
            let side = std::path::PathBuf::from(side);
            if side.exists() {
                restrict(&side)?;
            }
        }
        Ok(s)
    }

    /// Unencrypted in-memory store for tests.
    pub fn in_memory() -> Result<Self> {
        let s = Self {
            conn: Connection::open_in_memory()?,
        };
        s.conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        s.migrate()?;
        Ok(s)
    }

    /// Bring the schema to [`SCHEMA_VERSION`]. Each step runs in its own transaction
    /// together with its `user_version` bump, so an interrupted upgrade never leaves
    /// a half-applied step behind (which would fail forever on the next start).
    fn migrate(&self) -> Result<()> {
        let v: i64 = self.conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
        if v > SCHEMA_VERSION {
            return Err(Error::Invalid(
                format!("database schema v{v} is newer than this 404ME (v{SCHEMA_VERSION}) – update 404ME").into(),
            ));
        }
        for (i, sql) in MIGRATIONS.iter().enumerate().skip(v.max(0) as usize) {
            let tx = self.conn.unchecked_transaction()?;
            tx.execute_batch(sql)?;
            tx.pragma_update(None, "user_version", i as i64 + 1)?;
            tx.commit()?;
        }
        Ok(())
    }

    // ---- settings ----
    pub fn setting(&self, key: &str) -> Result<Option<String>> {
        Ok(self
            .conn
            .query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| r.get(0))
            .optional()?)
    }
    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO settings(key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    // ---- profiles ----
    pub fn save_profile(&self, p: &Profile) -> Result<()> {
        p.validate()?;
        self.conn.execute(
            "INSERT INTO profiles(id, data, created_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(id) DO UPDATE SET data = excluded.data",
            params![p.id, serde_json::to_string(p)?, ts(&Utc::now())],
        )?;
        Ok(())
    }
    pub fn profiles(&self) -> Result<Vec<Profile>> {
        let mut st = self.conn.prepare("SELECT data FROM profiles ORDER BY created_at")?;
        let rows = st.query_map([], |r| r.get::<_, String>(0))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(serde_json::from_str(&r?)?);
        }
        Ok(out)
    }
    pub fn profile(&self, id: &str) -> Result<Profile> {
        let s: String = self
            .conn
            .query_row("SELECT data FROM profiles WHERE id = ?1", [id], |r| r.get(0))
            .optional()?
            .ok_or_else(|| Error::NotFound(Msg::new("profileNotFound", [id], format!("profile {id}"))))?;
        Ok(serde_json::from_str(&s)?)
    }
    /// Deletes the profile and everything linked to it (right to be forgotten locally).
    pub fn delete_profile(&self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM profiles WHERE id = ?1", [id])?;
        // secure_delete overwrites freed pages from now on; VACUUM rewrites the file so
        // nothing of the profile is left in old pages or the WAL (internal review).
        self.conn
            .execute_batch("PRAGMA wal_checkpoint(TRUNCATE); VACUUM; PRAGMA wal_checkpoint(TRUNCATE);")?;
        Ok(())
    }

    // ---- requests ----
    pub fn insert_request(&self, r: &Request) -> Result<()> {
        self.conn.execute(
            "INSERT INTO requests(id, reference, profile_id, broker_id, kind, channel, status, subject, body,
               recipient, created_at, sent_at, message_id, deadline_at, extended_until, parent_id, status_changed_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17)",
            params![
                r.id,
                r.reference,
                r.profile_id,
                r.broker_id,
                r.kind.as_str(),
                r.channel.as_str(),
                r.status.as_str(),
                r.subject,
                r.body,
                r.recipient,
                ts(&r.created_at),
                r.sent_at.as_ref().map(ts),
                r.message_id,
                r.deadline_at.as_ref().map(ts),
                r.extended_until.as_ref().map(ts),
                r.parent_id,
                ts(&r.status_changed_at),
            ],
        )?;
        Ok(())
    }

    pub fn update_request(&self, r: &Request) -> Result<()> {
        let n = self.conn.execute(
            "UPDATE requests SET channel=?2, status=?3, subject=?4, body=?5, recipient=?6, sent_at=?7,
               message_id=?8, deadline_at=?9, extended_until=?10, status_changed_at=?11 WHERE id=?1",
            params![
                r.id,
                r.channel.as_str(),
                r.status.as_str(),
                r.subject,
                r.body,
                r.recipient,
                r.sent_at.as_ref().map(ts),
                r.message_id,
                r.deadline_at.as_ref().map(ts),
                r.extended_until.as_ref().map(ts),
                ts(&r.status_changed_at),
            ],
        )?;
        if n == 0 {
            return Err(Error::NotFound(Msg::new(
                "requestNotFound",
                [r.id.as_str()],
                format!("request {}", r.id),
            )));
        }
        Ok(())
    }

    fn row_to_request(row: &Row<'_>) -> rusqlite::Result<Request> {
        Ok(Request {
            id: row.get("id")?,
            reference: row.get("reference")?,
            profile_id: row.get("profile_id")?,
            broker_id: row.get("broker_id")?,
            kind: RequestKind::parse(&row.get::<_, String>("kind")?).map_err(conv)?,
            channel: Channel::parse(&row.get::<_, String>("channel")?).map_err(conv)?,
            status: Status::parse(&row.get::<_, String>("status")?).map_err(conv)?,
            subject: row.get("subject")?,
            body: row.get("body")?,
            recipient: row.get("recipient")?,
            created_at: parse_ts(&row.get::<_, String>("created_at")?)?,
            sent_at: opt_ts(row.get("sent_at")?)?,
            message_id: row.get("message_id")?,
            deadline_at: opt_ts(row.get("deadline_at")?)?,
            extended_until: opt_ts(row.get("extended_until")?)?.map(crate::model::deadlines::stored_extension),
            parent_id: row.get("parent_id")?,
            status_changed_at: parse_ts(&row.get::<_, String>("status_changed_at")?)?,
        })
    }

    fn query_requests(&self, sql: &str, p: impl rusqlite::Params) -> Result<Vec<Request>> {
        let mut st = self.conn.prepare(sql)?;
        let rows = st.query_map(p, Self::row_to_request)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn request(&self, id: &str) -> Result<Request> {
        self.query_requests("SELECT * FROM requests WHERE id = ?1 OR reference = ?1", [id])?
            .pop()
            .ok_or_else(|| Error::NotFound(Msg::new("requestNotFound", [id], format!("request {id}"))))
    }
    pub fn requests(&self) -> Result<Vec<Request>> {
        self.query_requests("SELECT * FROM requests ORDER BY created_at", [])
    }
    pub fn requests_for_profile(&self, profile_id: &str) -> Result<Vec<Request>> {
        self.query_requests(
            "SELECT * FROM requests WHERE profile_id = ?1 ORDER BY created_at",
            [profile_id],
        )
    }
    pub fn cases(&self, profile_id: &str, broker_id: &str) -> Result<Vec<Request>> {
        self.query_requests(
            "SELECT * FROM requests WHERE profile_id = ?1 AND broker_id = ?2 AND parent_id IS NULL ORDER BY created_at",
            [profile_id, broker_id],
        )
    }
    pub fn children(&self, parent_id: &str) -> Result<Vec<Request>> {
        self.query_requests(
            "SELECT * FROM requests WHERE parent_id = ?1 ORDER BY created_at",
            [parent_id],
        )
    }
    pub fn by_message_id(&self, message_id: &str) -> Result<Option<Request>> {
        Ok(self
            .query_requests("SELECT * FROM requests WHERE message_id = ?1", [message_id])?
            .pop())
    }
    pub fn by_reference(&self, reference: &str) -> Result<Option<Request>> {
        Ok(self
            .query_requests("SELECT * FROM requests WHERE reference = ?1", [reference])?
            .pop())
    }
    pub fn delete_request(&self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM requests WHERE id = ?1", [id])?;
        Ok(())
    }

    // ---- events ----
    pub fn log(&self, request_id: &str, kind: &str, payload: serde_json::Value) -> Result<()> {
        self.conn.execute(
            "INSERT INTO events(request_id, at, kind, payload) VALUES (?1, ?2, ?3, ?4)",
            params![request_id, ts(&Utc::now()), kind, payload.to_string()],
        )?;
        Ok(())
    }
    pub fn events(&self, request_id: &str) -> Result<Vec<Event>> {
        let mut st = self
            .conn
            .prepare("SELECT id, request_id, at, kind, payload FROM events WHERE request_id = ?1 ORDER BY id")?;
        let rows = st.query_map([request_id], |r| {
            Ok(Event {
                id: r.get(0)?,
                request_id: r.get(1)?,
                at: parse_ts(&r.get::<_, String>(2)?)?,
                kind: r.get(3)?,
                payload: serde_json::from_str(&r.get::<_, String>(4)?).unwrap_or_default(),
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    // ---- evidence ----
    /// Store evidence metadata and content (encrypted together with the database).
    pub fn add_evidence(&self, e: &Evidence, data: &[u8]) -> Result<()> {
        self.conn.execute(
            "INSERT INTO evidence(id, request_id, kind, path, sha256, at, data) VALUES (?1,?2,?3,?4,?5,?6,?7)",
            params![e.id, e.request_id, e.kind, e.path, e.sha256, ts(&e.at), data],
        )?;
        Ok(())
    }

    /// Content of an evidence item (`None` for legacy rows stored as files).
    pub fn evidence_data(&self, id: &str) -> Result<Option<Vec<u8>>> {
        Ok(self
            .conn
            .query_row("SELECT data FROM evidence WHERE id = ?1", [id], |r| {
                r.get::<_, Option<Vec<u8>>>(0)
            })
            .optional()?
            .flatten())
    }
    pub fn evidence(&self, request_id: &str) -> Result<Vec<Evidence>> {
        let mut st = self
            .conn
            .prepare("SELECT id, request_id, kind, path, sha256, at FROM evidence WHERE request_id = ?1 ORDER BY at")?;
        let rows = st.query_map([request_id], |r| {
            Ok(Evidence {
                id: r.get(0)?,
                request_id: r.get(1)?,
                kind: r.get(2)?,
                path: r.get(3)?,
                sha256: r.get(4)?,
                at: parse_ts(&r.get::<_, String>(5)?)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    // ---- findings ----
    pub fn add_finding(&self, f: &Finding) -> Result<()> {
        self.conn.execute(
            "INSERT INTO findings(id, profile_id, broker_id, at, url, snippet_hash, after_request_id) VALUES (?1,?2,?3,?4,?5,?6,?7)",
            params![f.id, f.profile_id, f.broker_id, ts(&f.at), f.url, f.snippet_hash, f.after_request_id],
        )?;
        Ok(())
    }
    pub fn findings(&self, profile_id: &str, broker_id: &str) -> Result<Vec<Finding>> {
        let mut st = self.conn.prepare(
            "SELECT id, profile_id, broker_id, at, url, snippet_hash, after_request_id FROM findings
             WHERE profile_id = ?1 AND broker_id = ?2 ORDER BY at",
        )?;
        let rows = st.query_map([profile_id, broker_id], |r| {
            Ok(Finding {
                id: r.get(0)?,
                profile_id: r.get(1)?,
                broker_id: r.get(2)?,
                at: parse_ts(&r.get::<_, String>(3)?)?,
                url: r.get(4)?,
                snippet_hash: r.get(5)?,
                after_request_id: r.get(6)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    // ---- leaks ----
    /// Insert or replace a leak record (one per person and leak).
    pub fn save_leak(&self, l: &Leak) -> Result<()> {
        self.conn.execute(
            "INSERT INTO leaks(id, profile_id, breach, data, found_at) VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(id) DO UPDATE SET data = excluded.data",
            params![l.id, l.profile_id, l.breach, serde_json::to_string(l)?, ts(&l.found_at)],
        )?;
        Ok(())
    }
    pub fn leaks(&self, profile_id: Option<&str>) -> Result<Vec<Leak>> {
        let mut st = self
            .conn
            .prepare("SELECT data FROM leaks WHERE ?1 IS NULL OR profile_id = ?1 ORDER BY found_at, breach")?;
        let rows = st.query_map([profile_id], |r| r.get::<_, String>(0))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(serde_json::from_str(&r?)?);
        }
        Ok(out)
    }
    pub fn leak(&self, id: &str) -> Result<Leak> {
        let s: String = self
            .conn
            .query_row("SELECT data FROM leaks WHERE id = ?1", [id], |r| r.get(0))
            .optional()?
            .ok_or_else(|| Error::NotFound(Msg::new("leakNotFound", [id], format!("leak {id}"))))?;
        Ok(serde_json::from_str(&s)?)
    }
    pub fn leak_by_breach(&self, profile_id: &str, breach: &str) -> Result<Option<Leak>> {
        let s: Option<String> = self
            .conn
            .query_row(
                "SELECT data FROM leaks WHERE profile_id = ?1 AND breach = ?2",
                [profile_id, breach],
                |r| r.get(0),
            )
            .optional()?;
        Ok(s.map(|s| serde_json::from_str(&s)).transpose()?)
    }
    pub fn set_leak_controller(&self, breach: &str, c: &Controller) -> Result<()> {
        self.conn.execute(
            "INSERT INTO leak_controllers(breach, data) VALUES (?1, ?2)
             ON CONFLICT(breach) DO UPDATE SET data = excluded.data",
            params![breach, serde_json::to_string(c)?],
        )?;
        Ok(())
    }
    pub fn leak_controller(&self, breach: &str) -> Result<Option<Controller>> {
        let s: Option<String> = self
            .conn
            .query_row("SELECT data FROM leak_controllers WHERE breach = ?1", [breach], |r| {
                r.get(0)
            })
            .optional()?;
        Ok(s.map(|s| serde_json::from_str(&s)).transpose()?)
    }
}
