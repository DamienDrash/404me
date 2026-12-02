//! Helpers for running the real `404me` binary against a throw-away data directory.
//!
//! Every run gets `FOUR04ME_HOME` pointing into a temporary directory and a fixed
//! `FOUR04ME_DB_KEY`, so the tests never touch the user's data or OS keychain.
//! stdin is closed and stderr is a pipe, so interactive prompts fail instead of waiting.

#![allow(dead_code)]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// Test-only database key (32 zero bytes).
pub const DB_KEY: &str = "0000000000000000000000000000000000000000000000000000000000000000";

pub fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_404me")
}

/// Repository root (two levels above this crate).
pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

pub struct Out {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

impl Out {
    fn from(o: Output) -> Self {
        // Windows consoles may write CRLF; compare on LF only.
        let norm = |b: &[u8]| String::from_utf8_lossy(b).replace("\r\n", "\n");
        Self {
            code: o.status.code(),
            stdout: norm(&o.stdout),
            stderr: norm(&o.stderr),
        }
    }

    #[track_caller]
    pub fn ok(&self) -> &Self {
        assert_eq!(
            self.code,
            Some(0),
            "expected success\nstdout:\n{}\nstderr:\n{}",
            self.stdout,
            self.stderr
        );
        self
    }

    /// Runtime error: exit code 1 and the message on stderr.
    #[track_caller]
    pub fn fails_with(&self, needle: &str) -> &Self {
        assert_eq!(
            self.code,
            Some(1),
            "expected exit 1\nstdout:\n{}\nstderr:\n{}",
            self.stdout,
            self.stderr
        );
        assert!(
            self.stderr.contains(needle),
            "stderr lacks {needle:?}\nstderr:\n{}",
            self.stderr
        );
        self
    }

    /// Usage error from the argument parser: exit code 2.
    #[track_caller]
    pub fn usage_error(&self) -> &Self {
        assert_eq!(
            self.code,
            Some(2),
            "expected exit 2\nstdout:\n{}\nstderr:\n{}",
            self.stdout,
            self.stderr
        );
        self
    }

    #[track_caller]
    pub fn has(&self, needle: &str) -> &Self {
        assert!(
            self.stdout.contains(needle),
            "stdout lacks {needle:?}\nstdout:\n{}\nstderr:\n{}",
            self.stdout,
            self.stderr
        );
        self
    }

    #[track_caller]
    pub fn lacks(&self, needle: &str) -> &Self {
        assert!(
            !self.stdout.contains(needle),
            "stdout has {needle:?}\nstdout:\n{}",
            self.stdout
        );
        self
    }

    /// All case references (`404ME-XXXXXX`) in stdout, in order.
    pub fn refs(&self) -> Vec<String> {
        refs_in(&self.stdout)
    }
}

pub fn refs_in(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = s;
    while let Some(i) = rest.find("404ME-") {
        let tail = &rest[i + 6..];
        let n = tail.chars().take_while(|c| c.is_ascii_alphanumeric()).count();
        if n == 6 {
            let r = format!("404ME-{}", &tail[..6]);
            if !out.contains(&r) {
                out.push(r);
            }
        }
        rest = &rest[i + 6..];
    }
    out
}

pub struct Home {
    pub dir: tempfile::TempDir,
}

impl Home {
    pub fn new() -> Self {
        Self {
            dir: tempfile::tempdir().unwrap(),
        }
    }

    pub fn data(&self) -> PathBuf {
        self.dir.path().join("data")
    }

    /// A file inside the temporary directory (outside the data directory).
    pub fn file(&self, name: &str, content: &[u8]) -> PathBuf {
        let p = self.dir.path().join(name);
        std::fs::write(&p, content).unwrap();
        p
    }

    pub fn cmd(&self) -> Command {
        let mut c = Command::new(bin());
        c.env("FOUR04ME_HOME", self.data())
            .env("FOUR04ME_DB_KEY", DB_KEY)
            .env("FOUR04ME_LANG", "en")
            .env_remove("LC_ALL")
            .env_remove("LANG")
            .env_remove("FOUR04ME_SMTP_PASSWORD")
            .env_remove("FOUR04ME_IMAP_PASSWORD")
            .current_dir(self.dir.path())
            .stdin(Stdio::null());
        c
    }

    pub fn run(&self, args: &[&str]) -> Out {
        Out::from(self.cmd().args(args).output().unwrap())
    }

    pub fn run_with(&self, args: &[&str], f: impl FnOnce(&mut Command)) -> Out {
        let mut c = self.cmd();
        c.args(args);
        f(&mut c);
        Out::from(c.output().unwrap())
    }

    /// Run with the given text on stdin (closed afterwards).
    pub fn run_stdin(&self, args: &[&str], input: &str) -> Out {
        let mut child = self
            .cmd()
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
        Out::from(child.wait_with_output().unwrap())
    }

    pub fn init(&self) {
        self.run(&["init"]).ok();
    }

    /// Import a profile from JSON and return its short id.
    pub fn import(&self, json: &str) -> String {
        let f = self.file("profile.json", json.as_bytes());
        let out = self.run(&["profile", "import", f.to_str().unwrap()]);
        out.ok();
        let line = out.stdout.lines().next().unwrap();
        let open = line.rfind('(').unwrap();
        line[open + 1..line.len() - 1].to_string()
    }

    /// Put a small leak list ([`BREACHES`]) into the data directory, as
    /// `404me leaks update` would (no network in tests).
    pub fn with_breaches(&self) {
        std::fs::write(self.data().join("breaches.json"), BREACHES).unwrap();
    }

    /// `init` plus one German profile; returns its short id.
    pub fn with_profile() -> (Self, String) {
        let h = Self::new();
        h.init();
        let id = h.import(ERIKA);
        (h, id)
    }
}

pub const ERIKA: &str = r#"{"full_name":"Erika Mustermann","address":"Musterstr. 1, 50667 Köln","emails":["erika@example.org"],"country":"DE","region":"NW","language":"de","birthdate":"1980-01-01"}"#;

/// A small leak list in the stored format (`BreachList`): a service with a company to
/// write to, a spam list without one, and a shop with personal data.
pub const BREACHES: &str = r#"{"fetched_at": "2026-11-30T10:00:00Z", "breaches": [
  {"Name": "Adobe", "Title": "Adobe", "Domain": "adobe.com", "BreachDate": "2013-10-04", "AddedDate": "2013-12-04T00:00:00Z",
   "PwnCount": 152445165, "Description": "In October 2013, 153 million Adobe accounts were breached.",
   "DataClasses": ["Email addresses", "Password hints", "Passwords", "Usernames"], "IsVerified": true},
  {"Name": "Collection1", "Title": "Collection #1", "Domain": "", "BreachDate": "2019-01-07", "AddedDate": "2019-01-16T21:46:07Z",
   "PwnCount": 772904991, "Description": "A combo list", "DataClasses": ["Email addresses", "Passwords"],
   "IsVerified": false, "IsSpamList": true},
  {"Name": "Shop", "Title": "Shop GmbH", "Domain": "shop.co.uk", "BreachDate": "2024-02-01", "AddedDate": "2024-03-01T00:00:00Z",
   "PwnCount": 1000, "Description": "",
   "DataClasses": ["Names", "Physical addresses", "Dates of birth", "Phone numbers", "Partial credit card data"], "IsVerified": true}
]}"#;

pub const REPRESENTED: &str = r#"{"full_name":"Max Muster","address":"Weg 2, 10115 Berlin","country":"DE","region":"BE","agent":{"name":"Verein Beispiel e.V.","address":"Vereinsweg 1, 10115 Berlin","email":"verein@example.org"}}"#;
