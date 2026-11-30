//! Broker and supervisory-authority catalog.
//!
//! The catalog is maintained as YAML in `catalog/` (CC0-1.0), compiled into the
//! binary, and can be updated from signed release assets.

use std::collections::HashSet;
use std::path::Path;

use chrono::NaiveDate;
use include_dir::{Dir, include_dir};
use once_cell::sync::Lazy;
use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

static EMBEDDED: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../../catalog");

static ID_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^[a-z0-9]+(-[a-z0-9]+)*$").unwrap());
static EMAIL_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^[^@\s]+@[^@\s]+\.[A-Za-z]{2,}$").unwrap());

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Category {
    AddressBroker,
    CreditAgency,
    Lettershop,
    MarketResearch,
    PeopleSearch,
    Directory,
    DataMarketplace,
    Adtech,
}

impl Category {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AddressBroker => "address-broker",
            Self::CreditAgency => "credit-agency",
            Self::Lettershop => "lettershop",
            Self::MarketResearch => "market-research",
            Self::PeopleSearch => "people-search",
            Self::Directory => "directory",
            Self::DataMarketplace => "data-marketplace",
            Self::Adtech => "adtech",
        }
    }
    /// Human-readable name in `lang`.
    pub fn label(self, lang: &str) -> String {
        crate::i18n::t(lang, &format!("category.{}", self.as_str()))
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contacts {
    #[serde(default)]
    pub privacy_email: Option<String>,
    #[serde(default)]
    pub dpo_email: Option<String>,
    #[serde(default)]
    pub postal: Option<String>,
    #[serde(default)]
    pub web_form: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub url: String,
    pub retrieved: NaiveDate,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Identity {
    #[serde(default)]
    pub matching_fields: Vec<String>,
    #[serde(default)]
    pub known_id_demand: bool,
}

/// How the optional search module may look for the user on a public site.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SearchSpec {
    /// URL with placeholders `{first}`, `{last}`, `{name}`, `{city}`, `{zip}` (URL-encoded on use).
    pub url_template: String,
    /// Set by maintainers after checking robots.txt and terms.
    #[serde(default)]
    pub robots_ok: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Behaviour {
    #[serde(default)]
    pub known_tactics: Vec<String>,
    #[serde(default)]
    pub avg_response_days: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Broker {
    pub id: String,
    pub name: String,
    pub jurisdiction: String,
    pub categories: Vec<Category>,
    #[serde(default)]
    pub eu_establishment: bool,
    #[serde(default)]
    pub art27_representative: Option<String>,
    pub contacts: Contacts,
    pub source: Source,
    #[serde(default)]
    pub identity: Identity,
    #[serde(default)]
    pub search: Option<SearchSpec>,
    #[serde(default)]
    pub behaviour: Behaviour,
    #[serde(default)]
    pub supervisory_authority: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    pub last_verified: NaiveDate,
}

impl Broker {
    pub fn is_credit_agency(&self) -> bool {
        self.categories.contains(&Category::CreditAgency)
    }
    /// Publishes personal data (people search, directories): letters then add Art. 17(2) GDPR.
    pub fn publishes(&self) -> bool {
        self.categories
            .iter()
            .any(|c| matches!(c, Category::PeopleSearch | Category::Directory))
    }
    /// Preferred email channel: privacy contact, else DPO.
    pub fn email(&self) -> Option<&str> {
        self.contacts
            .privacy_email
            .as_deref()
            .or(self.contacts.dpo_email.as_deref())
    }
    pub fn is_stale(&self, today: NaiveDate) -> bool {
        (today - self.last_verified).num_days() > 365
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AuthorityScope {
    Private,
    Public,
    Both,
    Telecom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Authority {
    pub id: String,
    pub country: String,
    #[serde(default)]
    pub region: Option<String>,
    pub scope: AuthorityScope,
    pub name: String,
    pub short_name: String,
    #[serde(default)]
    pub postal: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub website: Option<String>,
    #[serde(default)]
    pub complaint_url: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AuthorityFile {
    #[allow(dead_code)]
    version: u32,
    #[allow(dead_code)]
    retrieved: Option<NaiveDate>,
    authorities: Vec<Authority>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Catalog {
    /// Release version, e.g. `2026.11.30`.
    pub version: String,
    pub brokers: Vec<Broker>,
    pub authorities: Vec<Authority>,
}

impl Catalog {
    /// Catalog compiled into this binary.
    pub fn embedded() -> Result<Self> {
        let mut brokers = Vec::new();
        let mut authorities = Vec::new();
        collect_embedded(&EMBEDDED, &mut brokers, &mut authorities)?;
        let version = EMBEDDED.get_file("VERSION").and_then(|f| f.contents_utf8());
        Self::finish(brokers, authorities, version)
    }

    /// Load from a directory laid out like `catalog/` in the repository.
    pub fn load_dir(root: &Path) -> Result<Self> {
        let mut brokers = Vec::new();
        let mut authorities = Vec::new();
        walk(root, &mut |path, text| {
            let rel = path.strip_prefix(root).unwrap_or(path);
            parse_file(&rel.to_string_lossy(), text, &mut brokers, &mut authorities)
        })?;
        let version = std::fs::read_to_string(root.join("VERSION")).ok();
        Self::finish(brokers, authorities, version.as_deref())
    }

    /// The version comes from `catalog/VERSION`, raised with every change to the catalog
    /// (CI checks it). It used to be the newest `last_verified`, which a correction or a
    /// removed broker does not raise, so signed corrections were refused (security arena A5).
    fn finish(mut brokers: Vec<Broker>, mut authorities: Vec<Authority>, version: Option<&str>) -> Result<Self> {
        brokers.sort_by_key(|b| b.name.to_lowercase());
        authorities.sort_by(|a, b| a.id.cmp(&b.id));
        let version = version
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| {
                brokers
                    .iter()
                    .map(|b| b.last_verified)
                    .max()
                    .map(|d| d.format("%Y.%m.%d").to_string())
                    .unwrap_or_else(|| "0".into())
            });
        Ok(Self {
            version,
            brokers,
            authorities,
        })
    }

    pub fn broker(&self, id: &str) -> Option<&Broker> {
        self.brokers.iter().find(|b| b.id == id)
    }
    pub fn authority(&self, id: &str) -> Option<&Authority> {
        self.authorities.iter().find(|a| a.id == id)
    }

    /// Authority for a complaint: the one at the user's residence (Art. 77(1) GDPR).
    pub fn authority_for(&self, country: &str, region: Option<&str>) -> Option<&Authority> {
        let country = country.to_uppercase();
        let candidates = self
            .authorities
            .iter()
            .filter(|a| a.country == country && a.scope != AuthorityScope::Public);
        if let Some(r) = region {
            let r = r.to_uppercase();
            if let Some(a) = candidates
                .clone()
                .filter(|a| a.scope != AuthorityScope::Telecom)
                .find(|a| a.region.as_deref().map(str::to_uppercase) == Some(r.clone()))
            {
                return Some(a);
            }
        }
        candidates
            .clone()
            .find(|a| a.region.is_none() && a.scope != AuthorityScope::Telecom)
            .or_else(|| candidates.clone().next())
    }

    /// Structural checks; returns a list of problems (empty = valid).
    pub fn validate(&self) -> Vec<String> {
        let mut issues = Vec::new();
        let mut seen = HashSet::new();
        // Security arena A5: an explicit version, not below the newest check, and no
        // check dated in the future (it would have pushed the old version out of reach).
        if !VERSION_RE.is_match(&self.version) {
            issues.push(format!(
                "VERSION `{}` must look like 2026.12.01 or 2026.12.01.2",
                self.version
            ));
        }
        let tomorrow = chrono::Utc::now().date_naive() + chrono::Days::new(1);
        if let Some(newest) = self.brokers.iter().map(|b| b.last_verified).max()
            && version_key(&self.version) < version_key(&newest.format("%Y.%m.%d").to_string())
        {
            issues.push(format!(
                "VERSION `{}` is older than the newest last_verified ({newest})",
                self.version
            ));
        }
        for b in &self.brokers {
            let p = format!("broker `{}`", b.id);
            if b.last_verified > tomorrow {
                issues.push(format!("{p}: last_verified lies in the future"));
            }
            if !ID_RE.is_match(&b.id) {
                issues.push(format!("{p}: id must be kebab-case"));
            }
            if !seen.insert(b.id.clone()) {
                issues.push(format!("{p}: duplicate id"));
            }
            if b.categories.is_empty() {
                issues.push(format!("{p}: no category"));
            }
            if b.jurisdiction.len() != 2 || b.jurisdiction.to_uppercase() != b.jurisdiction {
                issues.push(format!("{p}: jurisdiction must be ISO 3166-1 alpha-2"));
            }
            let c = &b.contacts;
            if c.privacy_email.is_none() && c.dpo_email.is_none() && c.web_form.is_none() && c.postal.is_none() {
                issues.push(format!("{p}: needs at least one contact channel"));
            }
            for e in [&c.privacy_email, &c.dpo_email].into_iter().flatten() {
                if !EMAIL_RE.is_match(e) {
                    issues.push(format!("{p}: invalid email `{e}`"));
                }
            }
            for u in [Some(&b.source.url), c.web_form.as_ref()].into_iter().flatten() {
                if !u.starts_with("https://") {
                    issues.push(format!("{p}: URL must use https: `{u}`"));
                }
            }
            if !b.eu_establishment && b.art27_representative.is_none() {
                issues.push(format!(
                    "{p}: non-EU broker must state art27_representative (or \"missing\")"
                ));
            }
            if let Some(s) = &b.search
                && !s.url_template.starts_with("https://")
            {
                issues.push(format!("{p}: search.url_template must use https"));
            }
        }
        let mut seen = HashSet::new();
        for a in &self.authorities {
            if !seen.insert(a.id.clone()) {
                issues.push(format!("authority `{}`: duplicate id", a.id));
            }
            if let Some(e) = &a.email
                && !EMAIL_RE.is_match(e)
            {
                issues.push(format!("authority `{}`: invalid email `{e}`", a.id));
            }
        }
        issues
    }

    /// Is this catalog newer than `other`? Versions compare part by part as numbers
    /// (`2026.12.01.2` > `2026.12.01` > `2026.11.30`).
    pub fn is_newer_than(&self, other: &Catalog) -> bool {
        version_key(&self.version) > version_key(&other.version)
    }

    pub fn to_json(&self) -> Result<String> {
        Ok(serde_json::to_string_pretty(self)?)
    }
    pub fn from_json(s: &str) -> Result<Self> {
        Ok(serde_json::from_str(s)?)
    }
}

/// Numeric parts of a catalog version; anything unparsable sorts lowest.
fn version_key(v: &str) -> Vec<u64> {
    v.trim().split('.').map(|p| p.parse().unwrap_or(0)).collect()
}

static VERSION_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^\d{4}\.\d{2}\.\d{2}(\.\d+)?$").unwrap());

fn parse_file(path: &str, text: &str, brokers: &mut Vec<Broker>, authorities: &mut Vec<Authority>) -> Result<()> {
    let yaml_err = |source| Error::Yaml {
        file: path.to_string(),
        source,
    };
    if path.contains("authorities") {
        let f: AuthorityFile = serde_yaml::from_str(text).map_err(yaml_err)?;
        authorities.extend(f.authorities);
    } else if path.contains("brokers") {
        let b: Broker = serde_yaml::from_str(text).map_err(yaml_err)?;
        let stem = Path::new(path).file_stem().and_then(|s| s.to_str()).unwrap_or_default();
        if stem != b.id {
            return Err(Error::CatalogInvalid(format!(
                "{path}: file name must equal id `{}`",
                b.id
            )));
        }
        brokers.push(b);
    }
    Ok(())
}

fn is_yaml(p: &Path) -> bool {
    matches!(p.extension().and_then(|e| e.to_str()), Some("yaml" | "yml"))
}

fn collect_embedded(dir: &Dir<'_>, brokers: &mut Vec<Broker>, authorities: &mut Vec<Authority>) -> Result<()> {
    for f in dir.files() {
        if is_yaml(f.path()) {
            let text = f.contents_utf8().unwrap_or_default();
            parse_file(&f.path().to_string_lossy(), text, brokers, authorities)?;
        }
    }
    for d in dir.dirs() {
        collect_embedded(d, brokers, authorities)?;
    }
    Ok(())
}

fn walk(dir: &Path, f: &mut dyn FnMut(&Path, &str) -> Result<()>) -> Result<()> {
    let mut entries: Vec<_> = std::fs::read_dir(dir)?.collect::<std::io::Result<_>>()?;
    entries.sort_by_key(|e| e.path());
    for e in entries {
        let p = e.path();
        if p.is_dir() {
            walk(&p, f)?;
        } else if is_yaml(&p) {
            let text = std::fs::read_to_string(&p)?;
            f(&p, &text)?;
        }
    }
    Ok(())
}

/// Registrable part of a host name, roughly: the last two labels, or three under the
/// usual second-level suffixes (`co.uk`, `com.au`, …). Good enough for a hint.
pub fn base_domain(host: &str) -> String {
    let host = host.trim_start_matches("www.").trim_end_matches('.');
    let labels: Vec<&str> = host.split('.').collect();
    let n = labels.len();
    if n <= 2 {
        return host.to_string();
    }
    let keep = if matches!(labels[n - 2], "co" | "com" | "org" | "net" | "gov" | "ac" | "or" | "ne") {
        3
    } else {
        2
    };
    labels[n.saturating_sub(keep)..].join(".")
}

/// Minisign public key used to verify downloaded catalog updates (created 2026-11-30; the
/// secret key is a GitHub secret of the release workflow, see docs/RELEASING.md).
/// `None` would disable online updates.
pub const CATALOG_PUBLIC_KEY: Option<&str> = Some("RWR5g/lEkPswbGRyHHYV4Sbgmrpm6peXb52b+JfLkoA6xK/TyKYiI9al");

/// Verify a catalog JSON document against a minisign signature.
pub fn verify_signed(json: &[u8], signature: &str, public_key: &str) -> Result<()> {
    let pk = minisign_verify::PublicKey::from_base64(public_key).map_err(|e| Error::Signature(e.to_string().into()))?;
    let sig = minisign_verify::Signature::decode(signature).map_err(|e| Error::Signature(e.to_string().into()))?;
    pk.verify(json, &sig, false)
        .map_err(|e| Error::Signature(e.to_string().into()))
}
