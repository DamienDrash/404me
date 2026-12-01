//! Free ways to learn whether an address or a password was in a leak, without a paid
//! key (docs/LEAKS.md, "Free searches"):
//!
//! * **HPI Identity Leak Checker** and **Uni Bonn Leak Checker**: the person submits
//!   the form on the service's own page themselves (404ME opens it in a window of its
//!   own, but never fills in or submits anything: both sites forbid automated
//!   requests). The service mails the result to the address checked; 404ME picks up
//!   that mail over IMAP (only mails *from* the service, read-only) and reads it.
//! * **Have I Been Pwned website**: the free search on haveibeenpwned.com shows the
//!   leaks of an address; the person copies the result and 404ME finds the leak names
//!   in it. HIBP's free notification mails are read the same way.
//! * **Pwned Passwords** (k-anonymity): only the first five characters of the
//!   password's SHA-1 hash leave the device; the password itself never does and is
//!   never stored.
//! * **XposedOrNot** (opt-in): sends the address itself, in plain text, to a service in
//!   India. Off unless the person agrees to exactly that.
//!
//! Everything read from a mail or a pasted text is untrusted: only the leak entries
//! are kept (bounded, cleaned), never the mail itself, and never anything like the
//! partial passwords some result mails show.

use std::collections::BTreeSet;

use chrono::{DateTime, Utc};
use once_cell::sync::Lazy;
use regex::Regex;
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};

use crate::error::{Error, Msg, Result};
use crate::leaks::{BreachList, normalize_domain};
use crate::mail::IncomingMail;
use crate::search::{USER_AGENT, read_capped};

/// Pwned Passwords range API (k-anonymity, no key needed).
pub const PWNED_PASSWORDS_API: &str = "https://api.pwnedpasswords.com";
/// XposedOrNot API (no key; sends the address in plain text).
pub const XON_API: &str = "https://api.xposedornot.com";
/// XposedOrNot's terms and privacy notice, linked wherever the option is offered.
pub const XON_PRIVACY_URL: &str = "https://xposedornot.com/privacy";
/// HIBP's free search page (the person searches there themselves).
pub const HIBP_SEARCH_URL: &str = "https://haveibeenpwned.com/";
/// Largest answer accepted from Pwned Passwords (padded answers are about 40 KB).
const MAX_RANGE_BYTES: u64 = 2 * 1024 * 1024;
/// Largest answer accepted from XposedOrNot for one address.
const MAX_XON_BYTES: u64 = 1024 * 1024;
/// Largest text accepted for an import (a copied result page).
pub const MAX_IMPORT_CHARS: usize = 200_000;
/// At most this many entries are kept from one result mail.
const MAX_ENTRIES: usize = 500;

/// A free search service that answers by mail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum MailService {
    /// Hasso-Plattner-Institut, Potsdam.
    Hpi,
    /// Universität Bonn (run with Identeco).
    UniBonn,
    /// Have I Been Pwned's free notification service.
    HibpNotify,
}

impl MailService {
    pub const ALL: [MailService; 3] = [Self::Hpi, Self::UniBonn, Self::HibpNotify];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Hpi => "hpi",
            Self::UniBonn => "uni_bonn",
            Self::HibpNotify => "hibp_notify",
        }
    }

    pub fn parse(s: &str) -> Result<Self> {
        Ok(match s {
            "hpi" => Self::Hpi,
            "uni_bonn" | "bonn" => Self::UniBonn,
            "hibp_notify" | "hibp" => Self::HibpNotify,
            o => return Err(Error::Invalid(format!("unknown leak service {o}").into())),
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Hpi => "HPI Identity Leak Checker",
            Self::UniBonn => "Leak Checker Uni Bonn",
            Self::HibpNotify => "Have I Been Pwned",
        }
    }

    /// The page where the person submits the form themselves.
    pub fn form_url(self) -> &'static str {
        match self {
            Self::Hpi => "https://ilc.hpi.de/",
            Self::UniBonn => "https://leakchecker.uni-bonn.de/",
            Self::HibpNotify => "https://haveibeenpwned.com/NotifyMe",
        }
    }

    /// Who runs the service (shown with the privacy note before the page opens).
    pub fn operator(self) -> &'static str {
        match self {
            Self::Hpi => "Hasso-Plattner-Institut für Digital Engineering gGmbH, Potsdam (DE)",
            Self::UniBonn => "Rheinische Friedrich-Wilhelms-Universität Bonn, with Identeco GmbH (DE)",
            Self::HibpNotify => "Superlative Enterprises Pty Ltd, Australia (HIBP)",
        }
    }

    /// Domains the result mails come from (base domains).
    pub fn sender_domains(self) -> &'static [&'static str] {
        match self {
            Self::Hpi => &["hpi.de"],
            Self::UniBonn => &["uni-bonn.de", "identeco.de"],
            Self::HibpNotify => &["haveibeenpwned.com"],
        }
    }

    /// The service for a sender address, if it is one of them.
    pub fn of_sender(addr: &str) -> Option<Self> {
        let domain = normalize_domain(addr)?;
        let base = crate::catalog::base_domain(&domain);
        Self::ALL
            .into_iter()
            .find(|s| s.sender_domains().contains(&base.as_str()))
    }
}

/// One leak as a result mail or a pasted result names it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ServiceEntry {
    /// The service as the result names it, e.g. `dropbox.com` or `Unknown (Exploit.in Compilation)`.
    pub name: String,
    /// Domain of the service that leaked, if the result names one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    /// When the leak happened, as the result says (free text, e.g. `Okt. 2016`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// The service marked the leak as verified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verified: Option<bool>,
    /// What leaked, as HIBP data class names (`Passwords`, `Dates of birth` …).
    #[serde(default)]
    pub data: Vec<String>,
    /// The matching leak in the HIBP list, if one was found.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub breach: Option<String>,
}

/// What one result mail said.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ServiceReport {
    pub service: MailService,
    /// The address the result is about (the mail's recipient).
    pub email: String,
    pub received_at: DateTime<Utc>,
    /// The address was found in at least one leak.
    pub found: bool,
    pub entries: Vec<ServiceEntry>,
    /// The receiving provider confirmed the sender (DKIM, SPF or DMARC for the sender's
    /// domain). Leaks from an unconfirmed mail are recorded, but not as confirmed.
    pub sender_verified: bool,
    /// The mail's layout was recognised; otherwise only leak names known from the
    /// HIBP list were picked out of the text.
    pub layout_known: bool,
}

// ------------------------------------------------------------------ HPI

static HPI_SERVICE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?im)^\s*(?:Betroffener Dienst|Affected service|Service)\s*:\s*(.+?)\s*$").unwrap());
static FIELD: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?m)^\s*([^:\n]{2,40}?)\s*:\s*(.*?)\s*$").unwrap());
static HPI_NEGATIVE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)taucht nicht in unserer Datenbank auf|does not appear in our database|is not in our database|GLUECKWUNSCH|GLÜCKWUNSCH|CONGRATULATIONS").unwrap()
});
static HPI_POSITIVE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)taucht in mindestens einer|appears in at least one|Betroffener Dienst|Affected service").unwrap()
});

/// HPI's field names (German and English) → HIBP data class names.
fn hpi_class(field: &str) -> Option<&'static str> {
    let f = field.trim().to_lowercase();
    Some(match f.as_str() {
        "passwort" | "password" | "kennwort" => "Passwords",
        "vor- und zuname" | "name" | "full name" | "first and last name" | "vor- und nachname" => "Names",
        "kreditkarte" | "credit card" | "kreditkartendaten" => "Credit cards",
        "bankkontodaten" | "bank account" | "bank account details" | "bankverbindung" => "Bank account numbers",
        "telefonnummer" | "phone number" | "telephone number" => "Phone numbers",
        "anschrift" | "adresse" | "address" | "postal address" => "Physical addresses",
        "geburtsdatum" | "date of birth" | "birthday" => "Dates of birth",
        "sozialversicherungsnummer" | "social security number" => "Social security numbers",
        "ip-adresse" | "ip address" => "IP addresses",
        _ => return None,
    })
}

fn affected(v: &str) -> bool {
    let v = v.trim().to_lowercase();
    v.starts_with("betroffen") || v.starts_with("affected") || v == "ja" || v == "yes"
}

/// Read an HPI result mail. `None` if it is not laid out like one.
pub fn parse_hpi(text: &str) -> Option<(bool, Vec<ServiceEntry>)> {
    let starts: Vec<_> = HPI_SERVICE.find_iter(text).map(|m| m.start()).collect();
    if starts.is_empty() {
        return HPI_NEGATIVE.is_match(text).then(|| (false, Vec::new()));
    }
    let mut entries = Vec::new();
    for (i, &s) in starts.iter().enumerate().take(MAX_ENTRIES) {
        let end = starts.get(i + 1).copied().unwrap_or(text.len());
        let block = &text[s..end];
        let mut e = ServiceEntry::default();
        let mut data = BTreeSet::new();
        for c in FIELD.captures_iter(block) {
            let (k, v) = (c[1].trim(), c[2].trim());
            match k.to_lowercase().as_str() {
                "betroffener dienst" | "affected service" | "service" => e.name = clean(v, 120),
                "datum" | "date" => e.date = Some(clean(v, 30)).filter(|d| !d.is_empty()),
                "verifiziert" | "verified" => {
                    let v = v.to_lowercase();
                    e.verified = Some(v.starts_with("ja") || v.starts_with("yes"));
                }
                _ => {
                    if affected(v)
                        && let Some(class) = hpi_class(k)
                    {
                        data.insert(class.to_string());
                    }
                }
            }
        }
        if e.name.is_empty() {
            continue;
        }
        // Every HPI entry concerns the email address itself.
        data.insert("Email addresses".to_string());
        e.data = data.into_iter().collect();
        e.domain = normalize_domain(&e.name);
        entries.push(e);
    }
    let found = !entries.is_empty() || (HPI_POSITIVE.is_match(text) && !HPI_NEGATIVE.is_match(text));
    Some((found, entries))
}

// ------------------------------------------------------------------ generic

static NEGATIVE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(
        r"(?i)(nicht in (unserer|unseren|der) (datenbank|daten|leak)|wurde(n)? nicht gefunden|keine (treffer|ergebnisse|einträge)|kein treffer|not been found|was not found|were not found|no (results|matches|breaches)|good news|gute nachricht)",
    )
    .unwrap()
});
static POSITIVE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(
        r"(?i)(gefunden|betroffen|enthalten in|found in|been pwned|appeared in|appears in|data breach|datenleck)",
    )
    .unwrap()
});
static DOMAIN_TOKEN: Lazy<Regex> = Lazy::new(|| {
    Regex::new(
        r"(?i)\b([a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?(?:\.[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?)*\.[a-z]{2,24})\b",
    )
    .unwrap()
});

/// Normalised for comparing names: letters and digits only, lower case.
fn squash(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Leak names from the HIBP list that appear in `text`: by domain (as a whole word),
/// by title or by name (as a whole word, at least five characters, so that short
/// titles cannot match ordinary words). The domains of the senders themselves are
/// ignored. Returns HIBP names, in the order of the list.
pub fn find_known_leaks(text: &str, list: &BreachList, ignore_domains: &[&str]) -> Vec<String> {
    let lower = text.to_lowercase();
    let domains: BTreeSet<String> = DOMAIN_TOKEN
        .captures_iter(&lower)
        .filter_map(|c| normalize_domain(&c[1]))
        .map(|d| crate::catalog::base_domain(&d))
        .filter(|d| !ignore_domains.contains(&d.as_str()))
        .collect();
    let words: BTreeSet<String> = lower
        .split(|c: char| !(c.is_alphanumeric() || c == '.' || c == '-' || c == '_'))
        .map(|w| w.trim_matches(['.', '-', '_']).to_string())
        .filter(|w| w.len() >= 5)
        .collect();
    let mut out = Vec::new();
    for b in &list.breaches {
        let by_domain = !b.domain.is_empty() && domains.contains(&crate::catalog::base_domain(&b.domain));
        let name = b.name.to_lowercase();
        let by_name = name.len() >= 5 && words.contains(&name);
        let title = b.title.to_lowercase();
        let by_title = title.chars().count() >= 5 && contains_phrase(&lower, &title);
        if by_domain || by_name || by_title {
            out.push(b.name.clone());
        }
    }
    out
}

/// `phrase` occurs in `text` with no letter or digit right before or after it.
fn contains_phrase(text: &str, phrase: &str) -> bool {
    let mut from = 0;
    while let Some(i) = text[from..].find(phrase) {
        let start = from + i;
        let end = start + phrase.len();
        let before = text[..start].chars().next_back().is_none_or(|c| !c.is_alphanumeric());
        let after = text[end..].chars().next().is_none_or(|c| !c.is_alphanumeric());
        if before && after {
            return true;
        }
        from = start + phrase.len().max(1);
        while !text.is_char_boundary(from) {
            from += 1;
        }
    }
    false
}

/// Find the HIBP leak for an entry: its domain, then its name.
pub fn match_entry(e: &ServiceEntry, list: &BreachList) -> Option<String> {
    if let Some(d) = &e.domain {
        let hits = list.match_domains(std::slice::from_ref(d));
        if hits.len() == 1 {
            return Some(hits[0].0.clone());
        }
        // Several leaks of one service: prefer the one in the same year.
        if hits.len() > 1 {
            let year = e.date.as_deref().and_then(|d| {
                static YEAR: Lazy<Regex> = Lazy::new(|| Regex::new(r"(19|20)\d\d").unwrap());
                YEAR.find(d).map(|m| m.as_str().to_string())
            });
            if let Some(y) = year
                && let Some((n, _)) = hits
                    .iter()
                    .find(|(n, _)| list.get(n).is_some_and(|b| b.breach_date.starts_with(&y)))
            {
                return Some(n.clone());
            }
            return Some(hits[0].0.clone());
        }
    }
    // A named domain without a leak in the list: no guessing by name.
    if e.domain.is_some() {
        return None;
    }
    // `Unknown (Exploit.in Compilation)` → `Exploit.in Compilation`.
    let inner = e
        .name
        .split_once('(')
        .and_then(|(_, r)| r.rsplit_once(')'))
        .map(|(i, _)| i)
        .unwrap_or(&e.name);
    // Whole leading words only: `Exploit.in Compilation` matches `Exploit.In`, but
    // `Applebees` never matches `Apple`.
    let mut prefixes = Vec::new();
    let mut acc = String::new();
    for w in inner.split_whitespace() {
        acc.push_str(&squash(w));
        prefixes.push(acc.clone());
    }
    prefixes.retain(|p| p.len() >= 5);
    if prefixes.is_empty() {
        return None;
    }
    list.breaches
        .iter()
        .filter(|b| {
            let t = squash(&b.title);
            let n = squash(&b.name);
            prefixes.iter().any(|p| *p == t || *p == n)
        })
        .max_by_key(|b| squash(&b.title).len())
        .map(|b| b.name.clone())
}

/// Read a result mail of `service`. `recipients` are the addresses the mail went to;
/// the first one that belongs to `own_emails` is the address the result is about.
/// `None` if the mail is about none of `own_emails` or is no result at all.
pub fn read_result_mail(
    service: MailService,
    mail: &IncomingMail,
    recipients: &[String],
    own_emails: &[String],
    list: Option<&BreachList>,
) -> Option<ServiceReport> {
    let own: Vec<String> = own_emails.iter().map(|e| e.trim().to_lowercase()).collect();
    let email = recipients.iter().map(|r| r.to_lowercase()).find(|r| own.contains(r))?;
    let text = &mail.text;
    let (mut found, mut entries, layout_known) = match service {
        MailService::Hpi => match parse_hpi(text) {
            Some((f, e)) => (f, e, true),
            None => (false, Vec::new(), false),
        },
        _ => (false, Vec::new(), false),
    };
    if let Some(list) = list {
        for e in &mut entries {
            e.breach = match_entry(e, list);
        }
        if !layout_known {
            let names = find_known_leaks(text, list, service.sender_domains());
            entries = names
                .into_iter()
                .take(MAX_ENTRIES)
                .map(|n| {
                    let b = list.get(&n);
                    ServiceEntry {
                        name: b.map(|b| b.title.clone()).unwrap_or_else(|| n.clone()),
                        domain: b.map(|b| b.domain.clone()).filter(|d| !d.is_empty()),
                        date: b.and_then(|b| b.breach_day()).map(|d| d.to_string()),
                        verified: b.map(|b| b.is_verified),
                        data: Vec::new(),
                        breach: Some(n),
                    }
                })
                .collect();
        }
    }
    if !layout_known {
        let negative = NEGATIVE.is_match(text) || NEGATIVE.is_match(&mail.subject);
        found = !entries.is_empty() || (!negative && POSITIVE.is_match(&format!("{} {}", mail.subject, text)));
        // Nothing recognisable either way: not a result (a confirmation mail, a newsletter).
        if entries.is_empty() && !negative && !found {
            return None;
        }
    }
    let sender_verified = sender_verified(service, mail);
    Some(ServiceReport {
        service,
        email,
        received_at: mail.date.unwrap_or_else(Utc::now),
        found,
        entries,
        sender_verified,
        layout_known,
    })
}

/// The receiving provider confirmed a sender in one of the service's domains.
pub fn sender_verified(service: MailService, mail: &IncomingMail) -> bool {
    let Some(from) = crate::mail::address_of(&mail.from) else {
        return false;
    };
    if MailService::of_sender(&from) != Some(service) {
        return false;
    }
    let ours = |d: &str| {
        let base = crate::catalog::base_domain(d);
        service.sender_domains().contains(&base.as_str())
    };
    mail.auth.dmarc == Some(true) || mail.auth.passed.iter().any(|d| ours(d))
}

/// Recipients (`To`, `Cc`) of a raw mail, lower case.
pub fn recipients_of(raw: &[u8]) -> Vec<String> {
    let Ok((headers, _)) = mailparse::parse_headers(raw) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for h in headers.iter() {
        let key = h.get_key().to_ascii_lowercase();
        if key != "to" && key != "cc" && key != "delivered-to" && key != "x-original-to" {
            continue;
        }
        if let Ok(list) = mailparse::addrparse_header(h) {
            for a in list.iter() {
                match a {
                    mailparse::MailAddr::Single(s) => out.push(s.addr.trim().to_lowercase()),
                    mailparse::MailAddr::Group(g) => out.extend(g.addrs.iter().map(|s| s.addr.trim().to_lowercase())),
                }
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

fn clean(s: &str, max: usize) -> String {
    let one = crate::mail::one_line_unbounded(s);
    match one.char_indices().nth(max) {
        Some((i, _)) => format!("{}…", &one[..i]),
        None => one,
    }
}

// ------------------------------------------------------------------ pasted results

/// A leak found in a pasted text, for the person to confirm before it is recorded.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImportCandidate {
    pub breach: String,
    pub title: String,
    pub domain: String,
    pub breach_date: Option<String>,
}

/// Leaks of the HIBP list named in a copied result page (HIBP's own search, or any
/// other list of leak names). Nothing is sent anywhere.
pub fn import_candidates(text: &str, list: &BreachList) -> Result<Vec<ImportCandidate>> {
    if text.chars().count() > MAX_IMPORT_CHARS {
        return Err(Error::Invalid(Msg::code(
            "importTooLong",
            "the pasted text is too long – copy only the list of leaks",
        )));
    }
    Ok(find_known_leaks(text, list, &["haveibeenpwned.com"])
        .into_iter()
        .filter_map(|n| list.get(&n))
        .map(|b| ImportCandidate {
            breach: b.name.clone(),
            title: b.title.clone(),
            domain: b.domain.clone(),
            breach_date: b.breach_day().map(|d| d.to_string()),
        })
        .collect())
}

// ------------------------------------------------------------------ Pwned Passwords

fn client() -> Result<reqwest::blocking::Client> {
    reqwest::blocking::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(std::time::Duration::from_secs(30))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|e| Error::Net(e.to_string()))
}

/// SHA-1 of the password as 40 upper-case hex characters. Split into the five
/// characters that are sent and the 35 that stay on the device.
pub fn password_hash_parts(password: &str) -> (String, String) {
    let hex = hex::encode_upper(Sha1::digest(password.as_bytes()));
    (hex[..5].to_string(), hex[5..].to_string())
}

/// How often the suffix occurs in a range answer (`SUFFIX:COUNT` lines; padding
/// entries have the count 0).
pub fn count_in_range(body: &str, suffix: &str) -> u64 {
    body.lines()
        .filter_map(|l| l.trim().split_once(':'))
        .find(|(s, _)| s.eq_ignore_ascii_case(suffix))
        .and_then(|(_, n)| n.trim().parse().ok())
        .unwrap_or(0)
}

/// How often a password appears in known leaks (0: not found). Only the first five
/// characters of its SHA-1 hash are sent; the answer is padded so that its size
/// gives nothing away.
pub fn pwned_password_count(password: &str) -> Result<u64> {
    pwned_password_count_at(PWNED_PASSWORDS_API, password)
}

#[doc(hidden)]
pub fn pwned_password_count_at(base: &str, password: &str) -> Result<u64> {
    if password.is_empty() {
        return Err(Error::Invalid(Msg::code("passwordEmpty", "enter a password to check")));
    }
    let (prefix, suffix) = password_hash_parts(password);
    let r = client()?
        .get(format!("{base}/range/{prefix}"))
        .header("Add-Padding", "true")
        .send()
        .map_err(|e| Error::Net(e.to_string()))?;
    if !r.status().is_success() {
        return Err(Error::Net(format!("Pwned Passwords: HTTP {}", r.status())));
    }
    let body = read_capped(r, MAX_RANGE_BYTES)?;
    Ok(count_in_range(&String::from_utf8_lossy(&body), &suffix))
}

// ------------------------------------------------------------------ XposedOrNot

/// Leak names XposedOrNot reports for one address.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct XonResult {
    pub email: String,
    pub breaches: Vec<String>,
}

/// Read an answer of `check-email`. `{"Error":"Not found"}` (HTTP 404) means none.
pub fn parse_xon(body: &[u8]) -> Result<Vec<String>> {
    #[derive(Deserialize)]
    struct Found {
        breaches: Vec<Vec<String>>,
    }
    let f: Found = serde_json::from_slice(body).map_err(|e| Error::Net(format!("XposedOrNot: {e}")))?;
    static NAME: Lazy<Regex> = Lazy::new(|| Regex::new(r"^[A-Za-z0-9][A-Za-z0-9._-]{0,99}$").unwrap());
    let mut out: Vec<String> = f
        .breaches
        .into_iter()
        .flatten()
        .filter(|n| NAME.is_match(n))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    out.truncate(2000);
    Ok(out)
}

/// Look up `emails` at XposedOrNot. Sends each address in plain text.
pub fn check_xon(emails: &[String]) -> Result<Vec<XonResult>> {
    check_xon_at(XON_API, emails, std::time::Duration::from_secs(2))
}

#[doc(hidden)]
pub fn check_xon_at(base: &str, emails: &[String], pause: std::time::Duration) -> Result<Vec<XonResult>> {
    let client = client()?;
    let mut out = Vec::new();
    for (i, email) in emails.iter().enumerate() {
        if i > 0 {
            std::thread::sleep(pause);
        }
        let mut url = reqwest::Url::parse(&format!("{base}/v1/check-email/"))
            .map_err(|e| Error::Invalid(e.to_string().into()))?;
        url.path_segments_mut()
            .map_err(|_| Error::Invalid("bad XposedOrNot base".into()))?
            .pop_if_empty()
            .push(email.trim());
        let r = client.get(url).send().map_err(|e| Error::Net(e.to_string()))?;
        let breaches = match r.status().as_u16() {
            200 => parse_xon(&read_capped(r, MAX_XON_BYTES)?)?,
            404 => Vec::new(),
            429 => {
                return Err(Error::Policy(Msg::code(
                    "xonRateLimit",
                    "XposedOrNot allows only a limited number of searches per day – try again tomorrow",
                )));
            }
            s => return Err(Error::Net(format!("XposedOrNot: HTTP {s}"))),
        };
        out.push(XonResult {
            email: email.trim().to_string(),
            breaches,
        });
    }
    Ok(out)
}

/// The HIBP name for a leak name from XposedOrNot (most are the same; the rest are
/// matched by title).
pub fn xon_to_hibp(name: &str, list: &BreachList) -> Option<String> {
    if list.get(name).is_some() {
        return Some(name.to_string());
    }
    let want = squash(name);
    if want.len() < 4 {
        return None;
    }
    list.breaches
        .iter()
        .find(|b| squash(&b.name) == want || squash(&b.title) == want)
        .map(|b| b.name.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::leaks::parse_list;

    fn list() -> BreachList {
        let json = br#"[
          {"Name":"Dropbox","Title":"Dropbox","Domain":"dropbox.com","BreachDate":"2012-07-01","AddedDate":"2016-08-31T00:19:19Z","PwnCount":68648009,"DataClasses":["Email addresses","Passwords"],"IsVerified":true},
          {"Name":"Adobe","Title":"Adobe","Domain":"adobe.com","BreachDate":"2013-10-04","AddedDate":"2013-12-04T00:00:00Z","PwnCount":152445165,"DataClasses":["Email addresses","Passwords"],"IsVerified":true},
          {"Name":"Badoo","Title":"Badoo","Domain":"badoo.com","BreachDate":"2013-06-01","AddedDate":"2016-07-06T08:16:03Z","PwnCount":112005531,"DataClasses":["Email addresses"],"IsVerified":false},
          {"Name":"ExploitIn","Title":"Exploit.In","Domain":"","BreachDate":"2016-10-13","AddedDate":"2017-05-06T07:03:18Z","PwnCount":593427119,"DataClasses":["Email addresses","Passwords"],"IsVerified":false,"IsSpamList":false},
          {"Name":"Dailymotion","Title":"Dailymotion","Domain":"dailymotion.com","BreachDate":"2016-10-20","AddedDate":"2017-08-07T00:00:00Z","PwnCount":85176234,"DataClasses":["Email addresses"],"IsVerified":true},
          {"Name":"Apple","Title":"Apple","Domain":"apple.com","BreachDate":"2020-01-01","AddedDate":"2020-01-01T00:00:00Z","PwnCount":1,"DataClasses":["Email addresses"],"IsVerified":true}
        ]"#;
        parse_list(json, Utc::now()).unwrap()
    }

    // Synthetic, laid out like a real HPI result mail (no real person's data).
    const HPI_FOUND: &str = "Ergebnis Ihrer Anfrage bei HPI Identity Leak Checker\n\
--------------------------------------------------------------\n\nACHTUNG\n\n\
Ihre E-Mail Adresse taucht in mindestens einer gestohlenen und\nunrechtmaessig veroeffentlichten Identitaetsdatenbank (so\n\
genannter Identity Leak) auf. Folgende sensible Informationen\nstehen im Zusammenhang mit Ihrer E-Mail-Adresse:\nerika@example.org\n\n\
        --------------------------------------------------------------\n\
        Betroffener Dienst: Unknown (Exploit.in Compilation)\n\
        Datum: Aug. 2016\n\
        Verifiziert: Nein\n\
        Betroffene Nutzer: 686.582.779\n\n\
        Passwort: Betroffen\n\
        Vor- und Zuname: -\n\
        Geburtsdatum: -\n\
        --------------------------------------------------------------\n\
        Betroffener Dienst: badoo.com\n\
        Datum: Mär. 2016\n\
        Verifiziert: Nein\n\
        Betroffene Nutzer: 122.495.418\n\n\
        Passwort: Betroffen\n\
        Vor- und Zuname: Betroffen\n\
        Kreditkarte: -\n\
        Geburtsdatum: Betroffen\n\
        --------------------------------------------------------------\n\
        Betroffener Dienst: dropbox.com\n\
        Datum: Sep. 2012\n\
        Verifiziert: Ja\n\n\
        Passwort: Betroffen\n\
        --------------------------------------------------------------\n\
        Betroffener Dienst: Unknown (Some private combolist)\n\
        Datum: Jan. 2019\n\
        Verifiziert: Nein\n\
        --------------------------------------------------------------\n\n\
LEGENDE\n\nBetroffen: Diese Daten wurden in der zum angegebenen Zeitpunkt\n\
WIR EMPFEHLEN FOLGENDE REAKTIONEN\n\n* Passwort: Aendern Sie Ihr Passwort\nWebseite: https://sec.hpi.de/leak-checker\n";

    const HPI_NONE: &str = "Ergebnis Ihrer Anfrage bei HPI Identity Leak Checker\n\nGLUECKWUNSCH\n\n\
Ihre E-Mail-Adresse erika@example.org\ntaucht nicht in unserer Datenbank auf. Das garantiert jedoch\nnicht, dass keine Ihrer persoenlichen Informationen gestohlen\nwurden.\n";

    fn mail(from: &str, subject: &str, text: &str, dmarc: Option<bool>) -> IncomingMail {
        IncomingMail {
            uid: 1,
            message_id: None,
            in_reply_to: Vec::new(),
            from: from.into(),
            subject: subject.into(),
            date: None,
            text: text.into(),
            raw: Vec::new(),
            auth: crate::mail::SenderAuth {
                dmarc,
                ..Default::default()
            },
        }
    }

    #[test]
    fn hpi_result_mails_are_read_entry_by_entry() {
        let (found, e) = parse_hpi(HPI_FOUND).unwrap();
        assert!(found);
        assert_eq!(e.len(), 4);
        assert_eq!(e[0].name, "Unknown (Exploit.in Compilation)");
        assert_eq!(e[0].domain, None);
        assert_eq!(e[0].verified, Some(false));
        assert_eq!(e[0].data, vec!["Email addresses", "Passwords"]);
        assert_eq!(e[1].domain.as_deref(), Some("badoo.com"));
        assert_eq!(e[1].date.as_deref(), Some("Mär. 2016"));
        assert_eq!(
            e[1].data,
            vec!["Dates of birth", "Email addresses", "Names", "Passwords"]
        );
        assert_eq!(e[2].verified, Some(true));
        // The legend and the advice ("Passwort: Aendern Sie …") are no entries or data.
        assert!(e[3].data == vec!["Email addresses"]);
        let (found, e) = parse_hpi(HPI_NONE).unwrap();
        assert!(!found);
        assert!(e.is_empty());
        assert!(parse_hpi("Hallo, eine ganz andere Mail.").is_none());
    }

    #[test]
    fn entries_are_matched_to_the_hibp_list() {
        let l = list();
        let (_, e) = parse_hpi(HPI_FOUND).unwrap();
        let m: Vec<_> = e.iter().map(|x| match_entry(x, &l)).collect();
        assert_eq!(
            m,
            vec![
                Some("ExploitIn".into()),
                Some("Badoo".into()),
                Some("Dropbox".into()),
                None
            ]
        );
    }

    #[test]
    fn result_mails_need_an_own_address_and_a_verified_sender_to_count_fully() {
        let l = list();
        let own = vec!["Erika@example.org".to_string()];
        let to = vec!["erika@example.org".to_string()];
        let m = mail(
            "HPI Identity Leak Checker <sec-checker-admin@hpi.de>",
            "Ergebnis",
            HPI_FOUND,
            Some(true),
        );
        let r = read_result_mail(MailService::Hpi, &m, &to, &own, Some(&l)).unwrap();
        assert!(r.found && r.sender_verified && r.layout_known);
        assert_eq!(r.email, "erika@example.org");
        assert_eq!(r.entries.iter().filter(|e| e.breach.is_some()).count(), 3);
        // Not about one of the person's addresses: ignored.
        assert!(read_result_mail(MailService::Hpi, &m, &["x@example.net".into()], &own, Some(&l)).is_none());
        // No sender check from the provider: read, but not verified.
        let m = mail("sec-checker-admin@hpi.de", "Ergebnis", HPI_FOUND, None);
        assert!(
            !read_result_mail(MailService::Hpi, &m, &to, &own, Some(&l))
                .unwrap()
                .sender_verified
        );
        // A look-alike sender is never verified.
        let m = mail(
            "sec-checker-admin@hpi.de.evil.example",
            "Ergebnis",
            HPI_FOUND,
            Some(true),
        );
        assert!(!sender_verified(MailService::Hpi, &m));
    }

    #[test]
    fn other_result_mails_are_read_by_known_leak_names() {
        let l = list();
        let own = vec!["erika@example.org".to_string()];
        let to = own.clone();
        let text = "Hallo,\nwir haben deine E-Mail-Adresse in folgenden Datenlecks gefunden:\n\
                    - Dropbox (2012)\n- dailymotion.com\nPasswort: a…z\nViele Grüße, leakchecker@uni-bonn.de\n";
        let m = mail(
            "Leak Checker <noreply@uni-bonn.de>",
            "Ergebnis deiner Anfrage",
            text,
            Some(true),
        );
        let r = read_result_mail(MailService::UniBonn, &m, &to, &own, Some(&l)).unwrap();
        assert!(r.found && !r.layout_known);
        let names: Vec<_> = r.entries.iter().filter_map(|e| e.breach.clone()).collect();
        assert_eq!(names, vec!["Dailymotion", "Dropbox"]);
        // Nothing of the text itself is kept: no partial password anywhere.
        assert!(!serde_json::to_string(&r).unwrap().contains("a…z"));
        let none = mail(
            "noreply@uni-bonn.de",
            "Ergebnis",
            "Deine Adresse wurde nicht gefunden.",
            Some(true),
        );
        let r = read_result_mail(MailService::UniBonn, &none, &to, &own, Some(&l)).unwrap();
        assert!(!r.found && r.entries.is_empty());
        let other = mail("news@uni-bonn.de", "Newsletter", "Semesterbeginn.", Some(true));
        assert!(read_result_mail(MailService::UniBonn, &other, &to, &own, Some(&l)).is_none());
    }

    #[test]
    fn senders_map_to_services() {
        assert_eq!(
            MailService::of_sender("sec-checker-admin@hpi.de"),
            Some(MailService::Hpi)
        );
        assert_eq!(MailService::of_sender("x@mail.uni-bonn.de"), Some(MailService::UniBonn));
        assert_eq!(
            MailService::of_sender("support@identeco.de"),
            Some(MailService::UniBonn)
        );
        assert_eq!(
            MailService::of_sender("noreply@haveibeenpwned.com"),
            Some(MailService::HibpNotify)
        );
        assert_eq!(MailService::of_sender("a@hpi.de.example"), None);
        for s in MailService::ALL {
            assert_eq!(MailService::parse(s.as_str()).unwrap(), s);
            assert!(s.form_url().starts_with("https://"));
        }
    }

    #[test]
    fn pasted_results_find_only_whole_names() {
        let l = list();
        let text = "Oh no — pwned!\nPwned in 2 data breaches\nDropbox: In mid-2012, Dropbox suffered…\n\
                    Adobe: In October 2013 …\nDropboxer and applesauce are no leaks; haveibeenpwned.com neither.";
        let c = import_candidates(text, &l).unwrap();
        let names: Vec<_> = c.iter().map(|c| c.breach.as_str()).collect();
        assert_eq!(names, vec!["Adobe", "Dropbox"]);
        assert!(import_candidates(&"x".repeat(MAX_IMPORT_CHARS + 1), &l).is_err());
        assert!(contains_phrase("a exploit.in b", "exploit.in"));
        assert!(!contains_phrase("myadobe", "adobe"));
    }

    #[test]
    fn only_five_hash_characters_leave_the_device() {
        // FIPS 180 test vector: SHA-1("abc") = A9993E36 4706816A BA3E2571 7850C26C 9CD0D89D.
        let (p, s) = password_hash_parts("abc");
        assert_eq!(p, "A9993");
        assert_eq!(
            format!("{p}{s}"),
            ["A9993E36", "4706816A", "BA3E2571", "7850C26C", "9CD0D89D"].concat()
        );
        let body = format!("0018A45C4D1DEF81644B54AB7F969B88D65:1\r\n{s}:17\r\nABCDEF:0\r\n");
        assert_eq!(count_in_range(&body, &s), 17);
        assert_eq!(count_in_range(&body, "FFFF"), 0);
        assert!(pwned_password_count_at("http://127.0.0.1:9", "").is_err());
    }

    #[test]
    fn xon_answers_are_read_and_mapped() {
        let body =
            br#"{"breaches":[["Dropbox","Adobe","<script>","Exploit.In"]],"email":"x@example.org","status":"success"}"#;
        let names = parse_xon(body).unwrap();
        assert_eq!(names, vec!["Adobe", "Dropbox", "Exploit.In"]);
        let l = list();
        assert_eq!(xon_to_hibp("Dropbox", &l).as_deref(), Some("Dropbox"));
        assert_eq!(xon_to_hibp("Exploit.In", &l).as_deref(), Some("ExploitIn"));
        assert_eq!(xon_to_hibp("Nope", &l), None);
        assert!(parse_xon(b"{\"Error\":\"Not found\"}").is_err());
    }

    #[test]
    fn recipients_come_from_the_headers() {
        let raw = b"From: a@hpi.de\r\nTo: \"Erika\" <Erika@Example.org>\r\nCc: b@example.net\r\nSubject: x\r\n\r\nbody";
        assert_eq!(recipients_of(raw), vec!["b@example.net", "erika@example.org"]);
    }
}
