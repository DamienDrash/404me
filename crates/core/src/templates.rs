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
        })
    }

    #[test]
    fn all_templates_render_in_all_languages() {
        let t = Templates::new().unwrap();
        for lang in LANGUAGES {
            for kind in ["bundle", "access", "reminder", "identity_reply", "complaint", "mandate"] {
                assert!(
                    t.names().contains(&format!("{lang}/{kind}.j2")),
                    "{lang}/{kind} missing"
                );
                for (c, m) in [(false, false), (true, false), (false, true)] {
                    let l = t.render(lang, kind, ctx(c, m)).unwrap();
                    assert!(!l.subject.is_empty(), "{lang}/{kind}");
                    assert!(!l.body.contains("{{"), "{lang}/{kind}");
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
        assert!(l.body.contains("Art. 19 DSGVO"));
        assert!(l.body.contains("meiner"));
        // birthdate only when the broker holds it
        assert!(!l.body.contains("1980-01-01"));
        let m = t.render("de", "bundle", ctx(false, true)).unwrap();
        assert!(m.body.contains("im Namen und mit Vollmacht"));
        assert!(m.body.contains("ihrer"));
        let c = t.render("de", "bundle", ctx(true, false)).unwrap();
        assert!(c.body.contains("Art. 15 Abs. 1 lit. h"));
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
