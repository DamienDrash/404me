//! Heuristic classification of replies. It only *suggests* a status; the user
//! confirms. It never evaluates the legal merit of a rejection (§ 2 RDG).
//!
//! Patterns cover the eight letter languages (DE, EN, FR, ES, IT, RU, BG, TR),
//! because brokers usually answer in the language of the letter.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReplyClass {
    /// Data was deleted, blocked or the objection was implemented.
    Confirmed,
    /// The broker says it holds no data about the person.
    NoData,
    IdentityQuery,
    Extension,
    Rejected,
    AutoReply,
    Unknown,
}

impl ReplyClass {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Confirmed => "confirmed",
            Self::NoData => "no_data",
            Self::IdentityQuery => "identity_query",
            Self::Extension => "extension",
            Self::Rejected => "rejected",
            Self::AutoReply => "auto_reply",
            Self::Unknown => "unknown",
        }
    }
}

const AUTO: &[&str] = &[
    // de
    "automatische antwort",
    "abwesenheitsnotiz",
    "eingangsbestätigung",
    "wir haben ihre nachricht erhalten",
    // en
    "out of office",
    "auto-reply",
    "automatic reply",
    "we have received your",
    "ticket",
    // fr
    "réponse automatique",
    "absent du bureau",
    "accusé de réception",
    "nous avons bien reçu",
    // es
    "respuesta automática",
    "fuera de la oficina",
    "hemos recibido su",
    "acuse de recibo",
    // it
    "risposta automatica",
    "fuori ufficio",
    "abbiamo ricevuto la sua",
    // ru
    "автоматический ответ",
    "автоответ",
    "ваше обращение получено",
    // bg
    "автоматичен отговор",
    "получихме вашето",
    // tr
    "otomatik yanıt",
    "ofis dışında",
    "talebiniz alınmıştır",
];
const CONFIRMED: &[&str] = &[
    // de
    "gelöscht",
    "löschung wurde",
    "löschung bestätigt",
    "gesperrt",
    "sperrvermerk",
    "widerspruch wurde",
    "widerspruch umgesetzt",
    // en
    "has been deleted",
    "have been deleted",
    "erased",
    "deleted your",
    "suppression list",
    "opted out",
    // fr
    "supprimées",
    "supprimé vos",
    "effacées",
    "liste d'opposition",
    "liste de suppression",
    // es
    "suprimidos",
    "eliminados",
    "hemos eliminado",
    "lista de exclusión",
    // it
    "cancellati",
    "abbiamo cancellato",
    "eliminati",
    "lista di esclusione",
    // ru
    "удалены",
    "были удалены",
    "удалили ваши",
    // bg
    "изтрити",
    "бяха изтрити",
    "заличени",
    // tr
    "silinmiştir",
    "silindi",
    "imha edilmiştir",
];
/// "We hold no data about you" – distinct from a deletion. Only used when no
/// deletion pattern matches ("your data was deleted, we hold no data any more"
/// is a deletion).
const NO_DATA: &[&str] = &[
    // de
    "keine daten",
    "keine personenbezogenen daten",
    "nicht gespeichert",
    "nicht in unserer datenbank",
    "nicht in unseren systemen",
    // en
    "no personal data",
    "do not hold any",
    "we hold no",
    "no record of",
    "no data about you",
    "not in our database",
    // fr
    "aucune donnée",
    "ne détenons aucune",
    "ne figurez pas",
    // es
    "ningún dato",
    "no tenemos datos",
    "no disponemos de datos",
    "no consta en",
    // it
    "nessun dato",
    "non deteniamo",
    "non risultano dati",
    // ru
    "нет ваших данных",
    "не храним",
    "данные отсутствуют",
    "не обрабатываем ваши",
    // bg
    "нямаме данни",
    "не съхраняваме",
    "не обработваме ваши",
    // tr
    "kişisel veriniz bulunmamaktadır",
    "verileriniz bulunmamaktadır",
    "herhangi bir veri bulunmamaktadır",
    "kaydınız bulunmamaktadır",
];
const IDENTITY: &[&str] = &[
    // de
    "ausweis",
    "personalausweis",
    "identität",
    "identitätsnachweis",
    "geburtsdatum",
    "verifizierung",
    // en
    "identity",
    "verify your",
    "proof of",
    "id document",
    "passport",
    // fr
    "pièce d'identité",
    "justificatif d'identité",
    "vérifier votre identité",
    // es
    "documento de identidad",
    "verificar su identidad",
    "dni",
    // it
    "documento d'identità",
    "documento di identità",
    "verificare la sua identità",
    // ru
    "паспорт",
    "удостоверение личности",
    "подтвердить личность",
    // bg
    "лична карта",
    "самоличност",
    // tr
    "kimlik",
    "kimliğinizi doğrula",
];
const EXTENSION: &[&str] = &[
    // de
    "fristverlängerung",
    "verlängern die frist",
    // en
    "extend the",
    "extension of",
    // fr
    "prolonger le délai",
    "prolongation du délai",
    // es
    "prorrogar el plazo",
    "ampliar el plazo",
    "prórroga",
    // it
    "proroga",
    "prorogare il termine",
    // ru
    "продлить срок",
    "продление срока",
    // bg
    "удължаване на срока",
    "удължим срока",
    // tr
    "süreyi uzat",
    "süre uzatımı",
];
const REJECTED: &[&str] = &[
    // de
    "ablehnen",
    "lehnen wir",
    "können wir nicht nachkommen",
    "nicht entsprechen",
    "berechtigtes interesse",
    "aufbewahrungspflicht",
    "unbegründet",
    "exzessiv",
    // en
    "reject",
    "decline",
    "unable to comply",
    "legitimate interest",
    "manifestly unfounded",
    // fr
    "refusons",
    "ne pouvons pas donner suite",
    "intérêt légitime",
    "manifestement infondée",
    // es
    "denegamos",
    "no podemos atender",
    "interés legítimo",
    "manifiestamente infundada",
    // it
    "rifiutiamo",
    "non possiamo dare seguito",
    "legittimo interesse",
    "manifestamente infondata",
    // ru
    "отказываем",
    "не можем удовлетворить",
    "законный интерес",
    // bg
    "отказваме",
    "не можем да удовлетворим",
    "законен интерес",
    // tr
    "reddediyoruz",
    "talebinizi karşılayamıyoruz",
    "meşru menfaat",
];

fn hits(text: &str, words: &[&str]) -> usize {
    words.iter().filter(|w| text.contains(*w)).count()
}

pub fn classify(subject: &str, body: &str) -> ReplyClass {
    let t = format!("{subject}\n{body}").to_lowercase();
    let auto = hits(&t, AUTO);
    let conf = hits(&t, CONFIRMED);
    let none = hits(&t, NO_DATA);
    let id = hits(&t, IDENTITY);
    let ext = hits(&t, EXTENSION);
    let rej = hits(&t, REJECTED);
    if conf == 0 && none == 0 && id == 0 && rej == 0 && ext == 0 {
        return if auto > 0 {
            ReplyClass::AutoReply
        } else {
            ReplyClass::Unknown
        };
    }
    // A deletion mentioning "no data any more" is still a deletion.
    let none = if conf > 0 { 0 } else { none };
    [
        (conf, ReplyClass::Confirmed),
        (none, ReplyClass::NoData),
        (id, ReplyClass::IdentityQuery),
        (ext, ReplyClass::Extension),
        (rej, ReplyClass::Rejected),
    ]
    .into_iter()
    .max_by_key(|(n, _)| *n)
    .map(|(_, c)| c)
    .unwrap_or(ReplyClass::Unknown)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn class_names_match_serde() {
        for c in [
            ReplyClass::Confirmed,
            ReplyClass::NoData,
            ReplyClass::IdentityQuery,
            ReplyClass::Extension,
            ReplyClass::Rejected,
            ReplyClass::AutoReply,
            ReplyClass::Unknown,
        ] {
            assert_eq!(serde_json::to_string(&c).unwrap(), format!("\"{}\"", c.as_str()));
        }
    }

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

    #[test]
    fn no_data_is_not_a_deletion() {
        assert_eq!(
            classify("AW", "Zu Ihrer Person sind bei uns keine Daten gespeichert."),
            ReplyClass::NoData
        );
        assert_eq!(
            classify("Re", "We do not hold any personal data about you."),
            ReplyClass::NoData
        );
        // Deleted, and therefore no data any more → deletion.
        assert_eq!(
            classify(
                "AW",
                "Ihre Daten wurden gelöscht, es sind keine Daten mehr gespeichert."
            ),
            ReplyClass::Confirmed
        );
    }

    #[test]
    fn replies_in_all_letter_languages() {
        let cases = [
            ("Nous ne détenons aucune donnée vous concernant.", ReplyClass::NoData),
            ("Vos données ont été supprimées.", ReplyClass::Confirmed),
            ("Merci de nous fournir une pièce d'identité.", ReplyClass::IdentityQuery),
            ("No tenemos datos sobre usted.", ReplyClass::NoData),
            ("Sus datos han sido eliminados.", ReplyClass::Confirmed),
            ("Non risultano dati a suo nome.", ReplyClass::NoData),
            ("I suoi dati sono stati cancellati.", ReplyClass::Confirmed),
            ("Ваши данные были удалены.", ReplyClass::Confirmed),
            ("Мы не храним ваши данные.", ReplyClass::NoData),
            ("Вашите данни бяха изтрити.", ReplyClass::Confirmed),
            ("Нямаме данни за вас.", ReplyClass::NoData),
            ("Kişisel verileriniz silinmiştir.", ReplyClass::Confirmed),
            ("Sistemimizde kişisel veriniz bulunmamaktadır.", ReplyClass::NoData),
            ("Talebinizi meşru menfaat nedeniyle reddediyoruz.", ReplyClass::Rejected),
        ];
        for (text, want) in cases {
            assert_eq!(classify("", text), want, "{text}");
        }
    }
}
