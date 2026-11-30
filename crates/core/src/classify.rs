//! Heuristic classification of replies. It only *suggests* a status; the user
//! confirms. It never evaluates the legal merit of a rejection (§ 2 RDG).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReplyClass {
    Confirmed,
    IdentityQuery,
    Extension,
    Rejected,
    AutoReply,
    Unknown,
}

const AUTO: &[&str] = &[
    "automatische antwort",
    "abwesenheitsnotiz",
    "out of office",
    "auto-reply",
    "automatic reply",
    "eingangsbestätigung",
    "wir haben ihre nachricht erhalten",
    "we have received your",
    "ticket",
];
const CONFIRMED: &[&str] = &[
    "gelöscht",
    "löschung wurde",
    "löschung bestätigt",
    "gesperrt",
    "sperrvermerk",
    "widerspruch wurde",
    "widerspruch umgesetzt",
    "keine daten",
    "nicht gespeichert",
    "keine personenbezogenen daten",
    "has been deleted",
    "have been deleted",
    "erased",
    "deleted your",
    "suppression list",
    "no personal data",
    "do not hold any",
    "we hold no",
];
const IDENTITY: &[&str] = &[
    "ausweis",
    "personalausweis",
    "identität",
    "identitätsnachweis",
    "geburtsdatum",
    "verifizierung",
    "identity",
    "verify your",
    "proof of",
    "id document",
    "passport",
];
const EXTENSION: &[&str] = &[
    "fristverlängerung",
    "verlängern die frist",
    "extend the",
    "extension of",
];
const REJECTED: &[&str] = &[
    "ablehnen",
    "lehnen wir",
    "können wir nicht nachkommen",
    "nicht entsprechen",
    "berechtigtes interesse",
    "aufbewahrungspflicht",
    "unbegründet",
    "exzessiv",
    "reject",
    "decline",
    "unable to comply",
    "legitimate interest",
    "manifestly unfounded",
];

fn hits(text: &str, words: &[&str]) -> usize {
    words.iter().filter(|w| text.contains(*w)).count()
}

pub fn classify(subject: &str, body: &str) -> ReplyClass {
    let t = format!("{subject}\n{body}").to_lowercase();
    let auto = hits(&t, AUTO);
    let conf = hits(&t, CONFIRMED);
    let id = hits(&t, IDENTITY);
    let ext = hits(&t, EXTENSION);
    let rej = hits(&t, REJECTED);
    if conf == 0 && id == 0 && rej == 0 && ext == 0 {
        return if auto > 0 {
            ReplyClass::AutoReply
        } else {
            ReplyClass::Unknown
        };
    }
    let best = [
        (conf, ReplyClass::Confirmed),
        (id, ReplyClass::IdentityQuery),
        (ext, ReplyClass::Extension),
        (rej, ReplyClass::Rejected),
    ]
    .into_iter()
    .max_by_key(|(n, _)| *n)
    .unwrap();
    best.1
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {
        assert_eq!(
            classify("AW", "Ihre Daten wurden gelöscht und ein Sperrvermerk gesetzt."),
            ReplyClass::Confirmed
        );
        assert_eq!(
            classify("AW", "Bitte senden Sie uns eine Kopie Ihres Personalausweises."),
            ReplyClass::IdentityQuery
        );
        assert_eq!(classify("Out of office", "I am away"), ReplyClass::AutoReply);
        assert_eq!(
            classify("AW", "Wir lehnen Ihren Antrag ab, berechtigtes Interesse."),
            ReplyClass::Rejected
        );
        assert_eq!(classify("Hallo", "Danke"), ReplyClass::Unknown);
    }
}
