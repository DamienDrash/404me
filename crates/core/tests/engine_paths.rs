//! Engine paths not covered by `engine.rs`: opening the encrypted store, error
//! branches, child letters, deadlines, search bookkeeping and reply matching.
//!
//! Nothing here touches the OS keychain, the user's home or a real host:
//! keys and passwords come from environment variables set once for this test
//! binary, the data lives in temporary folders, and the only connections go to
//! a closed port on 127.0.0.1.

use std::collections::HashSet;
use std::path::PathBuf;

use chrono::{Duration, Utc};
use four04me_core::Engine;
use four04me_core::Error;
use four04me_core::catalog::Catalog;
use four04me_core::classify::ReplyClass;
use four04me_core::dashboard::{ListingState, Outcome};
use four04me_core::engine::CreateOptions;
use four04me_core::mail::{ImapFetch, IncomingMail, MailConfig, Security, SenderAuth};
use four04me_core::model::{Agent, Channel, Profile, RequestKind, Status};
use four04me_core::paths::Paths;
use four04me_core::search::SearchOutcome;
use four04me_core::store::Store;

const DB_KEY: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";

/// Every test calls this first, so the variables are set before any thread reads them.
fn env() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        // SAFETY: runs once, before any test of this binary reads the environment
        // (every test calls `env()` first and `Once` blocks until it is done).
        unsafe {
            std::env::set_var("FOUR04ME_DB_KEY", DB_KEY);
            std::env::set_var("FOUR04ME_SMTP_PASSWORD", "test-only");
            std::env::set_var("FOUR04ME_IMAP_PASSWORD", "test-only");
            std::env::set_var("FOUR04ME_HOME", home());
        }
    });
}

/// Data folder for `Engine::open_default`: in Cargo's temporary folder, never the user's home.
fn home() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("engine-paths-home-{}", std::process::id()))
}

fn fixture_catalog() -> Catalog {
    Catalog::load_dir(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/catalog")).unwrap()
}

fn engine() -> (Engine, tempfile::TempDir) {
    env();
    let dir = tempfile::tempdir().unwrap();
    let e = Engine::with_parts(
        Store::in_memory().unwrap(),
        fixture_catalog(),
        Paths::at(dir.path().to_path_buf()),
    )
    .unwrap();
    (e, dir)
}

fn person() -> Profile {
    Profile {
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
    }
}

fn profile(e: &Engine) -> Profile {
    e.add_profile(person()).unwrap()
}

/// A port on 127.0.0.1 nobody listens on (bound, then released).
fn closed_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

fn mail_cfg(max_per_hour: u32) -> MailConfig {
    MailConfig {
        from_name: "Erika Mustermann".into(),
        from_email: "erika@mail.example".into(),
        smtp_host: "127.0.0.1".into(),
        smtp_port: closed_port(),
        smtp_security: Security::Tls,
        username: "erika".into(),
        imap_host: Some("127.0.0.1".into()),
        imap_port: closed_port(),
        max_per_hour,
    }
}

fn sent_case(e: &Engine, p: &Profile, broker: &str, days_ago: i64) -> four04me_core::model::Request {
    let r = e.create_request(&p.id, broker, &CreateOptions::default()).unwrap();
    e.mark_sent_manually(
        &r.id,
        Channel::Letter,
        Some(Utc::now() - Duration::days(days_ago)),
        None,
    )
    .unwrap()
}

// ------------------------------------------------------------------ opening

#[test]
fn open_creates_and_reopens_the_encrypted_store() {
    env();
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::at(dir.path().join("data"));
    // Not initialised yet.
    let err = Engine::open(paths.clone(), false).err().unwrap();
    assert_eq!(err.code(), Some("notReady"));
    assert!(!paths.db().exists());

    // First run: folders, database (key from FOUR04ME_DB_KEY), embedded catalog.
    let e = Engine::open(paths.clone(), true).unwrap();
    for d in [paths.evidence_dir(), paths.outbox_dir(), paths.export_dir()] {
        assert!(d.is_dir(), "{d:?}");
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&paths.root).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o700);
    }
    assert_eq!(e.catalog.version, Catalog::embedded().unwrap().version);
    let p = e.add_profile(person()).unwrap();
    drop(e);

    // A cached catalog without a valid signature is ignored.
    std::fs::write(
        paths.catalog_cache(),
        b"{\"version\":\"9999.01.01\",\"brokers\":[],\"authorities\":[]}",
    )
    .unwrap();
    std::fs::write(
        paths.catalog_cache().with_extension("json.minisig"),
        "untrusted comment: x\nnot a signature\n",
    )
    .unwrap();
    let e = Engine::open(paths.clone(), false).unwrap();
    assert_eq!(e.store.profile(&p.id).unwrap().full_name, "Erika Mustermann");
    assert_ne!(e.catalog.version, "9999.01.01");
    assert!(!e.catalog.brokers.is_empty());
    drop(e);
    // Without the signature file the cache is ignored too.
    std::fs::remove_file(paths.catalog_cache().with_extension("json.minisig")).unwrap();
    let e = Engine::with_store(Store::in_memory().unwrap(), paths.clone()).unwrap();
    assert_ne!(e.catalog.version, "9999.01.01");
}

/// The database and its WAL sidecars are owner-only (0600), like the folders (0700);
/// a file left at 0644 by an older version is tightened on the next open.
#[cfg(unix)]
#[test]
fn database_files_are_owner_only() {
    use std::os::unix::fs::PermissionsExt;
    env();
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::at(dir.path().join("data"));
    let mode = |p: &std::path::Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
    let sidecars = |db: &std::path::Path| {
        ["-wal", "-shm"]
            .into_iter()
            .map(|s| {
                let mut x = db.as_os_str().to_owned();
                x.push(s);
                PathBuf::from(x)
            })
            .filter(|p| p.exists())
            .collect::<Vec<_>>()
    };
    let e = Engine::open(paths.clone(), true).unwrap();
    e.add_profile(person()).unwrap();
    assert_eq!(mode(&paths.db()), 0o600);
    for s in sidecars(&paths.db()) {
        assert_eq!(mode(&s), 0o600, "{s:?}");
    }
    drop(e);
    // Loosened (as created by an older version): tightened again on open.
    std::fs::set_permissions(paths.db(), std::fs::Permissions::from_mode(0o644)).unwrap();
    let e = Engine::open(paths.clone(), false).unwrap();
    assert_eq!(mode(&paths.db()), 0o600);
    for s in sidecars(&paths.db()) {
        assert_eq!(mode(&s), 0o600, "{s:?}");
    }
    drop(e);
}

#[test]
fn default_location_comes_from_four04me_home() {
    env();
    assert_eq!(Paths::resolve().unwrap().root, home());
    let e = Engine::open_default(true).unwrap();
    assert_eq!(e.paths.root, home());
    assert!(home().join("404me.db").exists());
    drop(e);
    assert!(Engine::open_default(false).is_ok());
    std::fs::remove_dir_all(home()).unwrap();
}

#[test]
fn database_key_comes_from_the_environment() {
    env();
    let key = four04me_core::secrets::database_key(false).unwrap();
    assert_eq!(hex_of(&key), DB_KEY);
    assert_eq!(four04me_core::secrets::smtp_password_name("erika"), "smtp:erika");
    assert_eq!(four04me_core::secrets::imap_password_name("erika"), "imap:erika");
}

fn hex_of(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

// ------------------------------------------------------------------ requests

#[test]
fn create_many_skips_blocked_and_unknown_brokers() {
    let (e, _d) = engine();
    let p = profile(&e);
    e.create_request(&p.id, "beispiel-adress", &CreateOptions::default())
        .unwrap();
    let ids = ["beispiel-adress", "beispiel-auskunft", "nicht-im-katalog"].map(String::from);
    let opts = CreateOptions {
        access_only: true,
        ..Default::default()
    };
    let (ok, skipped) = e.create_many(&p.id, &ids, &opts).unwrap();
    assert_eq!(ok.len(), 1);
    assert_eq!(ok[0].broker_id, "beispiel-auskunft");
    assert_eq!(ok[0].kind, RequestKind::Access);
    assert_eq!(skipped.len(), 2);
    assert_eq!(skipped[0].0, "beispiel-adress");
    assert_eq!(skipped[0].1.code, "caseStillOpen");
    assert_eq!(skipped[1].0, "nicht-im-katalog");
    assert!(skipped[1].1.text.contains("unknown broker id"), "{:?}", skipped[1].1);
    // An unknown profile: every broker is skipped with the reason.
    let (ok, skipped) = e.create_many("no-such-profile", &ids, &opts).unwrap();
    assert!(ok.is_empty());
    assert_eq!(skipped.len(), 3);
}

#[test]
fn profile_ids_are_kept_and_codes_upper_cased() {
    let (e, _d) = engine();
    let mut p = person();
    p.id = "fixed-id".into();
    let p = e.add_profile(p).unwrap();
    assert_eq!(p.id, "fixed-id");
    assert_eq!(p.country, "DE");
    assert_eq!(p.region.as_deref(), Some("NW"));
}

#[test]
fn agent_signs_the_mandate_and_the_letters() {
    let (e, _d) = engine();
    let mut p = person();
    p.agent = Some(Agent {
        name: "Verbraucherhilfe e.V.".into(),
        address: "Hilfeweg 2, 50667 Köln".into(),
        email: "hilfe@verbraucher.example".into(),
    });
    let p = e.add_profile(p).unwrap();
    let m = e.mandate_text(&p.id, "beispiel-adress", true, "31.12.2027").unwrap();
    assert!(m.body.contains("Verbraucherhilfe e.V."), "{}", m.body);
    assert!(m.body.contains("31.12.2027"), "{}", m.body);
    assert!(e.mandate_text(&p.id, "nicht-im-katalog", true, "x").is_err());
    let r = e
        .create_request(&p.id, "beispiel-adress", &CreateOptions::default())
        .unwrap();
    // Signed by the agent, not by the person, with the agent's address below (#35).
    assert!(
        r.body
            .trim_end()
            .ends_with("Verbraucherhilfe e.V.\nHilfeweg 2, 50667 Köln\nhilfe@verbraucher.example"),
        "{}",
        r.body
    );
}

#[test]
fn escalated_cases_block_new_requests() {
    let (e, _d) = engine();
    let p = profile(&e);
    let r = sent_case(&e, &p, "beispiel-adress", 10);
    e.set_status(&r.id, Status::Rejected, Some("lehnt ab")).unwrap();
    let r = e.escalate(&r.id, "Verbraucherzentrale").unwrap();
    assert_eq!(r.status, Status::Escalated);
    let notes: Vec<_> = e
        .store
        .events(&r.id)
        .unwrap()
        .into_iter()
        .filter(|ev| ev.kind == "note")
        .map(|ev| ev.payload["text"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(notes, ["lehnt ab", "handed over to Verbraucherzentrale"]);
    let err = e.check_may_create(&p.id, "beispiel-adress").unwrap_err();
    assert_eq!(err.code(), Some("caseEscalated"));
    assert_eq!(err.args(), std::slice::from_ref(&r.reference));
    // Setting the same status again changes nothing.
    let again = e.set_status(&r.id, Status::Escalated, None).unwrap();
    assert_eq!(again.status_changed_at, r.status_changed_at);
}

#[test]
fn language_of_follows_the_letter_kind() {
    let (e, _d) = engine();
    let mut p = person();
    p.country = "FR".into();
    p.region = None;
    let p = e.add_profile(p).unwrap();
    let r = sent_case(&e, &p, "beispiel-adress", 50);
    // To the broker: the broker's country.
    assert_eq!(e.language_of(&r).unwrap(), "de");
    // Complaints go to the person's own country.
    let mut c = r.clone();
    c.kind = RequestKind::Complaint;
    assert_eq!(e.language_of(&c).unwrap(), "fr");
    // Broker no longer in the catalog: the person's country.
    let mut gone = r.clone();
    gone.broker_id = "entfernt".into();
    assert_eq!(e.language_of(&gone).unwrap(), "fr");
    // No supervisory authority for FR in the fixture catalog.
    e.set_status(&r.id, Status::Rejected, None).unwrap();
    let err = e.draft_complaint(&r.id, "rejected").unwrap_err();
    assert_eq!(err.code(), Some("noAuthority"));
    assert_eq!(err.args(), ["FR".to_string()]);
}

#[test]
fn child_letters_and_their_effect_on_the_case() {
    let (e, _d) = engine();
    let p = profile(&e);
    // Sent 40 days ago: the deadline has passed, so a reminder is possible below.
    let r = sent_case(&e, &p, "beispiel-adress", 40);
    e.set_status(&r.id, Status::Query, None).unwrap();
    // Identity reply: answers the broker's question, the case is "sent" again.
    let id = e.draft_identity_reply(&r.id).unwrap();
    assert_eq!(id.kind, RequestKind::IdentityReply);
    assert_eq!(id.parent_id.as_deref(), Some(r.id.as_str()));
    assert_eq!(id.recipient, r.recipient);
    assert!(id.body.contains(&r.reference), "{}", id.body);
    // Child letters do not carry the case status.
    assert_eq!(
        e.set_status(&id.id, Status::Completed, None).unwrap_err().code(),
        Some("statusOnMain")
    );
    let sent_child = e
        .mark_sent_manually(&id.id, Channel::Letter, None, Some("per Post"))
        .unwrap();
    assert_eq!(sent_child.status, Status::Sent);
    assert!(sent_child.deadline_at.is_none(), "children have no own deadline");
    e.after_child_sent(&id.id).unwrap();
    assert_eq!(e.store.request(&r.id).unwrap().status, Status::Sent);
    // A sent letter cannot be marked sent again.
    let err = e.mark_sent_manually(&id.id, Channel::Letter, None, None).unwrap_err();
    assert_eq!(err.code(), Some("alreadySent"));
    // A primary request without a parent: nothing to update.
    e.after_child_sent(&r.id).unwrap();
    assert_eq!(e.store.request(&r.id).unwrap().status, Status::Sent);

    // Discarding a child draft is logged on the case.
    let rem = e.draft_reminder(&r.id).unwrap();
    e.discard_draft(&rem.id).unwrap();
    let ev = e.store.events(&r.id).unwrap();
    assert!(
        ev.iter()
            .any(|x| x.kind == "discarded" && x.payload["reference"] == rem.reference.as_str()),
        "{ev:?}"
    );
    assert!(e.store.request(&rem.id).is_err());
}

#[test]
fn outcome_extension_and_complaint_guards() {
    let (e, _d) = engine();
    let p = profile(&e);
    let draft = e
        .create_request(&p.id, "beispiel-adress", &CreateOptions::default())
        .unwrap();
    assert_eq!(
        e.record_extension(&draft.id, Utc::now()).unwrap_err().code(),
        Some("notSentYet")
    );
    assert_eq!(
        e.set_outcome(&draft.id, Outcome::Deleted).unwrap_err().code(),
        Some("outcomeOnCompleted")
    );
    let err = e.draft_complaint(&draft.id, "bored").unwrap_err();
    assert!(err.to_string().contains("unknown complaint reason bored"), "{err}");
    assert!(e.mark_complaint_filed(&draft.id, None).is_err());
}

#[test]
fn complaint_channel_follows_the_authority() {
    let (mut e, _d) = engine();
    let p = profile(&e);
    let r = sent_case(&e, &p, "beispiel-adress", 60);
    e.tick(Utc::now()).unwrap();
    // Portal when the authority has one.
    let c = e.draft_complaint(&r.id, "no_response").unwrap();
    assert_eq!(c.channel, Channel::Portal);
    assert_eq!(c.recipient.as_deref(), Some("https://www.ldi.nrw.de/beschwerde"));
    assert_eq!(e.store.request(&r.id).unwrap().status, Status::ComplaintDrafted);
    e.discard_draft(&c.id).unwrap();
    // Else by mail.
    e.catalog.authorities[0].complaint_url = None;
    let c = e.draft_complaint(&r.id, "no_response").unwrap();
    assert_eq!(
        (c.channel, c.recipient.as_deref()),
        (Channel::Smtp, Some("poststelle@ldi.nrw.de"))
    );
    e.discard_draft(&c.id).unwrap();
    // Else by post.
    e.catalog.authorities[0].email = None;
    let c = e.draft_complaint(&r.id, "no_response").unwrap();
    assert_eq!(c.channel, Channel::Letter);
    assert_eq!(c.recipient.as_deref(), Some("Postfach 20 04 44, 40102 Düsseldorf"));
    // Filing it records the send date and moves the case.
    let filed_at = Utc::now() - Duration::days(1);
    let parent = e.mark_complaint_filed(&c.id, Some(filed_at)).unwrap();
    assert_eq!(parent.status, Status::ComplaintFiled);
    assert_eq!(e.store.request(&c.id).unwrap().sent_at, Some(filed_at));
}

// ------------------------------------------------------------------ sending

#[test]
fn sending_needs_an_account_a_recipient_and_headroom() {
    let (e, _d) = engine();
    let p = profile(&e);
    let r = e
        .create_request(&p.id, "beispiel-adress", &CreateOptions::default())
        .unwrap();
    assert_eq!(e.prepare_send(&r.id).err().unwrap().code(), Some("noMailAccount"));
    assert_eq!(e.test_mail().unwrap_err().code(), Some("noMailAccount"));

    // Hourly limit 0: nothing may go out.
    e.set_mail_config(&mail_cfg(0), None).unwrap();
    let err = e.prepare_send(&r.id).err().unwrap();
    assert_eq!(err.code(), Some("hourlyLimit"));
    assert_eq!(err.args(), ["0".to_string()]);

    // Web-form broker: no mail recipient.
    e.set_mail_config(&mail_cfg(20), None).unwrap();
    let web = e
        .create_request(&p.id, "beispiel-auskunft", &CreateOptions::default())
        .unwrap();
    assert_eq!(e.prepare_send(&web.id).err().unwrap().code(), Some("noRecipient"));

    // Only mail drafts with an address are sendable.
    let sendable: Vec<_> = e.sendable_drafts().unwrap().into_iter().map(|x| x.id).collect();
    assert_eq!(sendable, std::slice::from_ref(&r.id));

    // Delivery fails (nothing listens): the draft stays a draft and is free again.
    let err = e.send(&r.id).unwrap_err();
    assert_eq!(err.kind(), "mail");
    assert_eq!(e.store.request(&r.id).unwrap().status, Status::Draft);
    assert!(e.prepare_send(&r.id).is_ok());
    // The login test reaches the same closed port.
    assert_eq!(e.test_mail().unwrap_err().kind(), "mail");
}

#[test]
fn hourly_limit_counts_sent_mails() {
    let (e, _d) = engine();
    let p = profile(&e);
    e.set_mail_config(&mail_cfg(1), None).unwrap();
    let a = e
        .create_request(&p.id, "beispiel-adress", &CreateOptions::default())
        .unwrap();
    let prepared = e.prepare_send(&a.id).unwrap();
    let a = e.finish_send(prepared, Ok(())).unwrap();
    assert_eq!(a.channel, Channel::Smtp);
    // The reminder answers the sent mail (In-Reply-To), but the hour is used up.
    // (Deadline moved into the past by hand: a reminder needs an expired deadline.)
    e.store
        .update_request(&{
            let mut x = e.store.request(&a.id).unwrap();
            x.status = Status::Overdue;
            x.deadline_at = Some(Utc::now() - Duration::days(10));
            x
        })
        .unwrap();
    let rem = e.draft_reminder(&a.id).unwrap();
    assert_eq!(e.prepare_send(&rem.id).err().unwrap().code(), Some("hourlyLimit"));
    e.set_mail_config(&mail_cfg(5), None).unwrap();
    let prepared = e.prepare_send(&rem.id).unwrap();
    let rem = e.finish_send(prepared, Ok(())).unwrap();
    let ev = e.store.evidence(&rem.id).unwrap();
    let eml = String::from_utf8(e.evidence_bytes(&ev[0]).unwrap()).unwrap();
    let parent_mid = a.message_id.unwrap();
    assert!(eml.contains(&format!("In-Reply-To: {parent_mid}")), "{eml}");
    e.after_child_sent(&rem.id).unwrap();
    assert_eq!(e.store.request(&a.id).unwrap().status, Status::Reminded);
}

#[test]
fn eml_export_uses_the_account_or_a_placeholder_sender() {
    let (e, d) = engine();
    let mut p = person();
    p.emails.clear();
    let p = e.add_profile(p).unwrap();
    let r = e
        .create_request(&p.id, "beispiel-adress", &CreateOptions::default())
        .unwrap();
    // No account, no address in the profile: a placeholder that cannot be delivered to.
    let path = e.export_eml(&r.id).unwrap();
    assert_eq!(path, d.path().join("outbox").join(format!("{}.eml", r.reference)));
    let eml = std::fs::read_to_string(&path).unwrap();
    assert!(eml.contains("absender@example.invalid"), "{eml}");
    let stored = e.store.request(&r.id).unwrap();
    assert_eq!(stored.channel, Channel::Draft);
    let mid = stored.message_id.clone().unwrap();
    // A second export keeps the Message-ID; the account's address is used now.
    e.set_mail_config(&mail_cfg(20), None).unwrap();
    let eml = std::fs::read_to_string(e.export_eml(&r.id).unwrap()).unwrap();
    assert!(eml.contains("erika@mail.example"), "{eml}");
    assert!(eml.contains(&mid), "{eml}");
    // Recording it as sent keeps the exported .eml as evidence.
    let sent = e
        .mark_sent_manually(&r.id, Channel::Draft, None, Some("aus Thunderbird"))
        .unwrap();
    let ev = e.store.evidence(&sent.id).unwrap();
    assert_eq!(ev.len(), 1);
    assert_eq!(ev[0].kind, "mail_sent");
    assert!(
        e.store
            .events(&sent.id)
            .unwrap()
            .iter()
            .any(|x| x.kind == "note" && x.payload["text"] == "aus Thunderbird")
    );
    // Unknown evidence: not found.
    assert!(matches!(e.export_evidence(&r.id, "nope"), Err(Error::NotFound(_))));
}

// ------------------------------------------------------------------ search

#[test]
fn search_bookkeeping_without_network() {
    let (e, _d) = engine();
    let p = profile(&e);
    // The fixture brokers have no search entry: answered without a request.
    let out = e.run_search(&p.id, "beispiel-adress").unwrap();
    assert!(matches!(out, SearchOutcome::NotAllowed { .. }), "{out:?}");
    // At most one search per broker and minute.
    let err = e.prepare_search(&p.id, "beispiel-adress").err().unwrap();
    assert_eq!(err.code(), Some("searchRateLimit"));
    assert_eq!(
        e.set_search_opt_in("beispiel-adress", true).unwrap_err().code(),
        Some("noSearch")
    );
    assert!(e.search_sites().unwrap().is_empty());

    // A hit after a completed case is recorded as a finding and reopens the broker.
    let r = sent_case(&e, &p, "beispiel-auskunft", 20);
    e.set_status(&r.id, Status::Completed, None).unwrap();
    let prepared = e.prepare_search(&p.id, "beispiel-auskunft").unwrap();
    let found = SearchOutcome::Found {
        url: "https://auskunft.example/p/erika".into(),
        snippet_hash: "abc".into(),
    };
    assert_eq!(e.finish_search(prepared, Ok(found.clone())).unwrap(), found);
    assert_eq!(e.store.request(&r.id).unwrap().status, Status::Refound);
    let f = e.store.findings(&p.id, "beispiel-auskunft").unwrap();
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].after_request_id.as_deref(), Some(r.id.as_str()));
    e.check_may_create(&p.id, "beispiel-auskunft").unwrap();

    // A hit without a completed case is only reported; errors pass through.
    e.store
        .set_setting("search-last:beispiel-adress", "2000-01-01T00:00:00Z")
        .unwrap();
    let prepared = e.prepare_search(&p.id, "beispiel-adress").unwrap();
    e.finish_search(prepared, Ok(found)).unwrap();
    assert!(e.store.findings(&p.id, "beispiel-adress").unwrap().is_empty());
    e.store
        .set_setting("search-last:beispiel-adress", "2000-01-01T00:00:00Z")
        .unwrap();
    let prepared = e.prepare_search(&p.id, "beispiel-adress").unwrap();
    assert!(e.finish_search(prepared, Err(Error::Net("down".into()))).is_err());
}

// ------------------------------------------------------------------ deadlines

#[test]
fn tick_drafts_the_complaint_and_flags_a_silent_authority() {
    let (e, _d) = engine();
    let p = profile(&e);
    let r = sent_case(&e, &p, "beispiel-adress", 60);
    // Query cases become overdue too.
    e.set_status(&r.id, Status::Query, None).unwrap();
    let rep = e.tick(Utc::now()).unwrap();
    assert_eq!(rep.overdue, std::slice::from_ref(&r.reference));
    let rem = e
        .store
        .children(&r.id)
        .unwrap()
        .into_iter()
        .find(|c| c.kind == RequestKind::Reminder)
        .unwrap();
    e.mark_sent_manually(&rem.id, Channel::Letter, Some(Utc::now() - Duration::days(20)), None)
        .unwrap();
    e.after_child_sent(&rem.id).unwrap();
    assert_eq!(e.store.request(&r.id).unwrap().status, Status::Reminded);

    // 14 days after the reminder: complaint drafted, once.
    let rep = e.tick(Utc::now()).unwrap();
    assert_eq!(rep.complaints_drafted.len(), 1, "{rep:?}");
    assert!(e.tick(Utc::now()).unwrap().complaints_drafted.is_empty());
    let c = e
        .store
        .children(&r.id)
        .unwrap()
        .into_iter()
        .find(|c| c.kind == RequestKind::Complaint)
        .unwrap();
    assert!(c.body.contains(&r.reference), "{}", c.body);

    // Filed; three months of silence from the authority are flagged once (Art. 78(2)).
    e.mark_complaint_filed(&c.id, Some(Utc::now() - Duration::days(10)))
        .unwrap();
    assert!(e.tick(Utc::now()).unwrap().authority_silent.is_empty());
    let later = Utc::now() + Duration::days(100);
    assert_eq!(
        e.tick(later).unwrap().authority_silent,
        std::slice::from_ref(&r.reference)
    );
    assert!(e.tick(later).unwrap().authority_silent.is_empty());
    // The feed tells the story in the person's language.
    let d = e.dashboard_at(Some(&p.id), "en", later).unwrap();
    let texts: Vec<_> = d.feed.iter().map(|f| f.text.clone()).collect();
    assert!(
        texts.contains(&four04me_core::i18n::t("en", "event.complaint_filed")),
        "{texts:?}"
    );
    assert!(
        texts.contains(&four04me_core::i18n::t("en", "event.query")),
        "{texts:?}"
    );
    // The case summary for an overdue case is due a week after the deadline.
    let sum = e.summaries(Some(&p.id), "en").unwrap();
    assert_eq!(sum.len(), 1);
    assert_eq!(sum[0].case.status, Status::ComplaintFiled);
    assert!(sum[0].due.is_none());
    assert!(e.summaries(Some("someone-else"), "en").unwrap().is_empty());
}

#[test]
fn feed_and_dashboard_cover_every_kind_of_event() {
    let (e, _d) = engine();
    let p = profile(&e);
    // Overdue case with a recorded extension: due a week after the extended deadline.
    let r = sent_case(&e, &p, "beispiel-adress", 60);
    // Six days: past even if the extended deadline fell on a row of days of rest.
    let until = Utc::now() - Duration::days(6);
    e.record_extension(&r.id, until).unwrap();
    e.tick(Utc::now()).unwrap();
    let sum = e.summaries(None, "de").unwrap();
    assert_eq!(sum[0].case.status, Status::Overdue);
    use four04me_core::model::deadlines::{last_day, reminder_due};
    assert_eq!(sum[0].due, Some(reminder_due(last_day(until))));
    e.escalate(&r.id, "Anwalt").unwrap();

    // Confirmed by the broker's reply, no own finding: listed, source "reply".
    let b = sent_case(&e, &p, "beispiel-auskunft", 10);
    let reply = format!(
        "From: service@auskunft.example\r\nSubject: AW: {}\r\nDate: {}\r\n\r\nIhre Daten wurden gesperrt.\r\n",
        b.reference,
        (Utc::now() - Duration::days(1)).to_rfc2822()
    );
    let class = e.add_reply_manually(&b.id, reply.as_bytes()).unwrap();
    let d = e.dashboard(Some(&p.id), "de").unwrap();
    let texts: Vec<_> = d.feed.iter().map(|f| f.text.clone()).collect();
    assert!(
        texts.contains(&four04me_core::i18n::t("de", "event.escalated")),
        "{texts:?}"
    );
    let ext = four04me_core::i18n::tf(
        "de",
        "event.extension",
        &[("date", &four04me_core::i18n::fmt_date(until, "de"))],
    );
    assert!(texts.contains(&ext), "{texts:?}");
    let row = d.brokers.iter().find(|x| x.broker_id == "beispiel-auskunft").unwrap();
    assert_eq!(class, ReplyClass::Confirmed);
    assert_eq!(row.state, ListingState::InProgress);
    assert_eq!(row.source.kind, "reply");
    assert!(row.source.at.is_some());
    // Refound after completion shows in the feed.
    e.set_status(&b.id, Status::Completed, None).unwrap();
    e.record_finding(&p.id, "beispiel-auskunft", "https://auskunft.example/x", "h")
        .unwrap();
    let d = e.dashboard(Some(&p.id), "de").unwrap();
    assert!(
        d.feed
            .iter()
            .any(|f| f.text == four04me_core::i18n::t("de", "event.refound"))
    );
    // Re-check reminders show in the feed as well.
    e.store.log(&b.id, "recheck_due", serde_json::json!({})).unwrap();
    let d = e.dashboard(Some(&p.id), "en").unwrap();
    assert!(
        d.feed
            .iter()
            .any(|f| f.text == four04me_core::i18n::t("en", "event.recheck_due"))
    );
}

// ------------------------------------------------------------------ replies

fn incoming(uid: u32, from: &str, subject: &str, in_reply_to: Vec<String>, raw: &str) -> IncomingMail {
    IncomingMail {
        uid,
        message_id: None,
        in_reply_to,
        from: from.into(),
        subject: subject.into(),
        date: Some(Utc::now() - Duration::hours(1)),
        text: "Ihre Daten wurden gelöscht.".into(),
        raw: raw.as_bytes().to_vec(),
        auth: SenderAuth::default(),
    }
}

#[test]
fn sync_needs_an_account_and_a_sent_request() {
    let (e, _d) = engine();
    let p = profile(&e);
    assert_eq!(e.prepare_sync().err().unwrap().code(), Some("noMailAccount"));
    e.set_mail_config(&mail_cfg(20), None).unwrap();
    // Nothing sent yet: nothing to look for.
    assert!(e.prepare_sync().unwrap().is_none());
    assert!(e.sync_replies().unwrap().is_empty());
    sent_case(&e, &p, "beispiel-adress", 3);
    // One sync at a time.
    let first = e.prepare_sync().unwrap().unwrap();
    assert_eq!(e.prepare_sync().err().unwrap().code(), Some("syncBusy"));
    assert!(e.finish_sync(first, Err(Error::Mail("down".into()))).is_err());
    // Released after the failure; the IMAP server (a closed local port) is unreachable.
    let err = e.sync_replies().unwrap_err();
    assert_eq!(err.kind(), "mail");
    assert!(e.prepare_sync().unwrap().is_some());
}

#[test]
fn fetched_replies_are_matched_to_their_cases() {
    let (e, _d) = engine();
    let p = profile(&e);
    e.set_mail_config(&mail_cfg(20), None).unwrap();
    let a = e
        .create_request(&p.id, "beispiel-adress", &CreateOptions::default())
        .unwrap();
    let a = e.finish_send(e.prepare_send(&a.id).unwrap(), Ok(())).unwrap();
    // Sent 40 days ago (deadline passed, so a reminder is possible).
    let b = sent_case(&e, &p, "beispiel-auskunft", 40);
    // A reminder for B: replies quoting the reminder's reference land on the case.
    let mut rem = e.draft_reminder(&b.id).unwrap();
    rem = e.mark_sent_manually(&rem.id, Channel::Letter, None, None).unwrap();

    let mails = vec![
        // By Message-ID, from the broker's own domain.
        incoming(
            1,
            "Datenschutz <datenschutz@beispiel.example>",
            "AW: Ihr Schreiben",
            vec!["<unknown@x>".into(), a.message_id.clone().unwrap()],
            "raw-1",
        ),
        // By reference of the reminder, from a stranger: kept with a warning.
        incoming(2, "x@evil.example", &format!("AW: {}", rem.reference), vec![], "raw-2"),
        // Unknown reference and no Message-ID: ignored.
        incoming(3, "shop@example.com", "404ME-ZZZZZZ Angebot", vec![], "raw-3"),
        // The same mail again (e.g. renumbered INBOX): stored once.
        incoming(
            4,
            "datenschutz@beispiel.example",
            "AW",
            vec![a.message_id.clone().unwrap()],
            "raw-1",
        ),
    ];
    let prepared = e.prepare_sync().unwrap().unwrap();
    let fetched = ImapFetch {
        uid_validity: Some(7),
        scanned: vec![1, 2, 3, 4],
        mails,
    };
    let out = e.finish_sync(prepared, Ok(fetched)).unwrap();
    assert_eq!(out.len(), 2, "{out:?}");
    assert_eq!(out[0].reference, a.reference);
    assert_eq!(out[0].sender_warning, None);
    assert_eq!(out[0].suggestion, ReplyClass::Confirmed);
    assert_eq!(out[1].reference, b.reference);
    assert_eq!(out[1].broker_id, "beispiel-auskunft");
    assert_eq!(out[1].sender_warning.as_deref(), Some("senderUnknown"));
    assert_eq!(
        e.store
            .evidence(&a.id)
            .unwrap()
            .iter()
            .filter(|x| x.kind == "mail_received")
            .count(),
        1
    );
    assert_eq!(e.store.setting("imap-uidvalidity").unwrap().as_deref(), Some("7"));
    let seen: HashSet<u32> = serde_json::from_str(&e.store.setting("imap-seen").unwrap().unwrap()).unwrap();
    assert_eq!(seen, HashSet::from([1, 2, 3, 4]));

    // A new UIDVALIDITY voids the old UIDs.
    let prepared = e.prepare_sync().unwrap().unwrap();
    let fetched = ImapFetch {
        uid_validity: Some(8),
        scanned: vec![1],
        mails: vec![],
    };
    assert!(e.finish_sync(prepared, Ok(fetched)).unwrap().is_empty());
    let seen: HashSet<u32> = serde_json::from_str(&e.store.setting("imap-seen").unwrap().unwrap()).unwrap();
    assert_eq!(seen, HashSet::from([1]));
    assert_eq!(e.store.setting("imap-uidvalidity").unwrap().as_deref(), Some("8"));
    // The timeline (used in letters) marks the stranger's reply neutrally.
    let tl = e.case_timeline(&e.store.request(&b.id).unwrap(), "en").unwrap();
    let warn = four04me_core::i18n::t("en", "timeline.sender_unconfirmed");
    assert!(tl.iter().any(|(_, t)| t.contains(&warn)), "{tl:?}");
}

#[test]
fn completion_outcome_follows_the_latest_reply() {
    let (e, _d) = engine();
    let p = profile(&e);
    let r = sent_case(&e, &p, "beispiel-adress", 10);
    let reply = format!(
        "From: datenschutz@beispiel.example\r\nSubject: AW: {}\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nIhre Daten wurden gelöscht.\r\n",
        r.reference
    );
    assert_eq!(
        e.add_reply_manually(&r.id, reply.as_bytes()).unwrap(),
        ReplyClass::Confirmed
    );
    e.set_status(&r.id, Status::Completed, None).unwrap();
    let outcome = e
        .store
        .events(&r.id)
        .unwrap()
        .into_iter()
        .rfind(|x| x.kind == "outcome")
        .unwrap();
    assert_eq!(outcome.payload["outcome"], "deleted");
    assert_eq!(outcome.payload["source"], "reply");
    e.set_outcome(&r.id, Outcome::NoData).unwrap();
    assert!(e.add_reply_manually("missing", reply.as_bytes()).is_err());
}

// ------------------------------------------------ internal round RC/1

/// H2: a recorded extension discards the reminder that denies it and lets the case wait.
#[test]
fn an_extension_discards_the_outdated_reminder() {
    let (e, _d) = engine();
    let p = profile(&e);
    let r = sent_case(&e, &p, "beispiel-adress", 60);
    assert_eq!(e.tick(Utc::now()).unwrap().reminders_drafted.len(), 1);
    let r = e.record_extension(&r.id, Utc::now() + Duration::days(20)).unwrap();
    assert_eq!(r.status, Status::Sent);
    assert!(e.store.children(&r.id).unwrap().is_empty());
    assert_eq!(e.draft_reminder(&r.id).unwrap_err().code(), Some("notOverdueYet"));
    let rep = e.tick(Utc::now()).unwrap();
    assert!(rep.overdue.is_empty() && rep.reminders_drafted.is_empty(), "{rep:?}");
}

/// M8: a second call returns the open draft.
#[test]
fn a_reminder_is_drafted_once() {
    let (e, _d) = engine();
    let p = profile(&e);
    let r = sent_case(&e, &p, "beispiel-adress", 60);
    let a = e.draft_reminder(&r.id).unwrap();
    assert_eq!(e.draft_reminder(&r.id).unwrap().id, a.id);
}

/// H3: a case without a known authority is reported, all others are processed.
/// M1: an authority without a postal address leaves no "None" in the complaint.
#[test]
fn one_blocked_case_does_not_stop_the_deadlines_of_others() {
    let (e, _d) = engine();
    let mut abroad = person();
    abroad.full_name = "Person In Bulgaria".into();
    abroad.country = "BG".into();
    abroad.region = None;
    let abroad = e.add_profile(abroad).unwrap();
    let blocked = sent_case(&e, &abroad, "beispiel-adress", 90);
    let rem = e.draft_reminder(&blocked.id).unwrap();
    e.tick(Utc::now()).unwrap();
    e.mark_sent_manually(&rem.id, Channel::Letter, Some(Utc::now() - Duration::days(20)), None)
        .unwrap();
    e.after_child_sent(&rem.id).unwrap();
    let p = profile(&e);
    let other = sent_case(&e, &p, "beispiel-adress", 60);
    let rep = e.tick(Utc::now()).unwrap();
    assert_eq!(rep.failed.len(), 1, "{rep:?}");
    assert_eq!(rep.failed[0].reference, blocked.reference);
    assert_eq!(rep.failed[0].code.as_deref(), Some("noAuthority"));
    assert_eq!(e.store.request(&other.id).unwrap().status, Status::Overdue);
    let c = e.draft_complaint(&other.id, "no_response").unwrap();
    assert!(!c.body.lines().any(|l| l.trim() == "None"), "{}", c.body);
}

/// M2: "after confirmed erasure" is not claimed when the broker said it held no data.
#[test]
fn refound_complaint_states_the_recorded_outcome() {
    let (e, _d) = engine();
    let p = profile(&e);
    let r = sent_case(&e, &p, "beispiel-adress", 20);
    e.set_status(&r.id, Status::Completed, None).unwrap();
    e.set_outcome(&r.id, Outcome::NoData).unwrap();
    e.record_finding(&p.id, "beispiel-adress", "https://example.org/x", "manual")
        .unwrap();
    let c = e.draft_complaint(&r.id, "refound").unwrap();
    assert!(c.body.contains("es seien keine Daten gespeichert"), "{}", c.body);
    assert!(!c.body.contains("bestätigter Löschung"), "{}", c.body);
}

/// M10: tomorrow is not a date on which something was sent.
#[test]
fn a_send_date_tomorrow_is_refused() {
    let (e, _d) = engine();
    let p = profile(&e);
    let r = e
        .create_request(&p.id, "beispiel-adress", &CreateOptions::default())
        .unwrap();
    let res = e.mark_sent_manually(&r.id, Channel::Letter, Some(Utc::now() + Duration::days(1)), None);
    assert_eq!(res.unwrap_err().code(), Some("sentInFuture"));
}

// ------------------------------------------------ internal round RC/2

/// R2-1: an extension also discards a complaint that says nobody answered in time.
#[test]
fn an_extension_discards_the_no_response_complaint() {
    let (e, _d) = engine();
    let p = profile(&e);
    let r = sent_case(&e, &p, "beispiel-adress", 60);
    e.tick(Utc::now()).unwrap();
    e.draft_complaint(&r.id, "no_response").unwrap();
    let r = e.record_extension(&r.id, Utc::now() + Duration::days(20)).unwrap();
    assert_eq!(r.status, Status::Sent);
    assert!(e.store.children(&r.id).unwrap().is_empty());
}

/// R2-2: a reminder that an earlier version left in place after an extension can
/// neither be sent nor exported, and the next `tick` removes it.
#[test]
fn a_stale_reminder_from_an_earlier_version_is_blocked_and_removed() {
    let (e, _d) = engine();
    e.set_mail_config(&mail_cfg(5), None).unwrap();
    let p = profile(&e);
    let r = sent_case(&e, &p, "beispiel-adress", 60);
    e.tick(Utc::now()).unwrap();
    let rem = e.draft_reminder(&r.id).unwrap();
    // What 1.0.0-rc.1 did: it only stored the date.
    let mut c = e.store.request(&r.id).unwrap();
    c.extended_until = Some(Utc::now() + Duration::days(20));
    e.store.update_request(&c).unwrap();
    e.store.log(&r.id, "extension", serde_json::json!({})).unwrap();
    assert_eq!(e.prepare_send(&rem.id).err().unwrap().code(), Some("draftOutdated"));
    assert_eq!(e.export_eml(&rem.id).unwrap_err().code(), Some("draftOutdated"));
    assert_eq!(e.export_text(&rem.id).unwrap_err().code(), Some("draftOutdated"));
    e.tick(Utc::now()).unwrap();
    assert!(e.store.children(&r.id).unwrap().is_empty());
    assert_eq!(e.store.request(&r.id).unwrap().status, Status::Sent);
}

/// R2-4: an exported reminder may have been sent before the extension arrived: it stays
/// and its sending can be recorded. The new deadline gets its own reminder.
#[test]
fn an_exported_reminder_survives_an_extension() {
    let (e, _d) = engine();
    let p = profile(&e);
    let r = sent_case(&e, &p, "beispiel-adress", 60);
    let rem = e.draft_reminder(&r.id).unwrap();
    e.export_text(&rem.id).unwrap();
    // Extended deadline already over, so that `tick` goes on at once.
    e.record_extension(&r.id, Utc::now() - Duration::days(15)).unwrap();
    assert_eq!(e.export_text(&rem.id).unwrap_err().code(), Some("draftOutdated"));
    let rep = e.tick(Utc::now()).unwrap();
    assert_eq!(rep.reminders_drafted.len(), 1, "{rep:?}");
    let at = Utc::now() - Duration::days(16);
    let sent = e.mark_sent_manually(&rem.id, Channel::Letter, Some(at), None).unwrap();
    assert_eq!(sent.sent_at, Some(at));
}

/// R2-6: a complaint about data found again can be filed.
#[test]
fn a_refound_complaint_can_be_filed() {
    let (e, _d) = engine();
    let p = profile(&e);
    let r = sent_case(&e, &p, "beispiel-adress", 20);
    e.set_status(&r.id, Status::Completed, None).unwrap();
    e.record_finding(&p.id, "beispiel-adress", "https://example.org/x", "manual")
        .unwrap();
    let c = e.draft_complaint(&r.id, "refound").unwrap();
    let case = e.mark_complaint_filed(&c.id, None).unwrap();
    assert_eq!(case.status, Status::Refound);
    let rep = e.tick(Utc::now() + Duration::days(100)).unwrap();
    assert_eq!(rep.authority_silent, vec![r.reference]);
}

/// R2-7: a reminder sent before `tick` noticed the missed deadline moves the case on.
#[test]
fn a_reminder_sent_before_tick_moves_the_case_on() {
    let (e, _d) = engine();
    let p = profile(&e);
    let r = sent_case(&e, &p, "beispiel-adress", 60);
    let rem = e.draft_reminder(&r.id).unwrap();
    e.mark_sent_manually(&rem.id, Channel::Letter, Some(Utc::now() - Duration::days(20)), None)
        .unwrap();
    e.after_child_sent(&rem.id).unwrap();
    assert_eq!(e.store.request(&r.id).unwrap().status, Status::Reminded);
    assert_eq!(e.tick(Utc::now()).unwrap().complaints_drafted.len(), 1);
}

/// R2-3, R2-8: only the deadline sentence is restated, whatever date it had.
#[test]
fn restating_the_deadline_leaves_the_users_own_dates_alone() {
    use four04me_core::i18n::fmt_date;
    use four04me_core::model::deadlines::response_deadline;
    let (e, _d) = engine();
    let p = profile(&e);
    let sent = Utc::now() - Duration::days(5);
    let (today, then) = (
        fmt_date(response_deadline(Utc::now()), "de"),
        fmt_date(response_deadline(sent), "de"),
    );
    let own = format!("Ich ziehe am {then} um, danach am {today}.");
    let opts = CreateOptions {
        objection_reasons: Some(own.clone()),
        ..Default::default()
    };
    let r = e.create_request(&p.id, "beispiel-adress", &opts).unwrap();
    let r = e.mark_sent_manually(&r.id, Channel::Letter, Some(sent), None).unwrap();
    assert!(r.body.contains(&own), "{}", r.body);
    assert!(r.body.contains(&format!("also bis zum {then}")), "{}", r.body);
}

// ------------------------------------------------ internal round RC/3

/// R3-1: unsent drafts of 1.0.0-alpha.1 (other wording) get the current deadline too.
#[test]
fn drafts_with_the_alpha_wording_are_restated() {
    use four04me_core::i18n::fmt_date;
    use four04me_core::model::deadlines::response_deadline;
    let cases = [
        ("de", "Bitte antworten Sie bis spätestens {} (Art. 12 Abs. 3 DSGVO)."),
        ("en", "Please reply by {} (Art. 12(3) GDPR)."),
        ("fr", "Je vous prie de répondre au plus tard le {} (article 12)."),
        ("es", "Les ruego que respondan a más tardar el {} (artículo 12)."),
        ("it", "Vi prego di rispondere entro il {} (articolo 12)."),
        ("ru", "Прошу ответить не позднее {} (ст. 12 п. 3)."),
        ("bg", "Моля, отговорете не по-късно от {} (член 12)."),
        ("tr", "Lütfen en geç {} tarihine kadar yanıt veriniz."),
    ];
    for (lang, text) in cases {
        let (e, _d) = engine();
        let mut p = profile(&e);
        p.letter_language = Some(lang.into());
        e.store.save_profile(&p).unwrap();
        let mut r = e
            .create_request(&p.id, "beispiel-adress", &CreateOptions::default())
            .unwrap();
        let old = fmt_date(Utc::now() - Duration::days(400), lang);
        r.body = text.replace("{}", &old);
        e.store.delete_request(&r.id).unwrap();
        e.store.insert_request(&r).unwrap();
        let body = e.refresh_draft(&r.id).unwrap().body;
        let new = fmt_date(response_deadline(Utc::now()), lang);
        assert_eq!(body, text.replace("{}", &new), "{lang}");
    }
}

/// R3-2: the history names the deadline that was missed, also after an extension.
#[test]
fn the_history_keeps_the_missed_deadline_after_an_extension() {
    let (e, _d) = engine();
    let p = profile(&e);
    let r = sent_case(&e, &p, "beispiel-adress", 60);
    let missed = r.effective_deadline().unwrap();
    e.tick(Utc::now()).unwrap();
    let text = four04me_core::i18n::t("de", "event.overdue");
    let day = |r: &four04me_core::model::Request| {
        let tl = e.case_timeline(r, "de").unwrap();
        tl.iter().find(|(_, t)| *t == text).unwrap().0
    };
    assert_eq!(day(&e.store.request(&r.id).unwrap()), missed);
    let r = e.record_extension(&r.id, Utc::now() + Duration::days(20)).unwrap();
    assert_eq!(day(&r), missed);
}

/// R3-3, R3-4: after any extension the case waits, gets its own reminder and only then a
/// complaint – also if the extended deadline has passed already. No flip-flop.
#[test]
fn an_extension_starts_the_follow_up_again() {
    let (e, _d) = engine();
    let p = profile(&e);
    let r = sent_case(&e, &p, "beispiel-adress", 70);
    e.tick(Utc::now()).unwrap();
    let send_reminder = |days: i64| {
        let rem = e.draft_reminder(&r.id).unwrap();
        e.mark_sent_manually(&rem.id, Channel::Letter, Some(Utc::now() - Duration::days(days)), None)
            .unwrap();
        e.after_child_sent(&rem.id).unwrap();
    };
    send_reminder(30);
    assert_eq!(e.tick(Utc::now()).unwrap().complaints_drafted.len(), 1);
    let c = e.record_extension(&r.id, Utc::now() - Duration::days(15)).unwrap();
    assert_eq!(c.status, Status::Sent);
    let rep = e.tick(Utc::now()).unwrap();
    assert_eq!((rep.overdue.len(), rep.reminders_drafted.len()), (1, 1), "{rep:?}");
    assert!(rep.complaints_drafted.is_empty(), "{rep:?}");
    let again = e.tick(Utc::now()).unwrap();
    assert!(
        again.overdue.is_empty() && again.reminders_drafted.is_empty(),
        "{again:?}"
    );
    send_reminder(14);
    assert_eq!(e.tick(Utc::now()).unwrap().complaints_drafted.len(), 1);
}

/// R3-5: the watch on the authority runs per complaint, not for the closed one.
#[test]
fn the_authority_watch_runs_per_complaint() {
    let (e, _d) = engine();
    let p = profile(&e);
    let r = sent_case(&e, &p, "beispiel-adress", 200);
    let first = e.draft_complaint(&r.id, "obstruction").unwrap();
    e.mark_complaint_filed(&first.id, Some(Utc::now() - Duration::days(120)))
        .unwrap();
    assert_eq!(e.tick(Utc::now()).unwrap().authority_silent.len(), 1);
    e.set_status(&r.id, Status::Completed, None).unwrap();
    e.record_finding(&p.id, "beispiel-adress", "https://example.org/x", "manual")
        .unwrap();
    let later = Utc::now() + Duration::days(100);
    assert!(e.tick(later).unwrap().authority_silent.is_empty());
    let c = e.draft_complaint(&r.id, "refound").unwrap();
    e.mark_complaint_filed(&c.id, None).unwrap();
    assert_eq!(e.tick(later).unwrap().authority_silent.len(), 1);
}

// ------------------------------------------------ internal round RC/4

/// R4-1: an extension stored by 1.0.0-alpha.1 (23:59 UTC) means the day that was entered.
#[test]
fn an_alpha_extension_keeps_the_day_that_was_entered() {
    use chrono::TimeZone;
    let (e, _d) = engine();
    let p = profile(&e);
    let r = sent_case(&e, &p, "beispiel-adress", 5);
    let mut c = e.store.request(&r.id).unwrap();
    c.extended_until = Some(Utc.with_ymd_and_hms(2027, 1, 6, 23, 59, 0).unwrap());
    e.store.update_request(&c).unwrap();
    let read = e.store.request(&r.id).unwrap().extended_until.unwrap();
    let day = read.with_timezone(&chrono::Local).date_naive();
    assert_eq!(day.to_string(), "2027-01-06");
}

/// R4-2: a case that is overdue again after an extension into the past is shown as stuck,
/// not as unknown.
#[test]
fn an_overdue_case_after_a_past_extension_is_stuck_in_the_dashboard() {
    let (e, _d) = engine();
    let p = profile(&e);
    let r = sent_case(&e, &p, "beispiel-adress", 70);
    e.tick(Utc::now()).unwrap();
    let before = e.dashboard(Some(&p.id), "de").unwrap();
    e.record_extension(&r.id, Utc::now() - Duration::days(15)).unwrap();
    e.tick(Utc::now()).unwrap();
    assert_eq!(e.store.request(&r.id).unwrap().status, Status::Overdue);
    let after = e.dashboard(Some(&p.id), "de").unwrap();
    let state = |d: &four04me_core::dashboard::Dashboard| format!("{:?}", d.brokers[0].state);
    assert_eq!(state(&after), state(&before));
}
