//! Data leaks: matching, steps, leak cases and their letters, HIBP account search
//! (against a local fake server – never the real one) and the leak list download.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use chrono::{Duration, Utc};
use four04me_core::Engine;
use four04me_core::catalog::Catalog;
use four04me_core::leaks::{self, Controller, LeakSource, LeakState};
use four04me_core::model::{Agent, Channel, Profile, RequestKind, Status};
use four04me_core::paths::Paths;
use four04me_core::store::Store;

const LIST: &str = r#"{"fetched_at":"2026-12-01T00:00:00Z","breaches":[
 {"Name":"Adobe","Title":"Adobe","Domain":"adobe.com","BreachDate":"2013-10-04","AddedDate":"2013-12-04T00:00:00Z",
  "PwnCount":152445165,"Description":"In October 2013, 153 million Adobe accounts were breached.",
  "DataClasses":["Email addresses","Password hints","Passwords","Usernames"],"IsVerified":true},
 {"Name":"Shop","Title":"Shop GmbH","Domain":"shop.example","BreachDate":"2024-02-01","AddedDate":"2024-03-01T00:00:00Z",
  "PwnCount":1000,"Description":"","DataClasses":["Names","Physical addresses","Dates of birth"],"IsVerified":false,
  "IsSensitive":true},
 {"Name":"Combo","Title":"Combo list","Domain":"","BreachDate":"2019-01-07","AddedDate":"2019-01-16T00:00:00Z",
  "PwnCount":5,"Description":"","DataClasses":["Email addresses","Passwords"],"IsSpamList":true}
]}"#;

/// The same key for every test in this binary (environment variables are process-wide).
const TEST_KEY: &str = "0123456789abcdef0123456789abcdef";

fn engine() -> (Engine, tempfile::TempDir) {
    // Never the keychain in tests.
    unsafe { std::env::set_var("FOUR04ME_HIBP_KEY", TEST_KEY) };
    let dir = tempfile::tempdir().unwrap();
    let cat = Catalog::load_dir(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/catalog")).unwrap();
    let e = Engine::with_parts(Store::in_memory().unwrap(), cat, Paths::at(dir.path().to_path_buf())).unwrap();
    (e, dir)
}

fn with_list(e: &Engine) {
    std::fs::write(e.paths.breach_list(), LIST).unwrap();
}

fn profile(e: &Engine, agent: bool) -> Profile {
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
        agent: agent.then(|| Agent {
            name: "Verein Beispiel e.V.".into(),
            address: "Vereinsweg 9, 10115 Berlin".into(),
            email: "hilfe@verein.example".into(),
        }),
    })
    .unwrap()
}

fn adobe() -> Controller {
    Controller {
        name: "Adobe Systems Software Ireland Ltd".into(),
        email: Some(" privacy@adobe.example ".into()),
        postal: Some("4-6 Riverwalk, Citywest, Dublin 24".into()),
        country: Some("ie".into()),
    }
}

fn code(e: four04me_core::Error) -> String {
    e.code().unwrap_or("").to_string()
}

#[test]
fn domains_are_matched_on_the_device() {
    let (e, _d) = engine();
    let p = profile(&e, false);
    assert_eq!(
        code(e.check_leaks_by_domain(&p.id, &["adobe.com".into()]).unwrap_err()),
        "breachListMissing"
    );
    with_list(&e);
    let r = e
        .check_leaks_by_domain(
            &p.id,
            &[
                "https://www.adobe.com/login".into(),
                "x@shop.example".into(),
                "combo.example".into(),
            ],
        )
        .unwrap();
    let names: Vec<_> = r.found.iter().map(|l| l.breach.as_str()).collect();
    assert_eq!(names, ["Adobe", "Shop"]);
    assert!(r.found.iter().all(|l| l.source == LeakSource::Domain && !l.confirmed));
    // Again: nothing new.
    let again = e.check_leaks_by_domain(&p.id, &["adobe.com".into()]).unwrap();
    assert!(again.found.is_empty());
    assert_eq!(again.known, 1);
    assert!(e.check_leaks_by_domain("nobody", &["adobe.com".into()]).is_err());

    let views = e.leak_views(Some(&p.id), "de").unwrap();
    assert_eq!(views.len(), 2);
    assert_eq!(views[0].title, "Shop GmbH", "newest leak first");
    let shop = &views[0];
    assert_eq!(shop.flags, ["unverified", "sensitive"]);
    assert_eq!(shop.data_classes, ["Namen", "Postanschriften", "Geburtsdaten"]);
    let a = &views[1];
    assert_eq!(a.breach_date.as_deref(), Some("2013-10-04"));
    assert_eq!(a.pwn_count, 152445165);
    assert!(a.can_write && !a.can_claim_damages && !a.can_complain && !a.unknown);
    assert_eq!(a.attribution, leaks::ATTRIBUTION);
    assert_eq!(
        a.steps.iter().map(|s| s.key.as_str()).collect::<Vec<_>>(),
        [
            "change-password",
            "reused-passwords",
            "enable-2fa",
            "phishing-email",
            "request-access"
        ]
    );
    assert_eq!(a.steps[0].title, "Passwort für diesen Dienst ändern");
    assert_eq!(a.steps.last().unwrap().group, "rights");
    assert!(a.steps.iter().all(|s| !s.done && !s.help.is_empty()));
}

#[test]
fn steps_and_states() {
    let (e, _d) = engine();
    with_list(&e);
    let p = profile(&e, false);
    let l = e
        .check_leaks_by_domain(&p.id, &["adobe.com".into()])
        .unwrap()
        .found
        .remove(0);
    assert_eq!(
        code(e.set_leak_step(&l.id, "credit-report", true).unwrap_err()),
        "unknownStep"
    );
    e.set_leak_step(&l.id, "enable-2fa", true).unwrap();
    e.set_leak_step(&l.id, "enable-2fa", true).unwrap();
    let v = e.leak_view(&l.id, "en").unwrap();
    assert_eq!(v.leak.steps_done, ["enable-2fa"], "no duplicates");
    assert!(v.steps.iter().find(|s| s.key == "enable-2fa").unwrap().done);
    e.set_leak_step(&l.id, "enable-2fa", false).unwrap();
    assert!(e.leak_view(&l.id, "en").unwrap().leak.steps_done.is_empty());

    assert_eq!(
        e.set_leak_state(&l.id, LeakState::Dismissed).unwrap().state,
        LeakState::Dismissed
    );
    // Confirming re-opens a dismissed leak: the address was there after all.
    let c = e.confirm_leak(&l.id).unwrap();
    assert!(c.confirmed);
    assert_eq!(c.state, LeakState::Open);
    assert_eq!(e.set_leak_state(&l.id, LeakState::Done).unwrap().state, LeakState::Done);
    assert!(e.leak_view("missing", "en").is_err());
}

#[test]
fn leak_case_runs_like_a_broker_case() {
    let (e, _d) = engine();
    with_list(&e);
    let p = profile(&e, false);
    let l = e
        .check_leaks_by_domain(&p.id, &["adobe.com".into()])
        .unwrap()
        .found
        .remove(0);

    assert_eq!(
        code(e.draft_leak_request(&l.id, false).unwrap_err()),
        "controllerMissing"
    );
    let bad = |f: &dyn Fn(&mut Controller)| {
        let mut c = adobe();
        f(&mut c);
        code(e.set_leak_controller(&l.id, c).unwrap_err())
    };
    assert_eq!(bad(&|c| c.name = " ".into()), "controllerName");
    assert_eq!(
        bad(&|c| {
            c.email = None;
            c.postal = Some("  ".into());
        }),
        "controllerContact"
    );
    assert_eq!(bad(&|c| c.email = Some("nope".into())), "controllerEmail");
    let c = e.set_leak_controller(&l.id, adobe()).unwrap();
    assert_eq!(c.email.as_deref(), Some("privacy@adobe.example"), "trimmed");
    assert_eq!(c.country.as_deref(), Some("IE"), "upper case");

    let r = e.draft_leak_request(&l.id, true).unwrap();
    assert_eq!(r.kind, RequestKind::LeakAccess);
    assert_eq!(r.broker_id, "leak:Adobe");
    assert_eq!(r.channel, Channel::Smtp);
    assert_eq!(r.recipient.as_deref(), Some("privacy@adobe.example"));
    // Ireland: the letter is in English.
    assert!(
        r.subject.contains("Adobe") && r.subject.contains(&r.reference),
        "{}",
        r.subject
    );
    assert!(
        r.body.contains("Art. 17(1)(a)") && r.body.contains("Passwords"),
        "{}",
        r.body
    );
    assert!(
        !r.body.contains("is contained in the affected records"),
        "not confirmed: no such claim"
    );
    assert_eq!(e.broker_name("leak:Adobe"), "Adobe Systems Software Ireland Ltd");
    assert_eq!(e.broker_name("leak:Nobody"), "leak:Nobody");
    assert_eq!(
        code(e.draft_leak_request(&l.id, false).unwrap_err()),
        "caseStillOpen",
        "one open case per person and company"
    );
    let s = e.summaries(Some(&p.id), "en").unwrap();
    assert_eq!(s[0].broker_name, "Adobe Systems Software Ireland Ltd");
    let v = e.leak_view(&l.id, "en").unwrap();
    assert_eq!(v.case.as_ref().unwrap().case.id, r.id);
    assert!(
        !v.steps.iter().find(|s| s.key == "request-access").unwrap().done,
        "not sent yet"
    );

    // Damages: not before the request went out, not without confirmation.
    assert_eq!(
        code(e.draft_leak_damages(&l.id, None, None).unwrap_err()),
        "caseNotSent"
    );
    let r = e
        .mark_sent_manually(&r.id, Channel::Draft, Some(Utc::now() - Duration::days(40)), None)
        .unwrap();
    assert_eq!(r.status, Status::Sent);
    assert!(
        e.leak_view(&l.id, "en")
            .unwrap()
            .steps
            .iter()
            .find(|s| s.key == "request-access")
            .unwrap()
            .done
    );
    assert_eq!(
        code(e.draft_leak_damages(&l.id, None, None).unwrap_err()),
        "leakNotConfirmed"
    );
    assert_eq!(
        code(e.draft_complaint(&r.id, "breach").unwrap_err()),
        "leakNotConfirmed"
    );
    e.confirm_leak(&l.id).unwrap();
    let v = e.leak_view(&l.id, "en").unwrap();
    assert!(v.can_claim_damages && v.can_complain);
    assert_eq!(
        code(e.draft_leak_damages(&l.id, Some(0), None).unwrap_err()),
        "amountZero"
    );
    let long = "x".repeat(2001);
    assert_eq!(
        code(e.draft_leak_damages(&l.id, None, Some(&long)).unwrap_err()),
        "impactTooLong"
    );
    let d = e
        .draft_leak_damages(&l.id, Some(500), Some("  Since then I get phishing mails every day.  "))
        .unwrap();
    assert_eq!(d.kind, RequestKind::LeakDamages);
    assert_eq!(d.parent_id.as_deref(), Some(r.id.as_str()));
    assert_eq!(d.recipient.as_deref(), Some("privacy@adobe.example"));
    for must in [
        "EUR 500",
        "Since then I get phishing mails every day.",
        "VI ZR 10/24",
        &r.reference,
    ] {
        assert!(d.body.contains(must), "{must}: {}", d.body);
    }
    let sendable: Vec<_> = e.sendable_drafts().unwrap().into_iter().map(|r| r.kind).collect();
    assert!(
        !sendable.contains(&RequestKind::LeakDamages),
        "a money claim is never part of a bulk send: {sendable:?}"
    );
    let offer = e.draft_leak_damages(&l.id, None, None).unwrap();
    assert!(offer.body.contains("appropriate offer") && !offer.body.contains("EUR 500"));

    // Overdue → reminder to the company, like any case.
    let rep = e.tick(Utc::now()).unwrap();
    assert_eq!(rep.overdue, vec![r.reference.clone()]);
    assert_eq!(rep.reminders_drafted.len(), 1);
    let reminder = e
        .store
        .children(&r.id)
        .unwrap()
        .into_iter()
        .find(|c| c.kind == RequestKind::Reminder)
        .unwrap();
    assert_eq!(reminder.recipient.as_deref(), Some("privacy@adobe.example"));

    // Complaint about the leak to the person's own authority (NRW), in German.
    let c = e.draft_complaint(&r.id, "breach").unwrap();
    assert_eq!(c.kind, RequestKind::Complaint);
    for must in [
        "Adobe Systems Software Ireland Ltd",
        "Art. 32",
        "Art. 34",
        "Passwörter",
        "Datenleck",
        "Art. 33 Abs. 5",
        "Art. 34 Abs. 4",
    ] {
        assert!(c.body.contains(must) || c.subject.contains(must), "{must}: {}", c.body);
    }
    // The timeline names the leak letters.
    let dossier = e.export_dossier(&r.id).unwrap();
    assert!(dossier.exists());
}

#[test]
fn breach_complaint_only_for_leak_cases() {
    let (e, _d) = engine();
    let p = profile(&e, false);
    let r = e.create_request(&p.id, "beispiel-adress", &Default::default()).unwrap();
    let r = e
        .mark_sent_manually(&r.id, Channel::Draft, Some(Utc::now() - Duration::days(3)), None)
        .unwrap();
    assert_eq!(code(e.draft_complaint(&r.id, "breach").unwrap_err()), "notLeakCase");
}

#[test]
fn no_damages_claim_for_someone_else() {
    let (e, _d) = engine();
    with_list(&e);
    let p = profile(&e, true);
    let l = e
        .check_leaks_by_domain(&p.id, &["adobe.com".into()])
        .unwrap()
        .found
        .remove(0);
    e.set_leak_controller(&l.id, adobe()).unwrap();
    let r = e.draft_leak_request(&l.id, false).unwrap();
    assert!(
        r.body.contains("Erika Mustermann") && r.body.contains("on behalf of"),
        "{}",
        r.body
    );
    e.mark_sent_manually(&r.id, Channel::Draft, Some(Utc::now()), None)
        .unwrap();
    e.confirm_leak(&l.id).unwrap();
    assert!(!e.leak_view(&l.id, "en").unwrap().can_claim_damages);
    assert_eq!(
        code(e.draft_leak_damages(&l.id, None, None).unwrap_err()),
        "damagesOwnClaim"
    );
}

#[test]
fn spam_lists_and_unknown_leaks_have_nobody_to_write_to() {
    let (e, _d) = engine();
    with_list(&e);
    let p = profile(&e, false);
    let mut out = e.check_leaks_by_domain(&p.id, &["combo.example".into()]).unwrap();
    assert!(out.found.is_empty(), "spam lists are never matched by domain");
    // A spam list reported by HIBP for the address itself.
    let hibp = FakeHibp::start(vec![(
        "erika@example.org",
        200,
        r#"[{"Name":"Combo"},{"Name":"Brandnew"}]"#,
    )]);
    e.store
        .set_setting("leaks.hibp-consent", "2026-12-01T00:00:00Z")
        .unwrap();
    let prep = e.prepare_hibp_check(&p.id).unwrap().with_base(&hibp.base);
    let res = prep.run();
    out = e.finish_hibp_check(prep, res).unwrap();
    assert_eq!(out.found.len(), 2);
    assert_eq!(out.unknown_breaches, ["Brandnew"]);
    let combo = out.found.iter().find(|l| l.breach == "Combo").unwrap();
    assert_eq!(
        code(e.draft_leak_request(&combo.id, false).unwrap_err()),
        "leakNoCompany"
    );
    let new = out.found.iter().find(|l| l.breach == "Brandnew").unwrap();
    assert_eq!(code(e.draft_leak_request(&new.id, false).unwrap_err()), "leakUnknown");
    let v = e.leak_view(&new.id, "en").unwrap();
    assert!(v.unknown && !v.can_write);
    assert_eq!(v.title, "Brandnew");
    assert_eq!(
        v.steps.iter().map(|s| s.key.as_str()).collect::<Vec<_>>(),
        ["change-password", "enable-2fa", "phishing-email"]
    );
    let combo_view = e.leak_view(&combo.id, "en").unwrap();
    assert!(combo_view.flags.contains(&"spam_list".to_string()) && !combo_view.can_write);
}

#[test]
fn hibp_search_needs_consent_and_confirms_leaks() {
    let (e, _d) = engine();
    with_list(&e);
    let p = profile(&e, false);
    assert_eq!(code(e.prepare_hibp_check(&p.id).err().unwrap()), "hibpConsent");
    assert_eq!(code(e.set_hibp_key(TEST_KEY, false).unwrap_err()), "hibpConsent");
    e.store
        .set_setting("leaks.hibp-consent", "2026-12-01T00:00:00Z")
        .unwrap();
    assert!(e.hibp_ready().unwrap());

    // Recorded by domain and dismissed first ("no account there").
    let l = e
        .check_leaks_by_domain(&p.id, &["adobe.com".into()])
        .unwrap()
        .found
        .remove(0);
    e.set_leak_state(&l.id, LeakState::Dismissed).unwrap();

    let hibp = FakeHibp::start(vec![(
        "erika@example.org",
        200,
        r#"[{"Name":"Adobe"},{"Name":"bad name!"}]"#,
    )]);
    let prep = e.prepare_hibp_check(&p.id).unwrap().with_base(&hibp.base);
    assert_eq!(prep.emails, ["erika@example.org"]);
    assert_eq!(
        code(e.prepare_hibp_check(&p.id).err().unwrap()),
        "leakCheckBusy",
        "one check at a time"
    );
    let res = prep.run();
    let out = e.finish_hibp_check(prep, res).unwrap();
    assert_eq!(out.found.len(), 1, "invalid names are ignored");
    let a = &out.found[0];
    assert_eq!(a.id, l.id, "the same leak, now confirmed");
    assert!(a.confirmed);
    assert_eq!(a.source, LeakSource::HibpAccount);
    assert_eq!(a.matched, "erika@example.org");
    assert_eq!(a.state, LeakState::Open, "re-opened");
    let req = hibp.requests();
    assert_eq!(req.len(), 1);
    assert!(
        req[0].starts_with("GET /breachedaccount/erika@example.org?truncateResponse=true"),
        "{req:?}"
    );
    assert!(req[0].contains(&format!("hibp-api-key: {TEST_KEY}")), "{req:?}");
    assert!(req[0].to_lowercase().contains("user-agent: 404me/"), "{req:?}");
    assert!(e.store.setting(&format!("leaks.hibp-last:{}", p.id)).unwrap().is_some());

    // The busy flag is released after an error, too.
    let prep = e.prepare_hibp_check(&p.id).unwrap().with_base("http://127.0.0.1:9");
    let res = prep.run();
    assert!(e.finish_hibp_check(prep, res).is_err());
    assert!(e.prepare_hibp_check(&p.id).is_ok());
}

#[test]
fn hibp_answers_are_handled() {
    let hibp = FakeHibp::start(vec![
        ("none@example.org", 404, ""),
        ("busy@example.org", 429, ""),
        ("bad@example.org", 401, ""),
        ("odd@example.org", 503, ""),
    ]);
    let pause = std::time::Duration::from_millis(1);
    let emails = |e: &str| vec![e.to_string()];
    let r = leaks::check_accounts_at(&hibp.base, TEST_KEY, &emails("none@example.org"), pause).unwrap();
    assert!(r[0].breaches.is_empty());
    let err = leaks::check_accounts_at(&hibp.base, TEST_KEY, &emails("busy@example.org"), pause).unwrap_err();
    assert!(err.to_string().contains("rate limit"), "{err}");
    assert_eq!(
        hibp.requests().iter().filter(|r| r.contains("busy@")).count(),
        4,
        "retried after Retry-After, then gave up"
    );
    let err = leaks::check_accounts_at(&hibp.base, TEST_KEY, &emails("bad@example.org"), pause).unwrap_err();
    assert_eq!(err.code(), Some("hibpKeyInvalid"));
    let err = leaks::check_accounts_at(&hibp.base, TEST_KEY, &emails("odd@example.org"), pause).unwrap_err();
    assert!(err.to_string().contains("503"), "{err}");
    // Several addresses, one result each.
    let r = leaks::check_accounts_at(
        &hibp.base,
        TEST_KEY,
        &["none@example.org".into(), " none@example.org ".into()],
        pause,
    )
    .unwrap();
    assert_eq!(r.len(), 2);
    assert_eq!(r[1].email, "none@example.org");
}

#[test]
fn hibp_needs_an_address() {
    let (e, _d) = engine();
    let mut p = profile(&e, false);
    p.emails.clear();
    let p = e.add_profile(p).unwrap();
    e.store.set_setting("leaks.hibp-consent", "x").unwrap();
    assert_eq!(code(e.prepare_hibp_check(&p.id).err().unwrap()), "noEmails");
}

#[test]
fn leak_list_download_and_storage() {
    let (e, _d) = engine();
    assert!(e.breach_list().unwrap().is_none());
    let list_json =
        serde_json::to_string(&serde_json::from_str::<serde_json::Value>(LIST).unwrap()["breaches"]).unwrap();
    let server = FakeHibp::start(vec![("__list__", 200, Box::leak(list_json.into_boxed_str()))]);
    let l = leaks::fetch_list_from(&server.base).unwrap();
    assert_eq!(l.breaches.len(), 3);
    assert_eq!(e.save_breach_list(&l).unwrap(), 3);
    assert_eq!(e.breach_list().unwrap().unwrap().breaches, l.breaches);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(e.paths.breach_list()).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }
    let broken = FakeHibp::start(vec![("__list__", 500, "")]);
    assert!(
        leaks::fetch_list_from(&broken.base)
            .unwrap_err()
            .to_string()
            .contains("500")
    );
    let empty = FakeHibp::start(vec![("__list__", 200, "[]")]);
    assert!(leaks::fetch_list_from(&empty.base).is_err());
}

#[test]
fn deleting_a_person_deletes_their_leaks() {
    let (e, _d) = engine();
    with_list(&e);
    let p = profile(&e, false);
    let l = e
        .check_leaks_by_domain(&p.id, &["adobe.com".into()])
        .unwrap()
        .found
        .remove(0);
    e.set_leak_controller(&l.id, adobe()).unwrap();
    e.draft_leak_request(&l.id, false).unwrap();
    e.delete_profile(&p.id).unwrap();
    assert!(e.store.leaks(None).unwrap().is_empty());
    assert!(e.store.requests().unwrap().is_empty());
}

// ------------------------------------------------------------------ fake HIBP

struct FakeHibp {
    base: String,
    log: Arc<Mutex<Vec<String>>>,
}

impl FakeHibp {
    /// Answers `/breachedaccount/<email>` from `routes` (email, status, body); the
    /// email `__list__` answers `/breaches`. A 429 carries `Retry-After: 1`.
    fn start(routes: Vec<(&'static str, u16, &'static str)>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let log = Arc::new(Mutex::new(Vec::new()));
        let l = log.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut head = String::new();
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
                        break;
                    }
                    head.push_str(&line);
                }
                let path = head.split_whitespace().nth(1).unwrap_or("").to_string();
                let decoded = path.replace("%40", "@");
                let mut full = head.clone();
                full.replace_range(..head.find('\r').unwrap_or(0), &format!("GET {decoded}"));
                l.lock().unwrap().push(full);
                let (status, body) = routes
                    .iter()
                    .find(|(k, _, _)| {
                        if *k == "__list__" {
                            decoded == "/breaches"
                        } else {
                            decoded.starts_with(&format!("/breachedaccount/{k}?"))
                        }
                    })
                    .map(|(_, s, b)| (*s, *b))
                    .unwrap_or((404, ""));
                let extra = if status == 429 { "Retry-After: 1\r\n" } else { "" };
                let resp = format!(
                    "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let mut s = stream;
                let _ = s.write_all(resp.as_bytes());
            }
        });
        Self { base, log }
    }
    fn requests(&self) -> Vec<String> {
        self.log.lock().unwrap().clone()
    }
}
