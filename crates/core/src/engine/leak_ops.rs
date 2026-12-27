//! Data leaks: finding the leaks that concern a person, the steps after a leak, and
//! the letters to the company that leaked (see `crate::leaks` and docs/LEAKS.md).
//!
//! A letter about a leak is an ordinary case: the company behind the leak stands in
//! for a broker (`leak:<name>`), so deadlines, reminders, replies, dossiers and
//! complaints work exactly as for brokers.

use std::collections::BTreeSet;

use chrono::{Days, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::{CaseSummary, Engine};
use crate::catalog::{Behaviour, Broker, Contacts, Identity, Source};
use crate::error::{Error, Msg, Result};
use crate::i18n::{fmt_date, t};
use crate::leaks::{
    self, AccountResult, Breach, BreachList, Controller, HIBP_KEY_NAME, Leak, LeakSource, LeakState, RIGHTS_STEPS,
};
use crate::mail::{self, MailConfig};
use crate::model::{Request, RequestKind, Status, deadlines, new_id, new_reference};
use crate::secrets;

/// Broker ids of leak cases: `leak:<HIBP name>` (cannot clash with catalog ids).
pub const LEAK_PREFIX: &str = "leak:";
/// Days the company gets to answer a damages claim (no statutory deadline; customary).
const DAMAGES_REPLY_DAYS: u64 = 14;
/// Longest description of the consequences in a damages claim.
const MAX_IMPACT_CHARS: usize = 2000;
/// Setting that records the person's consent to send their addresses to HIBP.
const HIBP_CONSENT: &str = "leaks.hibp-consent";
/// Steps shown when the leak is not (yet) in the downloaded list.
const DEFAULT_STEPS: [&str; 3] = ["change-password", "enable-2fa", "phishing-email"];

/// A leak with everything a front end shows about it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeakView {
    pub leak: Leak,
    pub title: String,
    /// Domain of the service that leaked (empty if none).
    pub domain: String,
    /// ISO date of the leak, if known.
    pub breach_date: Option<String>,
    pub pwn_count: u64,
    /// HIBP's description (plain text, English).
    pub description: String,
    /// What leaked, in the requested language.
    pub data_classes: Vec<String>,
    /// `unverified`, `fabricated`, `sensitive`, `retired`, `spam_list`, `malware`, `stealer_log`.
    pub flags: Vec<String>,
    /// HIBP's page about the leak.
    pub url: String,
    pub steps: Vec<StepView>,
    /// Whom to write to (entered by the person).
    pub controller: Option<Controller>,
    /// The leak names a company one can write to.
    pub can_write: bool,
    /// The access request to the company, if drafted.
    pub case: Option<CaseSummary>,
    /// A damages claim can be drafted now (confirmed leak, access request sent, own profile).
    pub can_claim_damages: bool,
    /// A complaint about the leak can be drafted now (confirmed leak, access request sent).
    pub can_complain: bool,
    /// The leak is not in the downloaded list (update the list).
    pub unknown: bool,
    pub attribution: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepView {
    pub key: String,
    /// `protect` or `rights`.
    pub group: String,
    pub title: String,
    pub help: String,
    pub done: bool,
}

/// What a check found.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LeakCheck {
    /// Leaks recorded for the first time, or newly confirmed.
    pub found: Vec<Leak>,
    /// Leaks that were already recorded and did not change.
    pub known: usize,
    /// Leak names HIBP reported that are not in the downloaded list (update it).
    pub unknown_breaches: Vec<String>,
    /// Leaks a free search named that are not in the HIBP list (shown in its result,
    /// but there is no company to write to).
    #[serde(default)]
    pub unmatched: Vec<String>,
}

/// An HIBP account search ready to run without the database.
pub struct PreparedHibp {
    pub profile_id: String,
    pub emails: Vec<String>,
    key: String,
    base: String,
}

impl PreparedHibp {
    /// Network part: sends each address to HIBP.
    pub fn run(&self) -> Result<Vec<AccountResult>> {
        leaks::check_accounts_at(&self.base, &self.key, &self.emails, std::time::Duration::from_secs(7))
    }
    #[doc(hidden)]
    pub fn with_base(mut self, base: &str) -> Self {
        self.base = base.to_string();
        self
    }
}

/// A mailbox scan ready to run without the database.
pub struct PreparedMailboxScan {
    pub profile_id: String,
    cfg: MailConfig,
    password: String,
}

impl PreparedMailboxScan {
    /// Network part: reads the senders (envelopes only) of INBOX, read-only.
    pub fn run(&self) -> Result<BTreeSet<String>> {
        mail::fetch_sender_domains(&self.cfg, &self.password)
    }
}

impl Engine {
    // ------------------------------------------------------------ leak list

    /// The downloaded leak list, if any.
    pub fn breach_list(&self) -> Result<Option<BreachList>> {
        match std::fs::read(self.paths.breach_list()) {
            Ok(b) => Ok(Some(serde_json::from_slice(&b)?)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    pub(super) fn require_breach_list(&self) -> Result<BreachList> {
        self.breach_list()?.ok_or_else(|| {
            Error::NotFound(Msg::code(
                "breachListMissing",
                "the leak list has not been downloaded yet – run `404me leaks update`",
            ))
        })
    }

    /// Download the public leak list (network, no personal data, no database needed).
    pub fn fetch_breach_list() -> Result<BreachList> {
        leaks::fetch_list()
    }

    /// Store a downloaded leak list. Returns the number of leaks in it.
    pub fn save_breach_list(&self, list: &BreachList) -> Result<usize> {
        let path = self.paths.breach_list();
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec(list)?)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))?;
        }
        std::fs::rename(&tmp, &path)?;
        Ok(list.breaches.len())
    }

    /// Download and store the leak list.
    pub fn update_breach_list(&self) -> Result<usize> {
        let l = Self::fetch_breach_list()?;
        self.save_breach_list(&l)
    }

    // ------------------------------------------------------------ finding leaks

    /// Record a leak for a person, or confirm one already recorded.
    pub(super) fn upsert_leak(
        &self,
        profile_id: &str,
        breach: &str,
        source: LeakSource,
        matched: &str,
        confirmed: bool,
        out: &mut LeakCheck,
    ) -> Result<()> {
        match self.store.leak_by_breach(profile_id, breach)? {
            None => {
                let l = Leak {
                    id: new_id(),
                    profile_id: profile_id.to_string(),
                    breach: breach.to_string(),
                    source,
                    matched: matched.to_string(),
                    found_at: Utc::now(),
                    confirmed,
                    state: LeakState::Open,
                    steps_done: Vec::new(),
                    case_id: None,
                };
                self.store.save_leak(&l)?;
                out.found.push(l);
            }
            Some(mut l) if confirmed && !l.confirmed => {
                // New certainty: the address itself was in the leak. A leak dismissed as
                // "no account there" is opened again.
                l.confirmed = true;
                l.source = source;
                l.matched = matched.to_string();
                if l.state == LeakState::Dismissed {
                    l.state = LeakState::Open;
                }
                self.store.save_leak(&l)?;
                out.found.push(l);
            }
            Some(_) => out.known += 1,
        }
        Ok(())
    }

    /// Match services the person names (domains, web addresses or email addresses)
    /// against the leak list. Runs on the device; nothing is sent.
    pub fn check_leaks_by_domain(&self, profile_id: &str, domains: &[String]) -> Result<LeakCheck> {
        self.store.profile(profile_id)?;
        let list = self.require_breach_list()?;
        let mut out = LeakCheck::default();
        for (breach, domain) in list.match_domains(domains) {
            self.upsert_leak(profile_id, &breach, LeakSource::Domain, &domain, false, &mut out)?;
        }
        Ok(out)
    }

    /// The person agreed that their addresses go to HIBP, and a key is stored.
    pub fn hibp_ready(&self) -> Result<bool> {
        Ok(self.store.setting(HIBP_CONSENT)?.is_some_and(|s| !s.is_empty()) && self.hibp_key()?.is_some())
    }

    fn hibp_key(&self) -> Result<Option<String>> {
        if let Ok(k) = std::env::var("FOUR04ME_HIBP_KEY") {
            return Ok(Some(k));
        }
        secrets::get(HIBP_KEY_NAME)
    }

    /// Store the person's own HIBP key and their consent that their email addresses
    /// are sent to HIBP. Without `consent` nothing is stored.
    pub fn set_hibp_key(&self, key: &str, consent: bool) -> Result<()> {
        if !consent {
            return Err(Error::Policy(Msg::code(
                "hibpConsent",
                "searching at HIBP sends the email addresses to HIBP – agree to that first",
            )));
        }
        if !leaks::valid_api_key(key) {
            return Err(Error::Invalid(Msg::code(
                "hibpKeyInvalid",
                "the HIBP API key is not valid",
            )));
        }
        secrets::set(HIBP_KEY_NAME, key.trim())?;
        self.store.set_setting(HIBP_CONSENT, &Utc::now().to_rfc3339())
    }

    /// Remove the key and the consent.
    pub fn remove_hibp_key(&self) -> Result<()> {
        secrets::delete(HIBP_KEY_NAME)?;
        self.store.set_setting(HIBP_CONSENT, "")
    }

    /// Prepare an HIBP search for the person's addresses (built under the lock).
    pub fn prepare_hibp_check(&self, profile_id: &str) -> Result<PreparedHibp> {
        let p = self.store.profile(profile_id)?;
        if !self.store.setting(HIBP_CONSENT)?.is_some_and(|s| !s.is_empty()) {
            return Err(Error::Policy(Msg::code(
                "hibpConsent",
                "searching at HIBP sends the email addresses to HIBP – agree to that first",
            )));
        }
        let key = self.hibp_key()?.ok_or_else(|| {
            Error::Secret(Msg::code(
                "hibpKeyMissing",
                "no HIBP API key stored – run `404me leaks hibp-key`",
            ))
        })?;
        let emails: Vec<String> = p
            .emails
            .iter()
            .map(|e| e.trim().to_string())
            .filter(|e| e.contains('@'))
            .collect();
        if emails.is_empty() {
            return Err(Error::Invalid(Msg::code(
                "noEmails",
                "this person has no email address to search for",
            )));
        }
        if !self.busy().insert("hibp".into()) {
            return Err(Error::Policy(Msg::code(
                "leakCheckBusy",
                "a leak check is already running",
            )));
        }
        Ok(PreparedHibp {
            profile_id: p.id,
            emails,
            key,
            base: leaks::HIBP_API.to_string(),
        })
    }

    /// Record what HIBP found (always releases the busy flag).
    pub fn finish_hibp_check(&self, p: PreparedHibp, found: Result<Vec<AccountResult>>) -> Result<LeakCheck> {
        self.busy().remove("hibp");
        let found = found?;
        let list = self.breach_list()?;
        let mut out = LeakCheck::default();
        for r in found {
            for b in r.breaches {
                if list.as_ref().is_none_or(|l| l.get(&b).is_none()) && !out.unknown_breaches.contains(&b) {
                    out.unknown_breaches.push(b.clone());
                }
                self.upsert_leak(&p.profile_id, &b, LeakSource::HibpAccount, &r.email, true, &mut out)?;
            }
        }
        self.store
            .set_setting(&format!("leaks.hibp-last:{}", p.profile_id), &Utc::now().to_rfc3339())?;
        Ok(out)
    }

    /// Prepare a scan of the person's mailbox for senders that had a leak.
    pub fn prepare_mailbox_scan(&self, profile_id: &str) -> Result<PreparedMailboxScan> {
        self.store.profile(profile_id)?;
        self.require_breach_list()?;
        let cfg = self
            .mail_config()?
            .ok_or_else(|| Error::Invalid(Msg::code("noMailAccount", "no mail account configured")))?;
        if cfg.imap_host.is_none() {
            return Err(Error::Invalid(Msg::code("noImap", "no IMAP host configured")));
        }
        let password = self.imap_password(&cfg)?;
        if !self.busy().insert("mailscan".into()) {
            return Err(Error::Policy(Msg::code(
                "leakCheckBusy",
                "a leak check is already running",
            )));
        }
        Ok(PreparedMailboxScan {
            profile_id: profile_id.to_string(),
            cfg,
            password,
        })
    }

    /// Match the sender domains found (always releases the busy flag). Only matches are kept.
    pub fn finish_mailbox_scan(&self, p: PreparedMailboxScan, domains: Result<BTreeSet<String>>) -> Result<LeakCheck> {
        self.busy().remove("mailscan");
        let domains: Vec<String> = domains?.into_iter().collect();
        let list = self.require_breach_list()?;
        let mut out = LeakCheck::default();
        for (breach, domain) in list.match_domains(&domains) {
            self.upsert_leak(&p.profile_id, &breach, LeakSource::Mailbox, &domain, false, &mut out)?;
        }
        Ok(out)
    }

    // ------------------------------------------------------------ views and steps

    fn steps_of(breach: Option<&Breach>) -> Vec<&'static str> {
        match breach {
            Some(b) => leaks::steps_for(b),
            None => DEFAULT_STEPS.to_vec(),
        }
    }

    fn view(&self, l: Leak, list: Option<&BreachList>, lang: &str) -> Result<LeakView> {
        let b = list.and_then(|x| x.get(&l.breach)).cloned();
        let controller = self.store.leak_controller(&l.breach)?;
        let case = match &l.case_id {
            Some(id) => match self.store.request(id) {
                Ok(r) => Some(self.summary_of(r, lang)),
                Err(Error::NotFound(_)) => None,
                Err(e) => return Err(e),
            },
            None => None,
        };
        let sent = case.as_ref().is_some_and(|c| c.case.sent_at.is_some());
        let own = self.store.profile(&l.profile_id)?.agent.is_none();
        let steps = Self::steps_of(b.as_ref())
            .into_iter()
            .map(|k| StepView {
                key: k.to_string(),
                group: if RIGHTS_STEPS.contains(&k) { "rights" } else { "protect" }.to_string(),
                title: t(lang, &format!("leakstep.{k}")),
                help: t(lang, &format!("leakstep.{k}.help")),
                done: l.steps_done.iter().any(|d| d == k) || (k == "request-access" && sent),
            })
            .collect();
        let mut flags = Vec::new();
        if let Some(b) = &b {
            for (on, f) in [
                (!b.is_verified, "unverified"),
                (b.is_fabricated, "fabricated"),
                (b.is_sensitive, "sensitive"),
                (b.is_retired, "retired"),
                (b.is_spam_list, "spam_list"),
                (b.is_malware, "malware"),
                (b.is_stealer_log, "stealer_log"),
            ] {
                if on {
                    flags.push(f.to_string());
                }
            }
        }
        Ok(LeakView {
            title: b.as_ref().map(|b| b.title.clone()).unwrap_or_else(|| l.breach.clone()),
            domain: b.as_ref().map(|b| b.domain.clone()).unwrap_or_default(),
            breach_date: b.as_ref().and_then(|b| b.breach_day()).map(|d| d.to_string()),
            pwn_count: b.as_ref().map(|b| b.pwn_count).unwrap_or(0),
            description: b.as_ref().map(|b| b.description.clone()).unwrap_or_default(),
            data_classes: b
                .as_ref()
                .map(|b| b.data_classes.iter().map(|c| leaks::class_label(c, lang)).collect())
                .unwrap_or_default(),
            flags,
            url: format!("https://haveibeenpwned.com/Breach/{}", l.breach),
            steps,
            controller,
            can_write: b.as_ref().is_some_and(Breach::has_controller),
            can_claim_damages: l.confirmed && sent && own,
            can_complain: l.confirmed && sent,
            unknown: b.is_none(),
            case,
            attribution: leaks::ATTRIBUTION.to_string(),
            leak: l,
        })
    }

    pub(super) fn summary_of(&self, r: Request, lang: &str) -> CaseSummary {
        let broker_name = self.broker_name(&r.broker_id);
        let next_step = r.status.next_step(lang);
        let due = match r.status {
            Status::Sent | Status::Query => r.effective_deadline(),
            Status::Overdue => r.effective_deadline().map(deadlines::reminder_due),
            _ => None,
        };
        CaseSummary {
            case: r,
            broker_name,
            next_step,
            due,
        }
    }

    /// Leaks of one person (or everyone), newest leak first.
    pub fn leak_views(&self, profile_id: Option<&str>, lang: &str) -> Result<Vec<LeakView>> {
        let list = self.breach_list()?;
        let mut out = Vec::new();
        for l in self.store.leaks(profile_id)? {
            out.push(self.view(l, list.as_ref(), lang)?);
        }
        out.sort_by(|a, b| b.breach_date.cmp(&a.breach_date).then(a.title.cmp(&b.title)));
        Ok(out)
    }

    pub fn leak_view(&self, leak_id: &str, lang: &str) -> Result<LeakView> {
        let l = self.store.leak(leak_id)?;
        self.view(l, self.breach_list()?.as_ref(), lang)
    }

    /// Mark a recommended step as done (or not).
    pub fn set_leak_step(&self, leak_id: &str, step: &str, done: bool) -> Result<Leak> {
        let mut l = self.store.leak(leak_id)?;
        let list = self.breach_list()?;
        let steps = Self::steps_of(list.as_ref().and_then(|x| x.get(&l.breach)));
        if !steps.contains(&step) {
            return Err(Error::Invalid(Msg::new(
                "unknownStep",
                [step.to_string()],
                format!("{step} is not a step for this leak"),
            )));
        }
        l.steps_done.retain(|s| s != step);
        if done {
            l.steps_done.push(step.to_string());
        }
        self.store.save_leak(&l)?;
        Ok(l)
    }

    pub fn set_leak_state(&self, leak_id: &str, state: LeakState) -> Result<Leak> {
        let mut l = self.store.leak(leak_id)?;
        l.state = state;
        self.store.save_leak(&l)?;
        Ok(l)
    }

    /// The person learned that their data were in the leak (e.g. from the company's
    /// answer or its notification under Art. 34 GDPR).
    pub fn confirm_leak(&self, leak_id: &str) -> Result<Leak> {
        let mut l = self.store.leak(leak_id)?;
        if !l.confirmed {
            l.confirmed = true;
            if l.state == LeakState::Dismissed {
                l.state = LeakState::Open;
            }
            self.store.save_leak(&l)?;
            if let Some(c) = &l.case_id {
                self.store.log(c, "note", json!({"text": "leak confirmed"}))?;
            }
        }
        Ok(l)
    }

    /// Whom to write to about this leak (from the company's privacy notice).
    pub fn set_leak_controller(&self, leak_id: &str, c: Controller) -> Result<Controller> {
        let l = self.store.leak(leak_id)?;
        let c = Controller {
            name: c.name.trim().to_string(),
            email: c.email.map(|e| e.trim().to_string()).filter(|e| !e.is_empty()),
            postal: c.postal.map(|e| e.trim().to_string()).filter(|e| !e.is_empty()),
            country: c.country.map(|e| e.trim().to_uppercase()).filter(|e| !e.is_empty()),
        };
        c.validate()?;
        self.store.set_leak_controller(&l.breach, &c)?;
        Ok(c)
    }

    /// The company behind a leak as a broker, for the case machinery.
    pub(super) fn leak_broker(&self, breach: &str) -> Result<Broker> {
        let c = self.store.leak_controller(breach)?.ok_or_else(|| {
            Error::NotFound(Msg::code(
                "controllerMissing",
                "enter whom to write to about this leak first (from the company's privacy notice)",
            ))
        })?;
        let today = Utc::now().date_naive();
        Ok(Broker {
            id: format!("{LEAK_PREFIX}{breach}"),
            name: c.name.clone(),
            jurisdiction: c.country.clone().unwrap_or_default(),
            categories: Vec::new(),
            eu_establishment: false,
            art27_representative: None,
            contacts: Contacts {
                privacy_email: c.email.clone(),
                dpo_email: None,
                postal: c.postal.clone(),
                web_form: None,
            },
            source: Source {
                url: format!("https://haveibeenpwned.com/Breach/{breach}"),
                retrieved: today,
            },
            identity: Identity::default(),
            search: None,
            behaviour: Behaviour::default(),
            supervisory_authority: None,
            notes: None,
            last_verified: today,
        })
    }

    // ------------------------------------------------------------ letters

    /// What letters say about the leak, in `lang`.
    fn leak_ctx(&self, l: &Leak, b: Option<&Breach>, lang: &str) -> serde_json::Value {
        let date = b
            .and_then(Breach::breach_day)
            .and_then(|d| d.and_hms_opt(12, 0, 0))
            .map(|d| fmt_date(d.and_utc(), lang));
        json!({
            "name": l.breach,
            "title": b.map(|b| b.title.clone()).unwrap_or_else(|| l.breach.clone()),
            "domain": b.map(|b| b.domain.clone()).unwrap_or_default(),
            "date": date,
            "data_classes": b
                .map(|b| b.data_classes.iter().map(|c| leaks::class_label(c, lang)).collect::<Vec<_>>())
                .unwrap_or_default(),
            "url": format!("https://haveibeenpwned.com/Breach/{}", l.breach),
            "confirmed": l.confirmed,
            "source": l.source.as_str(),
            // The address HIBP found in the leak (it is the person's own).
            "email": (l.source == LeakSource::HibpAccount).then(|| l.matched.clone()),
        })
    }

    /// Leak context for a follow-up letter of a leak case (complaint).
    pub(super) fn leak_letter_ctx(&self, parent: &Request, lang: &str) -> Result<serde_json::Value> {
        let l = self.leak_of_case(parent)?;
        let list = self.breach_list()?;
        Ok(self.leak_ctx(&l, list.as_ref().and_then(|x| x.get(&l.breach)), lang))
    }

    fn leak_of_case(&self, parent: &Request) -> Result<Leak> {
        self.store
            .leaks(Some(&parent.profile_id))?
            .into_iter()
            .find(|l| l.case_id.as_deref() == Some(parent.id.as_str()))
            .ok_or_else(|| {
                Error::Policy(Msg::new(
                    "notLeakCase",
                    [parent.reference.clone()],
                    format!("{} is not a request about a data leak", parent.reference),
                ))
            })
    }

    /// A letter saying "my data were in the leak" needs that to be on record.
    pub(super) fn confirmed_leak_of_case(&self, parent: &Request) -> Result<Leak> {
        let l = self.leak_of_case(parent)?;
        if !l.confirmed {
            return Err(Error::Policy(Msg::new(
                "leakNotConfirmed",
                [l.breach.clone()],
                format!(
                    "it is not on record that your data were in the leak {} – confirm it first (HIBP search or the company's answer)",
                    l.breach
                ),
            )));
        }
        Ok(l)
    }

    /// Draft the access request (Art. 15, optionally with erasure under Art. 17) to the
    /// company behind a leak. It becomes a case with the usual one-month deadline.
    pub fn draft_leak_request(&self, leak_id: &str, with_erasure: bool) -> Result<Request> {
        let mut l = self.store.leak(leak_id)?;
        let list = self.require_breach_list()?;
        let breach = list.get(&l.breach).ok_or_else(|| {
            Error::NotFound(Msg::new(
                "leakUnknown",
                [l.breach.clone()],
                format!(
                    "{} is not in the leak list – update it with `404me leaks update`",
                    l.breach
                ),
            ))
        })?;
        if !breach.has_controller() {
            return Err(Error::Policy(Msg::new(
                "leakNoCompany",
                [l.breach.clone()],
                format!("{} names no company to write to (e.g. a spam or combo list)", l.breach),
            )));
        }
        let p = self.store.profile(&l.profile_id)?;
        let broker_id = format!("{LEAK_PREFIX}{}", l.breach);
        let b = self.broker(&broker_id)?;
        self.check_may_create(&p.id, &broker_id)?;
        let reference = new_reference();
        let now = Utc::now();
        let deadline = deadlines::response_deadline(now);
        let lang = self.letter_language(&p, &b);
        let letter = self.render(
            &p,
            &b,
            RequestKind::LeakAccess.as_str(),
            &lang,
            json!({
                "request": {"ref": reference, "deadline": fmt_date(deadline, &lang)},
                "leak": self.leak_ctx(&l, Some(breach), &lang),
                "with_erasure": with_erasure,
            }),
        )?;
        let (channel, recipient) = Self::channel_for(&b);
        let r = Request {
            id: new_id(),
            reference,
            profile_id: p.id.clone(),
            broker_id,
            kind: RequestKind::LeakAccess,
            channel,
            status: Status::Draft,
            subject: letter.subject,
            body: letter.body,
            recipient,
            created_at: now,
            sent_at: None,
            message_id: None,
            deadline_at: None,
            extended_until: None,
            parent_id: None,
            status_changed_at: now,
        };
        self.store.insert_request(&r)?;
        self.store.log(
            &r.id,
            "created",
            json!({"kind": r.kind.as_str(), "channel": channel.as_str(), "leak": l.breach}),
        )?;
        l.case_id = Some(r.id.clone());
        self.store.save_leak(&l)?;
        Ok(r)
    }

    /// Draft a claim for compensation (Art. 82 GDPR) to the company behind a confirmed
    /// leak, after the access request went out. `amount_eur`: the sum the person asks
    /// for; without it the company is asked for an offer. `impact`: the consequences in
    /// the person's own words (time spent, phishing, worry), which strengthen the claim.
    pub fn draft_leak_damages(&self, leak_id: &str, amount_eur: Option<u32>, impact: Option<&str>) -> Result<Request> {
        let l = self.store.leak(leak_id)?;
        let p = self.store.profile(&l.profile_id)?;
        if p.agent.is_some() {
            // Claiming money for someone else can be a legal service under the RDG.
            return Err(Error::Policy(Msg::code(
                "damagesOwnClaim",
                "a damages claim for someone else can be a legal service (German RDG) – the person sends it themselves or gets advice",
            )));
        }
        let case_id = l.case_id.clone().ok_or_else(|| {
            Error::Policy(Msg::code(
                "leakNoRequest",
                "send the access request about this leak first; its answer shows what was affected",
            ))
        })?;
        let parent = self.store.request(&case_id)?;
        Self::require_sent(&parent)?;
        self.confirmed_leak_of_case(&parent)?;
        if amount_eur == Some(0) {
            return Err(Error::Invalid(Msg::code(
                "amountZero",
                "the amount must be more than 0",
            )));
        }
        let b = self.broker(&parent.broker_id)?;
        let lang = self.letter_language(&p, &b);
        let list = self.breach_list()?;
        let reply_by = Utc::now()
            .checked_add_days(Days::new(DAMAGES_REPLY_DAYS))
            .unwrap_or_else(Utc::now);
        let mut ctx = self.parent_ctx(&parent, &lang);
        ctx["leak"] = self.leak_ctx(&l, list.as_ref().and_then(|x| x.get(&l.breach)), &lang);
        ctx["amount"] = json!(amount_eur);
        let impact = impact.map(str::trim).filter(|s| !s.is_empty());
        if impact.is_some_and(|s| s.chars().count() > MAX_IMPACT_CHARS) {
            return Err(Error::Invalid(Msg::code(
                "impactTooLong",
                "the description of the consequences is too long (at most 2000 characters)",
            )));
        }
        ctx["impact"] = json!(impact);
        ctx["reply_by"] = json!(fmt_date(reply_by, &lang));
        let letter = self.render(&p, &b, RequestKind::LeakDamages.as_str(), &lang, ctx)?;
        self.child_letter(
            &parent,
            RequestKind::LeakDamages,
            letter,
            parent.recipient.clone(),
            parent.channel,
            None,
        )
    }
}
