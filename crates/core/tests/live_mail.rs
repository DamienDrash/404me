//! Live mail run against a real mailbox (roadmap A2, M1.8, M1.12). Ignored by default:
//! it needs a real account and sends one real mail – only to the account's own address.
//!
//! The test broker's privacy address is the account's own address with a `+404me-broker`
//! tag, so the request lands in the same inbox and no third party receives anything. The
//! delivered copy then serves as the "reply": the sync must find it over IMAPS (read only)
//! and attach it to the case by its reference.
//!
//! ```sh
//! FOUR04ME_LIVE_EMAIL=you@example.org FOUR04ME_LIVE_SMTP=smtp.example.org:465 \
//! FOUR04ME_LIVE_IMAP=imap.example.org:993 FOUR04ME_SMTP_PASSWORD=… FOUR04ME_IMAP_PASSWORD=… \
//! cargo test -p four04me-core --test live_mail -- --ignored --nocapture
//! ```
//!
//! Optionally a second, foreign account then answers like a broker (In-Reply-To the
//! request, a deletion confirmation): set `FOUR04ME_LIVE_REPLY_EMAIL`,
//! `FOUR04ME_LIVE_REPLY_SMTP` (host:port) and `FOUR04ME_LIVE_REPLY_PASSWORD`. The sync must
//! attach that reply to the case and suggest "confirmed".
//!
//! Passwords come only from the environment (never the keychain, never printed); the data
//! directory is a fresh temporary one. Port 465 means implicit TLS, anything else STARTTLS.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use four04me_core::Engine;
use four04me_core::catalog::Catalog;
use four04me_core::classify::ReplyClass;
use four04me_core::engine::CreateOptions;
use four04me_core::mail::{self, MailConfig, Security};
use four04me_core::model::{Profile, Status};
use four04me_core::paths::Paths;
use four04me_core::store::Store;

fn var(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("{name} is not set"))
}

fn host_port(v: &str) -> (String, u16) {
    let (h, p) = v.rsplit_once(':').expect("host:port");
    (h.to_string(), p.parse().expect("port"))
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

#[test]
#[ignore = "needs a real mailbox; see the module documentation"]
fn live_send_and_sync_to_own_mailbox() {
    let email = var("FOUR04ME_LIVE_EMAIL");
    let (smtp_host, smtp_port) = host_port(&var("FOUR04ME_LIVE_SMTP"));
    let (imap_host, imap_port) = host_port(&var("FOUR04ME_LIVE_IMAP"));
    var("FOUR04ME_SMTP_PASSWORD");
    var("FOUR04ME_IMAP_PASSWORD");
    let (local, domain) = email.split_once('@').expect("an e-mail address");
    let broker_address = format!("{local}+404me-broker@{domain}");

    // Catalog: the test fixture, with the broker's address pointed at the own mailbox.
    let dir = tempfile::tempdir().unwrap();
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/catalog");
    let catalog_dir = dir.path().join("catalog");
    copy_dir(&fixture, &catalog_dir);
    let broker_file = catalog_dir.join("brokers/de/beispiel-adress.yaml");
    let yaml = std::fs::read_to_string(&broker_file).unwrap();
    assert!(yaml.contains("datenschutz@beispiel.example"));
    std::fs::write(
        &broker_file,
        yaml.replace("datenschutz@beispiel.example", &broker_address),
    )
    .unwrap();
    let catalog = Catalog::load_dir(&catalog_dir).unwrap();
    let e = Engine::with_parts(Store::in_memory().unwrap(), catalog, Paths::at(dir.path().join("data"))).unwrap();

    let p = e
        .add_profile(Profile {
            id: String::new(),
            full_name: "404ME Live-Test".into(),
            address: "Teststraße 1, 12345 Teststadt".into(),
            previous_addresses: vec![],
            emails: vec![email.clone()],
            phones: vec![],
            birthdate: None,
            country: "de".into(),
            region: None,
            language: "de".into(),
            letter_language: None,
            agent: None,
        })
        .unwrap();
    let cfg = MailConfig {
        from_name: "404ME Live-Test".into(),
        from_email: email.clone(),
        smtp_host,
        smtp_port,
        smtp_security: if smtp_port == 465 {
            Security::Tls
        } else {
            Security::Starttls
        },
        username: email.clone(),
        imap_host: Some(imap_host),
        imap_port,
        max_per_hour: 20,
    };
    e.set_mail_config(&cfg, None).unwrap();

    // 1. Login test, then the app's send path: prepare, deliver, finish.
    mail::test_smtp(&cfg, &var("FOUR04ME_SMTP_PASSWORD")).expect("SMTP login");
    println!("SMTP login ok");
    let draft = e
        .create_request(&p.id, "beispiel-adress", &CreateOptions::default())
        .unwrap();
    assert_eq!(draft.recipient.as_deref(), Some(broker_address.as_str()));
    let prepared = e.prepare_send(&draft.id).unwrap();
    let delivered = Engine::deliver(&prepared);
    let sent = e.finish_send(prepared, delivered).expect("send");
    assert_eq!(sent.status, Status::Sent);
    println!(
        "sent {} to the own mailbox, Message-ID {:?}",
        sent.reference, sent.message_id
    );

    // 2. Sync until the delivered copy shows up (mail servers take a moment).
    let start = Instant::now();
    let synced = loop {
        let got = e.sync_replies().expect("IMAP sync");
        if !got.is_empty() {
            break got;
        }
        assert!(
            start.elapsed() < Duration::from_secs(180),
            "nothing arrived within 3 minutes"
        );
        std::thread::sleep(Duration::from_secs(10));
    };
    println!("synced after {:?}: {} mail(s)", start.elapsed(), synced.len());
    assert!(synced.iter().all(|s| s.reference == sent.reference), "{synced:?}");
    let evidence = e.store.evidence(&sent.id).unwrap();
    assert!(evidence.iter().any(|x| x.kind == "mail_received"), "{evidence:?}");

    // 3. A second sync attaches nothing twice.
    assert!(e.sync_replies().unwrap().is_empty(), "second sync found mail again");
    println!("second sync: nothing new");

    // 4. Optional: a foreign account answers like a broker would.
    let Ok(reply_from) = std::env::var("FOUR04ME_LIVE_REPLY_EMAIL") else {
        println!("no FOUR04ME_LIVE_REPLY_EMAIL: foreign reply skipped");
        return;
    };
    let (reply_host, reply_port) = host_port(&var("FOUR04ME_LIVE_REPLY_SMTP"));
    let broker_cfg = MailConfig {
        from_name: "Datenschutz Beispiel Adress (Live-Test)".into(),
        from_email: reply_from.clone(),
        smtp_host: reply_host,
        smtp_port: reply_port,
        smtp_security: if reply_port == 465 {
            Security::Tls
        } else {
            Security::Starttls
        },
        username: reply_from.clone(),
        imap_host: None,
        imap_port: 993,
        max_per_hour: 20,
    };
    let mid = sent.message_id.clone().expect("Message-ID of the request");
    let reply_mid = mail::message_id(&reply_from, &format!("{}-reply", sent.reference));
    let subject = format!("AW: {}", sent.subject);
    let body = format!(
        "Sehr geehrte Damen und Herren,\n\nwir bestätigen Ihnen, dass Ihre Daten gelöscht wurden und ein \
         Sperrvermerk gesetzt ist (Ihr Zeichen {}).\n\nLive-Test von 404ME – keine echte Broker-Antwort.\n",
        sent.reference
    );
    let msg = mail::build(
        &broker_cfg,
        &mail::OutgoingMail {
            to: &email,
            subject: &subject,
            body: &body,
            message_id: &reply_mid,
            in_reply_to: Some(&mid),
        },
    )
    .unwrap();
    mail::send_smtp(&broker_cfg, &var("FOUR04ME_LIVE_REPLY_PASSWORD"), &msg).expect("send the foreign reply");
    println!("foreign reply sent from {reply_from}");

    let start = Instant::now();
    let synced = loop {
        let got = e.sync_replies().expect("IMAP sync");
        if !got.is_empty() {
            break got;
        }
        assert!(
            start.elapsed() < Duration::from_secs(300),
            "the foreign reply did not arrive within 5 minutes"
        );
        std::thread::sleep(Duration::from_secs(10));
    };
    println!(
        "synced after {:?}: {:?}",
        start.elapsed(),
        synced.iter().map(|s| (&s.from, &s.suggestion)).collect::<Vec<_>>()
    );
    assert_eq!(synced.len(), 1, "{synced:?}");
    assert_eq!(synced[0].reference, sent.reference);
    assert!(synced[0].from.contains(&reply_from), "{synced:?}");
    assert_eq!(synced[0].suggestion, ReplyClass::Confirmed);
    assert!(e.sync_replies().unwrap().is_empty(), "the reply was attached twice");
    println!(
        "foreign reply attached to {} and classified as confirmed",
        sent.reference
    );
}
