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
    assert!(r.effective_deadline().unwrap() < Utc::now() + Duration::days(95));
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
    let zip = e.export_dossier(&r.id).unwrap();
    assert!(std::fs::metadata(zip).unwrap().len() > 0);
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
