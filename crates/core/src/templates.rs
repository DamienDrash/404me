//! Letter templates (Jinja syntax), embedded from `templates/<lang>/<kind>.j2`.

use include_dir::{Dir, include_dir};
use minijinja::Environment;
use serde::Serialize;

use crate::error::{Error, Result};

static TEMPLATES: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../../templates");

pub use crate::i18n::LANGUAGES;

/// A rendered letter.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Letter {
    pub subject: String,
    pub body: String,
}

/// Legal review of the templates of one language (templates/reviews.json).
#[derive(Debug, Clone, PartialEq, Serialize, serde::Deserialize)]
pub struct Review {
    /// Date of the written review (YYYY-MM-DD).
    pub reviewed: String,
    /// Who reviewed (organisation or qualification, no private names needed).
    pub by: String,
    /// Where the written feedback is archived.
    #[serde(default)]
    pub evidence: Option<String>,
}

/// The review of `lang`'s templates, if one is recorded. None means: not legally reviewed.
/// Only `templates/reviews.json` counts – an entry needs a written review (release criterion B1/S1).
pub fn review(lang: &str) -> Option<Review> {
    let file = TEMPLATES.get_file("reviews.json")?;
    let all: std::collections::BTreeMap<String, Review> = serde_json::from_slice(file.contents()).ok()?;
    all.get(crate::i18n::normalize(lang)).cloned()
}

pub struct Templates {
    env: Environment<'static>,
}

impl Templates {
    pub fn new() -> Result<Self> {
        let mut env = Environment::new();
        for lang in TEMPLATES.dirs() {
            for f in lang.files() {
                let name = f.path().to_string_lossy().replace('\\', "/");
                let src = f
                    .contents_utf8()
                    .ok_or_else(|| Error::Invalid(format!("template {name} is not UTF-8").into()))?;
                env.add_template_owned(name, src.to_string())?;
            }
        }
        Ok(Self { env })
    }

    pub fn names(&self) -> Vec<String> {
        self.env.templates().map(|(n, _)| n.to_string()).collect()
    }

    /// Render `templates/<lang>/<kind>.j2`; the first line holds the subject.
    pub fn render<S: Serialize>(&self, lang: &str, kind: &str, ctx: S) -> Result<Letter> {
        let lang = crate::i18n::normalize(lang);
        let tpl = self.env.get_template(&format!("{lang}/{kind}.j2"))?;
        let text = tpl.render(minijinja::Value::from(minijinja::value::Serde(&ctx)))?;
        Ok(split_subject(&text))
    }
}

fn split_subject(text: &str) -> Letter {
    let text = text.replace("\r\n", "\n");
    let (first, rest) = text.split_once('\n').unwrap_or((&text, ""));
    // The first line is "<word for Subject>: …" in the letter's language
    // (Betreff, Subject, Objet, Asunto, Oggetto, Тема, Относно, Konu).
    let subject = match first.split_once(':') {
        Some((label, s)) if !label.trim().is_empty() && !label.trim().contains(' ') => s,
        _ => first,
    }
    .trim()
    .to_string();
    // Collapse runs of more than one blank line left by template control blocks.
    let mut body = String::new();
    let mut blank = 0;
    for line in rest.trim_start_matches('\n').lines() {
        let line = line.trim_end();
        if line.is_empty() {
            blank += 1;
            if blank > 1 {
                continue;
            }
        } else {
            blank = 0;
        }
        body.push_str(line);
        body.push('\n');
    }
    Letter {
        subject,
        body: body.trim_end().to_string() + "\n",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn ctx(credit: bool, mandate: bool) -> serde_json::Value {
        json!({
            "profile": {"full_name": "Erika Mustermann", "primary_address": "Musterstr. 1, 12345 Musterstadt",
                        "previous_addresses": ["Altweg 2, 54321 Altstadt"], "emails": ["erika@example.org"],
                        "phones": [], "birthdate": "1980-01-01"},
            "broker": {"name": "Beispiel GmbH", "postal": "Weg 1", "credit_agency": credit, "matching_fields": ["name", "address"]},
            "request": {"ref": "404ME-ABCDEF", "deadline": "31.12.2026"},
            "sender": {"name": "Erika Mustermann", "email": "erika@example.org"},
            "with_access": true,
            "mandate": mandate,
            "agent": {"name": "Verein X", "address": "Str 1", "email": "x@example.org"},
            "valid_until": "31.12.2027",
            "parent": {"ref": "404ME-ABCDEF", "sent_date": "01.11.2026", "deadline": "01.12.2026", "body": "…"},
            "authority": {"name": "LDI NRW", "postal": "Postfach 1", "email": "poststelle@example.org"},
            "timeline": [{"date": "01.11.2026", "text": "x"}],
            "reason": "no_response",
            "attachments": ["a.eml"],
            "finding": {"date": "02.11.2026", "url": "https://example.org"},
            "leak": {"name": "Adobe", "title": "Adobe", "domain": "adobe.com", "date": "04.10.2013",
                     "data_classes": ["DC-ONE", "DC-TWO"], "url": "https://haveibeenpwned.com/Breach/Adobe",
                     "confirmed": true, "source": "hibp_account", "email": "erika@example.org"},
            "with_erasure": false,
            "amount": null,
            "impact": null,
            "reply_by": "15.12.2026",
        })
    }

    #[test]
    fn all_templates_render_in_all_languages() {
        let t = Templates::new().unwrap();
        for lang in LANGUAGES {
            for kind in [
                "bundle",
                "access",
                "reminder",
                "identity_reply",
                "complaint",
                "mandate",
                "leak_access",
                "leak_damages",
            ] {
                assert!(
                    t.names().contains(&format!("{lang}/{kind}.j2")),
                    "{lang}/{kind} missing"
                );
                for (c, m) in [(false, false), (true, false), (false, true)] {
                    let l = t.render(lang, kind, ctx(c, m)).unwrap();
                    assert!(!l.subject.is_empty(), "{lang}/{kind}");
                    assert!(!l.body.contains("{{"), "{lang}/{kind}");
                    // "Reply to the address below" needs the agent's address there (#35).
                    if m && ["bundle", "access", "identity_reply", "leak_access"].contains(&kind) {
                        assert!(l.body.trim_end().ends_with("x@example.org"), "{lang}/{kind}");
                        assert!(l.body.contains("\nStr 1\n"), "{lang}/{kind}");
                    }
                    // the subject label ("Betreff:", "Objet:", …) is stripped
                    let label_left = [
                        "Betreff",
                        "Subject",
                        "Objet",
                        "Asunto",
                        "Oggetto",
                        "Тема",
                        "Относно",
                        "Konu",
                    ]
                    .iter()
                    .any(|w| l.subject.starts_with(&format!("{w}:")));
                    assert!(!label_left, "{lang}/{kind}: {}", l.subject);
                }
            }
        }
    }

    #[test]
    fn bundle_content_de() {
        let t = Templates::new().unwrap();
        let l = t.render("de", "bundle", ctx(false, false)).unwrap();
        assert!(l.subject.contains("404ME-ABCDEF"));
        assert!(l.body.contains("Art. 21 Abs. 2 DSGVO"));
        assert!(l.body.contains("Art. 19 Satz 1 DSGVO"));
        assert!(l.body.contains("Art. 19 Satz 2 DSGVO"));
        assert!(l.body.contains("meiner"));
        // birthdate only when the broker holds it
        assert!(!l.body.contains("1980-01-01"));
        let m = t.render("de", "bundle", ctx(false, true)).unwrap();
        assert!(m.body.contains("im Namen und mit Vollmacht"));
        assert!(m.body.contains("ihrer"));
        let c = t.render("de", "bundle", ctx(true, false)).unwrap();
        assert!(c.body.contains("Art. 15 Abs. 1 lit. h"));
        // Art. 21(1) only with the person's own grounds (none here).
        assert!(!l.body.contains("Art. 21 Abs. 1"));
        assert!(!c.body.contains("Art. 21 Abs. 1"));
        // The suppression list is not worded as consent.
        assert!(!l.body.contains("einverstanden"));
        // Art. 17(2) only for brokers that publish.
        assert!(!l.body.contains("Art. 17 Abs. 2"));
    }

    fn with(mut v: serde_json::Value, path: &[&str], val: serde_json::Value) -> serde_json::Value {
        let mut cur = &mut v;
        for k in &path[..path.len() - 1] {
            cur = &mut cur[*k];
        }
        cur[path[path.len() - 1]] = val;
        v
    }

    /// Every language reacts to the optional variables in the same way.
    #[test]
    fn optional_clauses_in_all_languages() {
        let t = Templates::new().unwrap();
        for lang in LANGUAGES {
            for credit in [false, true] {
                let base = t.render(lang, "bundle", ctx(credit, false)).unwrap();
                let reasons = "GROUNDS-XYZ";
                let r = t
                    .render(
                        lang,
                        "bundle",
                        with(ctx(credit, false), &["objection_reasons"], json!(reasons)),
                    )
                    .unwrap();
                assert!(!base.body.contains(reasons), "{lang}");
                assert!(r.body.contains(reasons), "{lang}");
                assert!(r.body.contains("18"), "{lang}: restriction missing");
                let p = t
                    .render(
                        lang,
                        "bundle",
                        with(ctx(credit, false), &["broker", "publishes"], json!(true)),
                    )
                    .unwrap();
                // Art. 17(2) is added only in the objection/erasure letter.
                assert_eq!(p.body != base.body, !credit, "{lang} credit={credit}");
            }
            // Identity reply: birthdate only when the broker matches on it.
            let id = t.render(lang, "identity_reply", ctx(false, false)).unwrap();
            assert!(!id.body.contains("1980-01-01"), "{lang}");
            let id2 = t
                .render(
                    lang,
                    "identity_reply",
                    with(ctx(false, false), &["broker", "matching_fields"], json!(["birthdate"])),
                )
                .unwrap();
            assert!(id2.body.contains("1980-01-01"), "{lang}");
            let idm = t.render(lang, "identity_reply", ctx(false, true)).unwrap();
            assert!(idm.body.contains("Erika Mustermann") && idm.body != id.body, "{lang}");
            // Reminder: a recorded extension changes the wording.
            let rem = t.render(lang, "reminder", ctx(false, false)).unwrap();
            let ext = t
                .render(
                    lang,
                    "reminder",
                    with(ctx(false, false), &["parent", "extended"], json!(true)),
                )
                .unwrap();
            assert!(rem.body != ext.body, "{lang}");
            // Complaint: "despite a reminder" only when reminded; mandate names the agent.
            let c = t.render(lang, "complaint", ctx(false, false)).unwrap();
            let cr = t
                .render(
                    lang,
                    "complaint",
                    with(ctx(false, false), &["parent", "reminded"], json!(true)),
                )
                .unwrap();
            assert!(c.body.len() < cr.body.len(), "{lang}");
            let cm = t.render(lang, "complaint", ctx(false, true)).unwrap();
            assert!(cm.body.contains("Verein X"), "{lang}");
            let ca = t
                .render(
                    lang,
                    "complaint",
                    with(ctx(false, false), &["parent", "kind"], json!("access")),
                )
                .unwrap();
            assert!(ca.body != c.body, "{lang}");
        }
    }

    /// Letters about a data leak react to their options the same way in every language.
    #[test]
    fn leak_letters_in_all_languages() {
        let t = Templates::new().unwrap();
        for lang in LANGUAGES {
            let base = t.render(lang, "leak_access", ctx(false, false)).unwrap();
            for must in [
                "Adobe",
                "DC-ONE, DC-TWO",
                "04.10.2013",
                "erika@example.org",
                "15",
                "34",
                "404ME-ABCDEF",
            ] {
                assert!(
                    base.subject.contains("Adobe") && base.body.contains(must),
                    "{lang}/leak_access: {must}"
                );
            }
            assert!(!base.body.contains("17"), "{lang}: no erasure unless asked");
            // Access requests never mention money (CJEU C-526/24, project rule).
            assert!(!base.body.contains("82"), "{lang}: no damages in the access request");
            let erase = t
                .render(
                    lang,
                    "leak_access",
                    with(ctx(false, false), &["with_erasure"], json!(true)),
                )
                .unwrap();
            assert!(
                erase.body.contains("17") && erase.body.contains("19"),
                "{lang}: erasure"
            );
            // Without a confirmed address the letter does not claim the address was in the leak.
            let no_mail = t
                .render(
                    lang,
                    "leak_access",
                    with(ctx(false, false), &["leak", "email"], json!(null)),
                )
                .unwrap();
            assert!(
                !no_mail.body.contains("erika@example.org, ") && no_mail.body != base.body,
                "{lang}"
            );
            let m = t.render(lang, "leak_access", ctx(false, true)).unwrap();
            assert!(
                m.body.contains("Erika Mustermann") && m.body != base.body,
                "{lang}: mandate"
            );
            let nodate = t
                .render(
                    lang,
                    "leak_access",
                    with(ctx(false, false), &["leak", "date"], json!(null)),
                )
                .unwrap();
            assert!(!nodate.body.contains("04.10.2013"), "{lang}");

            let d = t.render(lang, "leak_damages", ctx(false, false)).unwrap();
            for must in [
                "82",
                "C-340/21",
                "C-300/21",
                "C-456/22",
                "C-200/23",
                "VI ZR 10/24",
                "15.12.2026",
                "DC-ONE",
            ] {
                assert!(d.body.contains(must), "{lang}/leak_damages: {must}");
            }
            // Art. 82(3): exempt only if not responsible for the *event* giving rise to
            // the damage (wording of the statute, CJEU C-340/21), never "for the damage".
            let event = match lang {
                "de" => "für den Umstand, durch den der Schaden eingetreten ist",
                "en" => "for the event giving rise to the damage",
                "fr" => "le fait qui a provoqué le dommage",
                "es" => "del hecho que haya causado los daños y perjuicios",
                "it" => "l'evento dannoso",
                "bg" => "за събитието, причинило вредата",
                _ => "",
            };
            assert!(d.body.contains(event), "{lang}/leak_damages: Art. 82(3) wording");
            let amount = t
                .render(lang, "leak_damages", with(ctx(false, false), &["amount"], json!(750)))
                .unwrap();
            assert!(amount.body.contains("750") && !d.body.contains("750"), "{lang}: amount");
            let impact = t
                .render(
                    lang,
                    "leak_damages",
                    with(ctx(false, false), &["impact"], json!("IMPACT-XYZ")),
                )
                .unwrap();
            assert!(impact.body.contains("IMPACT-XYZ"), "{lang}: impact");

            let c = t
                .render(
                    lang,
                    "complaint",
                    with(
                        with(ctx(false, false), &["reason"], json!("breach")),
                        &["parent", "kind"],
                        json!("leak_access"),
                    ),
                )
                .unwrap();
            for must in ["Adobe", "32", "33", "34", "58", "DC-ONE"] {
                assert!(c.body.contains(must), "{lang}/complaint breach: {must}");
            }
        }
    }

    #[test]
    fn identity_reply_does_not_claim_the_deadline_runs_unchanged() {
        let t = Templates::new().unwrap();
        let l = t.render("de", "identity_reply", ctx(false, false)).unwrap();
        assert!(!l.body.contains("unverändert"));
        assert!(l.body.contains("Bestätigungslink"));
        let e = t.render("en", "identity_reply", ctx(false, false)).unwrap();
        assert!(!e.body.contains("continues to run"));
    }
}

#[cfg(test)]
mod review_tests {
    #[test]
    fn reviews_file_parses_and_lists_only_known_languages() {
        let file = super::TEMPLATES
            .get_file("reviews.json")
            .expect("templates/reviews.json");
        let all: std::collections::BTreeMap<String, super::Review> =
            serde_json::from_slice(file.contents()).expect("valid reviews.json");
        for k in all.keys() {
            assert!(super::LANGUAGES.contains(&k.as_str()), "unknown language {k}");
        }
    }
}
