//! End-to-end test of the mail path without a real mailbox (roadmap M1.8/M1.12
//! preparation): a draft is sent over SMTP with STARTTLS and authentication,
//! the broker's reply is fetched over IMAPS and attached to its case.
//!
//! Both servers are tiny fakes on 127.0.0.1 that speak just enough of the
//! protocols. They present a self-signed certificate for `localhost`, which
//! only test builds trust (`mail::TEST_ROOT`); release builds keep using the
//! operating system's trust store.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};

use crate::Engine;
use crate::catalog::Catalog;
use crate::classify::ReplyClass;
use crate::engine::CreateOptions;
use crate::mail::{self, MailConfig, Security};
use crate::model::{Profile, Status};
use crate::paths::Paths;
use crate::store::Store;

struct TestCert {
    server: Arc<rustls::ServerConfig>,
}

/// One self-signed certificate for `localhost` per test binary, trusted by
/// the mail code through `mail::TEST_ROOT`.
fn test_cert() -> TestCert {
    static PAIR: std::sync::OnceLock<(Vec<u8>, Vec<u8>)> = std::sync::OnceLock::new();
    let (cert, key) = PAIR.get_or_init(|| {
        let ck = rcgen::generate_simple_self_signed(vec!["localhost".to_string()]).unwrap();
        (ck.cert.der().to_vec(), ck.signing_key.serialize_der())
    });
    let _ = mail::TEST_ROOT.set(cert.clone());
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let server = rustls::ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(
            vec![CertificateDer::from(cert.clone())],
            PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key.clone())),
        )
        .unwrap();
    TestCert {
        server: Arc::new(server),
    }
}

// ------------------------------------------------------------------ SMTP

/// One SMTP session: STARTTLS is required before AUTH; the DATA is captured.
fn smtp_session(
    tcp: TcpStream,
    tls: Arc<rustls::ServerConfig>,
    got: Arc<Mutex<Vec<String>>>,
    auth: Arc<Mutex<Vec<String>>>,
) {
    let mut plain = BufReader::new(tcp);
    let w = |s: &mut dyn Write, line: &str| {
        s.write_all(line.as_bytes()).unwrap();
        s.flush().unwrap();
    };
    w(plain.get_mut(), "220 localhost ESMTP fake\r\n");
    // Before TLS: only EHLO and STARTTLS.
    loop {
        let mut line = String::new();
        if plain.read_line(&mut line).unwrap() == 0 {
            return;
        }
        let cmd = line.trim_end().to_ascii_uppercase();
        if cmd.starts_with("EHLO") {
            w(plain.get_mut(), "250-localhost\r\n250 STARTTLS\r\n");
        } else if cmd == "STARTTLS" {
            w(plain.get_mut(), "220 go ahead\r\n");
            break;
        } else if cmd == "QUIT" {
            w(plain.get_mut(), "221 bye\r\n");
            return;
        } else {
            w(plain.get_mut(), "530 must issue STARTTLS first\r\n");
        }
    }
    let conn = rustls::ServerConnection::new(tls).unwrap();
    let stream = rustls::StreamOwned::new(conn, plain.into_inner());
    let mut s = BufReader::new(stream);
    let mut data = String::new();
    let mut in_data = false;
    loop {
        let mut line = String::new();
        match s.read_line(&mut line) {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
        if in_data {
            if line == ".\r\n" {
                in_data = false;
                got.lock().unwrap().push(std::mem::take(&mut data));
                w(s.get_mut(), "250 queued\r\n");
            } else {
                data.push_str(&line);
            }
            continue;
        }
        let cmd = line.trim_end().to_string();
        let up = cmd.to_ascii_uppercase();
        if up.starts_with("EHLO") {
            w(s.get_mut(), "250-localhost\r\n250-AUTH PLAIN LOGIN\r\n250 8BITMIME\r\n");
        } else if up.starts_with("AUTH PLAIN") {
            auth.lock().unwrap().push(cmd[10..].trim().to_string());
            w(s.get_mut(), "235 ok\r\n");
        } else if up.starts_with("MAIL FROM") || up.starts_with("RCPT TO") || up == "RSET" || up == "NOOP" {
            w(s.get_mut(), "250 ok\r\n");
        } else if up == "DATA" {
            in_data = true;
            w(s.get_mut(), "354 end with .\r\n");
        } else if up == "QUIT" {
            w(s.get_mut(), "221 bye\r\n");
            return;
        } else {
            w(s.get_mut(), "502 not implemented\r\n");
        }
    }
}

struct FakeSmtp {
    port: u16,
    got: Arc<Mutex<Vec<String>>>,
    auth: Arc<Mutex<Vec<String>>>,
}

fn fake_smtp(tls: Arc<rustls::ServerConfig>) -> FakeSmtp {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let got = Arc::new(Mutex::new(Vec::new()));
    let auth = Arc::new(Mutex::new(Vec::new()));
    let (g, a) = (got.clone(), auth.clone());
    std::thread::spawn(move || {
        for tcp in listener.incoming().flatten() {
            let (tls, g, a) = (tls.clone(), g.clone(), a.clone());
            std::thread::spawn(move || smtp_session(tcp, tls, g, a));
        }
    });
    FakeSmtp { port, got, auth }
}

// ------------------------------------------------------------------ IMAP

/// A message in the fake INBOX. `size` may claim more than `raw` holds, to
/// test the size cap without sending 25 MB.
struct Stored {
    uid: u32,
    size: u32,
    raw: Vec<u8>,
}

struct FakeImap {
    port: u16,
    /// Every command the client sent (without the tag), to check what was fetched.
    log: Arc<Mutex<Vec<String>>>,
}

fn header_part(raw: &[u8]) -> &[u8] {
    let end = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .map(|i| i + 4)
        .unwrap_or(raw.len());
    &raw[..end]
}

fn uid_list(set: &str) -> Vec<u32> {
    set.split(',').filter_map(|x| x.parse().ok()).collect()
}

fn imap_session(
    tcp: TcpStream,
    tls: Arc<rustls::ServerConfig>,
    inbox: Arc<Vec<Stored>>,
    validity: u32,
    log: Arc<Mutex<Vec<String>>>,
) {
    let conn = rustls::ServerConnection::new(tls).unwrap();
    let mut s = BufReader::new(rustls::StreamOwned::new(conn, tcp));
    let send = |s: &mut BufReader<rustls::StreamOwned<rustls::ServerConnection, TcpStream>>, b: &[u8]| {
        s.get_mut().write_all(b).unwrap();
        s.get_mut().flush().unwrap();
    };
    send(&mut s, b"* OK [CAPABILITY IMAP4rev1] fake ready\r\n");
    loop {
        let mut line = String::new();
        match s.read_line(&mut line) {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
        let line = line.trim_end();
        let (tag, rest) = line.split_once(' ').unwrap_or((line, ""));
        log.lock().unwrap().push(rest.to_string());
        let up = rest.to_ascii_uppercase();
        if up.starts_with("LOGIN") {
            send(&mut s, format!("{tag} OK logged in\r\n").as_bytes());
        } else if up.starts_with("EXAMINE") {
            let resp = format!(
                "* FLAGS (\\Seen)\r\n* {} EXISTS\r\n* 0 RECENT\r\n* OK [UIDVALIDITY {validity}] ok\r\n{tag} OK [READ-ONLY] done\r\n",
                inbox.len()
            );
            send(&mut s, resp.as_bytes());
        } else if up.starts_with("UID SEARCH") {
            let ids: Vec<String> = inbox.iter().map(|m| m.uid.to_string()).collect();
            send(
                &mut s,
                format!("* SEARCH {}\r\n{tag} OK done\r\n", ids.join(" ")).as_bytes(),
            );
        } else if up.starts_with("UID FETCH") {
            let mut parts = rest.splitn(4, ' ');
            let (_, _, set, what) = (
                parts.next(),
                parts.next(),
                parts.next().unwrap_or(""),
                parts.next().unwrap_or(""),
            );
            let what = what.to_ascii_uppercase();
            let mut out = Vec::new();
            for (n, m) in inbox.iter().enumerate().filter(|(_, m)| uid_list(set).contains(&m.uid)) {
                let seq = n + 1;
                if what.contains("RFC822.SIZE") {
                    out.extend(format!("* {seq} FETCH (UID {} RFC822.SIZE {})\r\n", m.uid, m.size).as_bytes());
                } else {
                    let (name, body) = if what.contains("BODY.PEEK[HEADER]") {
                        ("BODY[HEADER]", header_part(&m.raw))
                    } else {
                        ("BODY[]", &m.raw[..])
                    };
                    out.extend(format!("* {seq} FETCH (UID {} {name} {{{}}}\r\n", m.uid, body.len()).as_bytes());
                    out.extend(body);
                    out.extend(b")\r\n");
                }
            }
            out.extend(format!("{tag} OK done\r\n").as_bytes());
            send(&mut s, &out);
        } else if up.starts_with("LOGOUT") {
            send(&mut s, format!("* BYE\r\n{tag} OK bye\r\n").as_bytes());
            return;
        } else {
            send(&mut s, format!("{tag} BAD unknown\r\n").as_bytes());
        }
    }
}

fn fake_imap(tls: Arc<rustls::ServerConfig>, inbox: Vec<Stored>, validity: u32) -> FakeImap {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let inbox = Arc::new(inbox);
    let log = Arc::new(Mutex::new(Vec::new()));
    let l = log.clone();
    std::thread::spawn(move || {
        for tcp in listener.incoming().flatten() {
            let (tls, inbox, l) = (tls.clone(), inbox.clone(), l.clone());
            std::thread::spawn(move || imap_session(tcp, tls, inbox, validity, l));
        }
    });
    FakeImap { port, log }
}

// ------------------------------------------------------------------ test

fn engine() -> (Engine, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let cat = Catalog::load_dir(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/catalog")).unwrap();
    let e = Engine::with_parts(Store::in_memory().unwrap(), cat, Paths::at(dir.path().to_path_buf())).unwrap();
    (e, dir)
}

fn profile(e: &Engine) -> Profile {
    e.add_profile(Profile {
        id: String::new(),
        full_name: "Erika Mustermann".into(),
        address: "Musterstr. 1, 12345 Köln".into(),
        previous_addresses: vec![],
        emails: vec!["erika@example.org".into()],
        phones: vec![],
        birthdate: None,
        country: "de".into(),
        region: Some("nw".into()),
        language: "de".into(),
        letter_language: None,
        agent: None,
    })
    .unwrap()
}

fn header<'a>(mail: &'a str, name: &str) -> Option<&'a str> {
    mail.lines()
        .find(|l| {
            l.to_ascii_lowercase()
                .starts_with(&format!("{}:", name.to_ascii_lowercase()))
        })
        .map(|l| l[name.len() + 1..].trim())
}

#[test]
fn send_and_fetch_reply_end_to_end() {
    let cert = test_cert();
    let smtp = fake_smtp(cert.server.clone());
    // Passwords come from the environment, so the test never touches the keychain.
    // SAFETY: no other test in this binary reads these variables.
    unsafe {
        std::env::set_var("FOUR04ME_SMTP_PASSWORD", "smtp-secret");
        std::env::set_var("FOUR04ME_IMAP_PASSWORD", "imap-secret");
    }

    let (e, _dir) = engine();
    let p = profile(&e);
    let draft = e
        .create_request(&p.id, "beispiel-adress", &CreateOptions::default())
        .unwrap();
    let mut cfg = MailConfig {
        from_name: "Erika Mustermann".into(),
        from_email: "erika@example.org".into(),
        smtp_host: "localhost".into(),
        smtp_port: smtp.port,
        smtp_security: Security::Starttls,
        username: "erika".into(),
        imap_host: None,
        imap_port: 0,
        max_per_hour: 20,
    };
    e.set_mail_config(&cfg, None).unwrap();

    // 1. Login test and send (the app's flow: prepare under lock, deliver, finish).
    mail::test_smtp(&cfg, "smtp-secret").unwrap();
    let prepared = e.prepare_send(&draft.id).unwrap();
    let delivered = Engine::deliver(&prepared);
    let sent = e.finish_send(prepared, delivered).unwrap();
    assert_eq!(sent.status, Status::Sent);
    assert!(sent.sent_at.is_some() && sent.deadline_at.is_some());

    let got = smtp.got.lock().unwrap().clone();
    assert_eq!(got.len(), 1, "exactly one message delivered");
    let out = &got[0];
    assert!(out.contains(&sent.reference), "reference in the mail");
    let mid = header(out, "Message-ID").expect("Message-ID header").to_string();
    assert_eq!(Some(mid.clone()), sent.message_id);
    // AUTH PLAIN carried the password only inside TLS.
    let auth = smtp.auth.lock().unwrap().clone();
    assert!(!auth.is_empty());

    // 2. The broker answers; the inbox also holds a newsletter and a huge mail.
    let reply = format!(
        "From: Datenschutz <datenschutz@beispiel.example>\r\nTo: erika@example.org\r\nSubject: AW: {subj}\r\nMessage-ID: <r1@beispiel.example>\r\nIn-Reply-To: {mid}\r\nReferences: {mid}\r\nDate: Mon, 30 Nov 2026 10:00:00 +0000\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nSehr geehrte Frau Mustermann,\r\nIhre Daten wurden gelöscht und ein Sperrvermerk gesetzt.\r\n",
        subj = sent.subject
    );
    let newsletter =
        "From: shop@example.com\r\nSubject: Angebote der Woche\r\nMessage-ID: <n1@example.com>\r\n\r\nNur heute!\r\n";
    let huge = format!(
        "From: someone@example.net\r\nSubject: Fotos\r\nMessage-ID: <h1@example.net>\r\n\r\n{}",
        "x".repeat(1000)
    );
    let inbox = vec![
        Stored {
            uid: 11,
            size: reply.len() as u32,
            raw: reply.into_bytes(),
        },
        Stored {
            uid: 12,
            size: newsletter.len() as u32,
            raw: newsletter.as_bytes().to_vec(),
        },
        Stored {
            uid: 13,
            size: mail::MAX_MAIL_BYTES + 1,
            raw: huge.into_bytes(),
        },
    ];
    let imap = fake_imap(cert.server.clone(), inbox, 7);
    cfg.imap_host = Some("localhost".into());
    cfg.imap_port = imap.port;
    e.set_mail_config(&cfg, None).unwrap();

    // 3. Sync: only the reply is attached; the huge mail is read as headers only.
    let synced = e.sync_replies().unwrap();
    assert_eq!(synced.len(), 1, "{synced:?}");
    assert_eq!(synced[0].reference, sent.reference);
    assert_eq!(synced[0].suggestion, ReplyClass::Confirmed);
    let log = imap.log.lock().unwrap().clone();
    assert!(
        log.iter().all(|c| !c.to_ascii_uppercase().starts_with("SELECT")),
        "read-only: EXAMINE, never SELECT"
    );
    assert!(
        log.iter()
            .any(|c| c.contains("13") && c.to_ascii_uppercase().contains("BODY.PEEK[HEADER]")),
        "oversized mail fetched as headers only: {log:?}"
    );
    assert!(
        !log.iter()
            .any(|c| c.contains("13") && c.to_ascii_uppercase().contains("BODY.PEEK[]")),
        "oversized mail never downloaded in full: {log:?}"
    );
    let evidence = e.store.evidence(&sent.id).unwrap();
    assert!(evidence.iter().any(|x| x.kind == "mail_received"), "{evidence:?}");

    // 4. A second sync finds nothing new: all three UIDs are remembered.
    imap.log.lock().unwrap().clear();
    assert!(e.sync_replies().unwrap().is_empty());
    assert_eq!(e.store.setting("imap-uidvalidity").unwrap().as_deref(), Some("7"));
    let log = imap.log.lock().unwrap().clone();
    assert!(
        !log.iter().any(|c| c.to_ascii_uppercase().contains("BODY.PEEK")),
        "nothing fetched again: {log:?}"
    );
}

/// Wrong certificate (another host name) is refused, so a password never goes
/// to a server that is not who it claims to be.
#[test]
fn smtp_refuses_a_certificate_for_another_host() {
    let cert = test_cert();
    let smtp = fake_smtp(cert.server.clone());
    let cfg = MailConfig {
        from_name: "Erika".into(),
        from_email: "erika@example.org".into(),
        // The certificate is for "localhost"; 127.0.0.1 does not match it.
        smtp_host: "127.0.0.1".into(),
        smtp_port: smtp.port,
        smtp_security: Security::Starttls,
        username: "erika".into(),
        imap_host: None,
        imap_port: 0,
        max_per_hour: 20,
    };
    assert!(mail::test_smtp(&cfg, "smtp-secret").is_err());
    assert!(
        smtp.auth.lock().unwrap().is_empty(),
        "no AUTH before a trusted TLS session"
    );
}
