//! Data leaks (breaches): where leaks were found, what leaked, who leaked it, and
//! what to do next.
//!
//! Source of the leak list is Have I Been Pwned (HIBP, <https://haveibeenpwned.com>),
//! licensed CC BY 4.0: wherever its data is shown, [`ATTRIBUTION`] is shown too.
//!
//! Three ways to find the leaks that concern a person, from most private to least:
//!
//! 1. **Domains the person names** (services they have an account with) are matched
//!    against the leak list on the device. Nothing leaves the device.
//! 2. **Mailbox scan:** the sender domains in the person's own INBOX (headers only,
//!    read-only, over the IMAP account already set up) are matched the same way. Only
//!    the matches are kept.
//! 3. **HIBP account search:** the person's email addresses are sent to HIBP with the
//!    person's *own* paid API key, after explicit consent. Only this finds out whether
//!    the address itself was in a leak; 1 and 2 only show that the person had an
//!    account with a company that had a leak.
//!
//! The public leak list itself is downloaded without any personal data.

use std::collections::{BTreeSet, HashSet};

use chrono::{DateTime, NaiveDate, Utc};
use once_cell::sync::Lazy;
use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::catalog::base_domain;
use crate::error::{Error, Msg, Result};
use crate::search::{USER_AGENT, read_capped};

/// HIBP API base (v3).
pub const HIBP_API: &str = "https://haveibeenpwned.com/api/v3";
/// Shown wherever leak data from HIBP is shown (CC BY 4.0 attribution).
pub const ATTRIBUTION: &str = "Leak data: Have I Been Pwned (https://haveibeenpwned.com), licensed CC BY 4.0";
/// Licence of the leak data.
pub const LICENSE_URL: &str = "https://creativecommons.org/licenses/by/4.0/";
/// Name of the HIBP API key in the operating system's keychain.
pub const HIBP_KEY_NAME: &str = "hibp-api-key";
/// Largest leak list accepted (the real one is about 1 MB).
const MAX_LIST_BYTES: u64 = 20 * 1024 * 1024;
/// Largest answer accepted for one account.
const MAX_ACCOUNT_BYTES: u64 = 2 * 1024 * 1024;
/// Longest description kept (plain text).
const MAX_DESCRIPTION_CHARS: usize = 2000;
/// Longest title kept.
const MAX_TITLE_CHARS: usize = 120;

static NAME_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^[A-Za-z0-9][A-Za-z0-9._-]{0,99}$").unwrap());
static DOMAIN_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"^(?i)[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?(\.[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?)+$").unwrap()
});
static API_KEY_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^[A-Za-z0-9]{16,64}$").unwrap());

/// One leak as published by HIBP (only the fields 404ME uses).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "PascalCase")]
pub struct Breach {
    /// Stable identifier, e.g. `Adobe`.
    pub name: String,
    /// Display name.
    pub title: String,
    /// Domain of the service that leaked; empty for leaks without one (spam lists, combos).
    #[serde(default, deserialize_with = "null_as_empty")]
    pub domain: String,
    /// When the leak happened (ISO date; may be approximate).
    pub breach_date: String,
    /// When HIBP added it.
    pub added_date: String,
    #[serde(default)]
    pub pwn_count: u64,
    /// Plain text (HIBP sends HTML; [`clean`] converts it).
    #[serde(default, deserialize_with = "null_as_empty")]
    pub description: String,
    /// What leaked, as HIBP names it, e.g. `Email addresses`, `Passwords`.
    #[serde(default)]
    pub data_classes: Vec<String>,
    #[serde(default)]
    pub is_verified: bool,
    #[serde(default)]
    pub is_fabricated: bool,
    #[serde(default)]
    pub is_sensitive: bool,
    #[serde(default)]
    pub is_retired: bool,
    #[serde(default)]
    pub is_spam_list: bool,
    #[serde(default)]
    pub is_malware: bool,
    #[serde(default)]
    pub is_stealer_log: bool,
}

fn null_as_empty<'de, D: serde::Deserializer<'de>>(d: D) -> std::result::Result<String, D::Error> {
    Ok(Option::<String>::deserialize(d)?.unwrap_or_default())
}

impl Breach {
    /// A company the person can write to: the leak names a service (not a spam list,
    /// a malware or stealer-log collection or a fabricated set).
    pub fn has_controller(&self) -> bool {
        !self.domain.is_empty() && !self.is_spam_list && !self.is_malware && !self.is_stealer_log && !self.is_fabricated
    }
    /// HIBP's page for this leak.
    pub fn url(&self) -> String {
        format!("https://haveibeenpwned.com/Breach/{}", self.name)
    }
    pub fn breach_day(&self) -> Option<NaiveDate> {
        NaiveDate::parse_from_str(self.breach_date.get(..10).unwrap_or(""), "%Y-%m-%d").ok()
    }
    /// Data classes as stable keys (`email-addresses`), used for advice and translations.
    pub fn class_keys(&self) -> Vec<String> {
        self.data_classes.iter().map(|c| class_key(c)).collect()
    }
}

/// `Email addresses` → `email-addresses`.
pub fn class_key(class: &str) -> String {
    let mut out = String::new();
    for c in class.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_string()
}

/// A data class in `lang`: translated if known, else HIBP's English name.
pub fn class_label(class: &str, lang: &str) -> String {
    let key = format!("dataclass.{}", class_key(class));
    let s = crate::i18n::t(lang, &key);
    if s == key { class.to_string() } else { s }
}

/// The downloaded leak list with the time it was fetched.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BreachList {
    pub fetched_at: DateTime<Utc>,
    pub breaches: Vec<Breach>,
}

impl BreachList {
    pub fn get(&self, name: &str) -> Option<&Breach> {
        self.breaches.iter().find(|b| b.name == name)
    }

    /// Leaks of services whose domain (or a subdomain of it) is in `domains`.
    /// Returns (leak name, the domain it matched).
    pub fn match_domains(&self, domains: &[String]) -> Vec<(String, String)> {
        let wanted: HashSet<String> = domains
            .iter()
            .filter_map(|d| normalize_domain(d))
            .map(|d| base_domain(&d))
            .collect();
        let mut out = Vec::new();
        for b in self.breaches.iter().filter(|b| b.has_controller()) {
            let Some(d) = normalize_domain(&b.domain) else { continue };
            let base = base_domain(&d);
            if wanted.contains(&base) {
                out.push((b.name.clone(), base));
            }
        }
        out
    }

    /// Search by name, title or domain (case-insensitive), newest first, at most `limit`.
    pub fn search(&self, query: &str, limit: usize) -> Vec<&Breach> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return Vec::new();
        }
        let mut hits: Vec<&Breach> = self
            .breaches
            .iter()
            .filter(|b| {
                b.name.to_lowercase().contains(&q)
                    || b.title.to_lowercase().contains(&q)
                    || b.domain.to_lowercase().contains(&q)
            })
            .collect();
        hits.sort_by(|a, b| b.breach_date.cmp(&a.breach_date));
        hits.truncate(limit);
        hits
    }
}

/// `https://www.Example.com/login` or `user@example.com` → `example.com`; `None` if it is no domain.
pub fn normalize_domain(s: &str) -> Option<String> {
    let s = s.trim().to_lowercase();
    let s = s.rsplit('@').next().unwrap_or("");
    let s = s
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .split(['/', '?', '#', ':'])
        .next()
        .unwrap_or("")
        .trim_start_matches("www.")
        .trim_end_matches('.');
    DOMAIN_RE.is_match(s).then(|| s.to_string())
}

/// Untrusted text from the list as a plain, bounded string (no HTML, no control characters).
fn clean(s: &str, max: usize) -> String {
    let text = crate::mail::strip_html(s).replace("&#39;", "'").replace("&apos;", "'");
    let one = crate::mail::one_line_unbounded(&text);
    match one.char_indices().nth(max) {
        Some((i, _)) => format!("{}…", &one[..i]),
        None => one,
    }
}

/// Check and clean a list as HIBP sent it. Entries with an unusable name are dropped;
/// a list without a single usable entry is refused.
pub fn parse_list(json: &[u8], fetched_at: DateTime<Utc>) -> Result<BreachList> {
    let raw: Vec<Breach> = serde_json::from_slice(json).map_err(|e| Error::Net(format!("leak list: {e}")))?;
    let mut seen = HashSet::new();
    let mut breaches = Vec::new();
    for mut b in raw {
        if !NAME_RE.is_match(&b.name) || !seen.insert(b.name.clone()) {
            continue;
        }
        b.title = clean(&b.title, MAX_TITLE_CHARS);
        if b.title.is_empty() {
            b.title = b.name.clone();
        }
        b.description = clean(&b.description, MAX_DESCRIPTION_CHARS);
        b.domain = normalize_domain(&b.domain).unwrap_or_default();
        b.breach_date = b.breach_date.chars().take(10).collect();
        b.added_date = b.added_date.chars().take(20).collect();
        b.data_classes = b
            .data_classes
            .iter()
            .map(|c| clean(c, 60))
            .filter(|c| !c.is_empty())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        breaches.push(b);
    }
    if breaches.is_empty() {
        return Err(Error::Net("leak list: no usable entries".into()));
    }
    breaches.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(BreachList { fetched_at, breaches })
}

fn client() -> Result<reqwest::blocking::Client> {
    reqwest::blocking::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(std::time::Duration::from_secs(30))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|e| Error::Net(e.to_string()))
}

/// Download the public leak list (no personal data is sent).
pub fn fetch_list() -> Result<BreachList> {
    fetch_list_from(HIBP_API)
}

#[doc(hidden)]
pub fn fetch_list_from(base: &str) -> Result<BreachList> {
    let r = client()?
        .get(format!("{base}/breaches"))
        .send()
        .map_err(|e| Error::Net(e.to_string()))?;
    if !r.status().is_success() {
        return Err(Error::Net(format!("leak list: HTTP {}", r.status())));
    }
    parse_list(&read_capped(r, MAX_LIST_BYTES)?, Utc::now())
}

/// Accepts what HIBP issues as API keys (letters and digits).
pub fn valid_api_key(key: &str) -> bool {
    API_KEY_RE.is_match(key.trim())
}

/// Result of looking up one address at HIBP.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountResult {
    pub email: String,
    /// Names of the leaks the address appears in.
    pub breaches: Vec<String>,
}

/// Look up `emails` at HIBP with the person's own key. Sends each address to HIBP.
/// Waits between addresses as HIBP's rate limit asks (`Retry-After`).
pub fn check_accounts(api_key: &str, emails: &[String]) -> Result<Vec<AccountResult>> {
    check_accounts_at(HIBP_API, api_key, emails, std::time::Duration::from_secs(7))
}

#[doc(hidden)]
pub fn check_accounts_at(
    base: &str,
    api_key: &str,
    emails: &[String],
    pause: std::time::Duration,
) -> Result<Vec<AccountResult>> {
    if !valid_api_key(api_key) {
        return Err(Error::Invalid(Msg::code(
            "hibpKeyInvalid",
            "the HIBP API key is not valid",
        )));
    }
    let client = client()?;
    let mut out = Vec::new();
    for (i, email) in emails.iter().enumerate() {
        if i > 0 {
            std::thread::sleep(pause);
        }
        let mut url = reqwest::Url::parse(&format!("{base}/breachedaccount/"))
            .map_err(|e| Error::Invalid(e.to_string().into()))?;
        url.path_segments_mut()
            .map_err(|_| Error::Invalid("bad HIBP base".into()))?
            .pop_if_empty()
            .push(email.trim());
        url.query_pairs_mut().append_pair("truncateResponse", "true");
        let mut attempts = 0;
        let names = loop {
            attempts += 1;
            let r = client
                .get(url.clone())
                .header("hibp-api-key", api_key.trim())
                .send()
                .map_err(|e| Error::Net(e.to_string()))?;
            match r.status().as_u16() {
                200 => {
                    #[derive(Deserialize)]
                    struct Name {
                        #[serde(rename = "Name")]
                        name: String,
                    }
                    let v: Vec<Name> = serde_json::from_slice(&read_capped(r, MAX_ACCOUNT_BYTES)?)
                        .map_err(|e| Error::Net(format!("HIBP: {e}")))?;
                    break v.into_iter().map(|n| n.name).filter(|n| NAME_RE.is_match(n)).collect();
                }
                404 => break Vec::new(),
                401 => {
                    return Err(Error::Invalid(Msg::code(
                        "hibpKeyInvalid",
                        "HIBP did not accept the API key",
                    )));
                }
                429 if attempts < 4 => {
                    let wait = r
                        .headers()
                        .get("retry-after")
                        .and_then(|v| v.to_str().ok())
                        .and_then(|v| v.parse::<u64>().ok())
                        .unwrap_or(7)
                        .clamp(1, 120);
                    // Bounded by the pause, so tests with a short pause stay fast.
                    std::thread::sleep(std::time::Duration::from_secs(wait).min(pause * 20));
                }
                429 => {
                    return Err(Error::Net("HIBP rate limit: try again later".into()));
                }
                s => return Err(Error::Net(format!("HIBP: HTTP {s}"))),
            }
        };
        out.push(AccountResult {
            email: email.trim().to_string(),
            breaches: names,
        });
    }
    Ok(out)
}

/// How a leak was linked to the person.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LeakSource {
    /// HIBP found one of the person's addresses in the leak (confirmed).
    HibpAccount,
    /// The person named the service.
    Domain,
    /// A sender in the person's mailbox belongs to the service.
    Mailbox,
    /// The HPI Identity Leak Checker's result mail named the leak (address found).
    Hpi,
    /// The Uni Bonn Leak Checker's result mail named the leak (address found).
    UniBonn,
    /// A free HIBP notification mail named the leak (address found).
    HibpNotify,
    /// The person copied the leak from HIBP's free search (address found).
    HibpWeb,
    /// XposedOrNot found the address in the leak (opt-in).
    Xon,
}

impl LeakSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::HibpAccount => "hibp_account",
            Self::Domain => "domain",
            Self::Mailbox => "mailbox",
            Self::Hpi => "hpi",
            Self::UniBonn => "uni_bonn",
            Self::HibpNotify => "hibp_notify",
            Self::HibpWeb => "hibp_web",
            Self::Xon => "xon",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LeakState {
    /// Found, steps open.
    Open,
    /// The person has done what they wanted to do.
    Done,
    /// Not relevant (no account there, already handled elsewhere).
    Dismissed,
}

impl LeakState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Done => "done",
            Self::Dismissed => "dismissed",
        }
    }
    pub fn parse(s: &str) -> Result<Self> {
        Ok(match s {
            "open" => Self::Open,
            "done" => Self::Done,
            "dismissed" => Self::Dismissed,
            o => return Err(Error::Invalid(format!("unknown leak state {o}").into())),
        })
    }
}

/// A leak that concerns a person (stored encrypted).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Leak {
    pub id: String,
    pub profile_id: String,
    /// HIBP name of the leak.
    pub breach: String,
    pub source: LeakSource,
    /// The address (HIBP) or domain (domain list, mailbox) that linked it.
    pub matched: String,
    pub found_at: DateTime<Utc>,
    /// The person's data were in the leak: HIBP found the address, or the company
    /// confirmed it (recorded by the person). Damage claims and complaints need it.
    #[serde(default)]
    pub confirmed: bool,
    pub state: LeakState,
    /// Keys of the steps the person has done.
    #[serde(default)]
    pub steps_done: Vec<String>,
    /// The access request to the company that leaked (primary case), once drafted.
    #[serde(default)]
    pub case_id: Option<String>,
}

/// Who to write to about a leak (entered by the person from the company's privacy notice).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Controller {
    pub name: String,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub postal: Option<String>,
    /// ISO 3166-1 alpha-2 of the company's seat (selects the letter language).
    #[serde(default)]
    pub country: Option<String>,
}

impl Controller {
    pub fn validate(&self) -> Result<()> {
        if self.name.trim().len() < 2 {
            return Err(Error::Invalid(Msg::code(
                "controllerName",
                "the company's name is required",
            )));
        }
        let email = self.email.as_deref().map(str::trim).filter(|s| !s.is_empty());
        let postal = self.postal.as_deref().map(str::trim).filter(|s| !s.is_empty());
        if email.is_none() && postal.is_none() {
            return Err(Error::Invalid(Msg::code(
                "controllerContact",
                "an email address or postal address of the company is required",
            )));
        }
        if let Some(e) = email
            && !(e.contains('@') && !e.contains(char::is_whitespace) && e.len() <= 254)
        {
            return Err(Error::Invalid(Msg::code(
                "controllerEmail",
                "the email address is not valid",
            )));
        }
        if let Some(c) = &self.country
            && !(c.len() == 2 && c.chars().all(|c| c.is_ascii_alphabetic()))
        {
            return Err(Error::Invalid(Msg::code(
                "countryCode",
                "country must be a 2-letter code",
            )));
        }
        Ok(())
    }
}

/// A recommended step after a leak.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Step {
    /// Stable key, e.g. `change-password`.
    pub key: String,
    /// `protect` (do it yourself now) or `rights` (letters to the company / authority).
    pub group: String,
    pub done: bool,
}

/// Steps that make sense for a leak with these data classes, in order of urgency.
pub fn steps_for(b: &Breach) -> Vec<&'static str> {
    let keys: HashSet<String> = b.class_keys().into_iter().collect();
    let has = |k: &[&str]| k.iter().any(|k| keys.contains(*k));
    let mut out = Vec::new();
    if has(&[
        "passwords",
        "password-hints",
        "auth-tokens",
        "security-questions-and-answers",
    ]) {
        out.push("change-password");
        out.push("reused-passwords");
        out.push("enable-2fa");
    }
    if has(&["security-questions-and-answers"]) {
        out.push("security-questions");
    }
    if has(&[
        "credit-cards",
        "partial-credit-card-data",
        "bank-account-numbers",
        "payment-histories",
        "credit-card-cvv",
    ]) {
        out.push("check-payments");
    }
    if has(&[
        "government-issued-ids",
        "passport-numbers",
        "social-security-numbers",
        "national-ids",
        "tax-numbers",
        "driver-s-licenses",
    ]) || (has(&["dates-of-birth"]) && has(&["physical-addresses", "names"]))
    {
        out.push("identity-theft");
        out.push("credit-report");
    }
    if has(&["email-addresses"]) {
        out.push("phishing-email");
    }
    if has(&["phone-numbers"]) {
        out.push("phishing-sms");
    }
    if b.has_controller() {
        out.push("request-access");
    }
    out
}

/// Steps that need letters (and therefore a company to write to), shown under "rights".
pub const RIGHTS_STEPS: [&str; 1] = ["request-access"];

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) const LIST: &str = r#"[
      {"Name":"Adobe","Title":"Adobe","Domain":"adobe.com","BreachDate":"2013-10-04","AddedDate":"2013-12-04T00:00:00Z",
       "PwnCount":152445165,"Description":"In October 2013, 153 million <a href=\"x\">Adobe accounts</a> were breached &amp; more.",
       "DataClasses":["Email addresses","Password hints","Passwords","Usernames"],"IsVerified":true,"IsFabricated":false,
       "IsSensitive":false,"IsRetired":false,"IsSpamList":false,"IsMalware":false,"IsStealerLog":false},
      {"Name":"Collection1","Title":"Collection #1","Domain":"","BreachDate":"2019-01-07","AddedDate":"2019-01-16T21:46:07Z",
       "PwnCount":772904991,"Description":"A combo list","DataClasses":["Email addresses","Passwords"],"IsVerified":false,
       "IsSpamList":true},
      {"Name":"Shop","Title":"<b>Shop</b>\u0007 GmbH","Domain":"shop.co.uk","BreachDate":"2024-02-01","AddedDate":"2024-03-01T00:00:00Z",
       "PwnCount":1000,"Description":null,"DataClasses":["Names","Physical addresses","Dates of birth","Phone numbers","Partial credit card data"]},
      {"Name":"bad name!","Title":"x","Domain":"x.com","BreachDate":"2020-01-01","AddedDate":"2020-01-01T00:00:00Z"},
      {"Name":"Adobe","Title":"Duplicate","Domain":"adobe.com","BreachDate":"2013-10-04","AddedDate":"2013-12-04T00:00:00Z"}
    ]"#;

    fn list() -> BreachList {
        parse_list(LIST.as_bytes(), Utc::now()).unwrap()
    }

    #[test]
    fn parses_and_cleans_the_list() {
        let l = list();
        assert_eq!(
            l.breaches.iter().map(|b| b.name.as_str()).collect::<Vec<_>>(),
            ["Adobe", "Collection1", "Shop"],
            "bad names and duplicates are dropped"
        );
        let a = l.get("Adobe").unwrap();
        assert_eq!(
            a.description,
            "In October 2013, 153 million Adobe accounts were breached & more."
        );
        assert_eq!(a.url(), "https://haveibeenpwned.com/Breach/Adobe");
        assert_eq!(a.breach_day().unwrap().to_string(), "2013-10-04");
        let s = l.get("Shop").unwrap();
        assert_eq!(s.title, "Shop GmbH", "no HTML, no control characters");
        assert_eq!(s.description, "");
        assert!(
            !l.get("Collection1").unwrap().has_controller(),
            "spam list: nobody to write to"
        );
        assert!(parse_list(b"[]", Utc::now()).is_err());
        assert!(parse_list(b"{", Utc::now()).is_err());
    }

    #[test]
    fn long_descriptions_are_cut() {
        let long = format!(
            r#"[{{"Name":"L","Title":"L","Domain":"l.com","BreachDate":"2020-01-01","AddedDate":"2020","Description":"{}"}}]"#,
            "ä".repeat(5000)
        );
        let l = parse_list(long.as_bytes(), Utc::now()).unwrap();
        assert_eq!(l.breaches[0].description.chars().count(), MAX_DESCRIPTION_CHARS + 1);
    }

    #[test]
    fn matches_domains_on_the_device() {
        let l = list();
        let m = l.match_domains(&[
            "https://www.adobe.com/account".into(),
            "erika@mail.shop.co.uk".into(),
            "nonsense".into(),
            "".into(),
        ]);
        assert_eq!(
            m,
            vec![
                ("Adobe".to_string(), "adobe.com".to_string()),
                ("Shop".to_string(), "shop.co.uk".to_string())
            ]
        );
        assert!(l.match_domains(&["collection.com".into()]).is_empty());
    }

    #[test]
    fn search_finds_by_name_title_or_domain() {
        let l = list();
        assert_eq!(l.search("ADOBE", 10)[0].name, "Adobe");
        assert_eq!(l.search("co.uk", 10)[0].name, "Shop");
        assert_eq!(l.search("collection", 10)[0].name, "Collection1");
        assert!(l.search("  ", 10).is_empty());
        assert_eq!(l.search("o", 1).len(), 1);
    }

    #[test]
    fn domains_are_normalized() {
        assert_eq!(
            normalize_domain("HTTPS://WWW.Example.COM:443/x?y").as_deref(),
            Some("example.com")
        );
        assert_eq!(normalize_domain("a@b.example.org").as_deref(), Some("b.example.org"));
        assert_eq!(normalize_domain("localhost"), None);
        assert_eq!(normalize_domain("-bad-.com"), None);
        assert_eq!(normalize_domain("exa mple.com"), None);
    }

    #[test]
    fn data_classes_have_keys_and_labels() {
        assert_eq!(class_key("Email addresses"), "email-addresses");
        assert_eq!(class_key("Driver's licenses"), "driver-s-licenses");
        assert_eq!(class_key("  Auth tokens "), "auth-tokens");
        assert_eq!(class_label("Email addresses", "de"), "E-Mail-Adressen");
        assert_eq!(
            class_label("Some new class", "de"),
            "Some new class",
            "unknown: HIBP's name"
        );
    }

    #[test]
    fn steps_follow_what_leaked() {
        let l = list();
        assert_eq!(
            steps_for(l.get("Adobe").unwrap()),
            [
                "change-password",
                "reused-passwords",
                "enable-2fa",
                "phishing-email",
                "request-access"
            ]
        );
        assert_eq!(
            steps_for(l.get("Shop").unwrap()),
            [
                "check-payments",
                "identity-theft",
                "credit-report",
                "phishing-sms",
                "request-access"
            ]
        );
        assert_eq!(
            steps_for(l.get("Collection1").unwrap()),
            ["change-password", "reused-passwords", "enable-2fa", "phishing-email"],
            "no company to write to"
        );
    }

    #[test]
    fn controller_needs_a_name_and_a_way_to_reach_it() {
        let ok = Controller {
            name: "Adobe Systems Software Ireland Ltd".into(),
            email: Some("privacy@adobe.example".into()),
            postal: None,
            country: Some("IE".into()),
        };
        ok.validate().unwrap();
        let code = |f: &dyn Fn(&mut Controller)| {
            let mut c = ok.clone();
            f(&mut c);
            c.validate().unwrap_err().code()
        };
        assert_eq!(code(&|c| c.name = " ".into()), Some("controllerName"));
        assert_eq!(code(&|c| c.email = None), Some("controllerContact"));
        assert_eq!(code(&|c| c.email = Some("no-at".into())), Some("controllerEmail"));
        assert_eq!(code(&|c| c.country = Some("IRL".into())), Some("countryCode"));
        let mut post = ok.clone();
        post.email = Some("  ".into());
        post.postal = Some("4-6 Riverwalk, Dublin".into());
        post.validate().unwrap();
    }

    #[test]
    fn api_keys_and_states() {
        assert!(valid_api_key("0123456789abcdef0123456789abcdef"));
        assert!(!valid_api_key("short"));
        assert!(!valid_api_key("has space in it 0123456789"));
        for s in [LeakState::Open, LeakState::Done, LeakState::Dismissed] {
            assert_eq!(LeakState::parse(s.as_str()).unwrap(), s);
        }
        assert!(LeakState::parse("gone").is_err());
        assert_eq!(LeakSource::HibpAccount.as_str(), "hibp_account");
        assert_eq!(LeakSource::Domain.as_str(), "domain");
        assert_eq!(LeakSource::Mailbox.as_str(), "mailbox");
    }

    #[test]
    fn invalid_key_is_refused_before_anything_is_sent() {
        let err = check_accounts("bad", &["a@b.example".into()]).unwrap_err();
        assert_eq!(err.code(), Some("hibpKeyInvalid"));
    }
}
