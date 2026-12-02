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
        let national = candidates.clone().filter(|a| a.region.is_none());
        if let Some(a) = national.clone().find(|a| a.scope != AuthorityScope::Telecom) {
            return Some(a);
        }
        // Where the authorities are regional (Germany: one per federal state), the
        // complaint must not go to some other region's authority, nor to a national
        // authority that is not competent for private companies: no answer then, and
        // the profile needs its region (B2 round 1, P1).
        if candidates.clone().any(|a| a.region.is_some()) {
            return None;
        }
        // Only a national telecom authority: better than none.
        national.clone().next()
    }

    /// True if complaints for `country` go to regional authorities and `region` does
    /// not name one of them (the profile needs its federal state or region).
    pub fn region_needed(&self, country: &str, region: Option<&str>) -> bool {
        let c = country.to_uppercase();
        self.authority_for(&c, region).is_none()
            && self.authorities.iter().any(|a| a.country == c && a.region.is_some())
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

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Category; 8] = [
        Category::AddressBroker,
        Category::CreditAgency,
        Category::Lettershop,
        Category::MarketResearch,
        Category::PeopleSearch,
        Category::Directory,
        Category::DataMarketplace,
        Category::Adtech,
    ];

    fn broker(yaml_extra: &str) -> Broker {
        serde_yaml::from_str(&format!(
            "id: b\nname: B\njurisdiction: DE\ncategories: [address-broker]\neu_establishment: true\n\
             contacts: {{privacy_email: ds@b.example}}\n\
             source: {{url: 'https://b.example', retrieved: 2026-11-30}}\nlast_verified: 2026-11-30\n{yaml_extra}"
        ))
        .unwrap()
    }

    fn authority(id: &str, region: Option<&str>, scope: AuthorityScope) -> Authority {
        Authority {
            id: id.into(),
            country: "DE".into(),
            region: region.map(str::to_string),
            scope,
            name: id.into(),
            short_name: id.into(),
            postal: None,
            email: None,
            website: None,
            complaint_url: None,
            source: None,
        }
    }

    fn catalog(brokers: Vec<Broker>, authorities: Vec<Authority>) -> Catalog {
        Catalog {
            version: "2026.11.30".into(),
            brokers,
            authorities,
        }
    }

    #[test]
    fn categories_round_trip_and_have_labels() {
        for c in ALL {
            let json = serde_json::to_string(&c).unwrap();
            assert_eq!(json, format!("\"{}\"", c.as_str()));
            assert_eq!(serde_json::from_str::<Category>(&json).unwrap(), c);
            let label = c.label("en");
            assert!(
                !label.is_empty() && label != format!("category.{}", c.as_str()),
                "{label}"
            );
        }
        assert_eq!(Category::Adtech.label("en"), "Ad tech");
    }

    #[test]
    fn broker_helpers() {
        let mut b = broker("");
        assert!(!b.is_credit_agency() && !b.publishes());
        assert_eq!(b.email(), Some("ds@b.example"));
        b.contacts.privacy_email = None;
        b.contacts.dpo_email = Some("dpo@b.example".into());
        assert_eq!(b.email(), Some("dpo@b.example"));
        b.categories = vec![Category::Directory, Category::CreditAgency];
        assert!(b.is_credit_agency() && b.publishes());
        let verified = b.last_verified;
        assert!(!b.is_stale(verified + chrono::Days::new(365)));
        assert!(b.is_stale(verified + chrono::Days::new(366)));
    }

    #[test]
    fn complaint_goes_to_the_regional_authority_else_the_national_one() {
        let c = catalog(
            vec![],
            vec![
                authority("de-bund", None, AuthorityScope::Telecom),
                authority("de-nw", Some("NW"), AuthorityScope::Both),
                authority("de-nw-public", Some("NW"), AuthorityScope::Public),
                authority("de-national", None, AuthorityScope::Private),
            ],
        );
        assert_eq!(c.authority_for("de", Some("nw")).unwrap().id, "de-nw");
        assert_eq!(c.authority_for("DE", Some("BY")).unwrap().id, "de-national");
        assert_eq!(c.authority_for("DE", None).unwrap().id, "de-national");
        assert!(c.authority_for("FR", None).is_none());
        // Regional authorities but no national one for private companies: the region
        // is needed, never another region's authority or the telecom authority.
        let regional = catalog(
            vec![],
            vec![
                authority("de-bund", None, AuthorityScope::Telecom),
                authority("de-bb", Some("BB"), AuthorityScope::Both),
                authority("de-be", Some("BE"), AuthorityScope::Both),
            ],
        );
        assert_eq!(regional.authority_for("DE", Some("BE")).unwrap().id, "de-be");
        assert!(regional.authority_for("DE", None).is_none());
        assert!(regional.authority_for("DE", Some("XX")).is_none());
        assert!(regional.region_needed("de", None));
        assert!(!regional.region_needed("DE", Some("be")));
        assert!(!c.region_needed("DE", None));
        assert!(!c.region_needed("FR", None));
        // Only a telecom authority: better than none.
        let only_telecom = catalog(vec![], vec![authority("de-bund", None, AuthorityScope::Telecom)]);
        assert_eq!(only_telecom.authority_for("DE", Some("NW")).unwrap().id, "de-bund");
        assert_eq!(c.authority("de-nw").unwrap().name, "de-nw");
        assert!(c.authority("xx").is_none());
        assert!(c.broker("b").is_none());
    }

    #[test]
    fn validation_lists_every_problem() {
        let mut bad = broker("search: {url_template: 'http://b.example/s?q={name}'}\n");
        bad.id = "Bad_ID".into();
        bad.categories.clear();
        bad.jurisdiction = "de".into();
        bad.contacts = Contacts {
            privacy_email: Some("not-an-email".into()),
            ..Default::default()
        };
        bad.source.url = "http://b.example".into();
        bad.eu_establishment = false;
        let mut no_contact = broker("");
        no_contact.contacts = Contacts::default();
        let dup = broker("");
        let mut a = authority("de-nw", None, AuthorityScope::Both);
        a.email = Some("kaputt".into());
        let mut c = catalog(
            vec![bad, no_contact, dup],
            vec![a.clone(), authority("de-nw", None, AuthorityScope::Both)],
        );
        c.version = "2026.11.29".into();
        let issues = c.validate();
        for want in [
            "older than the newest last_verified",
            "`Bad_ID`: id must be kebab-case",
            "`Bad_ID`: no category",
            "jurisdiction must be ISO 3166-1 alpha-2",
            "invalid email `not-an-email`",
            "URL must use https: `http://b.example`",
            "art27_representative",
            "search.url_template must use https",
            "`b`: needs at least one contact channel",
            "`b`: duplicate id",
            "authority `de-nw`: duplicate id",
            "authority `de-nw`: invalid email `kaputt`",
        ] {
            assert!(
                issues.iter().any(|i| i.contains(want)),
                "missing {want:?} in {issues:#?}"
            );
        }
        c.version = "v1".into();
        assert!(c.validate().iter().any(|i| i.contains("must look like")));
        assert!(catalog(vec![broker("")], vec![]).validate().is_empty());
    }

    #[test]
    fn json_round_trip_and_version_order() {
        let c = catalog(
            vec![broker("")],
            vec![authority("de-nw", Some("NW"), AuthorityScope::Both)],
        );
        let back = Catalog::from_json(&c.to_json().unwrap()).unwrap();
        assert_eq!(back.version, c.version);
        assert_eq!(back.brokers[0].id, "b");
        assert_eq!(back.authorities[0].region.as_deref(), Some("NW"));
        assert!(Catalog::from_json("{").is_err());
        let mut newer = c.clone();
        newer.version = "2026.11.30.1".into();
        assert!(newer.is_newer_than(&c) && !c.is_newer_than(&c));
        // Unparsable parts sort lowest.
        assert_eq!(version_key("2026.x.1"), vec![2026, 0, 1]);
    }

    #[test]
    fn loading_from_a_folder() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("brokers/de")).unwrap();
        std::fs::create_dir_all(root.join("authorities")).unwrap();
        let yaml = "id: zeta\nname: Zeta\njurisdiction: DE\ncategories: [lettershop]\neu_establishment: true\n\
                    contacts: {postal: 'Weg 1, 12345 Ort'}\nsource: {url: 'https://z.example', retrieved: 2026-11-01}\n\
                    last_verified: 2026-11-02\n";
        std::fs::write(root.join("brokers/de/zeta.yaml"), yaml).unwrap();
        std::fs::write(
            root.join("brokers/de/alpha.yml"),
            yaml.replace("zeta", "alpha").replace("Zeta", "Alpha"),
        )
        .unwrap();
        std::fs::write(root.join("brokers/README.md"), "not yaml, ignored").unwrap();
        std::fs::write(
            root.join("authorities/a.yaml"),
            "version: 1\nauthorities:\n  - {id: de-b, country: DE, scope: private, name: B, short_name: B}\n  - {id: de-a, country: DE, scope: both, name: A, short_name: A}\n",
        )
        .unwrap();
        // No VERSION file: the newest check date.
        let c = Catalog::load_dir(root).unwrap();
        assert_eq!(c.version, "2026.11.02");
        let names: Vec<_> = c.brokers.iter().map(|b| b.name.as_str()).collect();
        assert_eq!(names, ["Alpha", "Zeta"], "sorted by name");
        let ids: Vec<_> = c.authorities.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids, ["de-a", "de-b"], "sorted by id");
        // A VERSION file wins.
        std::fs::write(root.join("VERSION"), "2026.12.01.3\n").unwrap();
        assert_eq!(Catalog::load_dir(root).unwrap().version, "2026.12.01.3");
        // Empty catalog without VERSION: "0".
        let empty = tempfile::tempdir().unwrap();
        assert_eq!(Catalog::load_dir(empty.path()).unwrap().version, "0");

        // The file name must equal the id.
        std::fs::write(root.join("brokers/de/other.yaml"), yaml).unwrap();
        let err = Catalog::load_dir(root).unwrap_err();
        assert!(
            matches!(err, Error::CatalogInvalid(ref m) if m.contains("file name must equal id `zeta`")),
            "{err}"
        );
        // Broken YAML names its file.
        std::fs::write(root.join("brokers/de/other.yaml"), "id: [").unwrap();
        let err = Catalog::load_dir(root).unwrap_err();
        assert!(
            matches!(err, Error::Yaml { ref file, .. } if file.contains("other.yaml")),
            "{err}"
        );
        assert!(Catalog::load_dir(&root.join("missing")).is_err());
    }

    #[test]
    fn base_domains() {
        assert_eq!(base_domain("www.beispiel.de"), "beispiel.de");
        assert_eq!(base_domain("mail.service.beispiel.co.uk."), "beispiel.co.uk");
        assert_eq!(base_domain("a.b.c.example"), "c.example");
        assert_eq!(base_domain("localhost"), "localhost");
    }

    #[test]
    fn signatures_are_checked() {
        let pk = CATALOG_PUBLIC_KEY.unwrap();
        let err = verify_signed(b"{}", "not a minisign signature", pk).unwrap_err();
        assert_eq!(err.kind(), "signature");
        let err = verify_signed(b"{}", "x", "not a key").unwrap_err();
        assert_eq!(err.kind(), "signature");
    }
}
