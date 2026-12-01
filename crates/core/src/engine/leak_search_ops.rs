//! Free leak searches (see `crate::leak_services` and docs/LEAKS.md): result mails of
//! the HPI and Uni Bonn leak checkers and of HIBP's notifications, leaks copied from
//! HIBP's free search, and XposedOrNot (opt-in).

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

use super::Engine;
use super::leak_ops::LeakCheck;
use crate::error::{Error, Msg, Result};
use crate::leak_services::{self, ImportCandidate, MailService, ServiceReport, XonResult};
use crate::leaks::LeakSource;
use crate::mail::{self, IncomingMail, MailConfig};

/// Setting that records the person's consent to send their addresses to XposedOrNot.
const XON_CONSENT: &str = "leaks.xon-consent";
/// How far back result mails are looked for.
const PICKUP_DAYS: i64 = 180;
/// Most leak names accepted in one import.
const MAX_IMPORT: usize = 1000;

fn reports_key(profile_id: &str) -> String {
    format!("leaks.service-reports:{profile_id}")
}
fn opened_key(profile_id: &str, s: MailService) -> String {
    format!("leaks.service-opened:{profile_id}:{}", s.as_str())
}

fn source_of(s: MailService) -> LeakSource {
    match s {
        MailService::Hpi => LeakSource::Hpi,
        MailService::UniBonn => LeakSource::UniBonn,
        MailService::HibpNotify => LeakSource::HibpNotify,
    }
}

/// State of the free searches for one person.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeakSearchStatus {
    /// Latest result per service and address.
    pub reports: Vec<ServiceReport>,
    /// When the person last opened a service's page (they may be waiting for its mail).
    pub opened: Vec<(MailService, DateTime<Utc>)>,
    /// The person agreed to send their addresses to XposedOrNot.
    pub xon_ready: bool,
    /// An IMAP account is set up, so result mails can be picked up.
    pub can_pick_up: bool,
}

/// What a pickup found.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ServicePickup {
    /// Result mails read in this pickup.
    pub reports: Vec<ServiceReport>,
    pub check: LeakCheck,
}

/// A pickup of result mails ready to run without the database.
pub struct PreparedServicePickup {
    pub profile_id: String,
    emails: Vec<String>,
    cfg: MailConfig,
    password: String,
    since: DateTime<Utc>,
}

impl PreparedServicePickup {
    /// Network part: reads only mails from the services' domains, read-only.
    pub fn run(&self) -> Result<Vec<IncomingMail>> {
        let domains: Vec<&str> = MailService::ALL
            .iter()
            .flat_map(|s| s.sender_domains().iter().copied())
            .collect();
        mail::fetch_from_domains(&self.cfg, &self.password, self.since, &domains)
    }
}

/// An XposedOrNot search ready to run without the database.
pub struct PreparedXon {
    pub profile_id: String,
    pub emails: Vec<String>,
    base: String,
}

impl PreparedXon {
    /// Network part: sends each address to XposedOrNot in plain text.
    pub fn run(&self) -> Result<Vec<XonResult>> {
        leak_services::check_xon_at(&self.base, &self.emails, std::time::Duration::from_secs(2))
    }
    #[doc(hidden)]
    pub fn with_base(mut self, base: &str) -> Self {
        self.base = base.to_string();
        self
    }
}

impl Engine {
    fn own_emails(&self, profile_id: &str) -> Result<Vec<String>> {
        let p = self.store.profile(profile_id)?;
        let emails: Vec<String> = p
            .emails
            .iter()
            .map(|e| e.trim().to_lowercase())
            .filter(|e| e.contains('@'))
            .collect();
        if emails.is_empty() {
            return Err(Error::Invalid(Msg::code(
                "noEmails",
                "this person has no email address to search for",
            )));
        }
        Ok(emails)
    }

    /// The free searches' state for a person.
    pub fn leak_search_status(&self, profile_id: &str) -> Result<LeakSearchStatus> {
        self.store.profile(profile_id)?;
        let mut opened = Vec::new();
        for s in MailService::ALL {
            if let Some(v) = self.store.setting(&opened_key(profile_id, s))?
                && let Ok(t) = DateTime::parse_from_rfc3339(&v)
            {
                opened.push((s, t.with_timezone(&Utc)));
            }
        }
        Ok(LeakSearchStatus {
            reports: self.service_reports(profile_id)?,
            opened,
            xon_ready: self.xon_ready()?,
            can_pick_up: self.mail_config()?.is_some_and(|c| c.imap_host.is_some()),
        })
    }

    /// The latest result per service and address.
    pub fn service_reports(&self, profile_id: &str) -> Result<Vec<ServiceReport>> {
        Ok(match self.store.setting(&reports_key(profile_id))? {
            Some(v) if !v.is_empty() => serde_json::from_str(&v)?,
            _ => Vec::new(),
        })
    }

    /// Note that the person opened a service's page for one of their addresses, so
    /// the app can say it is waiting for the result mail.
    pub fn note_service_opened(&self, profile_id: &str, service: MailService) -> Result<()> {
        self.store.profile(profile_id)?;
        self.store
            .set_setting(&opened_key(profile_id, service), &Utc::now().to_rfc3339())
    }

    /// Prepare picking up the services' result mails for a person.
    pub fn prepare_service_pickup(&self, profile_id: &str) -> Result<PreparedServicePickup> {
        let emails = self.own_emails(profile_id)?;
        let cfg = self
            .mail_config()?
            .ok_or_else(|| Error::Invalid(Msg::code("noMailAccount", "no mail account configured")))?;
        if cfg.imap_host.is_none() {
            return Err(Error::Invalid(Msg::code("noImap", "no IMAP host configured")));
        }
        let password = self.imap_password(&cfg)?;
        if !self.busy().insert("service-pickup".into()) {
            return Err(Error::Policy(Msg::code(
                "leakCheckBusy",
                "a leak check is already running",
            )));
        }
        Ok(PreparedServicePickup {
            profile_id: profile_id.to_string(),
            emails,
            cfg,
            password,
            since: Utc::now() - Duration::days(PICKUP_DAYS),
        })
    }

    /// Read the result mails and record the leaks they name (always releases the
    /// busy flag). Only the leak entries are kept, never the mails.
    pub fn finish_service_pickup(
        &self,
        p: PreparedServicePickup,
        mails: Result<Vec<IncomingMail>>,
    ) -> Result<ServicePickup> {
        self.busy().remove("service-pickup");
        let mails = mails?;
        let list = self.breach_list()?;
        let mut out = ServicePickup::default();
        for m in &mails {
            let Some(service) = mail::address_of(&m.from).and_then(|a| MailService::of_sender(&a)) else {
                continue;
            };
            let to = leak_services::recipients_of(&m.raw);
            if let Some(r) = leak_services::read_result_mail(service, m, &to, &p.emails, list.as_ref()) {
                out.reports.push(r);
            }
        }
        // Oldest first, so a newer result for the same address wins.
        out.reports.sort_by_key(|r| r.received_at);
        for r in &out.reports {
            for e in &r.entries {
                match &e.breach {
                    Some(b) => self.upsert_leak(
                        &p.profile_id,
                        b,
                        source_of(r.service),
                        &r.email,
                        r.sender_verified,
                        &mut out.check,
                    )?,
                    None => {
                        if !out.check.unmatched.contains(&e.name) {
                            out.check.unmatched.push(e.name.clone());
                        }
                    }
                }
            }
        }
        let mut stored = self.service_reports(&p.profile_id)?;
        for r in &out.reports {
            match stored.iter_mut().find(|s| s.service == r.service && s.email == r.email) {
                Some(s) if s.received_at <= r.received_at => *s = r.clone(),
                Some(_) => {}
                None => stored.push(r.clone()),
            }
        }
        stored.sort_by(|a, b| (a.service, &a.email).cmp(&(b.service, &b.email)));
        self.store
            .set_setting(&reports_key(&p.profile_id), &serde_json::to_string(&stored)?)?;
        Ok(out)
    }

    // ------------------------------------------------------------ copied results

    /// Leaks of the list named in a copied result (HIBP's free search). Nothing is
    /// recorded yet: the person picks which ones concern them.
    pub fn leak_import_preview(&self, text: &str) -> Result<Vec<ImportCandidate>> {
        let list = self.require_breach_list()?;
        leak_services::import_candidates(text, &list)
    }

    /// Record leaks the person found for one of their addresses on HIBP's website.
    pub fn import_leaks(&self, profile_id: &str, email: &str, breaches: &[String]) -> Result<LeakCheck> {
        let emails = self.own_emails(profile_id)?;
        let email = email.trim().to_lowercase();
        if !emails.contains(&email) {
            return Err(Error::Invalid(Msg::code(
                "importEmail",
                "choose one of this person's email addresses",
            )));
        }
        if breaches.len() > MAX_IMPORT {
            return Err(Error::Invalid(Msg::code(
                "importTooMany",
                "too many leaks in one import",
            )));
        }
        let list = self.require_breach_list()?;
        let mut out = LeakCheck::default();
        for b in breaches {
            if list.get(b).is_none() {
                if !out.unknown_breaches.contains(b) {
                    out.unknown_breaches.push(b.clone());
                }
                continue;
            }
            self.upsert_leak(profile_id, b, LeakSource::HibpWeb, &email, true, &mut out)?;
        }
        Ok(out)
    }

    // ------------------------------------------------------------ XposedOrNot

    /// The person agreed that their addresses go to XposedOrNot in plain text.
    pub fn xon_ready(&self) -> Result<bool> {
        Ok(self.store.setting(XON_CONSENT)?.is_some_and(|s| !s.is_empty()))
    }

    /// Record or withdraw the consent to send addresses to XposedOrNot.
    pub fn set_xon_consent(&self, consent: bool) -> Result<()> {
        let v = if consent {
            Utc::now().to_rfc3339()
        } else {
            String::new()
        };
        self.store.set_setting(XON_CONSENT, &v)
    }

    /// Prepare an XposedOrNot search for the person's addresses.
    pub fn prepare_xon_check(&self, profile_id: &str) -> Result<PreparedXon> {
        if !self.xon_ready()? {
            return Err(Error::Policy(Msg::code(
                "xonConsent",
                "searching at XposedOrNot sends the email addresses there in plain text – agree to that first",
            )));
        }
        let emails = self.own_emails(profile_id)?;
        if !self.busy().insert("xon".into()) {
            return Err(Error::Policy(Msg::code(
                "leakCheckBusy",
                "a leak check is already running",
            )));
        }
        Ok(PreparedXon {
            profile_id: profile_id.to_string(),
            emails,
            base: leak_services::XON_API.to_string(),
        })
    }

    /// Record what XposedOrNot found (always releases the busy flag).
    pub fn finish_xon_check(&self, p: PreparedXon, found: Result<Vec<XonResult>>) -> Result<LeakCheck> {
        self.busy().remove("xon");
        let found = found?;
        let list = self.require_breach_list()?;
        let mut out = LeakCheck::default();
        for r in found {
            for name in r.breaches {
                match leak_services::xon_to_hibp(&name, &list) {
                    Some(b) => self.upsert_leak(&p.profile_id, &b, LeakSource::Xon, &r.email, true, &mut out)?,
                    None => {
                        if !out.unmatched.contains(&name) {
                            out.unmatched.push(name);
                        }
                    }
                }
            }
        }
        Ok(out)
    }
}
