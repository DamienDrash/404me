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
/// `implicit`: TLS from the first byte (port 465 style), no STARTTLS.
fn smtp_session(
    tcp: TcpStream,
    tls: Arc<rustls::ServerConfig>,
    got: Arc<Mutex<Vec<String>>>,
    auth: Arc<Mutex<Vec<String>>>,
    implicit: bool,
) {
    let w = |s: &mut dyn Write, line: &str| {
        s.write_all(line.as_bytes()).unwrap();
        s.flush().unwrap();
    };
    if implicit {
        let conn = rustls::ServerConnection::new(tls).unwrap();
        let mut s = rustls::StreamOwned::new(conn, tcp);
        w(&mut s, "220 localhost ESMTP fake\r\n");
        return smtp_tls_loop(BufReader::new(s), got, auth);
    }
    let mut plain = BufReader::new(tcp);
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
    smtp_tls_loop(BufReader::new(stream), got, auth);
}

/// The SMTP dialogue inside TLS: EHLO, AUTH, MAIL/RCPT, DATA, QUIT.
fn smtp_tls_loop(
    mut s: BufReader<rustls::StreamOwned<rustls::ServerConnection, TcpStream>>,
    got: Arc<Mutex<Vec<String>>>,
    auth: Arc<Mutex<Vec<String>>>,
) {
    let w = |s: &mut dyn Write, line: &str| {
        s.write_all(line.as_bytes()).unwrap();
        s.flush().unwrap();
    };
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
    fake_smtp_with(tls, false)
}

fn fake_smtp_with(tls: Arc<rustls::ServerConfig>, implicit: bool) -> FakeSmtp {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let got = Arc::new(Mutex::new(Vec::new()));
    let auth = Arc::new(Mutex::new(Vec::new()));
    let (g, a) = (got.clone(), auth.clone());
    std::thread::spawn(move || {
        for tcp in listener.incoming().flatten() {
            let (tls, g, a) = (tls.clone(), g.clone(), a.clone());
            std::thread::spawn(move || smtp_session(tcp, tls, g, a, implicit));
        }
    });
    FakeSmtp { port, got, auth }
}

// ------------------------------------------------------------------ IMAP

/// A message in the fake INBOX. `size` may claim more than `raw` holds, to
/// test the size cap without sending 25 MB. An empty `raw` stands for a mail
/// deleted between SEARCH and FETCH: it is found but never returned.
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
        if up.starts_with("LOGIN") && rest.contains("wrong") {
            send(
                &mut s,
                format!("{tag} NO [AUTHENTICATIONFAILED] bad credentials\r\n").as_bytes(),
            );
        } else if up.starts_with("LOGIN") {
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
            for (n, m) in inbox
                .iter()
                .enumerate()
                .filter(|(_, m)| uid_list(set).contains(&m.uid) && !m.raw.is_empty())
            {
                let seq = n + 1;
                if what.contains("ENVELOPE") {
                    // Sender of the stored mail as an IMAP envelope (other fields NIL).
                    let from = String::from_utf8_lossy(header_part(&m.raw))
                        .lines()
                        .find_map(|l| l.strip_prefix("From: ").map(str::to_string))
                        .unwrap_or_default();
                    let addr = from.trim_matches(|c| c == '<' || c == '>');
                    let (mbox, host) = addr.split_once('@').unwrap_or((addr, ""));
                    out.extend(
                        format!(
                            "* {seq} FETCH (UID {} ENVELOPE (NIL NIL ((NIL NIL \"{mbox}\" \"{host}\")) NIL NIL NIL NIL NIL NIL NIL))\r\n",
                            m.uid
                        )
                        .as_bytes(),
                    );
                } else if what.contains("RFC822.SIZE") {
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

fn imap_cfg(port: u16) -> MailConfig {
    MailConfig {
        from_name: "Erika".into(),
        from_email: "erika@example.org".into(),
        smtp_host: "localhost".into(),
        smtp_port: 0,
        smtp_security: Security::Tls,
        username: "erika".into(),
        imap_host: Some("localhost".into()),
        imap_port: port,
        max_per_hour: 20,
    }
}

fn reply_to(reference: &str, n: u32) -> Vec<u8> {
    format!(
        "From: ds@beispiel.example\r\nSubject: AW: {reference}\r\nMessage-ID: <r{n}@beispiel.example>\r\n\r\nAntwort {n}\r\n"
    )
    .into_bytes()
}

fn filter(reference: &str) -> mail::ReplyFilter {
    mail::ReplyFilter {
        message_ids: Default::default(),
        references: [reference.to_string()].into(),
    }
}

/// Implicit TLS (port 465 style) works like STARTTLS, with the password inside TLS.
#[test]
fn smtp_with_implicit_tls() {
    let cert = test_cert();
    let smtp = fake_smtp_with(cert.server.clone(), true);
    let mut cfg = imap_cfg(0);
    cfg.smtp_port = smtp.port;
    mail::test_smtp(&cfg, "smtp-secret").unwrap();
    let msg = mail::build(
        &cfg,
        &mail::OutgoingMail {
            to: "datenschutz@beispiel.example",
            subject: "Widerspruch 404ME-AB2CDE",
            body: "Text",
            message_id: "<m1@example.org>",
            in_reply_to: None,
        },
    )
    .unwrap();
    mail::send_smtp(&cfg, "smtp-secret", &msg).unwrap();
    let got = smtp.got.lock().unwrap().clone();
    assert_eq!(got.len(), 1);
    assert!(got[0].contains("404ME-AB2CDE"));
    assert_eq!(smtp.auth.lock().unwrap().len(), 2, "one login per connection");
}

/// The leak check reads only the senders of INBOX and keeps only the matches.
#[test]
fn mailbox_scan_finds_senders_with_leaks() {
    let cert = test_cert();
    let mail = |uid: u32, from: &str| Stored {
        uid,
        size: 100,
        raw: format!("From: {from}\r\nSubject: Hallo\r\n\r\nText {uid}\r\n").into_bytes(),
    };
    let inbox = vec![
        mail(1, "news@mail.adobe.com"),
        mail(2, "<Info@Shop.Example>"),
        mail(3, "friend@private.example"),
        mail(4, "no-at-sign"),
    ];
    let imap = fake_imap(cert.server.clone(), inbox, 3);
    let domains = mail::fetch_sender_domains(&imap_cfg(imap.port), "imap-secret").unwrap();
    assert_eq!(
        domains.into_iter().collect::<Vec<_>>(),
        ["mail.adobe.com", "private.example", "shop.example"]
    );
    let log = imap.log.lock().unwrap().clone();
    assert!(log.iter().any(|c| c.starts_with("EXAMINE")), "read-only: {log:?}");
    assert!(
        !log.iter().any(|c| c.contains("BODY")),
        "no message content is read: {log:?}"
    );

    // Through the engine: only the senders with a leak are kept.
    let (e, _d) = engine();
    let p = profile(&e);
    std::fs::write(
        e.paths.breach_list(),
        r#"{"fetched_at":"2026-12-01T00:00:00Z","breaches":[
        {"Name":"Adobe","Title":"Adobe","Domain":"adobe.com","BreachDate":"2013-10-04","AddedDate":"2013","DataClasses":["Passwords"]},
        {"Name":"Other","Title":"Other","Domain":"other.example","BreachDate":"2020-01-01","AddedDate":"2020","DataClasses":[]}]}"#,
    )
    .unwrap();
    let mut cfg = imap_cfg(imap.port);
    cfg.smtp_host = "localhost".into();
    // SAFETY: tests that read these variables use the same values.
    unsafe {
        std::env::set_var("FOUR04ME_IMAP_PASSWORD", "imap-secret");
        std::env::set_var("FOUR04ME_SMTP_PASSWORD", "smtp-secret");
    }
    e.set_mail_config(&cfg, None).unwrap();
    let prep = e.prepare_mailbox_scan(&p.id).unwrap();
    assert_eq!(
        e.prepare_mailbox_scan(&p.id).err().unwrap().code(),
        Some("leakCheckBusy")
    );
    let found = prep.run();
    let out = e.finish_mailbox_scan(prep, found).unwrap();
    assert_eq!(out.found.len(), 1);
    assert_eq!(out.found[0].breach, "Adobe");
    assert_eq!(out.found[0].matched, "adobe.com");
    assert!(
        !out.found[0].confirmed,
        "a sender only shows an account, not that the address leaked"
    );
    // Busy flag released.
    let again = e.prepare_mailbox_scan(&p.id).unwrap();
    let res = again.run();
    assert_eq!(e.finish_mailbox_scan(again, res).unwrap().known, 1);
}

#[test]
fn imap_login_failure_is_reported() {
    let cert = test_cert();
    let imap = fake_imap(cert.server.clone(), vec![], 1);
    let err = mail::fetch_imap(
        &imap_cfg(imap.port),
        "wrong",
        chrono::Utc::now(),
        &Default::default(),
        None,
        &filter("404ME-AB2CDE"),
    )
    .unwrap_err();
    assert_eq!(err.code(), Some("imapLogin"));
    assert!(
        !imap.log.lock().unwrap().iter().any(|c| c.starts_with("EXAMINE")),
        "nothing read without a login"
    );
}

/// Deleted mails count as scanned, large replies are kept from their headers,
/// known UIDs are skipped unless the server renumbered INBOX.
#[test]
fn imap_skips_known_and_vanished_mails() {
    let cert = test_cert();
    let r = "404ME-AB2CDE";
    let inbox = vec![
        Stored {
            uid: 1,
            size: 100,
            raw: reply_to(r, 1),
        },
        // Vanished between SEARCH and FETCH.
        Stored {
            uid: 2,
            size: 100,
            raw: Vec::new(),
        },
        // Too large to download, but a reply: kept from its headers.
        Stored {
            uid: 3,
            size: mail::MAX_MAIL_BYTES + 1,
            raw: reply_to(r, 3),
        },
        // Too large and not a reply.
        Stored {
            uid: 4,
            size: mail::MAX_MAIL_BYTES + 1,
            raw: b"From: x@example.net\r\nSubject: Fotos\r\n\r\nxxx".to_vec(),
        },
    ];
    let imap = fake_imap(cert.server.clone(), inbox, 7);
    let cfg = imap_cfg(imap.port);
    let since = chrono::Utc::now() - chrono::Duration::days(3);
    let f = filter(r);
    let out = mail::fetch_imap(&cfg, "pw", since, &Default::default(), Some(7), &f).unwrap();
    assert_eq!(out.uid_validity, Some(7));
    let uids: Vec<u32> = out.mails.iter().map(|m| m.uid).collect();
    assert_eq!(uids, [1, 3]);
    assert!(out.mails[1].text.is_empty(), "headers only");
    let mut scanned = out.scanned.clone();
    scanned.sort_unstable();
    assert_eq!(scanned, [1, 2, 3, 4]);
    let search = imap
        .log
        .lock()
        .unwrap()
        .iter()
        .find(|c| c.starts_with("UID SEARCH"))
        .cloned()
        .unwrap();
    assert_eq!(search, format!("UID SEARCH SINCE {}", since.format("%d-%b-%Y")));

    // Known UIDs are skipped …
    imap.log.lock().unwrap().clear();
    let seen = [1, 2, 3, 4].into();
    let out = mail::fetch_imap(&cfg, "pw", since, &seen, Some(7), &f).unwrap();
    assert!(out.mails.is_empty() && out.scanned.is_empty());
    assert!(
        !imap.log.lock().unwrap().iter().any(|c| c.starts_with("UID FETCH")),
        "nothing fetched"
    );
    // … unless UIDVALIDITY changed: then every UID is new.
    let out = mail::fetch_imap(&cfg, "pw", since, &seen, Some(6), &f).unwrap();
    assert_eq!(out.mails.len(), 2);
}

/// At most MAX_KEPT_MAILS replies per sync; the rest stays unscanned for the next one.
#[test]
fn imap_keeps_a_bounded_number_of_replies() {
    let cert = test_cert();
    let r = "404ME-AB2CDE";
    let n = mail::MAX_KEPT_MAILS as u32 + 5;
    let inbox = (1..=n)
        .map(|uid| Stored {
            uid,
            size: 100,
            raw: reply_to(r, uid),
        })
        .collect();
    let imap = fake_imap(cert.server.clone(), inbox, 3);
    let out = mail::fetch_imap(
        &imap_cfg(imap.port),
        "pw",
        chrono::Utc::now(),
        &Default::default(),
        None,
        &filter(r),
    )
    .unwrap();
    assert_eq!(out.mails.len(), mail::MAX_KEPT_MAILS);
    assert_eq!(out.scanned.len(), mail::MAX_KEPT_MAILS);
    assert!(!out.scanned.contains(&n), "left for the next sync");
}
