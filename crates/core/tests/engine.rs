use std::path::PathBuf;

use chrono::{Duration, Utc};
use four04me_core::Engine;
use four04me_core::Error;
use four04me_core::catalog::Catalog;
use four04me_core::engine::CreateOptions;
use four04me_core::model::{Channel, Profile, RequestKind, Status};
use four04me_core::paths::Paths;
use four04me_core::store::Store;

fn engine() -> (Engine, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let cat = Catalog::load_dir(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/catalog")).unwrap();
    assert!(cat.validate().is_empty(), "{:?}", cat.validate());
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

#[test]
fn full_case_lifecycle() {
    let (e, _d) = engine();
    let p = profile(&e);
    let r = e
        .create_request(&p.id, "beispiel-adress", &CreateOptions::default())
        .unwrap();
    assert_eq!(r.channel, Channel::Smtp);
    assert_eq!(r.recipient.as_deref(), Some("datenschutz@beispiel.example"));
    assert!(r.body.contains("Art. 21 Abs. 2"));

    // No duplicates while open.
    assert!(matches!(
        e.create_request(&p.id, "beispiel-adress", &CreateOptions::default()),
        Err(Error::Policy(_))
    ));

    let sent_at = Utc::now() - Duration::days(45);
    let r = e
        .mark_sent_manually(&r.id, Channel::Draft, Some(sent_at), None)
        .unwrap();
    assert_eq!(r.status, Status::Sent);

    // Deadline passed + grace → overdue and reminder drafted.
    let rep = e.tick(Utc::now()).unwrap();
    assert_eq!(rep.overdue, vec![r.reference.clone()]);
    assert_eq!(rep.reminders_drafted.len(), 1);
    // Idempotent.
    let rep2 = e.tick(Utc::now()).unwrap();
    assert!(rep2.reminders_drafted.is_empty());

    let reminder = e
        .store
        .children(&r.id)
        .unwrap()
        .into_iter()
        .find(|c| c.kind == RequestKind::Reminder)
        .unwrap();
    assert!(reminder.body.contains(&r.reference));
    e.mark_sent_manually(
        &reminder.id,
        Channel::Draft,
        Some(Utc::now() - Duration::days(20)),
        None,
    )
    .unwrap();
    e.after_child_sent(&reminder.id).unwrap();
    assert_eq!(e.store.request(&r.id).unwrap().status, Status::Reminded);

    // 14 days after the reminder → complaint draft to the authority at the residence.
    let rep3 = e.tick(Utc::now()).unwrap();
    assert_eq!(rep3.complaints_drafted.len(), 1);
    let complaint = e
        .store
        .children(&r.id)
        .unwrap()
        .into_iter()
        .find(|c| c.kind == RequestKind::Complaint)
        .unwrap();
    assert_eq!(complaint.channel, Channel::Portal);
    assert!(complaint.body.contains("Art. 77"));
    assert!(complaint.body.contains("LDI NRW"));
    // The reminder was sent, so the complaint may say so.
    assert!(complaint.body.contains("trotz Erinnerung"), "{}", complaint.body);
    assert_eq!(e.store.request(&r.id).unwrap().status, Status::ComplaintDrafted);

    let parent = e.mark_complaint_filed(&complaint.id, None).unwrap();
    assert_eq!(parent.status, Status::ComplaintFiled);

    let c = e
        .set_status(&r.id, Status::Completed, Some("Löschung bestätigt"))
        .unwrap();
    assert_eq!(c.status, Status::Completed);

    // Completed → no new request until data is found again.
    assert!(matches!(
        e.create_request(&p.id, "beispiel-adress", &CreateOptions::default()),
        Err(Error::Policy(_))
    ));
    e.record_finding(&p.id, "beispiel-adress", "https://x.example/erika", "manual")
        .unwrap();
    assert_eq!(e.store.request(&r.id).unwrap().status, Status::Refound);
    assert!(
        e.create_request(&p.id, "beispiel-adress", &CreateOptions::default())
            .is_ok()
    );

    let zip = e.export_dossier(&r.id).unwrap();
    assert!(zip.exists());
}

#[test]
fn web_form_broker_and_credit_agency_letter() {
    let (e, _d) = engine();
    let p = profile(&e);
    let r = e
        .create_request(&p.id, "beispiel-auskunft", &CreateOptions::default())
        .unwrap();
    assert_eq!(r.channel, Channel::WebForm);
    assert!(r.body.contains("Art. 15"));
    assert!(e.export_eml(&r.id).is_err());
}

#[test]
fn extension_is_capped_at_three_months() {
    let (e, _d) = engine();
    let p = profile(&e);
    let r = e
        .create_request(&p.id, "beispiel-adress", &CreateOptions::default())
        .unwrap();
    let r = e.mark_sent_manually(&r.id, Channel::Letter, None, None).unwrap();
    let r = e.record_extension(&r.id, Utc::now() + Duration::days(365)).unwrap();
    assert!(r.effective_deadline().unwrap() < Utc::now() + Duration::days(100));
}

#[test]
fn invalid_transitions_are_rejected() {
    let (e, _d) = engine();
    let p = profile(&e);
    let r = e
        .create_request(&p.id, "beispiel-adress", &CreateOptions::default())
        .unwrap();
    assert!(matches!(
        e.set_status(&r.id, Status::Completed, None),
        Err(Error::Policy(_))
    ));
}

/// Security review M1: a draft must not become "sent" by a status change alone
/// (e.g. through the MCP assistant) – only by sending or `mark_sent_manually`.
#[test]
fn draft_cannot_be_marked_sent_by_status_change() {
    let (e, _d) = engine();
    let p = profile(&e);
    let r = e
        .create_request(&p.id, "beispiel-adress", &CreateOptions::default())
        .unwrap();
    let err = e.set_status(&r.id, Status::Sent, None).unwrap_err();
    assert_eq!(err.code(), Some("draftNotSent"));
    let r = e.store.request(&r.id).unwrap();
    assert_eq!(r.status, Status::Draft);
    assert!(r.sent_at.is_none());
    assert!(!Status::Draft.can_set_manually(Status::Sent));
    assert!(Status::Query.can_set_manually(Status::Sent));
}

#[test]
fn mandate_requires_agent() {
    let (e, _d) = engine();
    let p = profile(&e);
    assert!(e.mandate_text(&p.id, "beispiel-adress", false, "31.12.2027").is_err());
}

#[test]
fn obstruction_complaint_can_be_filed_while_sent() {
    let (e, _d) = engine();
    let p = profile(&e);
    let r = e
        .create_request(&p.id, "beispiel-auskunft", &CreateOptions::default())
        .unwrap();
    e.mark_sent_manually(&r.id, Channel::WebForm, None, None).unwrap();
    let c = e.draft_complaint(&r.id, "obstruction").unwrap();
    assert!(c.body.contains("Art. 12 Abs. 2"));
    let parent = e.mark_complaint_filed(&c.id, None).unwrap();
    assert_eq!(parent.status, Status::ComplaintFiled);
}

#[test]
fn drafts_can_be_discarded_but_sent_letters_stay() {
    let (e, _d) = engine();
    let p = profile(&e);
    let r = e
        .create_request(&p.id, "beispiel-adress", &CreateOptions::default())
        .unwrap();
    e.discard_draft(&r.id).unwrap();
    // Discarding frees the broker for a new request.
    let r2 = e
        .create_request(&p.id, "beispiel-adress", &CreateOptions::default())
        .unwrap();
    e.mark_sent_manually(&r2.id, Channel::Letter, None, None).unwrap();
    assert!(matches!(e.discard_draft(&r2.id), Err(Error::Policy(_))));
}

#[test]
fn evidence_lives_in_the_database_and_exports() {
    let (e, d) = engine();
    let p = profile(&e);
    let r = e
        .create_request(&p.id, "beispiel-adress", &CreateOptions::default())
        .unwrap();
    let ev = e.attach_file(&r.id, "screenshot", "beleg.png", b"PNGDATA").unwrap();
    assert!(!d.path().join("evidence").join(&r.id).join("beleg.png").exists());
    let out = e.export_evidence(&r.id, &ev.id).unwrap();
    assert_eq!(std::fs::read(out).unwrap(), b"PNGDATA");
    // Security review L1: a second file with the same name must not break the export.
    e.attach_file(&r.id, "screenshot", "beleg.png", b"PNGDATA2").unwrap();
    let zip = e.export_dossier(&r.id).unwrap();
    assert!(std::fs::metadata(zip).unwrap().len() > 0);
    // Security review L5: findings take web addresses only, from every caller.
    let bad = e.record_finding(&p.id, "beispiel-adress", "javascript:alert(1)", "manual");
    assert_eq!(bad.unwrap_err().code(), Some("webAddress"));
    assert!(
        e.record_finding(&p.id, "beispiel-adress", "https://example.org/x", "manual")
            .is_ok()
    );
    e.delete_profile(&p.id).unwrap();
    assert!(e.store.requests().unwrap().is_empty());
}

#[test]
fn complaint_timeline_is_readable() {
    let (e, _d) = engine();
    let p = profile(&e);
    let r = e
        .create_request(&p.id, "beispiel-adress", &CreateOptions::default())
        .unwrap();
    e.mark_sent_manually(&r.id, Channel::Draft, Some(Utc::now() - Duration::days(40)), None)
        .unwrap();
    e.tick(Utc::now()).unwrap();
    let mail_date = Utc::now() - Duration::days(5);
    let reply = format!(
        "From: dsb@beispiel.example\r\nSubject: AW: {}\r\nDate: {}\r\n\r\nWir lehnen ab.\r\n",
        r.reference,
        mail_date.to_rfc2822()
    );
    e.add_reply_manually(&r.id, reply.as_bytes()).unwrap();
    let c = e.draft_complaint(&r.id, "no_response").unwrap();
    // No reminder was sent: the complaint must not claim one.
    assert!(!c.body.contains("trotz Erinnerung"), "{}", c.body);
    assert!(c.body.contains("die Daten löscht"), "{}", c.body);
    let de = |d| four04me_core::i18n::fmt_date(d, "de");
    assert!(
        c.body.contains(&four04me_core::i18n::t("de", "letter.bundle")),
        "{}",
        c.body
    );
    // Dated when it happened, not when 404ME noticed it.
    let expiry = four04me_core::model::deadlines::response_deadline(Utc::now() - Duration::days(40));
    assert!(
        c.body
            .contains(&format!("{}: Frist nach Art. 12 Abs. 3 DSGVO abgelaufen", de(expiry))),
        "{}",
        c.body
    );
    assert!(c.body.contains(&format!("{}: Antwort", de(mail_date))), "{}", c.body);
    // Attachments carry the file names used in the dossier, not internal paths.
    assert!(c.body.contains("- reply-"), "{}", c.body);
    assert!(!c.body.contains(&format!("{}/", r.id)), "{}", c.body);
    assert!(!c.body.contains("{\""));
}

#[test]
fn draft_deadline_is_refreshed_until_sent_then_frozen() {
    use four04me_core::model::deadlines::response_deadline;
    let fmt = |d| four04me_core::i18n::fmt_date(d, "de");
    let (e, _d) = engine();
    let p = profile(&e);
    let mut r = e
        .create_request(&p.id, "beispiel-adress", &CreateOptions::default())
        .unwrap();
    // Simulate a draft written 10 days ago.
    let created = Utc::now() - Duration::days(10);
    r.body = r
        .body
        .replace(&fmt(response_deadline(Utc::now())), &fmt(response_deadline(created)));
    r.created_at = created;
    e.store.delete_request(&r.id).unwrap();
    e.store.insert_request(&r).unwrap();

    // Viewing/printing/exporting restates the deadline from today.
    let r = e.refresh_draft(&r.id).unwrap();
    let today = fmt(response_deadline(Utc::now()));
    assert!(r.body.contains(&today), "{}", r.body);
    e.export_eml(&r.id).unwrap();

    // Marking it as sent (even with an earlier date) keeps the text that went out,
    // while the legal deadline counts from the sending date.
    let sent = Utc::now() - Duration::days(3);
    let r = e.mark_sent_manually(&r.id, Channel::Draft, Some(sent), None).unwrap();
    assert!(r.body.contains(&today), "{}", r.body);
    assert_eq!(r.deadline_at, Some(response_deadline(sent)));
    // Sent letters are never rewritten.
    let again = e.refresh_draft(&r.id).unwrap();
    assert_eq!(again.body, r.body);

    // A printed letter marked as sent on an earlier day states the deadline from
    // that day, like the stored deadline (#34).
    let r = e
        .create_request(&p.id, "beispiel-adress", &CreateOptions::default())
        .unwrap_or_else(|_| {
            let other = e.catalog.brokers.iter().find(|b| b.id != "beispiel-adress").unwrap();
            e.create_request(&p.id, &other.id, &CreateOptions::default()).unwrap()
        });
    let sent = Utc::now() - Duration::days(20);
    let r = e.mark_sent_manually(&r.id, Channel::Letter, Some(sent), None).unwrap();
    assert_eq!(r.deadline_at, Some(response_deadline(sent)));
    assert!(r.body.contains(&fmt(response_deadline(sent))), "{}", r.body);
    assert!(!r.body.contains(&today), "{}", r.body);
}

#[test]
fn letter_language_follows_broker_country_unless_chosen() {
    let (e, _d) = engine();
    let mut p = profile(&e);
    p.language = "en".into();
    e.store.save_profile(&p).unwrap();
    // Broker based in DE → German letter, regardless of the interface language.
    let r = e
        .create_request(&p.id, "beispiel-adress", &CreateOptions::default())
        .unwrap();
    assert!(r.body.contains("Art. 21 Abs. 2 DSGVO"), "{}", r.body);
    e.discard_draft(&r.id).unwrap();

    // Explicit choice wins; deadlines use that language's date format.
    p.letter_language = Some("fr".into());
    e.store.save_profile(&p).unwrap();
    let r = e
        .create_request(&p.id, "beispiel-adress", &CreateOptions::default())
        .unwrap();
    assert!(r.body.contains("RGPD"), "{}", r.body);
    assert!(!r.subject.starts_with("Objet"), "{}", r.subject);
    let deadline =
        four04me_core::i18n::fmt_date(four04me_core::model::deadlines::response_deadline(r.created_at), "fr");
    assert!(r.body.contains(&deadline), "{deadline} not in {}", r.body);

    // Unsupported letter languages are refused.
    p.letter_language = Some("xx".into());
    assert!(p.validate().is_err());
}

#[test]
fn dashboard_shows_only_evidenced_states() {
    use four04me_core::dashboard::{ListingState, Outcome};
    let (e, _d) = engine();
    let p = profile(&e);
    let reply = |r: &four04me_core::model::Request, text: &str| {
        format!(
            "From: dsb@beispiel.example\r\nSubject: AW: {}\r\nDate: {}\r\n\r\n{}\r\n",
            r.reference,
            (Utc::now() - Duration::days(2)).to_rfc2822(),
            text
        )
    };
    let state = |e: &Engine, broker: &str| {
        e.dashboard(None, "en")
            .unwrap()
            .brokers
            .into_iter()
            .find(|b| b.broker_id == broker)
            .map(|b| b.state)
    };

    // A: request sent, no answer → unknown (a sent letter proves no listing).
    let a = e
        .create_request(&p.id, "beispiel-adress", &CreateOptions::default())
        .unwrap();
    assert_eq!(state(&e, "beispiel-adress"), Some(ListingState::Unknown));
    let a = e
        .mark_sent_manually(&a.id, Channel::Draft, Some(Utc::now() - Duration::days(20)), None)
        .unwrap();
    assert_eq!(state(&e, "beispiel-adress"), Some(ListingState::Unknown));
    // Broker: no data held → completed with outcome no_data → not listed.
    let class = e
        .add_reply_manually(
            &a.id,
            reply(&a, "Zu Ihrer Person sind keine Daten gespeichert.").as_bytes(),
        )
        .unwrap();
    assert_eq!(class, four04me_core::classify::ReplyClass::NoData);
    e.set_status(&a.id, Status::Completed, None).unwrap();
    assert_eq!(state(&e, "beispiel-adress"), Some(ListingState::NotListed));

    // B: own finding first → listed; request → in progress; deletion → removed.
    e.record_finding(&p.id, "beispiel-auskunft", "https://people.example/erika", "h1")
        .unwrap();
    assert_eq!(state(&e, "beispiel-auskunft"), Some(ListingState::Listed));
    let b = e
        .create_request(&p.id, "beispiel-auskunft", &CreateOptions::default())
        .unwrap();
    let b = e
        .mark_sent_manually(&b.id, Channel::WebForm, Some(Utc::now() - Duration::days(10)), None)
        .unwrap();
    assert_eq!(state(&e, "beispiel-auskunft"), Some(ListingState::InProgress));
    e.add_reply_manually(&b.id, reply(&b, "Ihre Daten wurden gelöscht.").as_bytes())
        .unwrap();
    e.set_status(&b.id, Status::Completed, None).unwrap();
    assert_eq!(state(&e, "beispiel-auskunft"), Some(ListingState::Removed));

    // The user can correct the outcome; only on completed cases.
    e.set_outcome(&b.id, Outcome::NoData).unwrap();
    assert_eq!(state(&e, "beispiel-auskunft"), Some(ListingState::NotListed));
    e.set_outcome(&b.id, Outcome::Deleted).unwrap();
    assert!(e.set_outcome(&p.id, Outcome::Deleted).is_err());

    let d = e.dashboard(Some(&p.id), "de").unwrap();
    assert_eq!(d.totals.contacted, 2);
    assert_eq!(d.totals.done, 2);
    assert_eq!(d.totals.progress, Some(1.0));
    let row = d.brokers.iter().find(|r| r.broker_id == "beispiel-adress").unwrap();
    assert_eq!(row.source.kind, "reply");
    assert_eq!(row.state_label, "Nicht gelistet");
    // History ends with today's counts.
    let last = d.history.last().unwrap();
    let removed = last.counts.iter().find(|(s, _)| *s == ListingState::Removed).unwrap().1;
    let not_listed = last
        .counts
        .iter()
        .find(|(s, _)| *s == ListingState::NotListed)
        .unwrap()
        .1;
    assert_eq!((removed, not_listed), (1, 1));
    // Tracks follow the weeks; both cases end done, with send and completion dates.
    for t in &d.tracks {
        assert_eq!(t.phases.len(), d.history.len());
        assert_eq!(
            t.phases.last().copied().flatten(),
            Some(four04me_core::dashboard::Phase::Done)
        );
        assert!(t.sent_at.is_some() && t.done_at.is_some());
    }
    let auskunft = d.tracks.iter().find(|t| t.broker_id == "beispiel-auskunft").unwrap();
    assert!(auskunft.replied_at.is_some());
    // Feed is newest first and dated with real dates (sent 20 days ago).
    assert!(d.feed.windows(2).all(|w| w[0].at >= w[1].at));
    assert!(
        d.feed
            .iter()
            .any(|f| f.text == four04me_core::i18n::t("de", "event.outcome_no_data"))
    );
    let sent = d
        .feed
        .iter()
        .find(|f| f.text == four04me_core::i18n::tf("de", "event.sent", &[("ref", &a.reference)]))
        .unwrap();
    assert!(Utc::now() - sent.at > Duration::days(19));

    // Re-check after the interval, reported once.
    let later = Utc::now() + Duration::days(200);
    let r1 = e.tick(later).unwrap();
    assert_eq!(r1.recheck_due.len(), 2, "{r1:?}");
    assert!(e.tick(later).unwrap().recheck_due.is_empty());
    assert!(e.set_recheck_months(0).is_err());
    e.set_recheck_months(12).unwrap();
    assert_eq!(e.recheck_months().unwrap(), 12);

    // Found again after deletion → listed again, needs attention.
    e.record_finding(&p.id, "beispiel-auskunft", "https://people.example/erika", "h2")
        .unwrap();
    assert_eq!(state(&e, "beispiel-auskunft"), Some(ListingState::ListedAgain));
    assert_eq!(e.dashboard(None, "en").unwrap().totals.attention, 1);
}

/// M2.3: the app sends without holding the database lock. While a mail is on
/// its way, the same draft must not be sent a second time, and a failed
/// delivery must leave the draft as it was.
#[test]
fn send_is_split_and_guarded() {
    use four04me_core::mail::{MailConfig, Security};
    let (e, _d) = engine();
    let p = profile(&e);
    let r = e
        .create_request(&p.id, "beispiel-adress", &CreateOptions::default())
        .unwrap();
    // SAFETY: only this test reads the variable; no other thread changes it.
    unsafe { std::env::set_var("FOUR04ME_SMTP_PASSWORD", "test-only") };
    e.set_mail_config(
        &MailConfig {
            from_name: "Erika".into(),
            from_email: "erika@example.org".into(),
            smtp_host: "smtp.example.invalid".into(),
            smtp_port: 465,
            smtp_security: Security::Tls,
            username: "erika@example.org".into(),
            imap_host: None,
            imap_port: 993,
            max_per_hour: 20,
        },
        None,
    )
    .unwrap();

    let prepared = e.prepare_send(&r.id).unwrap();
    assert!(matches!(e.prepare_send(&r.id), Err(Error::Policy(_))));

    let failed = e.finish_send(prepared, Err(Error::Net("connection refused".into())));
    assert!(failed.is_err());
    assert_eq!(e.store.request(&r.id).unwrap().status, Status::Draft);

    // Released again after the failure.
    let prepared = e.prepare_send(&r.id).unwrap();
    let sent = e.finish_send(prepared, Ok(())).unwrap();
    assert_eq!(sent.status, Status::Sent);
    assert!(sent.message_id.is_some());
    assert!(matches!(e.prepare_send(&r.id), Err(Error::Policy(_))));
}

/// Security review L6: a stored password does not follow a changed server.
#[test]
fn stored_password_does_not_follow_a_new_host() {
    use four04me_core::mail::{MailConfig, Security};
    let (e, _d) = engine();
    let cfg = MailConfig {
        from_name: "Erika Beispiel".into(),
        from_email: "erika@example.org".into(),
        smtp_host: "smtp.example.org".into(),
        smtp_port: 587,
        smtp_security: Security::Starttls,
        username: "erika".into(),
        imap_host: Some("imap.example.org".into()),
        imap_port: 993,
        max_per_hour: 20,
    };
    // First setup with the passwords entered (as setup asks for them). Without a saved
    // account the check would otherwise look for passwords left in the OS keychain,
    // which tests never touch; with both passwords given it does not read it, and
    // `set_mail_config` without a password neither writes nor deletes there.
    e.check_host_change(&cfg, true, true).unwrap();
    e.set_mail_config(&cfg, None).unwrap();
    // From here on a saved account exists: every check below compares hosts only
    // (passwords for sending come from FOUR04ME_SMTP_PASSWORD, as in the other tests).
    // Same hosts (case does not matter): the stored passwords may be kept.
    let mut same = cfg.clone();
    same.smtp_host = "SMTP.example.org".into();
    e.check_host_change(&same, false, false).unwrap();
    // New SMTP host without a new password: refused.
    let mut moved = cfg.clone();
    moved.smtp_host = "smtp.attacker.example".into();
    let err = e.check_host_change(&moved, false, true).unwrap_err();
    assert_eq!(err.code(), Some("passwordForNewHost"));
    e.check_host_change(&moved, true, false).unwrap();
    // New IMAP host without a new IMAP password: refused.
    let mut imap = cfg.clone();
    imap.imap_host = Some("imap.attacker.example".into());
    assert!(e.check_host_change(&imap, true, false).is_err());
    e.check_host_change(&imap, false, true).unwrap();
}

/// M1.11: only sites the maintainers cleared are on by default; the user can switch others
/// on (with the site's permission), and without that they are never queried.
#[test]
fn search_sites_are_off_unless_cleared_or_switched_on() {
    let dir = tempfile::tempdir().unwrap();
    let e = Engine::with_parts(
        Store::in_memory().unwrap(),
        Catalog::embedded().unwrap(),
        Paths::at(dir.path().to_path_buf()),
    )
    .unwrap();
    let sites = e.search_sites().unwrap();
    let site = |id: &str| sites.iter().find(|s| s.broker_id == id).cloned().unwrap();
    assert!(site("das-oertliche").cleared);
    for id in ["11880-internet-services", "radaris", "spokeo"] {
        assert!(!site(id).cleared && !site(id).opted_in, "{id}");
    }
    let p = profile(&e);
    let spokeo = e.broker("spokeo").unwrap().clone();
    let out = four04me_core::search::search(&spokeo, &p, false).unwrap();
    assert!(
        matches!(out, four04me_core::search::SearchOutcome::NotAllowed { .. }),
        "{out:?}"
    );

    e.set_search_opt_in("spokeo", true).unwrap();
    assert!(
        e.search_sites()
            .unwrap()
            .iter()
            .any(|s| s.broker_id == "spokeo" && s.opted_in)
    );
    e.set_search_opt_in("spokeo", false).unwrap();
    assert!(
        e.search_sites()
            .unwrap()
            .iter()
            .any(|s| s.broker_id == "spokeo" && !s.opted_in)
    );
    assert!(e.set_search_opt_in("beispiel-unbekannt", true).is_err());
}

#[test]
fn objection_reasons_add_art_21_1_and_restriction() {
    let (e, _d) = engine();
    let p = profile(&e);
    // Without own grounds: Art. 21(2) only, no Art. 21(1) objection.
    let r = e
        .create_request(&p.id, "beispiel-adress", &CreateOptions::default())
        .unwrap();
    assert!(r.body.contains("Art. 21 Abs. 2"));
    assert!(r.body.contains("Art. 21 Abs. 3"));
    assert!(r.body.contains("Art. 7 Abs. 3"));
    assert!(!r.body.contains("Art. 21 Abs. 1"), "{}", r.body);
    assert!(!r.body.contains("Art. 18"), "{}", r.body);
    e.discard_draft(&r.id).unwrap();
    // Blank grounds count as none.
    let opts = CreateOptions {
        objection_reasons: Some("   ".into()),
        ..Default::default()
    };
    let r = e.create_request(&p.id, "beispiel-adress", &opts).unwrap();
    assert!(!r.body.contains("Art. 21 Abs. 1"), "{}", r.body);
    e.discard_draft(&r.id).unwrap();
    let opts = CreateOptions {
        objection_reasons: Some("Ich werde seit Jahren von Werbung belästigt.".into()),
        ..Default::default()
    };
    let r = e.create_request(&p.id, "beispiel-adress", &opts).unwrap();
    assert!(r.body.contains("Art. 21 Abs. 1"), "{}", r.body);
    assert!(r.body.contains("Ich werde seit Jahren von Werbung belästigt."));
    assert!(r.body.contains("Art. 18 Abs. 1 lit. d"), "{}", r.body);
}

#[test]
fn reminder_states_a_recorded_extension() {
    let (e, _d) = engine();
    let p = profile(&e);
    let r = e
        .create_request(&p.id, "beispiel-adress", &CreateOptions::default())
        .unwrap();
    let r = e
        .mark_sent_manually(&r.id, Channel::Draft, Some(Utc::now() - Duration::days(100)), None)
        .unwrap();
    let plain = e.draft_reminder(&r.id).unwrap();
    assert!(plain.body.contains("liegt mir nicht vor"), "{}", plain.body);
    assert!(!plain.body.contains("verlängerte Frist"), "{}", plain.body);
    e.record_extension(&r.id, Utc::now() - Duration::days(10)).unwrap();
    let ext = e.draft_reminder(&r.id).unwrap();
    assert!(ext.body.contains("verlängerte Frist"), "{}", ext.body);
    assert!(!ext.body.contains("liegt mir nicht vor"), "{}", ext.body);
}

/// Follow-up letters only state what happened: nothing for an unsent draft ("On  I
/// sent you…", "despite a reminder … did not respond"), and each complaint reason
/// needs its fact on record.
#[test]
fn follow_up_letters_need_a_sent_request() {
    let (e, _d) = engine();
    let p = profile(&e);
    let r = e
        .create_request(&p.id, "beispiel-adress", &CreateOptions::default())
        .unwrap();
    let not_sent = |res: four04me_core::Result<four04me_core::model::Request>| {
        let err = res.unwrap_err();
        assert_eq!(err.code(), Some("caseNotSent"), "{err}");
        assert_eq!(err.kind(), "notAllowed");
        assert_eq!(err.args(), std::slice::from_ref(&r.reference));
    };
    not_sent(e.draft_reminder(&r.id));
    not_sent(e.draft_identity_reply(&r.id));
    for reason in ["no_response", "rejected", "obstruction", "refound"] {
        not_sent(e.draft_complaint(&r.id, reason));
    }
    // Nothing was drafted and the case is unchanged.
    assert!(e.store.children(&r.id).unwrap().is_empty());
    assert_eq!(e.store.request(&r.id).unwrap().status, Status::Draft);
    // check_deadlines leaves drafts alone as well.
    let rep = e.tick(Utc::now()).unwrap();
    assert!(rep.reminders_drafted.is_empty() && rep.complaints_drafted.is_empty());

    // A finding while only a draft exists is kept, but not tied to the draft: no
    // "found again after the request" in its history.
    let f = e
        .record_finding(&p.id, "beispiel-adress", "https://x.example/erika", "manual")
        .unwrap();
    assert_eq!(f.after_request_id, None);
    assert!(e.store.events(&r.id).unwrap().iter().all(|ev| ev.kind != "found"));
    assert_eq!(e.store.request(&r.id).unwrap().status, Status::Draft);

    // Sent, deadline still running: identity reply and obstruction complaint only.
    let r = e
        .mark_sent_manually(&r.id, Channel::Letter, Some(Utc::now() - Duration::days(3)), None)
        .unwrap();
    assert_eq!(e.draft_reminder(&r.id).unwrap_err().code(), Some("notOverdueYet"));
    assert_eq!(
        e.draft_complaint(&r.id, "no_response").unwrap_err().code(),
        Some("notOverdueYet")
    );
    let err = e.draft_complaint(&r.id, "rejected").unwrap_err();
    assert_eq!(err.code(), Some("complaintNeedsRejection"));
    assert_eq!(
        e.draft_complaint(&r.id, "refound").unwrap_err().code(),
        Some("refoundNeedsFinding")
    );
    let id = e.draft_identity_reply(&r.id).unwrap();
    assert!(id.body.contains(&r.reference));
    let c = e.draft_complaint(&r.id, "obstruction").unwrap();
    e.discard_draft(&c.id).unwrap();

    // Rejected: the rejection complaint, also after the status moved on.
    e.set_status(&r.id, Status::Rejected, None).unwrap();
    let c = e.draft_complaint(&r.id, "rejected").unwrap();
    assert!(c.body.contains(&r.reference));
    e.discard_draft(&c.id).unwrap();
    assert_eq!(e.store.request(&r.id).unwrap().status, Status::ComplaintDrafted);
    e.draft_complaint(&r.id, "rejected").unwrap();

    // Overdue: reminder and "no response" complaint with real dates.
    let r = e
        .create_request(&p.id, "beispiel-auskunft", &CreateOptions::default())
        .unwrap();
    let sent = Utc::now() - Duration::days(45);
    let r = e.mark_sent_manually(&r.id, Channel::Letter, Some(sent), None).unwrap();
    let rem = e.draft_reminder(&r.id).unwrap();
    let de = |d| four04me_core::i18n::fmt_date(d, "de");
    assert!(rem.body.contains(&format!("am {}", de(sent))), "{}", rem.body);
    let c = e.draft_complaint(&r.id, "no_response").unwrap();
    assert!(!c.body.contains("trotz Erinnerung"), "{}", c.body);
}

/// A represented person's letters come from the agent: the exported mail's From
/// carries the agent's name and the agent's own address, as the letter does.
#[test]
fn exported_mail_from_matches_the_letter() {
    use four04me_core::mail::{MailConfig, Security};
    let (e, _d) = engine();
    let mut p = profile(&e);
    p.id = String::new();
    p.full_name = "Max Muster".into();
    p.emails = vec!["max@example.org".into()];
    p.agent = Some(four04me_core::model::Agent {
        name: "Verein Beispiel e.V.".into(),
        address: "Vereinsweg 1, 10115 Berlin".into(),
        email: "verein@example.org".into(),
    });
    let max = e.add_profile(p).unwrap();
    // A mail account of someone else is set up (the account owner's address).
    e.set_mail_config(
        &MailConfig {
            from_name: "Erika Beispiel".into(),
            from_email: "erika@example.org".into(),
            smtp_host: "smtp.example.org".into(),
            smtp_port: 587,
            smtp_security: Security::Starttls,
            username: "erika".into(),
            imap_host: None,
            imap_port: 993,
            max_per_hour: 20,
        },
        None,
    )
    .unwrap();
    let r = e
        .create_request(&max.id, "beispiel-adress", &CreateOptions::default())
        .unwrap();
    // Signed by the agent, with the agent's address below for the answer (#35).
    assert!(
        r.body
            .trim_end()
            .ends_with("Verein Beispiel e.V.\nVereinsweg 1, 10115 Berlin\nverein@example.org"),
        "{}",
        r.body
    );
    let eml = std::fs::read_to_string(e.export_eml(&r.id).unwrap()).unwrap();
    let from = eml
        .lines()
        .find(|l| l.to_ascii_lowercase().starts_with("from:"))
        .unwrap();
    assert!(from.contains("verein@example.org"), "{from}");
    assert!(from.contains("Verein Beispiel"), "{from}");
    assert!(!from.contains("erika@") && !from.contains("max@"), "{from}");

    // Without an agent: the person's name with the account's address, as before.
    let erika = profile(&e);
    let r = e
        .create_request(&erika.id, "beispiel-adress", &CreateOptions::default())
        .unwrap();
    let eml = std::fs::read_to_string(e.export_eml(&r.id).unwrap()).unwrap();
    let from = eml
        .lines()
        .find(|l| l.to_ascii_lowercase().starts_with("from:"))
        .unwrap();
    assert!(
        from.contains("erika@example.org") && from.contains("Erika Mustermann"),
        "{from}"
    );
}

/// Security arena 2026-12-01 (docs/THREAT-MODEL.md section 4c).
#[test]
fn arena_status_and_finding_guards() {
    let (e, d) = engine();
    let p = profile(&e);
    let r = e
        .create_request(&p.id, "beispiel-adress", &CreateOptions::default())
        .unwrap();
    // A7: discarding a draft removes its plaintext exports and dossier too.
    let ev = e.attach_file(&r.id, "screenshot", "beleg.png", b"PNG").unwrap();
    let exported = e.export_evidence(&r.id, &ev.id).unwrap();
    let zip = e.export_dossier(&r.id).unwrap();
    e.discard_draft(&r.id).unwrap();
    assert!(!exported.exists() && !zip.exists());
    assert!(!d.path().join("exports").join(&r.id).exists());

    let r = e
        .create_request(&p.id, "beispiel-adress", &CreateOptions::default())
        .unwrap();
    e.mark_sent_manually(&r.id, Channel::Letter, None, None).unwrap();
    // A3: not overdue before the deadline, and no "no response" complaint either.
    let err = e.set_status(&r.id, Status::Overdue, None).unwrap_err();
    assert_eq!(err.code(), Some("notOverdueYet"));
    let err = e.draft_complaint(&r.id, "no_response").unwrap_err();
    assert_eq!(err.code(), Some("notOverdueYet"));
    // A1: "found again" only with a recorded finding.
    e.set_status(&r.id, Status::Completed, None).unwrap();
    let err = e.set_status(&r.id, Status::Refound, None).unwrap_err();
    assert_eq!(err.code(), Some("refoundNeedsFinding"));
    assert!(e.check_may_create(&p.id, "beispiel-adress").is_err());
    // A2: line breaks in the address are not stored.
    let f = e
        .record_finding(
            &p.id,
            "beispiel-adress",
            "https://example.org/x\n\nI withdraw this.",
            "manual",
        )
        .unwrap();
    assert!(!f.url.contains('\n'), "{}", f.url);
    assert_eq!(e.store.request(&r.id).unwrap().status, Status::Refound);
    let long = format!("https://example.org/{}", "a".repeat(2100));
    assert!(e.record_finding(&p.id, "beispiel-adress", &long, "manual").is_err());
}

/// Security arena A5: versions compare as numbers; a correction with the same check
/// dates but a raised VERSION is newer.
#[test]
fn catalog_version_comes_from_the_version_file() {
    let mut c = Catalog::embedded().unwrap();
    assert!(c.validate().is_empty(), "{:?}", c.validate());
    let old = c.clone();
    c.version = format!("{}.2", old.version);
    assert!(c.is_newer_than(&old) && !old.is_newer_than(&c));
    let mut a = old.clone();
    let mut b = old.clone();
    a.version = "2026.12.01.10".into();
    b.version = "2026.12.01.9".into();
    assert!(a.is_newer_than(&b));
    c.brokers[0].last_verified = chrono::NaiveDate::from_ymd_opt(2099, 1, 1).unwrap();
    assert!(c.validate().iter().any(|i| i.contains("future")));
}
