//! Interface strings in the eight supported languages.
//!
//! One flat JSON file per language in `crates/core/locales/`, `{name}` placeholders,
//! English as fallback for missing keys. Letter texts live in `templates/<lang>/`.

use std::collections::HashMap;
use std::sync::OnceLock;

use chrono::{DateTime, Utc};

/// Supported languages (ISO 639-1).
pub const LANGUAGES: [&str; 8] = ["de", "en", "fr", "es", "it", "ru", "bg", "tr"];

/// Language names in their own language, same order as [`LANGUAGES`].
pub const LANGUAGE_NAMES: [&str; 8] = [
    "Deutsch",
    "English",
    "Français",
    "Español",
    "Italiano",
    "Русский",
    "Български",
    "Türkçe",
];

const RAW: [(&str, &str); 8] = [
    ("de", include_str!("../locales/de.json")),
    ("en", include_str!("../locales/en.json")),
    ("fr", include_str!("../locales/fr.json")),
    ("es", include_str!("../locales/es.json")),
    ("it", include_str!("../locales/it.json")),
    ("ru", include_str!("../locales/ru.json")),
    ("bg", include_str!("../locales/bg.json")),
    ("tr", include_str!("../locales/tr.json")),
];

type Table = HashMap<String, String>;

fn tables() -> &'static HashMap<&'static str, Table> {
    static T: OnceLock<HashMap<&'static str, Table>> = OnceLock::new();
    T.get_or_init(|| {
        RAW.iter()
            .map(|(lang, json)| {
                // The files are embedded and checked by the tests below.
                let table: Table = serde_json::from_str(json).unwrap_or_default();
                (*lang, table)
            })
            .collect()
    })
}

pub fn is_supported(lang: &str) -> bool {
    LANGUAGES.contains(&lang)
}

/// The supported language meant by "de", "de_DE.UTF-8" or "DE", if any.
pub fn recognize(lang: &str) -> Option<&'static str> {
    let short = lang.get(..2).unwrap_or("").to_ascii_lowercase();
    LANGUAGES.iter().copied().find(|l| *l == short)
}

/// Map anything like "de", "de_DE.UTF-8" or "DE" to a supported language, else English.
pub fn normalize(lang: &str) -> &'static str {
    recognize(lang).unwrap_or("en")
}

/// Look up a string; falls back to English, then to the key itself.
pub fn t(lang: &str, key: &str) -> String {
    let all = tables();
    all.get(normalize(lang))
        .and_then(|t| t.get(key))
        .or_else(|| all.get("en").and_then(|t| t.get(key)))
        .cloned()
        .unwrap_or_else(|| key.to_string())
}

/// Look up a string and fill `{name}` placeholders.
pub fn tf(lang: &str, key: &str, args: &[(&str, &str)]) -> String {
    let mut s = t(lang, key);
    for (k, v) in args {
        s = s.replace(&format!("{{{k}}}"), v);
    }
    s
}

/// Default letter language for a controller based in `country` (ISO 3166-1 alpha-2).
/// Requests may be written in any language, but the controller's own language gets the
/// quickest and least disputable handling.
pub fn letter_language_for(country: &str) -> &'static str {
    match country.to_ascii_uppercase().as_str() {
        "DE" | "AT" | "CH" | "LI" => "de",
        "FR" | "BE" | "LU" | "MC" => "fr",
        "ES" => "es",
        "IT" | "SM" | "VA" => "it",
        "BG" => "bg",
        "TR" => "tr",
        "RU" | "BY" => "ru",
        _ => "en",
    }
}

/// A calendar day the user typed, at `hour:min` in the user's local time (B2 round 1,
/// P2): "2026-03-01" must still read 01.03.2026 when shown again.
pub fn local_day(d: chrono::NaiveDate, hour: u32, min: u32) -> Option<DateTime<Utc>> {
    use chrono::TimeZone;
    let t = d.and_hms_opt(hour, min, 0)?;
    // A gap in local time (clock change) falls back to UTC rather than failing.
    Some(
        chrono::Local
            .from_local_datetime(&t)
            .earliest()
            .map(|x| x.with_timezone(&Utc))
            .unwrap_or_else(|| Utc.from_utc_datetime(&t)),
    )
}

/// Date as customarily written in letters of that language.
pub fn fmt_date(d: DateTime<Utc>, lang: &str) -> String {
    let f = match normalize(lang) {
        "de" | "ru" | "bg" | "tr" => "%d.%m.%Y",
        "fr" | "es" | "it" => "%d/%m/%Y",
        _ => "%Y-%m-%d",
    };
    // In the user's local time: at 00:10 on 3 December the letter must not say
    // 2 December, nor the deadline one day early (B2 round 1, P2).
    d.with_timezone(&chrono::Local).format(f).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn placeholders(s: &str) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        let mut rest = s;
        while let Some(i) = rest.find('{') {
            let Some(j) = rest[i..].find('}') else { break };
            out.insert(rest[i + 1..i + j].to_string());
            rest = &rest[i + j + 1..];
        }
        out
    }

    #[test]
    fn all_locales_complete_and_consistent() {
        let en: Table = serde_json::from_str(RAW[1].1).expect("en.json");
        for (lang, json) in RAW {
            let t: Table = serde_json::from_str(json).unwrap_or_else(|e| panic!("{lang}.json: {e}"));
            let missing: Vec<_> = en.keys().filter(|k| !t.contains_key(*k)).collect();
            assert!(missing.is_empty(), "{lang}: missing {missing:?}");
            let extra: Vec<_> = t.keys().filter(|k| !en.contains_key(*k)).collect();
            assert!(extra.is_empty(), "{lang}: unknown {extra:?}");
            for (k, v) in &en {
                assert_eq!(placeholders(v), placeholders(&t[k]), "{lang}: placeholders of {k}");
                assert!(!t[k].trim().is_empty(), "{lang}: empty {k}");
            }
        }
    }

    #[test]
    fn lookup_and_fallback() {
        assert_eq!(t("de_DE.UTF-8", "status.sent"), "Gesendet");
        assert_eq!(t("xx", "status.sent"), "Sent");
        assert_eq!(t("de", "no.such.key"), "no.such.key");
        assert_eq!(
            tf("en", "cli.deadline", &[("date", "2026-12-31")]),
            "Deadline: 2026-12-31"
        );
        assert_eq!(letter_language_for("at"), "de");
        assert_eq!(letter_language_for("US"), "en");
    }

    #[test]
    fn letter_language_per_country() {
        for (country, lang) in [
            ("CH", "de"),
            ("BE", "fr"),
            ("ES", "es"),
            ("SM", "it"),
            ("BG", "bg"),
            ("TR", "tr"),
            ("by", "ru"),
            ("NL", "en"),
        ] {
            assert_eq!(letter_language_for(country), lang, "{country}");
            assert!(is_supported(lang));
        }
    }
}
