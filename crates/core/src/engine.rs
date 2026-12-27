//! High-level operations used by the CLI and the desktop app.
//!
//! Every rule derived from the legal analysis (docs/legal/LEGAL-FRAMEWORK.md) is
//! enforced here, so that no front end can bypass it.

use std::borrow::Cow;
use std::collections::HashSet;
use std::path::PathBuf;

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::catalog::{Broker, Catalog};
use crate::classify::{ReplyClass, classify};
use crate::dashboard::{self, BrokerRow, Dashboard, FeedItem, HistoryPoint, ListingState, Outcome};
use crate::dossier;
use crate::error::{Error, Msg, Result};
use crate::i18n::{fmt_date, t, tf};
use crate::mail::{self, MailConfig, OutgoingMail};
use crate::model::{Channel, Profile, Request, RequestKind, Status, deadlines, new_id, new_reference};
use crate::paths::Paths;
use crate::search::{self, SearchOutcome};
use crate::secrets;
use crate::store::{Evidence, Finding, Store};
use crate::templates::{Letter, Templates};

mod leak_ops;
mod leak_search_ops;
pub use leak_ops::{LEAK_PREFIX, LeakCheck, LeakView, PreparedHibp, PreparedMailboxScan, StepView};
pub use leak_search_ops::{LeakSearchStatus, PreparedServicePickup, PreparedXon, ServicePickup};

pub struct Engine {
    pub store: Store,
    pub catalog: Catalog,
    pub templates: Templates,
    pub paths: Paths,
    /// Network operations in flight ("send:<id>", "sync"). The app runs the
    /// network part without holding its database lock; this set keeps a draft
    /// from being sent twice and the hourly limit exact meanwhile.
    busy: std::sync::Mutex<HashSet<String>>,
}

/// A mail ready to go out: built under the database lock, delivered without it.
pub struct PreparedSend {
    pub request: Request,
    cfg: MailConfig,
    password: String,
    msg: lettre::Message,
    message_id: String,
}

/// What an IMAP sync needs; built under the lock, fetched without it.
pub struct PreparedSync {
    cfg: MailConfig,
    password: String,
    since: DateTime<Utc>,
    seen: HashSet<u32>,
    uid_validity: Option<u32>,
    filter: mail::ReplyFilter,
}

/// A search ready to run without the database.
pub struct PreparedSearch {
    profile: Profile,
    broker: Broker,
    opted_in: bool,
}

/// A site the search module knows, for the settings (M1.11).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchSite {
    pub broker_id: String,
    pub name: String,
    /// Cleared by the catalog maintainers (terms and robots.txt allow it): on by default.
    pub cleared: bool,
    /// Switched on by the user for a site that is not cleared.
    pub opted_in: bool,
}

/// A downloaded and signature-checked catalog, not yet applied.
pub struct FetchedCatalog {
    json: Vec<u8>,
    sig: String,
    catalog: Catalog,
}

/// Options for a new primary request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CreateOptions {
    /// Add an Art. 15 access request to the bundle.
    #[serde(default)]
    pub with_access: bool,
    /// Access-only request instead of the bundle.
    #[serde(default)]
    pub access_only: bool,
    /// The person's own grounds relating to their particular situation (Art. 21(1) GDPR).
    /// Only with them does the bundle add an objection under Art. 21(1) and ask for
    /// restriction while it is assessed (Art. 18(1)(d)); without them it objects under
    /// Art. 21(2) only, which needs no grounds.
    #[serde(default)]
    pub objection_reasons: Option<String>,
}

/// Longest web address stored for a finding (security arena A2).
const MAX_URL_LEN: usize = 2000;

/// Created drafts and (broker id, reason) for skipped brokers.
pub type CreateManyResult = (Vec<Request>, Vec<(String, Msg)>);

/// What `tick` did.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TickReport {
    pub overdue: Vec<String>,
    pub reminders_drafted: Vec<String>,
    pub complaints_drafted: Vec<String>,
    pub authority_silent: Vec<String>,
    /// Removed / not-listed cases whose re-check is due (search again).
    #[serde(default)]
    pub recheck_due: Vec<String>,
    /// Cases whose next step could not be prepared; all other cases were processed.
    #[serde(default)]
    pub failed: Vec<TickFailure>,
}

/// Why one case was skipped (`code` and `args` as in [`Msg`], `text` in English).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TickFailure {
    pub reference: String,
    /// Kind of error (`Error::kind`).
    pub kind: String,
    pub code: Option<String>,
    pub args: Vec<String>,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncedReply {
    pub reference: String,
    pub broker_id: String,
    pub from: String,
    pub subject: String,
    pub suggestion: ReplyClass,
    /// `Some("senderUnknown")` or `Some("senderUnverified")` when the sender check failed
    /// (security review R19). A hint only: the reply is kept, the user decides.
    #[serde(default)]
    pub sender_warning: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaseSummary {
    pub case: Request,
    pub broker_name: String,
    pub next_step: String,
    pub due: Option<DateTime<Utc>>,
}

impl Engine {
    /// Open the encrypted store at the default location (creates it on first run).
    pub fn open_default(create: bool) -> Result<Self> {
        let paths = Paths::resolve()?;
        Self::open(paths, create)
    }

    pub fn open(paths: Paths, create: bool) -> Result<Self> {
        if !create && !paths.db().exists() {
            return Err(Error::NotFound(Msg::code(
                "notReady",
                "no 404ME data found – run `404me init` first",
            )));
        }
        paths.ensure()?;
        let key = secrets::database_key(create)?;
        let store = Store::open(&paths.db(), &key)?;
        Self::with_store(store, paths)
    }

    /// Assemble from explicit parts (tests, embedding).
    pub fn with_parts(store: Store, catalog: Catalog, paths: Paths) -> Result<Self> {
        paths.ensure()?;
        Ok(Self {
            store,
            catalog,
            templates: Templates::new()?,
            paths,
            busy: Default::default(),
        })
    }

    pub fn with_store(store: Store, paths: Paths) -> Result<Self> {
        let catalog = load_catalog(&paths)?;
        Ok(Self {
            store,
            catalog,
            templates: Templates::new()?,
            paths,
            busy: Default::default(),
        })
    }

    // ------------------------------------------------------------ settings

    pub fn mail_config(&self) -> Result<Option<MailConfig>> {
        self.store
            .setting("mail")?
            .map(|s| Ok(serde_json::from_str(&s)?))
            .transpose()
    }

    /// A stored password is only used for the server it was entered for: when
    /// the SMTP or IMAP host changes, the matching password must be entered
    /// again, so a changed setting cannot send it elsewhere (security review L6).
    pub fn check_host_change(
        &self,
        cfg: &MailConfig,
        smtp_password_given: bool,
        imap_password_given: bool,
    ) -> Result<()> {
        let refuse = || {
            Err(Error::Invalid(Msg::code(
                "passwordForNewHost",
                "the mail server or user name changed – please enter the password again",
            )))
        };
        let Some(old) = self.mail_config()? else {
            // No saved account, so no known host: a password left in the keychain
            // (e.g. from an earlier installation) must not go to whatever host is
            // entered now. Without a keychain (CI, headless) there is nothing to protect.
            let stored = |name: String| secrets::get(&name).ok().flatten().is_some();
            if (!smtp_password_given && stored(secrets::smtp_password_name(&cfg.username)))
                || (cfg.imap_host.is_some()
                    && !imap_password_given
                    && stored(secrets::imap_password_name(&cfg.username)))
            {
                return refuse();
            }
            return Ok(());
        };
        let same = |a: &str, b: &str| a.trim().eq_ignore_ascii_case(b.trim());
        let smtp_moved = !same(&old.smtp_host, &cfg.smtp_host) || !same(&old.username, &cfg.username);
        let imap_moved = match (&old.imap_host, &cfg.imap_host) {
            (Some(a), Some(b)) => !same(a, b) || !same(&old.username, &cfg.username),
            (None, Some(_)) => true,
            _ => false,
        };
        if (smtp_moved && !smtp_password_given) || (imap_moved && !imap_password_given) {
            return refuse();
        }
        Ok(())
    }

    /// Save the account. Callers check [`check_host_change`](Self::check_host_change)
    /// first. When the user name changes, the passwords stored for the old name are
    /// removed from the keychain, so they cannot follow a later change back.
    pub fn set_mail_config(&self, cfg: &MailConfig, password: Option<&str>) -> Result<()> {
        if let Some(old) = self.mail_config()?
            && !old.username.trim().eq_ignore_ascii_case(cfg.username.trim())
        {
            secrets::delete(&secrets::smtp_password_name(&old.username))?;
            secrets::delete(&secrets::imap_password_name(&old.username))?;
        }
        if let Some(pw) = password {
            secrets::set(&secrets::smtp_password_name(&cfg.username), pw)?;
        }
        self.store.set_setting("mail", &serde_json::to_string(cfg)?)
    }

    fn mail_password(&self, cfg: &MailConfig) -> Result<String> {
        if let Ok(pw) = std::env::var("FOUR04ME_SMTP_PASSWORD") {
            return Ok(pw);
        }
        secrets::get(&secrets::smtp_password_name(&cfg.username))?.ok_or_else(|| {
            Error::Secret(Msg::code(
                "noMailPassword",
                "no mail password stored – run `404me mail setup`",
            ))
        })
    }

    /// IMAP password: its own entry, else the SMTP password (same account).
    fn imap_password(&self, cfg: &MailConfig) -> Result<String> {
        match std::env::var("FOUR04ME_IMAP_PASSWORD") {
            Ok(p) => Ok(p),
            Err(_) => secrets::get(&secrets::imap_password_name(&cfg.username))?
                .map(Ok)
                .unwrap_or_else(|| self.mail_password(cfg)),
        }
    }

    // ------------------------------------------------------------ profiles

    pub fn add_profile(&self, mut p: Profile) -> Result<Profile> {
        if p.id.is_empty() {
            p.id = new_id();
        }
        p.country = p.country.to_uppercase();
        p.region = p.region.map(|r| r.trim().to_uppercase()).filter(|r| !r.is_empty());
        // Complaints go to the authority of the person's federal state (Germany):
        // without it, 404ME could not name the right authority (B2 round 1, P1).
        if self.catalog.region_needed(&p.country, p.region.as_deref()) {
            return Err(Error::Invalid(Msg::new(
                "regionNeeded",
                [p.country.clone()],
                format!(
                    "region needed: complaints in {} go to the authority of the federal state or region; set it in the profile",
                    p.country
                ),
            )));
        }
        self.store.save_profile(&p)?;
        Ok(p)
    }

    // ------------------------------------------------------------ requests

    /// A broker from the catalog, or – for `leak:<name>` – the company behind a data
    /// leak as the person entered it.
    pub fn broker(&self, id: &str) -> Result<Cow<'_, Broker>> {
        if let Some(b) = self.catalog.broker(id) {
            return Ok(Cow::Borrowed(b));
        }
        if let Some(name) = id.strip_prefix(LEAK_PREFIX) {
            return self.leak_broker(name).map(Cow::Owned);
        }
        Err(Error::NotFound(format!("broker {id}").into()))
    }

    /// Display name of a case's recipient (broker or leaking company).
    pub fn broker_name(&self, id: &str) -> String {
        self.broker(id)
            .map(|b| b.name.clone())
            .unwrap_or_else(|_| id.to_string())
    }

    /// Anti-abuse rule: one open case per person and broker; a new case only after
    /// completion plus a recorded re-finding (Art. 12(5) GDPR, CJEU C-526/24).
    pub fn check_may_create(&self, profile_id: &str, broker_id: &str) -> Result<()> {
        let cases = self.store.cases(profile_id, broker_id)?;
        let Some(last) = cases.iter().rfind(|c| c.kind.is_primary()) else {
            return Ok(());
        };
        match last.status {
            Status::Refound => Ok(()),
            Status::Escalated => Err(Error::Policy(Msg::new(
                "caseEscalated",
                [last.reference.clone()],
                format!(
                    "case {} was handed over for individual advice; open a new case only after that has concluded",
                    last.reference
                ),
            ))),
            s if s.is_open() => Err(Error::Policy(Msg::new(
                "caseStillOpen",
                [last.reference.clone(), s.as_str().to_string()],
                format!(
                    "case {} with this broker is still open ({}) – no duplicate requests",
                    last.reference,
                    s.label("en")
                ),
            ))),
            _ => Err(Error::Policy(Msg::new(
                "caseCompleted",
                [last.reference.clone()],
                format!(
                    "case {} was completed; a new request is only allowed after the data has been found again (`404me found`)",
                    last.reference
                ),
            ))),
        }
    }

    fn base_context(&self, p: &Profile, b: &Broker) -> serde_json::Value {
        json!({
            "profile": {
                "full_name": p.full_name,
                "primary_address": p.address,
                "previous_addresses": p.previous_addresses,
                "emails": p.emails,
                "phones": p.phones,
                "birthdate": p.birthdate,
            },
            "broker": {
                "name": b.name,
                // The mandate writes "name, postal": drop the name when the address repeats it.
                "postal": postal_without_name(&b.name, b.contacts.postal.as_deref().unwrap_or_default()),
                "credit_agency": b.is_credit_agency(),
                "publishes": b.publishes(),
                "matching_fields": b.identity.matching_fields,
            },
            "mandate": p.agent.is_some(),
            "agent": p.agent,
        })
    }

    fn sender(&self, p: &Profile) -> Result<(String, String)> {
        let cfg = self.mail_config()?;
        if let Some(a) = &p.agent {
            return Ok((a.name.clone(), a.email.clone()));
        }
        let email = cfg
            .as_ref()
            .map(|c| c.from_email.clone())
            .or_else(|| p.emails.first().cloned())
            .unwrap_or_default();
        Ok((p.full_name.clone(), email))
    }

    /// Language of letters from this profile to this broker.
    pub fn letter_language(&self, p: &Profile, b: &Broker) -> String {
        p.letter_language_for(&b.jurisdiction)
    }

    /// Language a stored letter was written in (letters to the broker follow the broker's
    /// country; complaints and mandates the person's own country).
    pub fn language_of(&self, r: &Request) -> Result<String> {
        let p = self.store.profile(&r.profile_id)?;
        Ok(match (r.kind, self.broker(&r.broker_id).ok()) {
            (RequestKind::Complaint, _) => crate::i18n::letter_language_for(&p.country).to_string(),
            (RequestKind::Mandate, _) | (_, None) => p.letter_language_for(&p.country),
            (_, Some(b)) => self.letter_language(&p, &b),
        })
    }

    fn render(&self, p: &Profile, b: &Broker, kind: &str, lang: &str, extra: serde_json::Value) -> Result<Letter> {
        let mut ctx = self.base_context(p, b);
        let (name, email) = self.sender(p)?;
        ctx["sender"] = json!({"name": name, "email": email});
        if let (Some(obj), Some(ext)) = (ctx.as_object_mut(), extra.as_object()) {
            for (k, v) in ext {
                obj.insert(k.clone(), v.clone());
            }
        }
        self.templates.render(lang, kind, ctx)
    }

    /// Create a draft primary request (bundle or access) for one broker.
    pub fn create_request(&self, profile_id: &str, broker_id: &str, opts: &CreateOptions) -> Result<Request> {
        let p = self.store.profile(profile_id)?;
        let b = self.broker(broker_id)?;
        let b: &Broker = &b;
        self.check_may_create(profile_id, broker_id)?;
        let kind = if opts.access_only {
            RequestKind::Access
        } else {
            RequestKind::Bundle
        };
        let reference = new_reference();
        let now = Utc::now();
        // The letter states the deadline counted from today; it is recomputed on sending.
        let deadline = deadlines::response_deadline(now);
        let lang = self.letter_language(&p, b);
        let letter = self.render(
            &p,
            b,
            kind.as_str(),
            &lang,
            json!({
                "request": {"ref": reference, "deadline": fmt_date(deadline, &lang)},
                "with_access": opts.with_access,
                "objection_reasons": opts
                    .objection_reasons
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty()),
            }),
        )?;
        let (channel, recipient) = Self::channel_for(b);
        let r = Request {
            id: new_id(),
            reference,
            profile_id: p.id.clone(),
            broker_id: b.id.clone(),
            kind,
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
            json!({"kind": kind.as_str(), "channel": channel.as_str()}),
        )?;
        Ok(r)
    }

    /// Create drafts for many brokers; skips those blocked by the anti-abuse rule.
    pub fn create_many(
        &self,
        profile_id: &str,
        broker_ids: &[String],
        opts: &CreateOptions,
    ) -> Result<CreateManyResult> {
        let mut ok = Vec::new();
        let mut skipped = Vec::new();
        for id in broker_ids {
            match self.create_request(profile_id, id, opts) {
                Ok(r) => ok.push(r),
                Err(Error::Policy(m)) => skipped.push((id.clone(), m)),
                Err(Error::NotFound(_)) if self.catalog.broker(id).is_none() => {
                    skipped.push((id.clone(), format!("unknown broker id {id} – see the catalog").into()))
                }
                Err(Error::NotFound(m)) => skipped.push((id.clone(), m)),
                Err(e) => return Err(e),
            }
        }
        Ok((ok, skipped))
    }

    /// Generate the written mandate for represented profiles.
    pub fn mandate_text(
        &self,
        profile_id: &str,
        broker_id: &str,
        with_access: bool,
        valid_until: &str,
    ) -> Result<Letter> {
        let p = self.store.profile(profile_id)?;
        if p.agent.is_none() {
            return Err(Error::Invalid(Msg::code(
                "noAgent",
                "this profile has no agent – no mandate needed",
            )));
        }
        let b = self.broker(broker_id)?;
        let b: &Broker = &b;
        // Signed by the person: in the language of their country, not the broker's.
        let lang = p.letter_language_for(&p.country);
        // The letter to a credit agency always asks for access, so its mandate covers it.
        let with_access = with_access || b.is_credit_agency();
        self.render(
            &p,
            b,
            "mandate",
            &lang,
            json!({"with_access": with_access, "valid_until": valid_until}),
        )
    }

    fn sent_count_last_hour(&self) -> Result<usize> {
        let since = Utc::now() - Duration::hours(1);
        Ok(self
            .store
            .requests()?
            .iter()
            .filter(|r| r.channel == Channel::Smtp && r.sent_at.is_some_and(|t| t > since))
            .count())
    }

    fn store_evidence(&self, request_id: &str, kind: &str, file_name: &str, bytes: &[u8]) -> Result<Evidence> {
        let rel = PathBuf::from(request_id).join(safe_file_name(file_name));
        let e = Evidence {
            id: new_id(),
            request_id: request_id.to_string(),
            kind: kind.to_string(),
            path: rel.to_string_lossy().to_string(),
            sha256: hex::encode(Sha256::digest(bytes)),
            at: Utc::now(),
        };
        self.store.add_evidence(&e, bytes)?;
        Ok(e)
    }

    /// A draft states the deadline counted from the day its text leaves 404ME
    /// (shown, exported, sent). Restate it for `at`. Sent letters are never changed.
    fn refresh_deadline_text(&self, r: &mut Request, at: DateTime<Utc>) -> Result<bool> {
        if !r.kind.is_primary() || r.status != Status::Draft {
            return Ok(false);
        }
        let p = self.store.profile(&r.profile_id)?;
        let lang = self.letter_language(&p, &*self.broker(&r.broker_id)?);
        let new = fmt_date(deadlines::response_deadline(at), &lang);
        // Only the date in the deadline sentence: the same date may also stand in the
        // user's own words (RC/2). The sentence follows after them, so the last match counts.
        let is_date = |old: &str| {
            old.bytes()
                .zip(new.bytes())
                .all(|(o, n)| if n.is_ascii_digit() { o.is_ascii_digit() } else { o == n })
        };
        let place = deadline_phrases(&lang).iter().find_map(|phrase| {
            let start = r.body.rfind(phrase)? + phrase.len();
            let range = start..start + new.len();
            r.body.get(range.clone()).filter(|old| is_date(old)).map(|_| range)
        });
        let Some(range) = place else {
            return Ok(false);
        };
        if r.body[range.clone()] == new {
            return Ok(false);
        }
        r.body.replace_range(range, &new);
        Ok(true)
    }

    /// Bring a draft's deadline text up to today before it is shown, printed or copied.
    pub fn refresh_draft(&self, request_id: &str) -> Result<Request> {
        let mut r = self.store.request(request_id)?;
        // An exported .eml may already be on its way: the record keeps the text that was
        // exported. Exporting or sending again restates the deadline.
        if r.channel == Channel::Draft && self.exported_eml(&r).exists() {
            return Ok(r);
        }
        if self.refresh_deadline_text(&mut r, Utc::now())? {
            self.store.update_request(&r)?;
        }
        Ok(r)
    }

    fn exported_eml(&self, r: &Request) -> PathBuf {
        self.paths.outbox_dir().join(format!("{}.eml", r.reference))
    }

    /// Record sending. The letter text stays exactly as it was sent or handed out.
    fn mark_sent(&self, r: &mut Request, channel: Channel, at: DateTime<Utc>) -> Result<()> {
        r.channel = channel;
        r.sent_at = Some(at);
        if r.kind.is_primary() {
            r.deadline_at = Some(deadlines::response_deadline(at));
            self.set_status_inner(r, Status::Sent)?;
        } else {
            r.status = Status::Sent;
            r.status_changed_at = at;
        }
        self.store.update_request(r)?;
        self.store
            .log(&r.id, "sent", json!({"channel": channel.as_str(), "to": r.recipient}))?;
        Ok(())
    }

    fn busy(&self) -> std::sync::MutexGuard<'_, HashSet<String>> {
        self.busy.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Send a draft through SMTP. Respects the hourly limit.
    pub fn send(&self, request_id: &str) -> Result<Request> {
        let p = self.prepare_send(request_id)?;
        let delivered = Self::deliver(&p);
        self.finish_send(p, delivered)
    }

    /// First part of [`send`](Self::send): checks and builds the mail. Must be
    /// followed by [`finish_send`](Self::finish_send), also when delivery fails.
    pub fn prepare_send(&self, request_id: &str) -> Result<PreparedSend> {
        let mut r = self.store.request(request_id)?;
        if r.status != Status::Draft {
            return Err(Error::Policy(Msg::new(
                "alreadySent",
                [r.reference.clone()],
                format!("{} was already sent", r.reference),
            )));
        }
        self.require_current(&r)?;
        let key = format!("send:{}", r.id);
        if self.busy().contains(&key) {
            return Err(Error::Policy(Msg::new(
                "beingSent",
                [r.reference.clone()],
                format!("{} is being sent", r.reference),
            )));
        }
        let cfg = self.mail_config()?.ok_or_else(|| {
            Error::Invalid(Msg::code(
                "noMailAccount",
                "no mail account configured – run `404me mail setup`",
            ))
        })?;
        let in_flight = self.busy().iter().filter(|k| k.starts_with("send:")).count();
        if self.sent_count_last_hour()? + in_flight >= cfg.max_per_hour as usize {
            return Err(Error::Policy(Msg::new(
                "hourlyLimit",
                [cfg.max_per_hour.to_string()],
                format!("hourly limit of {} mails reached – try again later", cfg.max_per_hour),
            )));
        }
        let to = r.recipient.clone().filter(|t| t.contains('@')).ok_or_else(|| {
            Error::Invalid(Msg::new(
                "noRecipient",
                [r.reference.clone()],
                format!("{} has no email recipient – use a letter or the web form", r.reference),
            ))
        })?;
        self.refresh_deadline_text(&mut r, Utc::now())?;
        let mid = mail::message_id(&cfg.from_email, &r.reference);
        let parent_mid = match &r.parent_id {
            Some(pid) => self.store.request(pid)?.message_id,
            None => None,
        };
        let msg = mail::build(
            &cfg,
            &OutgoingMail {
                to: &to,
                subject: &r.subject,
                body: &r.body,
                message_id: &mid,
                in_reply_to: parent_mid.as_deref(),
            },
        )?;
        let password = self.mail_password(&cfg)?;
        if !self.busy().insert(key) {
            return Err(Error::Policy(Msg::new(
                "beingSent",
                [r.reference.clone()],
                format!("{} is being sent", r.reference),
            )));
        }
        Ok(PreparedSend {
            request: r,
            cfg,
            password,
            msg,
            message_id: mid,
        })
    }

    /// Network part of sending; needs no database.
    pub fn deliver(p: &PreparedSend) -> Result<()> {
        mail::send_smtp(&p.cfg, &p.password, &p.msg)
    }

    /// Last part of sending: records the mail as evidence and marks it sent.
    pub fn finish_send(&self, p: PreparedSend, delivered: Result<()>) -> Result<Request> {
        self.busy().remove(&format!("send:{}", p.request.id));
        delivered?;
        let mut r = p.request;
        r.message_id = Some(p.message_id);
        self.store_evidence(&r.id, "mail_sent", &format!("{}.eml", r.reference), &p.msg.formatted())?;
        self.mark_sent(&mut r, Channel::Smtp, Utc::now())?;
        Ok(r)
    }

    /// Write a draft as .eml into the outbox; the user sends it from their mail program
    /// and then confirms with `mark_sent_manually`.
    /// Export a letter or web-form case as plain text to print or to copy into the
    /// form (#36): recipient (postal address, or the form's web address), subject and
    /// letter. Mail cases are exported as .eml with [`Engine::export_eml`].
    pub fn export_text(&self, request_id: &str) -> Result<PathBuf> {
        let mut r = self.store.request(request_id)?;
        if r.status == Status::Draft {
            self.require_current(&r)?;
        }
        self.refresh_deadline_text(&mut r, Utc::now())?;
        self.store.update_request(&r)?;
        let to = r.recipient.clone().unwrap_or_default();
        let content = format!("{}\n\n{}\n\n{}", to.trim(), r.subject, r.body);
        let path = self.paths.outbox_dir().join(format!("{}.txt", r.reference));
        std::fs::write(&path, content)?;
        Ok(path)
    }

    pub fn export_eml(&self, request_id: &str) -> Result<PathBuf> {
        let mut r = self.store.request(request_id)?;
        if r.status == Status::Draft {
            self.require_current(&r)?;
        }
        let profile = self.store.profile(&r.profile_id)?;
        let (from_name, sender_email) = self.sender(&profile)?;
        // A representative writes from their own address, as the letter says (its
        // signature and "represented by" block carry the agent's email); the From line
        // must not pair the agent's name with the person's or the account's address.
        let agent_writes = profile.agent.as_ref().is_some_and(|a| a.email.contains('@'));
        let from = if agent_writes {
            sender_email
        } else {
            self.mail_config()?
                .map(|c| c.from_email)
                .or_else(|| profile.emails.first().cloned())
                .unwrap_or_else(|| "absender@example.invalid".into())
        };
        let cfg = MailConfig {
            from_name,
            from_email: from.clone(),
            smtp_host: String::new(),
            smtp_port: 0,
            smtp_security: mail::Security::Starttls,
            username: String::new(),
            imap_host: None,
            imap_port: 993,
            max_per_hour: 20,
        };
        let to = r
            .recipient
            .clone()
            .filter(|t| t.contains('@'))
            .ok_or_else(|| Error::Invalid(Msg::code("noRecipientPlain", "no email recipient")))?;
        self.refresh_deadline_text(&mut r, Utc::now())?;
        self.store.update_request(&r)?;
        let mid = r
            .message_id
            .clone()
            .unwrap_or_else(|| mail::message_id(&from, &r.reference));
        let msg = mail::build(
            &cfg,
            &OutgoingMail {
                to: &to,
                subject: &r.subject,
                body: &r.body,
                message_id: &mid,
                in_reply_to: None,
            },
        )?;
        let path = self.paths.outbox_dir().join(format!("{}.eml", r.reference));
        std::fs::write(&path, msg.formatted())?;
        if r.message_id.is_none() {
            r.message_id = Some(mid);
            r.channel = Channel::Draft;
            self.store.update_request(&r)?;
        }
        Ok(path)
    }

    /// The user sent the request themselves (draft, letter, web form).
    pub fn mark_sent_manually(
        &self,
        request_id: &str,
        channel: Channel,
        at: Option<DateTime<Utc>>,
        note: Option<&str>,
    ) -> Result<Request> {
        let mut r = self.store.request(request_id)?;
        if r.status != Status::Draft {
            return Err(Error::Policy(Msg::new(
                "alreadySent",
                [r.reference.clone()],
                format!("{} was already sent", r.reference),
            )));
        }
        let at = at.unwrap_or_else(Utc::now);
        // A send date in the future would set a wrong deadline that cannot be corrected
        // afterwards (B2 round 1, P3).
        if deadlines::later_day(at, Utc::now()) {
            return Err(Error::Invalid(Msg::code(
                "sentInFuture",
                "the send date lies in the future",
            )));
        }
        // A letter or form text handed out on `at` states the deadline from that day,
        // as the stored deadline does, so letter and reminder agree (#34). An exported
        // .eml (channel "draft") went out exactly as exported and is kept as it is.
        if channel != Channel::Draft || !self.exported_eml(&r).exists() {
            self.refresh_deadline_text(&mut r, at)?;
        }
        self.mark_sent(&mut r, channel, at)?;
        // Keep the .eml the user sent from their own mail program as evidence.
        let eml = self.paths.outbox_dir().join(format!("{}.eml", r.reference));
        if channel == Channel::Draft && eml.exists() {
            let bytes = std::fs::read(&eml)?;
            self.store_evidence(&r.id, "mail_sent", &format!("{}.eml", r.reference), &bytes)?;
        }
        if let Some(n) = note {
            self.store.log(&r.id, "note", json!({"text": n}))?;
        }
        Ok(r)
    }

    fn set_status_inner(&self, r: &mut Request, to: Status) -> Result<()> {
        if r.status == to {
            return Ok(());
        }
        if !r.status.can_transition(to) {
            return Err(Error::Policy(Msg::new(
                "cannotChange",
                [
                    r.reference.clone(),
                    r.status.as_str().to_string(),
                    to.as_str().to_string(),
                ],
                format!(
                    "cannot change {} from {} to {}",
                    r.reference,
                    r.status.label("en"),
                    to.label("en")
                ),
            )));
        }
        let from = r.status;
        r.status = to;
        r.status_changed_at = Utc::now();
        let mut change = json!({"from": from.as_str(), "to": to.as_str()});
        if to == Status::Overdue {
            // The deadline that was missed; an extension may set another one later.
            change["deadline"] = json!(r.effective_deadline());
        }
        self.store.log(&r.id, "status", change)?;
        if to == Status::Completed {
            // How did it end? Taken from the latest classified reply; the user can change it.
            let last = self
                .store
                .events(&r.id)?
                .into_iter()
                .filter(|e| e.kind == "reply")
                .filter_map(|e| e.payload.get("suggestion").and_then(|v| v.as_str()).map(str::to_string))
                .rfind(|s| s == ReplyClass::NoData.as_str() || s == ReplyClass::Confirmed.as_str());
            let (outcome, source) = match last.as_deref() {
                Some("no_data") => (Outcome::NoData, "reply"),
                Some(_) => (Outcome::Deleted, "reply"),
                None => (Outcome::Deleted, "status"),
            };
            self.store
                .log(&r.id, "outcome", json!({"outcome": outcome.as_str(), "source": source}))?;
        }
        Ok(())
    }

    /// Correct how a completed case ended (deleted vs. broker holds no data).
    pub fn set_outcome(&self, case_id: &str, outcome: Outcome) -> Result<Request> {
        let r = self.store.request(case_id)?;
        if !r.kind.is_primary() || r.status != Status::Completed {
            return Err(Error::Invalid(Msg::code(
                "outcomeOnCompleted",
                "the outcome can only be set on a completed case",
            )));
        }
        self.store
            .log(&r.id, "outcome", json!({"outcome": outcome.as_str(), "source": "user"}))?;
        Ok(r)
    }

    /// Months after a deletion until 404ME reminds the user to search again (default 6).
    pub fn recheck_months(&self) -> Result<u32> {
        Ok(self
            .store
            .setting("recheck-months")?
            .and_then(|v| v.parse().ok())
            .filter(|m| (1..=24).contains(m))
            .unwrap_or(6))
    }

    pub fn set_recheck_months(&self, months: u32) -> Result<()> {
        if !(1..=24).contains(&months) {
            return Err(Error::Invalid(Msg::code(
                "recheckRange",
                "re-check interval must be 1 to 24 months",
            )));
        }
        self.store.set_setting("recheck-months", &months.to_string())
    }

    /// Change the status of a case (user decision).
    pub fn set_status(&self, request_id: &str, to: Status, note: Option<&str>) -> Result<Request> {
        let mut r = self.store.request(request_id)?;
        if !r.kind.is_primary() {
            return Err(Error::Invalid(Msg::code(
                "statusOnMain",
                "status is tracked on the main request of a case",
            )));
        }
        if r.status == Status::Draft && to == Status::Sent {
            return Err(Error::Policy(Msg::new(
                "draftNotSent",
                [r.reference.clone()],
                format!(
                    "{} is a draft – send it or record that you sent it yourself (`404me mark-sent`)",
                    r.reference
                ),
            )));
        }
        // "Overdue" only once the deadline has passed (security arena A3): otherwise the
        // history and a "no response" complaint would claim a missed deadline.
        if to == Status::Overdue
            && let Some(d) = r.effective_deadline()
            && !deadlines::passed(d, Utc::now())
        {
            return Err(Error::Policy(Msg::new(
                "notOverdueYet",
                [
                    r.reference.clone(),
                    d.with_timezone(&chrono::Local).format("%Y-%m-%d").to_string(),
                ],
                format!(
                    "the deadline of {} runs until {}",
                    r.reference,
                    d.with_timezone(&chrono::Local).format("%Y-%m-%d")
                ),
            )));
        }
        // "Found again" only with a recorded finding (security arena A1): it reopens new
        // requests to the broker (check_may_create) and cannot be undone.
        if to == Status::Refound
            && !self
                .store
                .findings(&r.profile_id, &r.broker_id)?
                .iter()
                .any(|f| f.after_request_id.as_deref() == Some(r.id.as_str()))
        {
            return Err(Error::Policy(Msg::new(
                "refoundNeedsFinding",
                [r.reference.clone()],
                format!("record where the data was found again for {} first", r.reference),
            )));
        }
        self.set_status_inner(&mut r, to)?;
        self.store.update_request(&r)?;
        if let Some(n) = note {
            self.store.log(&r.id, "note", json!({"text": n}))?;
        }
        Ok(r)
    }

    /// Broker announced an extension (Art. 12(3) sentence 2) — capped at three months.
    pub fn record_extension(&self, request_id: &str, until: DateTime<Utc>) -> Result<Request> {
        let mut r = self.store.request(request_id)?;
        let sent = r
            .sent_at
            .ok_or_else(|| Error::Invalid(Msg::code("notSentYet", "request not sent yet")))?;
        let max = deadlines::max_extension(sent);
        // An extension extends: a date before the normal deadline is a typo (P8).
        if let Some(d) = r.deadline_at
            && !deadlines::later_day(until, d)
        {
            return Err(Error::Invalid(Msg::new(
                "extensionTooEarly",
                [d.with_timezone(&chrono::Local).format("%Y-%m-%d").to_string()],
                format!(
                    "an extension must end after the deadline ({})",
                    d.with_timezone(&chrono::Local).format("%Y-%m-%d")
                ),
            )));
        }
        r.extended_until = Some(until.min(max));
        self.store.update_request(&r)?;
        self.store.log(
            &r.id,
            "extension",
            json!({"until": r.extended_until, "capped": until > max}),
        )?;
        self.settle_extension(&mut r)?;
        Ok(r)
    }

    /// Letters drafted before an extension was recorded state the old deadline: discard
    /// them and let the case wait for its answer again. An exported draft may already
    /// be on its way; it is kept, so that its sending can still be recorded, but cannot be
    /// sent or exported again (`require_current`). Also cleans up after 1.0.0-rc.1.
    fn settle_extension(&self, case: &mut Request) -> Result<()> {
        if case.extended_until.is_none() {
            return Ok(());
        }
        let mut current_complaint = false;
        for c in self.store.children(&case.id)? {
            if c.status != Status::Draft {
                continue;
            }
            if !self.is_outdated(case, &c)? {
                current_complaint |= c.kind == RequestKind::Complaint;
            } else if !self.was_exported(&c) {
                self.store.delete_request(&c.id)?;
            }
        }
        // Whatever step the old deadline had led to, the case waits for the new one, once
        // per extension. If that has passed as well, `tick` goes on from there.
        let extended = self.extension_recorded_at(case)?;
        let waits_again = extended.is_some_and(|at| case.status_changed_at <= at)
            && match case.status {
                Status::Overdue | Status::Reminded => true,
                Status::ComplaintDrafted => !current_complaint,
                _ => false,
            };
        if waits_again {
            let from = case.status;
            case.status = Status::Sent;
            case.status_changed_at = Utc::now();
            self.store.update_request(case)?;
            self.store.log(
                &case.id,
                "status",
                json!({"from": from.as_str(), "to": Status::Sent.as_str()}),
            )?;
        }
        Ok(())
    }

    fn was_exported(&self, r: &Request) -> bool {
        let eml = self.exported_eml(r);
        r.message_id.is_some() || eml.exists() || eml.with_extension("txt").exists()
    }

    /// When the latest extension of a case was recorded.
    fn extension_recorded_at(&self, case: &Request) -> Result<Option<DateTime<Utc>>> {
        Ok(self
            .store
            .events(&case.id)?
            .iter()
            .filter(|e| e.kind == "extension")
            .map(|e| e.at)
            .max())
    }

    /// A reminder, or a complaint about a missing answer, written before the latest
    /// extension. Complaints drafted before 1.0.0-rc.2 carry no reason: treated the same.
    fn is_outdated(&self, case: &Request, letter: &Request) -> Result<bool> {
        let about_deadline = match letter.kind {
            RequestKind::Reminder => true,
            RequestKind::Complaint => self
                .store
                .events(&case.id)?
                .iter()
                .rfind(|e| {
                    e.kind == "drafted"
                        && e.payload.get("reference").and_then(|v| v.as_str()) == Some(letter.reference.as_str())
                })
                .and_then(|e| {
                    e.payload
                        .get("reason")
                        .and_then(|v| v.as_str())
                        .map(|r| r == "no_response")
                })
                // Before 1.0.0-rc.2 without a reason: after a rejection, it is about that.
                .unwrap_or(!self.was_rejected(case)?),
            _ => false,
        };
        Ok(about_deadline
            && self
                .extension_recorded_at(case)?
                .is_some_and(|at| letter.created_at < at))
    }

    fn was_rejected(&self, case: &Request) -> Result<bool> {
        Ok(self.store.events(&case.id)?.iter().any(|e| {
            e.kind == "status" && e.payload.get("to").and_then(|v| v.as_str()) == Some(Status::Rejected.as_str())
        }))
    }

    /// No letter leaves 404ME that a recorded extension has made wrong.
    fn require_current(&self, letter: &Request) -> Result<()> {
        if let Some(pid) = &letter.parent_id
            && self.is_outdated(&self.store.request(pid)?, letter)?
        {
            return Err(Error::Policy(Msg::new(
                "draftOutdated",
                [letter.reference.clone()],
                format!(
                    "{} was written before the extension and states the old deadline",
                    letter.reference
                ),
            )));
        }
        Ok(())
    }

    fn child_letter(
        &self,
        parent: &Request,
        kind: RequestKind,
        letter: Letter,
        recipient: Option<String>,
        channel: Channel,
        reason: Option<&str>,
    ) -> Result<Request> {
        let now = Utc::now();
        let r = Request {
            id: new_id(),
            reference: new_reference(),
            profile_id: parent.profile_id.clone(),
            broker_id: parent.broker_id.clone(),
            kind,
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
            parent_id: Some(parent.id.clone()),
            status_changed_at: now,
        };
        self.store.insert_request(&r)?;
        self.store.log(
            &parent.id,
            "drafted",
            json!({"kind": kind.as_str(), "reference": r.reference, "reason": reason}),
        )?;
        Ok(r)
    }

    fn parent_ctx(&self, parent: &Request, lang: &str) -> serde_json::Value {
        json!({"parent": {
            "ref": parent.reference,
            "sent_date": parent.sent_at.map(|d| fmt_date(d, lang)).unwrap_or_default(),
            "deadline": parent.effective_deadline().map(|d| fmt_date(d, lang)).unwrap_or_default(),
            "extended": parent.extended_until.is_some(),
            "kind": parent.kind.as_str(),
            "body": parent.body,
        }})
    }

    /// Follow-up letters refer to a request that went out ("On … I sent you"): a case
    /// that was never sent (still a draft) gets none, or the letter would state
    /// something that did not happen.
    fn require_sent(parent: &Request) -> Result<()> {
        if parent.sent_at.is_some() && parent.status != Status::Draft {
            return Ok(());
        }
        Err(Error::Policy(Msg::new(
            "caseNotSent",
            [parent.reference.clone()],
            format!(
                "{} has not been sent yet – a follow-up letter would refer to a request that never left",
                parent.reference
            ),
        )))
    }

    /// The letter says the deadline has expired: only once it has (security arena A3).
    fn require_deadline_passed(parent: &Request) -> Result<()> {
        Self::require_sent(parent)?;
        match parent.effective_deadline() {
            Some(d) if deadlines::passed(d, Utc::now()) => Ok(()),
            d => {
                let d = d
                    .map(|d| d.with_timezone(&chrono::Local).format("%Y-%m-%d").to_string())
                    .unwrap_or_default();
                Err(Error::Policy(Msg::new(
                    "notOverdueYet",
                    [parent.reference.clone(), d.clone()],
                    format!("the deadline of {} runs until {d}", parent.reference),
                )))
            }
        }
    }

    /// A reminder states that the request was sent and that the deadline expired
    /// without a final answer: only for a sent case whose deadline has passed. An
    /// unsent reminder that is still correct is returned instead of a second one.
    pub fn draft_reminder(&self, case_id: &str) -> Result<Request> {
        let mut parent = self.store.request(case_id)?;
        self.settle_extension(&mut parent)?;
        Self::require_deadline_passed(&parent)?;
        let p = self.store.profile(&parent.profile_id)?;
        let b = self.broker(&parent.broker_id)?;
        let b: &Broker = &b;
        let lang = self.letter_language(&p, b);
        for c in self.store.children(&parent.id)?.into_iter().rev() {
            if c.kind == RequestKind::Reminder && c.status == Status::Draft && !self.is_outdated(&parent, &c)? {
                return Ok(c);
            }
        }
        let letter = self.render(&p, b, "reminder", &lang, self.parent_ctx(&parent, &lang))?;
        self.child_letter(
            &parent,
            RequestKind::Reminder,
            letter,
            parent.recipient.clone(),
            parent.channel,
            None,
        )
    }

    /// Answers the broker's identity query ("thank you for your reply"): only once the
    /// request was sent – a broker can only have asked after that.
    pub fn draft_identity_reply(&self, case_id: &str) -> Result<Request> {
        let parent = self.store.request(case_id)?;
        Self::require_sent(&parent)?;
        let p = self.store.profile(&parent.profile_id)?;
        let b = self.broker(&parent.broker_id)?;
        let b: &Broker = &b;
        let lang = self.letter_language(&p, b);
        let letter = self.render(&p, b, "identity_reply", &lang, self.parent_ctx(&parent, &lang))?;
        self.child_letter(
            &parent,
            RequestKind::IdentityReply,
            letter,
            parent.recipient.clone(),
            parent.channel,
            None,
        )
    }

    /// Readable, dated history of a case for complaints and dossiers.
    pub fn case_timeline(&self, parent: &Request, lang: &str) -> Result<Vec<(DateTime<Utc>, String)>> {
        let mut entries: Vec<(DateTime<Utc>, String)> = Vec::new();
        for r in std::iter::once(parent.clone()).chain(self.store.children(&parent.id)?) {
            if let (Some(t), Some(label)) = (r.sent_at, letter_label(r.kind, lang)) {
                let to = r.recipient.clone().unwrap_or_default();
                entries.push((
                    t,
                    tf(
                        lang,
                        "timeline.sent",
                        &[("label", &label), ("ref", &r.reference), ("to", &to)],
                    ),
                ));
            }
        }
        for e in self.store.events(&parent.id)? {
            if let Some(text) = describe_timeline_event(&e, lang) {
                entries.push((event_date(&e, parent), text));
            }
        }
        entries.sort_by_key(|(t, _)| *t);
        Ok(entries)
    }

    /// Prepare an Art. 77 complaint to the authority at the user's residence.
    /// `reason`: no_response | rejected | obstruction | refound | breach (data leak:
    /// only for a leak case whose leak is confirmed)
    pub fn draft_complaint(&self, case_id: &str, reason: &str) -> Result<Request> {
        if !matches!(
            reason,
            "no_response" | "rejected" | "obstruction" | "refound" | "breach"
        ) {
            return Err(Error::Invalid(format!("unknown complaint reason {reason}").into()));
        }
        let mut parent = self.store.request(case_id)?;
        // Every complaint describes a request that was sent; each reason also needs
        // the fact it states to be on record.
        Self::require_sent(&parent)?;
        match reason {
            // "Did not respond within the time limit" only after the deadline (security arena A3).
            "no_response" => Self::require_deadline_passed(&parent)?,
            // "The controller rejected my request" only with a recorded rejection.
            "rejected" => {
                let rejected = parent.status == Status::Rejected
                    || self.store.events(&parent.id)?.iter().any(|e| {
                        e.kind == "status"
                            && e.payload.get("to").and_then(|v| v.as_str()) == Some(Status::Rejected.as_str())
                    });
                if !rejected {
                    return Err(Error::Policy(Msg::new(
                        "complaintNeedsRejection",
                        [parent.reference.clone()],
                        format!(
                            "{} was not rejected – record the broker's rejection first",
                            parent.reference
                        ),
                    )));
                }
            }
            // "Published again on <date> (<url>)" only with a finding after this request.
            "refound" => {
                let found = self
                    .store
                    .findings(&parent.profile_id, &parent.broker_id)?
                    .iter()
                    .any(|f| f.after_request_id.as_deref() == Some(parent.id.as_str()));
                if !found {
                    return Err(Error::Policy(Msg::new(
                        "refoundNeedsFinding",
                        [parent.reference.clone()],
                        format!("record where the data was found again for {} first", parent.reference),
                    )));
                }
            }
            // "My data were in the leak" only for a leak case with a confirmed leak.
            "breach" => {
                self.confirmed_leak_of_case(&parent)?;
            }
            // Obstruction (web form only, ID copy demanded): the sent request is enough.
            _ => {}
        }
        let p = self.store.profile(&parent.profile_id)?;
        let b = self.broker(&parent.broker_id)?;
        let b: &Broker = &b;
        let authority = self
            .catalog
            .authority_for(&p.country, p.region.as_deref())
            .ok_or_else(|| {
                if self.catalog.region_needed(&p.country, p.region.as_deref()) {
                    return Error::Invalid(Msg::new(
                        "regionNeeded",
                        [p.country.clone()],
                        format!(
                            "region needed: complaints in {} go to the authority of the federal state or region; set it in the profile",
                            p.country
                        ),
                    ));
                }
                Error::NotFound(Msg::new(
                    "noAuthority",
                    [p.country.clone()],
                    format!("no supervisory authority in catalog for {}", p.country),
                ))
            })?
            .clone();
        // The complaint goes to the authority of the person's own country.
        let lang = crate::i18n::letter_language_for(&p.country);
        let entries = self.case_timeline(&parent, lang)?;
        let timeline: Vec<_> = entries
            .into_iter()
            .map(|(t, text)| json!({"date": fmt_date(t, lang), "text": text}))
            .collect();
        // Named as in the dossier (`evidence/<file name>`).
        let mut evidence = self.store.evidence(&parent.id)?;
        for c in self.store.children(&parent.id)? {
            evidence.extend(self.store.evidence(&c.id)?);
        }
        let attachments: Vec<String> = evidence
            .iter()
            .map(|e| {
                std::path::Path::new(&e.path)
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| e.id.clone())
            })
            .collect();
        let finding = self.store.findings(&p.id, &b.id)?.pop();
        let leak = if parent.kind == RequestKind::LeakAccess {
            self.leak_letter_ctx(&parent, lang)?
        } else {
            serde_json::Value::Null
        };
        // "After confirmed erasure" only if the broker did not say it held no data.
        let no_data = self
            .store
            .events(&parent.id)?
            .iter()
            .rfind(|e| e.kind == "outcome")
            .and_then(|e| {
                e.payload
                    .get("outcome")
                    .and_then(|v| v.as_str())
                    .and_then(Outcome::parse)
            })
            == Some(Outcome::NoData);
        // "despite a reminder" only when one was actually sent.
        // One from before an extension does not count for the new deadline.
        let extended = self.extension_recorded_at(&parent)?;
        let reminded = self.store.children(&parent.id)?.iter().any(|c| {
            c.kind == RequestKind::Reminder && c.sent_at.is_some() && extended.is_none_or(|at| c.created_at >= at)
        });
        let letter = self.render(
            &p,
            b,
            "complaint",
            lang,
            json!({
                "authority": {
                    "name": authority.name,
                    "postal": authority.postal.clone().unwrap_or_default(),
                },
                "broker": {
                    "name": b.name,
                    "postal": b.contacts.postal.clone().unwrap_or_default(),
                    "credit_agency": b.is_credit_agency(),
                },
                "timeline": timeline,
                "reason": reason,
                "attachments": attachments,
                "finding": finding.map(|f| json!({"date": fmt_date(f.at, lang), "url": f.url})),
                "parent": {"ref": parent.reference, "kind": parent.kind.as_str(), "reminded": reminded, "no_data": no_data},
                "leak": leak,
            }),
        )?;
        let (channel, recipient) = match (&authority.complaint_url, &authority.email) {
            (Some(u), _) => (Channel::Portal, Some(u.clone())),
            (None, Some(e)) => (Channel::Smtp, Some(e.clone())),
            _ => (Channel::Letter, authority.postal.clone()),
        };
        let c = self.child_letter(
            &parent,
            RequestKind::Complaint,
            letter,
            recipient,
            channel,
            Some(reason),
        )?;
        if parent.status.can_transition(Status::ComplaintDrafted) {
            self.set_status_inner(&mut parent, Status::ComplaintDrafted)?;
            self.store.update_request(&parent)?;
        }
        Ok(c)
    }

    /// The user filed the complaint (portal, mail or letter).
    pub fn mark_complaint_filed(&self, complaint_id: &str, at: Option<DateTime<Utc>>) -> Result<Request> {
        let mut c = self.store.request(complaint_id)?;
        if c.kind != RequestKind::Complaint {
            // Given the case's reference: point to its complaint (B2 round 1).
            let complaint = self
                .store
                .children(&c.id)?
                .into_iter()
                .rfind(|x| x.kind == RequestKind::Complaint);
            return Err(Error::Invalid(match complaint {
                Some(x) => Msg::new(
                    "complaintIsChild",
                    [x.reference.clone()],
                    format!("not a complaint; the complaint of this case is {}", x.reference),
                ),
                None => Msg::code("notAComplaint", "not a complaint"),
            }));
        }
        if c.status == Status::Draft {
            let ch = c.channel;
            self.mark_sent(&mut c, ch, at.unwrap_or_else(Utc::now))?;
        }
        let mut parent = self.store.request(c.parent_id.as_deref().unwrap_or_default())?;
        // A case "found again" keeps its status, so that a new request stays possible.
        if parent.status != Status::Refound {
            self.set_status_inner(&mut parent, Status::ComplaintFiled)?;
        }
        self.store.update_request(&parent)?;
        Ok(parent)
    }

    /// Hand a case over for individual advice instead of arguing automatically (§ 2 RDG).
    pub fn escalate(&self, case_id: &str, to_whom: &str) -> Result<Request> {
        let to_whom = to_whom.trim();
        if to_whom.is_empty() {
            return Err(Error::Invalid(Msg::code(
                "escalateToEmpty",
                "name who takes the case over",
            )));
        }
        let r = self.set_status(case_id, Status::Escalated, Some(&format!("handed over to {to_whom}")))?;
        Ok(r)
    }

    /// Record that the person's data was found again after completion.
    pub fn record_finding(&self, profile_id: &str, broker_id: &str, url: &str, snippet_hash: &str) -> Result<Finding> {
        // Every caller (app, CLI, MCP, search) gets the same check (security review L5).
        let parsed = reqwest::Url::parse(url.trim())
            .ok()
            .filter(|u| matches!(u.scheme(), "https" | "http"))
            .filter(|u| u.as_str().len() <= MAX_URL_LEN);
        let Some(parsed) = parsed else {
            return Err(Error::Invalid(Msg::code(
                "webAddress",
                "please enter a web address (https://…)",
            )));
        };
        // Store the parsed form: the parser drops tabs and line breaks, the raw input
        // keeps them and they would inject lines into the complaint (security arena A2).
        let url = parsed.as_str();
        let cases = self.store.cases(profile_id, broker_id)?;
        // "Found again after the request" only refers to a request that was sent: an
        // unsent draft is not linked, so no history, complaint or dossier says a
        // request had gone out. The finding itself is always kept.
        let last = cases
            .into_iter()
            .rfind(|c| c.kind.is_primary() && c.sent_at.is_some() && c.status != Status::Draft);
        let f = Finding {
            id: new_id(),
            profile_id: profile_id.to_string(),
            broker_id: broker_id.to_string(),
            at: Utc::now(),
            url: url.to_string(),
            snippet_hash: snippet_hash.to_string(),
            after_request_id: last.as_ref().map(|c| c.id.clone()),
        };
        self.store.add_finding(&f)?;
        if let Some(mut c) = last {
            self.store.log(&c.id, "found", json!({"url": url}))?;
            if c.status == Status::Completed {
                self.set_status_inner(&mut c, Status::Refound)?;
                self.store.update_request(&c)?;
            }
        }
        Ok(f)
    }

    pub fn run_search(&self, profile_id: &str, broker_id: &str) -> Result<SearchOutcome> {
        let p = self.prepare_search(profile_id, broker_id)?;
        let out = Self::search_remote(&p);
        self.finish_search(p, out)
    }

    /// Checks the rate limit (at most one search per broker and minute).
    pub fn prepare_search(&self, profile_id: &str, broker_id: &str) -> Result<PreparedSearch> {
        let profile = self.store.profile(profile_id)?;
        let broker = self.broker(broker_id)?.into_owned();
        let key = format!("search-last:{}", broker.id);
        if let Some(last) = self
            .store
            .setting(&key)?
            .and_then(|s| DateTime::parse_from_rfc3339(&s).ok())
            && Utc::now() - last.with_timezone(&Utc) < Duration::minutes(1)
        {
            return Err(Error::Policy(Msg::code(
                "searchRateLimit",
                "rate limit: at most one search per broker and minute",
            )));
        }
        self.store.set_setting(&key, &Utc::now().to_rfc3339())?;
        let opted_in = self.search_opted_in(&broker.id)?;
        Ok(PreparedSearch {
            profile,
            broker,
            opted_in,
        })
    }

    /// Network part of a search; needs no database.
    pub fn search_remote(p: &PreparedSearch) -> Result<SearchOutcome> {
        search::search(&p.broker, &p.profile, p.opted_in)
    }

    /// All sites with a search entry and whether they are on (M1.11).
    pub fn search_sites(&self) -> Result<Vec<SearchSite>> {
        self.catalog
            .brokers
            .iter()
            .filter_map(|b| b.search.as_ref().map(|s| (b, s)))
            .map(|(b, s)| {
                Ok(SearchSite {
                    broker_id: b.id.clone(),
                    name: b.name.clone(),
                    cleared: s.robots_ok == Some(true),
                    opted_in: self.search_opted_in(&b.id)?,
                })
            })
            .collect()
    }

    fn search_opted_in(&self, broker_id: &str) -> Result<bool> {
        Ok(self.store.setting(&format!("search-optin:{broker_id}"))?.as_deref() == Some("1"))
    }

    /// Switch searching on a site that is not cleared on or off. The caller has made sure
    /// the user confirmed having the site's permission.
    pub fn set_search_opt_in(&self, broker_id: &str, on: bool) -> Result<()> {
        let b = self.broker(broker_id)?;
        let b: &Broker = &b;
        if b.search.is_none() {
            return Err(Error::Invalid(Msg::code("noSearch", "this broker has no search entry")));
        }
        self.store
            .set_setting(&format!("search-optin:{broker_id}"), if on { "1" } else { "0" })
    }

    /// Records a finding after a completed case (the broker listed the person again).
    pub fn finish_search(&self, p: PreparedSearch, out: Result<SearchOutcome>) -> Result<SearchOutcome> {
        let out = out?;
        if let SearchOutcome::Found { url, snippet_hash } = &out {
            let completed = self
                .store
                .cases(&p.profile.id, &p.broker.id)?
                .iter()
                .any(|c| c.status == Status::Completed);
            if completed {
                self.record_finding(&p.profile.id, &p.broker.id, url, snippet_hash)?;
            }
        }
        Ok(out)
    }

    // ------------------------------------------------------------ deadlines

    /// Advance deadlines: mark overdue cases, draft reminders and complaints.
    pub fn tick(&self, now: DateTime<Utc>) -> Result<TickReport> {
        let mut rep = TickReport::default();
        for r in self.store.requests()? {
            if !r.kind.is_primary() {
                continue;
            }
            // One case that cannot go on (no authority in the catalog, no region in the
            // profile) must not stop the deadlines of all others.
            let reference = r.reference.clone();
            if let Err(e) = self.tick_case(r, now, &mut rep) {
                rep.failed.push(TickFailure {
                    reference,
                    code: e.code().map(str::to_string),
                    args: e.args().to_vec(),
                    kind: e.kind().to_string(),
                    text: e.detail(),
                });
            }
        }
        // Re-check reminders after a deletion or "no data" answer.
        for row in self.dashboard_rows(None, "en", now)? {
            let (Some(at), Some(case_id), Some(reference)) = (row.recheck_at, row.case_id, row.reference) else {
                continue;
            };
            if now < at {
                continue;
            }
            let since = row.since.unwrap_or(at);
            let already = self
                .store
                .events(&case_id)?
                .iter()
                .any(|e| e.kind == "recheck_due" && e.at >= since);
            if !already {
                self.store.log(&case_id, "recheck_due", json!({"since": since}))?;
                rep.recheck_due.push(reference);
            }
        }
        Ok(rep)
    }

    /// Deadlines of one case (see [`tick`](Self::tick)).
    fn tick_case(&self, mut r: Request, now: DateTime<Utc>, rep: &mut TickReport) -> Result<()> {
        self.settle_extension(&mut r)?;
        match r.status {
            Status::Sent | Status::Query => {
                if let Some(d) = r.effective_deadline()
                    && deadlines::passed(d, now)
                {
                    self.set_status_inner(&mut r, Status::Overdue)?;
                    self.store.update_request(&r)?;
                    rep.overdue.push(r.reference.clone());
                }
            }
            _ => {}
        }
        match r.status {
            Status::Overdue => {
                let d = r.effective_deadline().unwrap_or(now);
                // One sent or drafted before an extension does not count for the new deadline.
                let extended = self.extension_recorded_at(&r)?;
                let has_reminder = self
                    .store
                    .children(&r.id)?
                    .iter()
                    .any(|c| c.kind == RequestKind::Reminder && extended.is_none_or(|at| c.created_at >= at));
                if now >= deadlines::reminder_due(d) && !has_reminder {
                    let rem = self.draft_reminder(&r.id)?;
                    rep.reminders_drafted.push(rem.reference);
                }
            }
            Status::Reminded => {
                let children = self.store.children(&r.id)?;
                let reminded_at = children
                    .iter()
                    .filter(|c| c.kind == RequestKind::Reminder)
                    .filter_map(|c| c.sent_at)
                    .max();
                let has_complaint = children.iter().any(|c| c.kind == RequestKind::Complaint);
                if let Some(t) = reminded_at
                    && now >= deadlines::complaint_due(t)
                    && r.effective_deadline().is_none_or(|d| deadlines::passed(d, now))
                    && !has_complaint
                {
                    let c = self.draft_complaint(&r.id, "no_response")?;
                    rep.complaints_drafted.push(c.reference);
                }
            }
            // "Found again" stays the status when a complaint about it is filed.
            Status::ComplaintFiled | Status::Refound => {
                let filed = self
                    .store
                    .children(&r.id)?
                    .iter()
                    .filter(|c| c.kind == RequestKind::Complaint)
                    // Found again: complaints from before that are closed with the old case.
                    .filter(|c| r.status != Status::Refound || c.created_at >= r.status_changed_at)
                    .filter_map(|c| c.sent_at)
                    .max();
                // Once per complaint.
                let flagged = self
                    .store
                    .events(&r.id)?
                    .iter()
                    .any(|e| e.kind == "authority_silent" && filed.is_some_and(|t| e.at >= t));
                if let Some(t) = filed
                    && now >= deadlines::authority_silence(t)
                    && !flagged
                {
                    self.store.log(
                        &r.id,
                        "authority_silent",
                        json!({"since": t, "hint": "Art. 78(2) GDPR"}),
                    )?;
                    rep.authority_silent.push(r.reference.clone());
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Sending a reminder moves the case to "reminded".
    pub fn after_child_sent(&self, child_id: &str) -> Result<()> {
        let c = self.store.request(child_id)?;
        if let Some(pid) = &c.parent_id {
            let mut p = self.store.request(pid)?;
            // Recorded late, after an extension: no reminder of the new deadline.
            if c.kind == RequestKind::Reminder && self.is_outdated(&p, &c)? {
                return Ok(());
            }
            // The reminder may go out before `tick` has noticed the missed deadline (RC/2).
            if c.kind == RequestKind::Reminder
                && matches!(p.status, Status::Sent | Status::Query)
                && p.effective_deadline().is_some_and(|d| deadlines::passed(d, Utc::now()))
            {
                self.set_status_inner(&mut p, Status::Overdue)?;
            }
            let target = match c.kind {
                RequestKind::Reminder => Some(Status::Reminded),
                RequestKind::IdentityReply => Some(Status::Sent),
                RequestKind::Complaint => Some(Status::ComplaintFiled),
                _ => None,
            };
            if let Some(t) = target
                && p.status.can_transition(t)
            {
                self.set_status_inner(&mut p, t)?;
                self.store.update_request(&p)?;
            }
        }
        Ok(())
    }

    // ------------------------------------------------------------ replies

    /// Read replies from IMAP and attach them to their cases.
    pub fn sync_replies(&self) -> Result<Vec<SyncedReply>> {
        let Some(p) = self.prepare_sync()? else {
            return Ok(vec![]);
        };
        let fetched = Self::fetch_replies(&p);
        self.finish_sync(p, fetched)
    }

    /// First part of [`sync_replies`](Self::sync_replies). `None`: nothing was
    /// sent yet, so there is nothing to look for. Must be followed by
    /// [`finish_sync`](Self::finish_sync).
    pub fn prepare_sync(&self) -> Result<Option<PreparedSync>> {
        let cfg = self
            .mail_config()?
            .ok_or_else(|| Error::Invalid(Msg::code("noMailAccount", "no mail account configured")))?;
        let password = self.imap_password(&cfg)?;
        let requests = self.store.requests()?;
        let Some(oldest) = requests.iter().filter_map(|r| r.sent_at).min() else {
            return Ok(None);
        };
        let seen: HashSet<u32> = self
            .store
            .setting("imap-seen")?
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        let uid_validity = self.store.setting("imap-uidvalidity")?.and_then(|s| s.parse().ok());
        let filter = mail::ReplyFilter {
            message_ids: requests.iter().filter_map(|r| r.message_id.clone()).collect(),
            references: requests.iter().map(|r| r.reference.clone()).collect(),
        };
        if !self.busy().insert("sync".into()) {
            return Err(Error::Policy(Msg::code(
                "syncBusy",
                "replies are already being fetched",
            )));
        }
        Ok(Some(PreparedSync {
            cfg,
            password,
            since: oldest - Duration::days(1),
            seen,
            uid_validity,
            filter,
        }))
    }

    /// Network part of the sync; needs no database. Read-only on the server.
    pub fn fetch_replies(p: &PreparedSync) -> Result<mail::ImapFetch> {
        mail::fetch_imap(&p.cfg, &p.password, p.since, &p.seen, p.uid_validity, &p.filter)
    }

    /// Attach fetched replies to their cases.
    pub fn finish_sync(&self, p: PreparedSync, fetched: Result<mail::ImapFetch>) -> Result<Vec<SyncedReply>> {
        self.busy().remove("sync");
        let fetched = fetched?;
        // A new UIDVALIDITY means the server renumbered INBOX: old UIDs are void.
        let mut seen = if p.uid_validity.is_some() && fetched.uid_validity != p.uid_validity {
            HashSet::new()
        } else {
            p.seen
        };
        seen.extend(fetched.scanned.iter().copied());
        let mut out = Vec::new();
        let ref_re = regex::Regex::new(r"404ME-[2-9A-HJ-NP-Z]{6}").expect("valid regex");
        for m in fetched.mails {
            let mut target = None;
            for id in &m.in_reply_to {
                if let Some(r) = self.store.by_message_id(id)? {
                    target = Some(r);
                    break;
                }
            }
            if target.is_none() {
                // The first reference that belongs to a case (a reply may quote others).
                let hay = format!("{} {}", m.subject, m.text);
                for cap in ref_re.find_iter(&hay) {
                    if let Some(r) = self.store.by_reference(cap.as_str())? {
                        target = Some(r);
                        break;
                    }
                }
            }
            let Some(r) = target else { continue };
            let case_id = r.parent_id.clone().unwrap_or(r.id.clone());
            let case = self.store.request(&case_id)?;
            // Already stored (e.g. fetched again after the server renumbered INBOX).
            let digest = hex::encode(Sha256::digest(&m.raw));
            if self
                .store
                .evidence(&case.id)?
                .iter()
                .any(|e| e.kind == "mail_received" && e.sha256 == digest)
            {
                continue;
            }
            let suggestion = classify(&m.subject, &m.text);
            let sender_warning = self
                .catalog
                .broker(&case.broker_id)
                .and_then(|b| sender_warning(b, &m.from, &m.auth))
                .map(str::to_string);
            self.store_evidence(&case.id, "mail_received", &format!("reply-{}.eml", m.uid), &m.raw)?;
            self.store.log(
                &case.id,
                "reply",
                json!({"from": m.from, "subject": m.subject, "suggestion": suggestion, "date": m.date,
                       "sender_warning": sender_warning, "auth": m.auth}),
            )?;
            out.push(SyncedReply {
                reference: case.reference.clone(),
                broker_id: case.broker_id.clone(),
                from: m.from,
                subject: m.subject,
                suggestion,
                sender_warning,
            });
        }
        self.store.set_setting("imap-seen", &serde_json::to_string(&seen)?)?;
        if let Some(v) = fetched.uid_validity {
            self.store.set_setting("imap-uidvalidity", &v.to_string())?;
        }
        Ok(out)
    }

    /// Save a reply the user pasted or forwarded manually (no IMAP).
    pub fn add_reply_manually(&self, case_id: &str, raw_eml: &[u8]) -> Result<ReplyClass> {
        let case = self.store.request(case_id)?;
        let m = mail::parse_incoming(0, raw_eml)?;
        let suggestion = classify(&m.subject, &m.text);
        // Same sender check as for fetched replies (security arena A9).
        let sender_warning = self
            .catalog
            .broker(&case.broker_id)
            .and_then(|b| sender_warning(b, &m.from, &m.auth));
        self.store_evidence(
            &case.id,
            "mail_received",
            &format!("reply-{}.eml", Utc::now().timestamp()),
            raw_eml,
        )?;
        self.store.log(
            &case.id,
            "reply",
            json!({"from": m.from, "subject": m.subject, "suggestion": suggestion, "date": m.date,
                   "sender_warning": sender_warning, "auth": m.auth}),
        )?;
        Ok(suggestion)
    }

    /// Attach a screenshot or other file (e.g. after a web-form submission).
    pub fn attach_file(&self, case_id: &str, kind: &str, file_name: &str, bytes: &[u8]) -> Result<Evidence> {
        self.store.request(case_id)?;
        self.store_evidence(case_id, kind, file_name, bytes)
    }

    // ------------------------------------------------------------ dashboard

    /// Facts about every (profile, broker) pair that has a case or a finding.
    fn broker_facts(&self, profile_id: Option<&str>) -> Result<Vec<BrokerFacts>> {
        let profiles: Vec<String> = match profile_id {
            Some(p) => vec![self.store.profile(p)?.id],
            None => self.store.profiles()?.into_iter().map(|p| p.id).collect(),
        };
        let mut out = Vec::new();
        for pid in profiles {
            let mut broker_ids: Vec<String> = self
                .store
                .requests_for_profile(&pid)?
                .into_iter()
                .filter(|r| r.kind.is_primary())
                .map(|r| r.broker_id)
                .collect();
            for b in &self.catalog.brokers {
                if !broker_ids.contains(&b.id) && !self.store.findings(&pid, &b.id)?.is_empty() {
                    broker_ids.push(b.id.clone());
                }
            }
            broker_ids.sort();
            broker_ids.dedup();
            for bid in broker_ids {
                let mut cases = Vec::new();
                for c in self
                    .store
                    .cases(&pid, &bid)?
                    .into_iter()
                    .filter(|c| c.kind.is_primary())
                {
                    let events = self.store.events(&c.id)?;
                    cases.push((c, events));
                }
                cases.sort_by_key(|(c, _)| c.created_at);
                let findings = self.store.findings(&pid, &bid)?;
                out.push(BrokerFacts {
                    profile_id: pid.clone(),
                    broker_id: bid,
                    cases,
                    findings,
                });
            }
        }
        Ok(out)
    }

    /// Current state of every broker for a profile (or all profiles).
    fn dashboard_rows(&self, profile_id: Option<&str>, lang: &str, now: DateTime<Utc>) -> Result<Vec<BrokerRow>> {
        let months = self.recheck_months()?;
        let mut rows = Vec::new();
        for f in self.broker_facts(profile_id)? {
            let Some(snap) = f.state_at(now) else { continue };
            let broker = self.catalog.broker(&f.broker_id);
            let case = snap.case.as_ref();
            let due = case.and_then(|c| match c.status {
                Status::Sent | Status::Query => c.effective_deadline(),
                Status::Overdue => c.effective_deadline().map(deadlines::reminder_due),
                _ => None,
            });
            rows.push(BrokerRow {
                profile_id: f.profile_id.clone(),
                broker_id: f.broker_id.clone(),
                broker_name: broker.map(|b| b.name.clone()).unwrap_or(f.broker_id.clone()),
                country: broker.map(|b| b.jurisdiction.clone()).unwrap_or_default(),
                case_id: case.map(|c| c.id.clone()),
                reference: case.map(|c| c.reference.clone()),
                status: case.map(|c| c.status),
                state: snap.state,
                state_label: snap.state.label(lang),
                since: snap.since,
                source: snap.source,
                next_step: case.map(|c| c.status.next_step(lang)),
                due,
                recheck_at: snap
                    .state
                    .is_done()
                    .then(|| snap.since.map(|s| dashboard::add_months(s, months)))
                    .flatten(),
                contacted: snap.contacted,
            });
        }
        rows.sort_by(|a, b| {
            a.state
                .cmp(&b.state)
                .then_with(|| a.broker_name.to_lowercase().cmp(&b.broker_name.to_lowercase()))
        });
        Ok(rows)
    }

    /// Where the person is listed, progress and history (docs/DASHBOARD.md).
    pub fn dashboard(&self, profile_id: Option<&str>, lang: &str) -> Result<Dashboard> {
        self.dashboard_at(profile_id, lang, Utc::now())
    }

    /// Same as [`Engine::dashboard`] at a given moment (for tests and replays).
    pub fn dashboard_at(&self, profile_id: Option<&str>, lang: &str, now: DateTime<Utc>) -> Result<Dashboard> {
        let facts = self.broker_facts(profile_id)?;
        let brokers = self.dashboard_rows(profile_id, lang, now)?;
        // History: state at the end of every week since the first case or finding.
        let first = facts
            .iter()
            .flat_map(|f| {
                f.cases
                    .iter()
                    .map(|(c, _)| case_start(c))
                    .chain(f.findings.iter().map(|x| x.at))
            })
            .min();
        let mut history = Vec::new();
        let mut tracks: Vec<dashboard::BrokerTrack> = facts
            .iter()
            .map(|f| {
                let broker = self.catalog.broker(&f.broker_id);
                let latest = f.cases.last();
                let case_time = |kind: &str, to: Option<&str>| {
                    latest.and_then(|(c, ev)| {
                        ev.iter()
                            .filter(|e| {
                                e.kind == kind
                                    && to.is_none_or(|t| e.payload.get("to").and_then(|v| v.as_str()) == Some(t))
                            })
                            .map(|e| event_date(e, c))
                            .filter(|t| *t <= now)
                            .min()
                    })
                };
                dashboard::BrokerTrack {
                    profile_id: f.profile_id.clone(),
                    broker_id: f.broker_id.clone(),
                    broker_name: broker.map(|b| b.name.clone()).unwrap_or(f.broker_id.clone()),
                    category: broker
                        .and_then(|b| b.categories.first())
                        .map(|c| c.as_str().to_string())
                        .unwrap_or_default(),
                    case_id: latest.map(|(c, _)| c.id.clone()),
                    phases: Vec::new(),
                    sent_at: latest.and_then(|(c, _)| c.sent_at).filter(|t| *t <= now),
                    replied_at: case_time("reply", None),
                    done_at: case_time("status", Some(Status::Completed.as_str())),
                }
            })
            .collect();
        if let Some(first) = first {
            for w in dashboard::weeks(first, now) {
                let at = dashboard::week_end(w).min(now);
                let snaps: Vec<Option<Snapshot>> = facts.iter().map(|f| f.state_at(at)).collect();
                for (t, s) in tracks.iter_mut().zip(&snaps) {
                    t.phases.push(s.as_ref().map(|s| s.phase));
                }
                let states: Vec<ListingState> = snaps.iter().flatten().map(|s| s.state).collect();
                history.push(HistoryPoint {
                    week: w,
                    counts: ListingState::ALL
                        .iter()
                        .map(|s| (*s, states.iter().filter(|x| *x == s).count()))
                        .collect(),
                });
            }
        }
        // Feed: what happened, newest first.
        let mut feed = Vec::new();
        for f in &facts {
            let name = self
                .catalog
                .broker(&f.broker_id)
                .map(|b| b.name.clone())
                .unwrap_or(f.broker_id.clone());
            for (c, events) in &f.cases {
                let mut push = |at: DateTime<Utc>, text: String| {
                    feed.push(FeedItem {
                        at,
                        profile_id: f.profile_id.clone(),
                        broker_id: f.broker_id.clone(),
                        broker_name: name.clone(),
                        reference: c.reference.clone(),
                        case_id: c.id.clone(),
                        text,
                    })
                };
                if let Some(t) = c.sent_at {
                    push(t, tf(lang, "event.sent", &[("ref", &c.reference)]));
                }
                for e in events {
                    if let Some(text) = feed_text(e, lang) {
                        push(event_date(e, c), text);
                    }
                }
            }
        }
        feed.retain(|i| i.at <= now);
        feed.sort_by_key(|a| std::cmp::Reverse(a.at));
        Ok(Dashboard {
            generated_at: now,
            profile_id: profile_id.map(str::to_string),
            totals: dashboard::totals(&brokers),
            brokers,
            history,
            tracks,
            feed,
            recheck_months: self.recheck_months()?,
        })
    }

    // ------------------------------------------------------------ overview

    /// Primary cases with their next step in `lang`.
    pub fn summaries(&self, profile_id: Option<&str>, lang: &str) -> Result<Vec<CaseSummary>> {
        let mut out = Vec::new();
        for r in self.store.requests()? {
            if !r.kind.is_primary() || profile_id.is_some_and(|p| p != r.profile_id) {
                continue;
            }
            let broker_name = self.broker_name(&r.broker_id);
            let next_step = r.status.next_step(lang);
            let due = match r.status {
                Status::Sent | Status::Query => r.effective_deadline(),
                Status::Overdue => r.effective_deadline().map(deadlines::reminder_due),
                _ => None,
            };
            out.push(CaseSummary {
                case: r,
                broker_name,
                next_step,
                due,
            });
        }
        Ok(out)
    }

    pub fn export_dossier(&self, case_id: &str) -> Result<PathBuf> {
        let case = self.store.request(case_id)?;
        let related = self.store.children(&case.id)?;
        let events = self.store.events(&case.id)?;
        let mut items = self.store.evidence(&case.id)?;
        for c in &related {
            items.extend(self.store.evidence(&c.id)?);
        }
        let mut evidence = Vec::new();
        for e in items {
            let data = self.evidence_bytes(&e)?;
            evidence.push((e, data));
        }
        let broker_name = self.broker(&case.broker_id).map(|b| b.name.clone()).unwrap_or_default();
        // The dossier accompanies a complaint to the authority of the person's country.
        let p = self.store.profile(&case.profile_id)?;
        let lang = p.letter_language_for(&p.country);
        let timeline = self.case_timeline(&case, &lang)?;
        let state = self
            .dashboard_rows(Some(&case.profile_id), &lang, Utc::now())?
            .into_iter()
            .find(|r| r.broker_id == case.broker_id)
            .map(|r| {
                let mut s = r.state_label.clone();
                if let Some(at) = r.since {
                    s.push_str(&format!(" ({})", fmt_date(at, &lang)));
                }
                if let (k, Some(at)) = (r.source.kind.as_str(), r.source.at)
                    && k != "none"
                {
                    s.push_str(&format!(
                        " – {}",
                        tf(&lang, &format!("source.{k}"), &[("date", &fmt_date(at, &lang))])
                    ));
                }
                s
            });
        dossier::export(
            &dossier::DossierInput {
                case: &case,
                related: &related,
                events: &events,
                evidence: &evidence,
                broker_name: &broker_name,
                lang: &lang,
                timeline: &timeline,
                state,
            },
            &self.paths.export_dir(),
        )
    }

    /// Content of an evidence item (from the encrypted database; legacy rows from files).
    pub fn evidence_bytes(&self, e: &Evidence) -> Result<Vec<u8>> {
        match self.store.evidence_data(&e.id)? {
            Some(d) => Ok(d),
            None => Ok(std::fs::read(self.paths.evidence_dir().join(&e.path))?),
        }
    }

    /// Write one evidence item as a plain file into the export folder (the user asked to see it).
    pub fn export_evidence(&self, request_id: &str, evidence_id: &str) -> Result<PathBuf> {
        let e = self
            .store
            .evidence(request_id)?
            .into_iter()
            .find(|e| e.id == evidence_id)
            .ok_or_else(|| Error::NotFound(format!("evidence {evidence_id}").into()))?;
        let name = std::path::Path::new(&e.path)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| e.id.clone());
        let dir = self.paths.export_dir().join(request_id);
        std::fs::create_dir_all(&dir)?;
        let out = dir.join(name);
        std::fs::write(&out, self.evidence_bytes(&e)?)?;
        Ok(out)
    }

    /// Delete a draft that should not be sent. Sent letters are part of the record and stay.
    pub fn discard_draft(&self, request_id: &str) -> Result<()> {
        let r = self.store.request(request_id)?;
        if r.status != Status::Draft {
            return Err(Error::Policy(Msg::new(
                "alreadySentStays",
                [r.reference.clone()],
                format!("{} was already sent and stays in the record", r.reference),
            )));
        }
        if let Some(pid) = &r.parent_id {
            self.store.log(
                pid,
                "discarded",
                json!({"kind": r.kind.as_str(), "reference": r.reference}),
            )?;
        }
        self.store.delete_request(&r.id)?;
        self.remove_files(&r);
        Ok(())
    }

    /// Files kept outside the database for a request: evidence, plaintext exports, the
    /// dossier zip and the .eml draft. Removed with the request (security arena A7).
    fn remove_files(&self, r: &Request) {
        let _ = std::fs::remove_dir_all(self.paths.evidence_dir().join(&r.id));
        let _ = std::fs::remove_dir_all(self.paths.export_dir().join(&r.id));
        let _ = std::fs::remove_file(self.paths.outbox_dir().join(format!("{}.eml", r.reference)));
        let _ = std::fs::remove_file(self.paths.outbox_dir().join(format!("{}.txt", r.reference)));
        let _ = std::fs::remove_file(self.paths.export_dir().join(format!("{}-dossier.zip", r.reference)));
    }

    /// Delete a person with all cases, evidence and exported files.
    pub fn delete_profile(&self, profile_id: &str) -> Result<()> {
        let requests = self.store.requests_for_profile(profile_id)?;
        self.store.delete_profile(profile_id)?;
        for r in requests {
            self.remove_files(&r);
        }
        Ok(())
    }

    /// Channel a new request to this broker would use.
    pub fn channel_for(broker: &Broker) -> (Channel, Option<String>) {
        match broker.email() {
            Some(e) => (Channel::Smtp, Some(e.to_string())),
            None if broker.contacts.web_form.is_some() => (Channel::WebForm, broker.contacts.web_form.clone()),
            None => (Channel::Letter, broker.contacts.postal.clone()),
        }
    }

    /// Drafts that can be sent by SMTP right now (no complaints – those are filed by the
    /// user; no compensation claims – each is sent on its own, deliberately).
    pub fn sendable_drafts(&self) -> Result<Vec<Request>> {
        Ok(self
            .store
            .requests()?
            .into_iter()
            .filter(|r| {
                r.status == Status::Draft
                    && r.channel == Channel::Smtp
                    && r.kind != RequestKind::Complaint
                    && r.kind != RequestKind::LeakDamages
                    && r.recipient.as_deref().is_some_and(|t| t.contains('@'))
            })
            .collect())
    }

    /// Test the stored mail account.
    pub fn test_mail(&self) -> Result<()> {
        let cfg = self
            .mail_config()?
            .ok_or_else(|| Error::Invalid(Msg::code("noMailAccount", "no mail account configured")))?;
        mail::test_smtp(&cfg, &self.mail_password(&cfg)?)
    }

    /// Fetch a newer signed catalog from the project's releases.
    pub fn update_catalog(&mut self) -> Result<Option<String>> {
        let f = Self::fetch_catalog()?;
        self.apply_catalog(f)
    }

    /// Network part of the catalog update: download and verify the signature.
    pub fn fetch_catalog() -> Result<FetchedCatalog> {
        const MAX_CATALOG_BYTES: u64 = 10 * 1024 * 1024;
        let Some(pk) = crate::catalog::CATALOG_PUBLIC_KEY else {
            return Err(Error::Signature(Msg::code(
                "catalogUpdatesDisabled",
                "online catalog updates are disabled in this build (no signing key configured)",
            )));
        };
        // `releases/latest` skips pre-releases, so alpha/beta users would never get an update:
        // ask the API for the newest published release that carries a signed catalog. The
        // download is still accepted only with a valid signature, whatever the API says.
        const REPO: &str = "DamienDrash/404me";
        // Timeout, size cap and https-only redirects (security review L7); the
        // release download redirects to GitHub's file host, so hosts may change.
        let client = reqwest::blocking::Client::builder()
            .user_agent(search::USER_AGENT)
            .timeout(std::time::Duration::from_secs(30))
            .redirect(reqwest::redirect::Policy::custom(|a| {
                if a.previous().len() > 5 {
                    a.error("too many redirects")
                } else if a.url().scheme() != "https" {
                    a.error("redirect to plain http")
                } else {
                    a.follow()
                }
            }))
            .build()
            .map_err(|e| Error::Net(e.to_string()))?;
        let releases: Vec<serde_json::Value> = {
            let r = client
                .get(format!("https://api.github.com/repos/{REPO}/releases?per_page=20"))
                .header("Accept", "application/vnd.github+json")
                .send()
                .map_err(|e| Error::Net(e.to_string()))?;
            if !r.status().is_success() {
                return Err(Error::Net(format!("release list: HTTP {}", r.status())));
            }
            serde_json::from_slice(&search::read_capped(r, MAX_CATALOG_BYTES)?)
                .map_err(|e| Error::Net(format!("release list: {e}")))?
        };
        let tag = newest_catalog_release(&releases)
            .ok_or_else(|| Error::Net("no published release carries a signed catalog yet".into()))?;
        let base = format!("https://github.com/{REPO}/releases/download/{tag}");
        let get = |name: &str| -> Result<Vec<u8>> {
            let r = client
                .get(format!("{base}/{name}"))
                .send()
                .map_err(|e| Error::Net(e.to_string()))?;
            if !r.status().is_success() {
                return Err(Error::Net(format!("{name}: HTTP {}", r.status())));
            }
            search::read_capped(r, MAX_CATALOG_BYTES)
        };
        let json = get("catalog.json")?;
        let sig =
            String::from_utf8(get("catalog.json.minisig")?).map_err(|e| Error::Signature(e.to_string().into()))?;
        crate::catalog::verify_signed(&json, &sig, pk)?;
        let catalog =
            Catalog::from_json(std::str::from_utf8(&json).map_err(|e| Error::Invalid(e.to_string().into()))?)?;
        // Signed is not the same as well-formed: run the same checks as CI.
        let issues = catalog.validate();
        if !issues.is_empty() {
            return Err(Error::CatalogInvalid(issues.join("\n")));
        }
        Ok(FetchedCatalog { json, sig, catalog })
    }

    /// Use a fetched catalog if it is newer. Returns the new version.
    pub fn apply_catalog(&mut self, f: FetchedCatalog) -> Result<Option<String>> {
        if !f.catalog.is_newer_than(&self.catalog) {
            return Ok(None);
        }
        std::fs::write(self.paths.catalog_cache(), &f.json)?;
        std::fs::write(self.paths.catalog_cache().with_extension("json.minisig"), f.sig)?;
        let v = f.catalog.version.clone();
        self.catalog = f.catalog;
        Ok(Some(v))
    }
}

/// Domains a broker writes from: its privacy and DPO addresses, its web form and its source page.
fn broker_domains(b: &Broker) -> Vec<String> {
    let host = |u: &str| {
        u.split("://")
            .nth(1)
            .and_then(|r| r.split(['/', '?', '#', ':']).next())
            .map(|h| h.to_ascii_lowercase())
    };
    let mut out: Vec<String> = [&b.contacts.privacy_email, &b.contacts.dpo_email]
        .into_iter()
        .flatten()
        .filter_map(|e| e.rsplit_once('@').map(|(_, d)| d.to_ascii_lowercase()))
        .chain([&b.contacts.web_form].into_iter().flatten().filter_map(|u| host(u)))
        .chain(host(&b.source.url))
        .map(|d| crate::catalog::base_domain(&d))
        .collect();
    out.sort();
    out.dedup();
    out
}

/// R19: does a reply plausibly come from the broker? `None` = no warning.
/// "senderUnknown": the sender's domain is none of the broker's (e.g. a processor or a
/// forger – check before relying on it). "senderUnverified": the domain fits, but the
/// user's provider reports that DMARC (or, without DMARC, DKIM) failed.
fn sender_warning(b: &Broker, from: &str, auth: &mail::SenderAuth) -> Option<&'static str> {
    let domain = mail::address_of(from).and_then(|a| a.rsplit_once('@').map(|(_, d)| crate::catalog::base_domain(d)));
    let Some(domain) = domain else {
        return Some("senderUnknown");
    };
    if !broker_domains(b).contains(&domain) {
        return Some("senderUnknown");
    }
    // DMARC decides when the provider reports it. Without DMARC only a pass for the From
    // domain itself counts (a pass for another domain proves nothing); if the provider
    // checked and nothing passed for it, the sender is not verified (security arena A9).
    // No report at all: nothing to go on, no warning.
    let verified = match auth.dmarc {
        Some(ok) => ok,
        None => auth.is_empty() || auth.passed.iter().any(|d| crate::catalog::base_domain(d) == domain),
    };
    (!verified).then_some("senderUnverified")
}

#[cfg(test)]
mod sender_tests {
    use super::*;
    use crate::mail::SenderAuth;

    fn broker() -> Broker {
        serde_yaml::from_str(
            "id: b\nname: B\njurisdiction: DE\ncategories: [address-broker]\n\
             contacts: {privacy_email: datenschutz@beispiel.de, web_form: 'https://service.beispiel-gruppe.co.uk/form'}\n\
             source: {url: 'https://www.beispiel.de/datenschutz', retrieved: 2026-11-30}\nlast_verified: 2026-11-30\n",
        )
        .unwrap()
    }

    #[test]
    fn sender_domain_must_belong_to_the_broker() {
        let b = broker();
        let ok = SenderAuth::default();
        assert_eq!(sender_warning(&b, "Datenschutz <datenschutz@beispiel.de>", &ok), None);
        assert_eq!(sender_warning(&b, "noreply@mail.beispiel.de", &ok), None, "subdomain");
        assert_eq!(
            sender_warning(&b, "x@beispiel-gruppe.co.uk", &ok),
            None,
            "web form host"
        );
        assert_eq!(
            sender_warning(&b, "datenschutz@beispiel.de.evil.example", &ok),
            Some("senderUnknown")
        );
        assert_eq!(sender_warning(&b, "impulscheck@frigew.ski", &ok), Some("senderUnknown"));
        assert_eq!(sender_warning(&b, "no address", &ok), Some("senderUnknown"));
    }

    #[test]
    fn failed_authentication_is_reported() {
        let b = broker();
        let from = "datenschutz@beispiel.de";
        let parse = SenderAuth::parse;
        let pass = parse(
            "mx.google.com; dkim=pass header.i=@beispiel.de; spf=pass smtp.mailfrom=beispiel.de; dmarc=pass (p=REJECT) header.from=beispiel.de",
        );
        assert_eq!(
            pass,
            SenderAuth {
                dkim: Some(true),
                spf: Some(true),
                dmarc: Some(true),
                passed: vec!["beispiel.de".into()],
            }
        );
        assert_eq!(sender_warning(&b, from, &pass), None);
        let dmarc_fail = parse("mx.google.com; dkim=none; spf=softfail; dmarc=fail (p=NONE) header.from=beispiel.de");
        assert_eq!(sender_warning(&b, from, &dmarc_fail), Some("senderUnverified"));
        let dkim_fail = parse("mx.example; dkim=fail reason=\"bad signature\"");
        assert_eq!(dkim_fail.dmarc, None);
        assert_eq!(sender_warning(&b, from, &dkim_fail), Some("senderUnverified"));
        // One valid signature among several is enough.
        let two = parse("mx; dkim=fail header.d=x.example; dkim=pass header.d=beispiel.de");
        assert_eq!(two.dkim, Some(true));
        assert_eq!(parse("mx; none"), SenderAuth::default());
        assert_eq!(sender_warning(&b, from, &two), None);
    }

    #[test]
    fn arena_sender_bypasses_are_closed() {
        let b = broker();
        let pass_evil = SenderAuth::parse(
            "mx.provider.example; dkim=pass header.d=evil.example; spf=pass smtp.mailfrom=evil.example; dmarc=pass header.from=evil.example",
        );
        // A8: an address in a comment or a second mailbox does not count.
        let m = crate::mail::parse_incoming(
            1,
            b"From: x@evil.example (<datenschutz@beispiel.de>)\r\nSubject: Re\r\n\r\nok",
        )
        .unwrap();
        assert_eq!(sender_warning(&b, &m.from, &pass_evil), Some("senderUnknown"));
        assert_eq!(
            sender_warning(&b, "x <x@evil.example>, <datenschutz@beispiel.de>", &pass_evil),
            Some("senderUnknown")
        );
        // A9: no DMARC, SPF failed, no DKIM: not verified.
        let spf_fail = SenderAuth::parse(
            "mx.provider.example; dkim=none; spf=fail smtp.mailfrom=beispiel.de; dmarc=none header.from=beispiel.de",
        );
        assert_eq!(
            sender_warning(&b, "datenschutz@beispiel.de", &spf_fail),
            Some("senderUnverified")
        );
        // A9: a passing signature of another domain does not verify the broker's From.
        let other = SenderAuth::parse("mx; dkim=fail header.d=beispiel.de; dkim=pass header.d=evil.example");
        assert_eq!(
            sender_warning(&b, "datenschutz@beispiel.de", &other),
            Some("senderUnverified")
        );
        // An aligned SPF pass without DMARC is enough.
        let spf_ok = SenderAuth::parse("mx; dkim=none; spf=pass smtp.mailfrom=bounce@mail.beispiel.de");
        assert_eq!(sender_warning(&b, "datenschutz@beispiel.de", &spf_ok), None);
    }
}

/// Tag of the newest published (not draft) release with `catalog.json` and its signature.
/// The API lists releases newest first; pre-releases count, so alpha and beta users are
/// served too.
fn newest_catalog_release(releases: &[serde_json::Value]) -> Option<String> {
    releases.iter().find_map(|r| {
        if r["draft"].as_bool() != Some(false) {
            return None;
        }
        let names: Vec<&str> = r["assets"]
            .as_array()?
            .iter()
            .filter_map(|a| a["name"].as_str())
            .collect();
        (names.contains(&"catalog.json") && names.contains(&"catalog.json.minisig"))
            .then(|| r["tag_name"].as_str().map(str::to_string))
            .flatten()
            .filter(|t| t.chars().all(|c| c.is_ascii_alphanumeric() || ".-_".contains(c)))
    })
}

#[cfg(test)]
mod catalog_release_tests {
    use super::newest_catalog_release;
    use serde_json::json;

    #[test]
    fn picks_newest_published_release_with_signed_catalog() {
        let list = json!([
            {"tag_name": "v1.0.0-beta.1", "draft": true,
             "assets": [{"name": "catalog.json"}, {"name": "catalog.json.minisig"}]},
            {"tag_name": "v1.0.0-alpha.2", "draft": false, "prerelease": true,
             "assets": [{"name": "catalog.json"}]},
            {"tag_name": "v1.0.0-alpha.1", "draft": false, "prerelease": true,
             "assets": [{"name": "catalog.json"}, {"name": "catalog.json.minisig"}]},
        ]);
        let list = list.as_array().unwrap();
        assert_eq!(newest_catalog_release(list).as_deref(), Some("v1.0.0-alpha.1"));
        assert_eq!(newest_catalog_release(&list[..2]), None);
        let odd = json!([{"tag_name": "v1/../x", "draft": false,
            "assets": [{"name": "catalog.json"}, {"name": "catalog.json.minisig"}]}]);
        assert_eq!(newest_catalog_release(odd.as_array().unwrap()), None);
    }
}

/// Embedded catalog, or a newer verified download from a previous update.
fn load_catalog(paths: &Paths) -> Result<Catalog> {
    let embedded = Catalog::embedded()?;
    let (Some(pk), Ok(json)) = (crate::catalog::CATALOG_PUBLIC_KEY, std::fs::read(paths.catalog_cache())) else {
        return Ok(embedded);
    };
    let Ok(sig) = std::fs::read_to_string(paths.catalog_cache().with_extension("json.minisig")) else {
        return Ok(embedded);
    };
    if crate::catalog::verify_signed(&json, &sig, pk).is_err() {
        return Ok(embedded);
    }
    match std::str::from_utf8(&json).ok().and_then(|s| Catalog::from_json(s).ok()) {
        Some(c) if c.is_newer_than(&embedded) => Ok(c),
        _ => Ok(embedded),
    }
}

fn letter_label(kind: RequestKind, lang: &str) -> Option<String> {
    match kind {
        RequestKind::Bundle | RequestKind::Access | RequestKind::Reminder | RequestKind::IdentityReply => {
            Some(t(lang, &format!("letter.{}", kind.as_str())))
        }
        RequestKind::LeakAccess | RequestKind::LeakDamages => Some(t(lang, &format!("letter.{}", kind.as_str()))),
        RequestKind::Complaint | RequestKind::Mandate => None,
    }
}

/// When something actually happened: the mail's own date for replies, the expiry date
/// for an overdue deadline – not the moment 404ME noticed it.
fn event_date(e: &crate::store::Event, case: &Request) -> DateTime<Utc> {
    let p = &e.payload;
    match e.kind.as_str() {
        "reply" => p
            .get("date")
            .and_then(|v| v.as_str())
            .and_then(|v| DateTime::parse_from_rfc3339(v).ok())
            .map(|d| d.with_timezone(&Utc))
            .filter(|d| *d <= e.at)
            .unwrap_or(e.at),
        "status" if p.get("to").and_then(|v| v.as_str()) == Some(Status::Overdue.as_str()) => {
            let recorded = p
                .get("deadline")
                .and_then(|v| v.as_str())
                .and_then(|v| DateTime::parse_from_rfc3339(v).ok())
                .map(|d| d.with_timezone(&Utc));
            // Recorded before 1.0.0-rc.2 without the deadline: the latest one that had passed.
            recorded
                .or_else(|| {
                    [case.extended_until, case.deadline_at]
                        .into_iter()
                        .flatten()
                        .map(deadlines::last_day)
                        .filter(|d| *d <= e.at)
                        .max()
                })
                .unwrap_or(e.at)
        }
        // A letter marked as sent later counts from its real send date (not a case that
        // goes back to waiting after an extension or an identity reply).
        "status"
            if p.get("to").and_then(|v| v.as_str()) == Some(Status::Sent.as_str())
                && p.get("from").and_then(|v| v.as_str()) == Some(Status::Draft.as_str()) =>
        {
            case.sent_at.filter(|d| *d <= e.at).unwrap_or(e.at)
        }
        _ => e.at,
    }
}

/// The words before the deadline in the request letters (`templates/<lang>/bundle.j2`,
/// `access.j2`, `leak_access.j2`; checked by a test). First today's wording, then the one
/// of 1.0.0-alpha.1, whose unsent drafts may still exist.
fn deadline_phrases(lang: &str) -> &'static [&'static str] {
    match crate::i18n::normalize(lang) {
        "de" => &["also bis zum ", "bis spätestens "],
        "fr" => &["au plus tard le "],
        "es" => &["a más tardar el "],
        "it" => &["ossia entro il ", "rispondere entro il "],
        "ru" => &["не позднее "],
        "bg" => &["т.е. до ", "не по-късно от "],
        "tr" => &["en geç "],
        _ => &["i.e. by ", "reply by "],
    }
}

/// [`describe_event`] for letters and dossiers: a doubtful sender stays marked, but
/// without the advice addressed to the user.
fn describe_timeline_event(e: &crate::store::Event, lang: &str) -> Option<String> {
    let doubtful = |v: &serde_json::Value| matches!(v.as_str(), Some("senderUnknown" | "senderUnverified"));
    if e.kind != "reply" || !e.payload.get("sender_warning").is_some_and(doubtful) {
        return describe_event(e, lang);
    }
    let mut plain = e.clone();
    if let Some(o) = plain.payload.as_object_mut() {
        o.remove("sender_warning");
    }
    describe_event(&plain, lang).map(|text| format!("{text} – {}", t(lang, "timeline.sender_unconfirmed")))
}

fn describe_event(e: &crate::store::Event, lang: &str) -> Option<String> {
    let p = &e.payload;
    let s = |k: &str| p.get(k).and_then(|v| v.as_str()).unwrap_or_default().to_string();
    Some(match e.kind.as_str() {
        "reply" => {
            let text = tf(lang, "event.reply", &[("from", &s("from")), ("subject", &s("subject"))]);
            match p.get("sender_warning").and_then(|v| v.as_str()) {
                Some(w @ ("senderUnknown" | "senderUnverified")) => {
                    format!("{text} – {}", t(lang, &format!("sender.{w}")))
                }
                _ => text,
            }
        }
        "status" => match Status::parse(&s("to")).ok()? {
            to @ (Status::Query | Status::Rejected | Status::Overdue | Status::Completed) => {
                t(lang, &format!("event.{}", to.as_str()))
            }
            _ => return None,
        },
        "extension" => {
            let until = p
                .get("until")
                .and_then(|v| v.as_str())
                .and_then(|v| DateTime::parse_from_rfc3339(v).ok());
            let d = until
                .map(|d| fmt_date(deadlines::stored_extension(d.with_timezone(&Utc)), lang))
                .unwrap_or_default();
            tf(lang, "event.extension", &[("date", &d)])
        }
        "found" => tf(lang, "event.found", &[("url", &crate::mail::one_line(&s("url")))]),
        _ => return None,
    })
}

/// When a case begins for the history: a send recorded after the fact
/// (letter by post, entered later) can predate the draft.
fn case_start(c: &Request) -> DateTime<Utc> {
    c.sent_at.map_or(c.created_at, |s| s.min(c.created_at))
}

/// Everything stored about one broker for one profile.
struct BrokerFacts {
    profile_id: String,
    broker_id: String,
    /// Primary cases, oldest first, with their events.
    cases: Vec<(Request, Vec<crate::store::Event>)>,
    findings: Vec<Finding>,
}

struct Snapshot {
    state: ListingState,
    since: Option<DateTime<Utc>>,
    source: dashboard::Source,
    /// The latest case as it is now (for links and next steps).
    case: Option<Request>,
    contacted: bool,
    /// Phase at that moment (status and replies known then).
    phase: dashboard::Phase,
}

impl BrokerFacts {
    /// State as known at `at`, from evidence recorded until then. None if nothing existed yet.
    fn state_at(&self, at: DateTime<Utc>) -> Option<Snapshot> {
        let cases: Vec<&(Request, Vec<crate::store::Event>)> =
            self.cases.iter().filter(|(c, _)| case_start(c) <= at).collect();
        let findings: Vec<&Finding> = self.findings.iter().filter(|f| f.at <= at).collect();
        if cases.is_empty() && findings.is_empty() {
            return None;
        }
        let contacted = cases.iter().any(|(c, _)| c.sent_at.is_some_and(|t| t <= at));
        // Latest completion before `at` (any case): older findings no longer prove a listing.
        let last_completion = cases
            .iter()
            .flat_map(|(c, ev)| ev.iter().map(move |e| (c, e)))
            .filter(|(_, e)| e.kind == "status" && e.payload.get("to").and_then(|v| v.as_str()) == Some("completed"))
            .map(|(c, e)| event_date(e, c))
            .filter(|t| *t <= at)
            .max();
        let finding = findings
            .iter()
            .filter(|f| last_completion.is_none_or(|c| f.at > c))
            .max_by_key(|f| f.at);
        let latest = cases.last();
        let status_change = latest.and_then(|(c, ev)| {
            ev.iter()
                .filter(|e| e.kind == "status")
                .map(|e| (event_date(e, c), e))
                // The last one recorded counts: a missed deadline is dated before the day it
                // was noticed, and so perhaps before the previous change (RC/4).
                .rfind(|(t, _)| *t <= at)
                .and_then(|(t, e)| {
                    let to = e.payload.get("to").and_then(|v| v.as_str())?;
                    Some((t, Status::parse(to).ok()?))
                })
        });
        let status = latest.map(|(c, _)| {
            status_change
                .map(|(_, s)| s)
                .unwrap_or(if c.sent_at.is_some_and(|t| t <= at) {
                    Status::Sent
                } else {
                    Status::Draft
                })
        });
        let outcome = latest.and_then(|(_, ev)| {
            ev.iter()
                .filter(|e| e.kind == "outcome" && e.at <= at)
                .max_by_key(|e| e.at)
        });
        let reply_confirmed = latest.and_then(|(c, ev)| {
            ev.iter()
                .filter(|e| {
                    e.kind == "reply"
                        && e.payload.get("suggestion").and_then(|v| v.as_str()) == Some(ReplyClass::Confirmed.as_str())
                })
                .map(|e| event_date(e, c))
                .filter(|t| *t <= at)
                .max()
        });
        let replied = latest.is_some_and(|(c, ev)| ev.iter().any(|e| e.kind == "reply" && event_date(e, c) <= at));
        let phase = dashboard::Phase::of(status, replied);
        let listed = finding.is_some() || reply_confirmed.is_some();
        let state = dashboard::listing_state(
            status,
            outcome
                .and_then(|e| e.payload.get("outcome").and_then(|v| v.as_str()))
                .and_then(Outcome::parse),
            listed,
        );
        let none = dashboard::Source {
            kind: "none".into(),
            at: None,
            url: None,
        };
        let (since, source) = match state {
            ListingState::Removed | ListingState::NotListed => {
                let src = outcome
                    .and_then(|e| e.payload.get("source").and_then(|v| v.as_str()))
                    .unwrap_or("status")
                    .to_string();
                let t = status_change.map(|(t, _)| t);
                (
                    t,
                    dashboard::Source {
                        kind: src,
                        at: outcome.map(|e| e.at).or(t),
                        url: None,
                    },
                )
            }
            ListingState::Listed | ListingState::InProgress | ListingState::ListedAgain => match finding {
                Some(f) => (
                    Some(f.at.max(status_change.map(|(t, _)| t).unwrap_or(f.at))),
                    dashboard::Source {
                        kind: "finding".into(),
                        at: Some(f.at),
                        url: Some(f.url.clone()),
                    },
                ),
                None => (
                    reply_confirmed,
                    dashboard::Source {
                        kind: "reply".into(),
                        at: reply_confirmed,
                        url: None,
                    },
                ),
            },
            ListingState::Stuck => {
                let t = status_change.map(|(t, _)| t);
                (
                    t,
                    dashboard::Source {
                        kind: "status".into(),
                        at: t,
                        url: None,
                    },
                )
            }
            ListingState::Unknown => (
                status_change
                    .map(|(t, _)| t)
                    .or(latest.and_then(|(c, _)| c.sent_at.filter(|t| *t <= at)))
                    .or(latest.map(|(c, _)| c.created_at)),
                none,
            ),
        };
        Some(Snapshot {
            phase,
            state,
            since,
            source,
            case: latest.map(|(c, _)| c.clone()),
            contacted,
        })
    }
}

/// One line for the dashboard history.
fn feed_text(e: &crate::store::Event, lang: &str) -> Option<String> {
    let p = &e.payload;
    let s = |k: &str| p.get(k).and_then(|v| v.as_str()).unwrap_or_default().to_string();
    Some(match e.kind.as_str() {
        "outcome" => match Outcome::parse(&s("outcome"))? {
            Outcome::Deleted => t(lang, "event.outcome_deleted"),
            Outcome::NoData => t(lang, "event.outcome_no_data"),
        },
        "status" => match Status::parse(&s("to")).ok()? {
            to @ (Status::Query | Status::Rejected | Status::Overdue) => t(lang, &format!("event.{}", to.as_str())),
            Status::Refound => t(lang, "event.refound"),
            Status::ComplaintFiled => t(lang, "event.complaint_filed"),
            Status::Escalated => t(lang, "event.escalated"),
            _ => return None,
        },
        "recheck_due" => t(lang, "event.recheck_due"),
        _ => return describe_event(e, lang),
    })
}

/// A file name that stays one plain entry in the evidence store and in a dossier
/// ZIP on every system: no path separators, control characters, leading dots or
/// reserved characters, at most 120 characters.
fn safe_file_name(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let cleaned: String = base
        .chars()
        .map(|c| match c {
            c if c.is_control() => '_',
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c => c,
        })
        .collect();
    let trimmed = cleaned.trim().trim_start_matches('.');
    let mut out: String = trimmed.chars().take(120).collect();
    if out.is_empty() {
        out = "file".to_string();
    }
    out
}

#[cfg(test)]
mod name_tests {
    #[test]
    fn evidence_names_are_plain() {
        assert_eq!(super::safe_file_name("..\\..\\evil.png"), "evil.png");
        assert_eq!(super::safe_file_name("a/b/c.txt"), "c.txt");
        assert_eq!(super::safe_file_name(".hidden"), "hidden");
        assert_eq!(super::safe_file_name("x\ny|z.pdf"), "x_y_z.pdf");
        assert_eq!(super::safe_file_name(""), "file");
    }
}

#[cfg(test)]
mod catalog_apply_tests {
    use super::*;

    /// The network part (`fetch_catalog`) is not run in tests; this checks what
    /// happens with an already verified download.
    #[test]
    fn only_a_newer_catalog_is_applied_and_cached() {
        let dir = tempfile::tempdir().unwrap();
        let base = Catalog::embedded().unwrap();
        let mut e = Engine::with_parts(
            Store::in_memory().unwrap(),
            base.clone(),
            Paths::at(dir.path().to_path_buf()),
        )
        .unwrap();
        let fetched = |c: Catalog| FetchedCatalog {
            json: c.to_json().unwrap().into_bytes(),
            sig: "untrusted comment: test\n".into(),
            catalog: c,
        };
        // Same version: nothing changes, nothing is written.
        assert_eq!(e.apply_catalog(fetched(base.clone())).unwrap(), None);
        assert!(!e.paths.catalog_cache().exists());

        let mut newer = base.clone();
        newer.version = format!("{}.7", base.version);
        newer.brokers.truncate(1);
        let v = e.apply_catalog(fetched(newer.clone())).unwrap();
        assert_eq!(v.as_deref(), Some(newer.version.as_str()));
        assert_eq!(e.catalog.version, newer.version);
        assert_eq!(e.catalog.brokers.len(), 1);
        let cached = std::fs::read_to_string(e.paths.catalog_cache()).unwrap();
        assert_eq!(Catalog::from_json(&cached).unwrap().version, newer.version);
        let sig = std::fs::read_to_string(e.paths.catalog_cache().with_extension("json.minisig")).unwrap();
        assert_eq!(sig, "untrusted comment: test\n");
        // The cache is not trusted on the next start: the signature is not valid.
        assert_eq!(load_catalog(&e.paths).unwrap().version, base.version);
        // An older one is ignored.
        assert_eq!(e.apply_catalog(fetched(base)).unwrap(), None);
        assert_eq!(e.catalog.version, newer.version);
    }

    #[test]
    fn event_descriptions() {
        let ev = |kind: &str, payload: serde_json::Value| crate::store::Event {
            id: 1,
            request_id: "r".into(),
            at: Utc::now(),
            kind: kind.into(),
            payload,
        };
        assert_eq!(describe_event(&ev("note", json!({})), "en"), None);
        assert_eq!(describe_event(&ev("status", json!({"to": "sent"})), "en"), None);
        assert_eq!(describe_event(&ev("status", json!({"to": "bogus"})), "en"), None);
        assert_eq!(
            describe_event(&ev("status", json!({"to": "completed"})), "en"),
            Some(t("en", "event.completed"))
        );
        // A broken extension date still gives a line.
        let s = describe_event(&ev("extension", json!({"until": "kaputt"})), "en").unwrap();
        assert_eq!(s, tf("en", "event.extension", &[("date", "")]));
        let s = describe_event(
            &ev(
                "reply",
                json!({"from": "a@b", "subject": "Re", "sender_warning": "other"}),
            ),
            "en",
        )
        .unwrap();
        assert_eq!(s, tf("en", "event.reply", &[("from", "a@b"), ("subject", "Re")]));
        assert_eq!(feed_text(&ev("outcome", json!({"outcome": "?"})), "en"), None);
        assert_eq!(feed_text(&ev("status", json!({"to": "draft"})), "en"), None);
        assert_eq!(
            feed_text(&ev("found", json!({"url": "https://x.example/\nInjected"})), "en"),
            Some(tf("en", "event.found", &[("url", "https://x.example/ Injected")]))
        );
        assert_eq!(letter_label(RequestKind::Mandate, "en"), None);
    }
}

/// A broker's postal address without a leading repetition of its name ("SCHUFA Holding AG,
/// SCHUFA Holding AG, Abteilung …" in the mandate, B2 round 1).
fn postal_without_name(name: &str, postal: &str) -> String {
    let p = postal.trim();
    match p.strip_prefix(name.trim()) {
        Some(rest) if rest.is_empty() || rest.starts_with([',', '\n']) => {
            rest.trim_start_matches([',', '\n', ' ']).to_string()
        }
        _ => p.to_string(),
    }
}

#[cfg(test)]
mod postal_tests {
    /// Restating a draft's deadline depends on these words.
    #[test]
    fn deadline_phrase_matches_every_request_template() {
        for lang in ["de", "en", "fr", "es", "it", "ru", "bg", "tr"] {
            for kind in ["bundle", "access", "leak_access"] {
                let path = format!("{}/../../templates/{lang}/{kind}.j2", env!("CARGO_MANIFEST_DIR"));
                let text = std::fs::read_to_string(&path).unwrap();
                let want = format!("{}{{{{ request.deadline }}}}", super::deadline_phrases(lang)[0]);
                assert_eq!(text.matches(&want).count(), 1, "{path}");
            }
        }
    }

    use super::postal_without_name;

    #[test]
    fn drops_a_repeated_name_only() {
        assert_eq!(
            postal_without_name("SCHUFA Holding AG", "SCHUFA Holding AG, Postfach 10 34 41, 50474 Köln"),
            "Postfach 10 34 41, 50474 Köln"
        );
        assert_eq!(postal_without_name("Acme", "Acme\nWeg 1"), "Weg 1");
        assert_eq!(postal_without_name("Acme", "Acmestraße 1"), "Acmestraße 1");
        assert_eq!(postal_without_name("Acme", "Weg 1"), "Weg 1");
    }
}
