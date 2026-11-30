//! High-level operations used by the CLI and the desktop app.
//!
//! Every rule derived from the legal analysis (docs/legal/LEGAL-FRAMEWORK.md) is
//! enforced here, so that no front end can bypass it.

use std::collections::HashSet;
use std::path::PathBuf;

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::catalog::{Broker, Catalog};
use crate::classify::{ReplyClass, classify};
use crate::dossier;
use crate::error::{Error, Result};
use crate::i18n::{fmt_date, t, tf};
use crate::mail::{self, MailConfig, OutgoingMail};
use crate::model::{Channel, Profile, Request, RequestKind, Status, deadlines, new_id, new_reference};
use crate::paths::Paths;
use crate::search::{self, SearchOutcome};
use crate::secrets;
use crate::store::{Evidence, Finding, Store};
use crate::templates::{Letter, Templates};

pub struct Engine {
    pub store: Store,
    pub catalog: Catalog,
    pub templates: Templates,
    pub paths: Paths,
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
}

/// Created drafts and (broker id, reason) for skipped brokers.
pub type CreateManyResult = (Vec<Request>, Vec<(String, String)>);

/// What `tick` did.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TickReport {
    pub overdue: Vec<String>,
    pub reminders_drafted: Vec<String>,
    pub complaints_drafted: Vec<String>,
    pub authority_silent: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncedReply {
    pub reference: String,
    pub broker_id: String,
    pub from: String,
    pub subject: String,
    pub suggestion: ReplyClass,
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
            return Err(Error::NotFound("no 404ME data found – run `404me init` first".into()));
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
        })
    }

    pub fn with_store(store: Store, paths: Paths) -> Result<Self> {
        let catalog = load_catalog(&paths)?;
        Ok(Self {
            store,
            catalog,
            templates: Templates::new()?,
            paths,
        })
    }

    // ------------------------------------------------------------ settings

    pub fn mail_config(&self) -> Result<Option<MailConfig>> {
        self.store
            .setting("mail")?
            .map(|s| Ok(serde_json::from_str(&s)?))
            .transpose()
    }

    pub fn set_mail_config(&self, cfg: &MailConfig, password: Option<&str>) -> Result<()> {
        if let Some(pw) = password {
            secrets::set(&secrets::smtp_password_name(&cfg.username), pw)?;
        }
        self.store.set_setting("mail", &serde_json::to_string(cfg)?)
    }

    fn mail_password(&self, cfg: &MailConfig) -> Result<String> {
        if let Ok(pw) = std::env::var("FOUR04ME_SMTP_PASSWORD") {
            return Ok(pw);
        }
        secrets::get(&secrets::smtp_password_name(&cfg.username))?
            .ok_or_else(|| Error::Secret("no mail password stored – run `404me mail setup`".into()))
    }

    // ------------------------------------------------------------ profiles

    pub fn add_profile(&self, mut p: Profile) -> Result<Profile> {
        if p.id.is_empty() {
            p.id = new_id();
        }
        p.country = p.country.to_uppercase();
        p.region = p.region.map(|r| r.to_uppercase());
        self.store.save_profile(&p)?;
        Ok(p)
    }

    // ------------------------------------------------------------ requests

    pub fn broker(&self, id: &str) -> Result<&Broker> {
        self.catalog
            .broker(id)
            .ok_or_else(|| Error::NotFound(format!("broker {id}")))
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
            Status::Escalated => Err(Error::Policy(format!(
                "case {} was handed over for individual advice; open a new case only after that has concluded",
                last.reference
            ))),
            s if s.is_open() => Err(Error::Policy(format!(
                "case {} with this broker is still open ({}) – no duplicate requests",
                last.reference,
                s.label("en")
            ))),
            _ => Err(Error::Policy(format!(
                "case {} was completed; a new request is only allowed after the data has been found again (`404me found`)",
                last.reference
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
                "postal": b.contacts.postal.clone().unwrap_or_default(),
                "credit_agency": b.is_credit_agency(),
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
            json!({"request": {"ref": reference, "deadline": fmt_date(deadline, &lang)}, "with_access": opts.with_access}),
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
                    skipped.push((id.clone(), format!("unknown broker id {id} – see the catalog")))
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
            return Err(Error::Invalid("this profile has no agent – no mandate needed".into()));
        }
        let b = self.broker(broker_id)?;
        let lang = self.letter_language(&p, b);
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
        let rel = PathBuf::from(request_id).join(file_name);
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
        let lang = self.letter_language(&p, self.broker(&r.broker_id)?);
        let new = fmt_date(deadlines::response_deadline(at), &lang);
        if r.body.contains(&new) {
            return Ok(false);
        }
        // The text states the deadline as of the last refresh, some day since creation.
        let mut day = at;
        while day >= r.created_at - Duration::days(1) {
            let old = fmt_date(deadlines::response_deadline(day), &lang);
            if r.body.contains(&old) {
                r.body = r.body.replace(&old, &new);
                return Ok(true);
            }
            day -= Duration::days(1);
        }
        Ok(false)
    }

    /// Bring a draft's deadline text up to today before it is shown, printed or copied.
    pub fn refresh_draft(&self, request_id: &str) -> Result<Request> {
        let mut r = self.store.request(request_id)?;
        if self.refresh_deadline_text(&mut r, Utc::now())? {
            self.store.update_request(&r)?;
        }
        Ok(r)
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

    /// Send a draft through SMTP. Respects the hourly limit.
    pub fn send(&self, request_id: &str) -> Result<Request> {
        let mut r = self.store.request(request_id)?;
        if r.status != Status::Draft {
            return Err(Error::Policy(format!("{} was already sent", r.reference)));
        }
        let cfg = self
            .mail_config()?
            .ok_or_else(|| Error::Invalid("no mail account configured – run `404me mail setup`".into()))?;
        if self.sent_count_last_hour()? >= cfg.max_per_hour as usize {
            return Err(Error::Policy(format!(
                "hourly limit of {} mails reached – try again later",
                cfg.max_per_hour
            )));
        }
        let to = r.recipient.clone().filter(|t| t.contains('@')).ok_or_else(|| {
            Error::Invalid(format!(
                "{} has no email recipient – use a letter or the web form",
                r.reference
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
        let pw = self.mail_password(&cfg)?;
        mail::send_smtp(&cfg, &pw, &msg)?;
        r.message_id = Some(mid);
        self.store_evidence(&r.id, "mail_sent", &format!("{}.eml", r.reference), &msg.formatted())?;
        self.mark_sent(&mut r, Channel::Smtp, Utc::now())?;
        Ok(r)
    }

    /// Write a draft as .eml into the outbox; the user sends it from their mail program
    /// and then confirms with `mark_sent_manually`.
    pub fn export_eml(&self, request_id: &str) -> Result<PathBuf> {
        let mut r = self.store.request(request_id)?;
        let from = self
            .mail_config()?
            .map(|c| c.from_email)
            .or_else(|| self.store.profile(&r.profile_id).ok()?.emails.first().cloned())
            .unwrap_or_else(|| "absender@example.invalid".into());
        let cfg = MailConfig {
            from_name: self.sender(&self.store.profile(&r.profile_id)?)?.0,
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
            .ok_or_else(|| Error::Invalid("no email recipient".into()))?;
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
            return Err(Error::Policy(format!("{} was already sent", r.reference)));
        }
        self.mark_sent(&mut r, channel, at.unwrap_or_else(Utc::now))?;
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
            return Err(Error::Policy(format!(
                "cannot change {} from {} to {}",
                r.reference,
                r.status.label("en"),
                to.label("en")
            )));
        }
        let from = r.status;
        r.status = to;
        r.status_changed_at = Utc::now();
        self.store
            .log(&r.id, "status", json!({"from": from.as_str(), "to": to.as_str()}))?;
        Ok(())
    }

    /// Change the status of a case (user decision).
    pub fn set_status(&self, request_id: &str, to: Status, note: Option<&str>) -> Result<Request> {
        let mut r = self.store.request(request_id)?;
        if !r.kind.is_primary() {
            return Err(Error::Invalid("status is tracked on the main request of a case".into()));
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
        let sent = r.sent_at.ok_or_else(|| Error::Invalid("request not sent yet".into()))?;
        let max = deadlines::max_extension(sent);
        r.extended_until = Some(until.min(max));
        self.store.update_request(&r)?;
        self.store.log(
            &r.id,
            "extension",
            json!({"until": r.extended_until, "capped": until > max}),
        )?;
        Ok(r)
    }

    fn child_letter(
        &self,
        parent: &Request,
        kind: RequestKind,
        letter: Letter,
        recipient: Option<String>,
        channel: Channel,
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
            json!({"kind": kind.as_str(), "reference": r.reference}),
        )?;
        Ok(r)
    }

    fn parent_ctx(&self, parent: &Request, lang: &str) -> serde_json::Value {
        json!({"parent": {
            "ref": parent.reference,
            "sent_date": parent.sent_at.map(|d| fmt_date(d, lang)).unwrap_or_default(),
            "deadline": parent.effective_deadline().map(|d| fmt_date(d, lang)).unwrap_or_default(),
            "body": parent.body,
        }})
    }

    pub fn draft_reminder(&self, case_id: &str) -> Result<Request> {
        let parent = self.store.request(case_id)?;
        let p = self.store.profile(&parent.profile_id)?;
        let b = self.broker(&parent.broker_id)?;
        let lang = self.letter_language(&p, b);
        let letter = self.render(&p, b, "reminder", &lang, self.parent_ctx(&parent, &lang))?;
        self.child_letter(
            &parent,
            RequestKind::Reminder,
            letter,
            parent.recipient.clone(),
            parent.channel,
        )
    }

    pub fn draft_identity_reply(&self, case_id: &str) -> Result<Request> {
        let parent = self.store.request(case_id)?;
        let p = self.store.profile(&parent.profile_id)?;
        let b = self.broker(&parent.broker_id)?;
        let lang = self.letter_language(&p, b);
        let letter = self.render(&p, b, "identity_reply", &lang, self.parent_ctx(&parent, &lang))?;
        self.child_letter(
            &parent,
            RequestKind::IdentityReply,
            letter,
            parent.recipient.clone(),
            parent.channel,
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
            if let Some(text) = describe_event(&e, lang) {
                entries.push((event_date(&e, parent), text));
            }
        }
        entries.sort_by_key(|(t, _)| *t);
        Ok(entries)
    }

    /// Prepare an Art. 77 complaint to the authority at the user's residence.
    /// `reason`: no_response | rejected | obstruction | refound
    pub fn draft_complaint(&self, case_id: &str, reason: &str) -> Result<Request> {
        if !matches!(reason, "no_response" | "rejected" | "obstruction" | "refound") {
            return Err(Error::Invalid(format!("unknown complaint reason {reason}")));
        }
        let mut parent = self.store.request(case_id)?;
        let p = self.store.profile(&parent.profile_id)?;
        let b = self.broker(&parent.broker_id)?;
        let authority = self
            .catalog
            .authority_for(&p.country, p.region.as_deref())
            .ok_or_else(|| Error::NotFound(format!("no supervisory authority in catalog for {}", p.country)))?
            .clone();
        // The complaint goes to the authority of the person's own country.
        let lang_owned = p.letter_language_for(&p.country);
        let lang = lang_owned.as_str();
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
        let letter = self.render(
            &p,
            b,
            "complaint",
            lang,
            json!({
                "authority": authority,
                "broker": {"name": b.name, "postal": b.contacts.postal.clone().unwrap_or_default()},
                "timeline": timeline,
                "reason": reason,
                "attachments": attachments,
                "finding": finding.map(|f| json!({"date": fmt_date(f.at, lang), "url": f.url})),
                "parent": {"ref": parent.reference},
            }),
        )?;
        let (channel, recipient) = match (&authority.complaint_url, &authority.email) {
            (Some(u), _) => (Channel::Portal, Some(u.clone())),
            (None, Some(e)) => (Channel::Smtp, Some(e.clone())),
            _ => (Channel::Letter, authority.postal.clone()),
        };
        let c = self.child_letter(&parent, RequestKind::Complaint, letter, recipient, channel)?;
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
            return Err(Error::Invalid("not a complaint".into()));
        }
        if c.status == Status::Draft {
            let ch = c.channel;
            self.mark_sent(&mut c, ch, at.unwrap_or_else(Utc::now))?;
        }
        let mut parent = self.store.request(c.parent_id.as_deref().unwrap_or_default())?;
        self.set_status_inner(&mut parent, Status::ComplaintFiled)?;
        self.store.update_request(&parent)?;
        Ok(parent)
    }

    /// Hand a case over for individual advice instead of arguing automatically (§ 2 RDG).
    pub fn escalate(&self, case_id: &str, to_whom: &str) -> Result<Request> {
        let r = self.set_status(case_id, Status::Escalated, Some(&format!("handed over to {to_whom}")))?;
        Ok(r)
    }

    /// Record that the person's data was found again after completion.
    pub fn record_finding(&self, profile_id: &str, broker_id: &str, url: &str, snippet_hash: &str) -> Result<Finding> {
        let cases = self.store.cases(profile_id, broker_id)?;
        let last = cases.into_iter().rfind(|c| c.kind.is_primary());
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
        let p = self.store.profile(profile_id)?;
        let b = self.broker(broker_id)?;
        let key = format!("search-last:{}", b.id);
        if let Some(last) = self
            .store
            .setting(&key)?
            .and_then(|s| DateTime::parse_from_rfc3339(&s).ok())
        {
            if Utc::now() - last.with_timezone(&Utc) < Duration::minutes(1) {
                return Err(Error::Policy(
                    "rate limit: at most one search per broker and minute".into(),
                ));
            }
        }
        self.store.set_setting(&key, &Utc::now().to_rfc3339())?;
        let out = search::search(b, &p)?;
        if let SearchOutcome::Found { url, snippet_hash } = &out {
            let completed = self
                .store
                .cases(profile_id, broker_id)?
                .iter()
                .any(|c| c.status == Status::Completed);
            if completed {
                self.record_finding(profile_id, broker_id, url, snippet_hash)?;
            }
        }
        Ok(out)
    }

    // ------------------------------------------------------------ deadlines

    /// Advance deadlines: mark overdue cases, draft reminders and complaints.
    pub fn tick(&self, now: DateTime<Utc>) -> Result<TickReport> {
        let mut rep = TickReport::default();
        for mut r in self.store.requests()? {
            if !r.kind.is_primary() {
                continue;
            }
            match r.status {
                Status::Sent | Status::Query => {
                    if let Some(d) = r.effective_deadline() {
                        if now > d {
                            self.set_status_inner(&mut r, Status::Overdue)?;
                            self.store.update_request(&r)?;
                            rep.overdue.push(r.reference.clone());
                        }
                    }
                }
                _ => {}
            }
            match r.status {
                Status::Overdue => {
                    let d = r.effective_deadline().unwrap_or(now);
                    let has_reminder = self
                        .store
                        .children(&r.id)?
                        .iter()
                        .any(|c| c.kind == RequestKind::Reminder);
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
                    if let Some(t) = reminded_at {
                        if now >= deadlines::complaint_due(t) && !has_complaint {
                            let c = self.draft_complaint(&r.id, "no_response")?;
                            rep.complaints_drafted.push(c.reference);
                        }
                    }
                }
                Status::ComplaintFiled => {
                    let filed = self
                        .store
                        .children(&r.id)?
                        .iter()
                        .filter(|c| c.kind == RequestKind::Complaint)
                        .filter_map(|c| c.sent_at)
                        .max();
                    let flagged = self.store.events(&r.id)?.iter().any(|e| e.kind == "authority_silent");
                    if let Some(t) = filed {
                        if now >= deadlines::authority_silence(t) && !flagged {
                            self.store.log(
                                &r.id,
                                "authority_silent",
                                json!({"since": t, "hint": "Art. 78(2) GDPR"}),
                            )?;
                            rep.authority_silent.push(r.reference.clone());
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(rep)
    }

    /// Sending a reminder moves the case to "reminded".
    pub fn after_child_sent(&self, child_id: &str) -> Result<()> {
        let c = self.store.request(child_id)?;
        if let Some(pid) = &c.parent_id {
            let mut p = self.store.request(pid)?;
            let target = match c.kind {
                RequestKind::Reminder => Some(Status::Reminded),
                RequestKind::IdentityReply => Some(Status::Sent),
                _ => None,
            };
            if let Some(t) = target {
                if p.status.can_transition(t) {
                    self.set_status_inner(&mut p, t)?;
                    self.store.update_request(&p)?;
                }
            }
        }
        Ok(())
    }

    // ------------------------------------------------------------ replies

    /// Read replies from IMAP and attach them to their cases.
    pub fn sync_replies(&self) -> Result<Vec<SyncedReply>> {
        let cfg = self
            .mail_config()?
            .ok_or_else(|| Error::Invalid("no mail account configured".into()))?;
        let pw = match std::env::var("FOUR04ME_IMAP_PASSWORD") {
            Ok(p) => p,
            Err(_) => secrets::get(&secrets::imap_password_name(&cfg.username))?
                .map(Ok)
                .unwrap_or_else(|| self.mail_password(&cfg))?,
        };
        let requests = self.store.requests()?;
        let Some(oldest) = requests.iter().filter_map(|r| r.sent_at).min() else {
            return Ok(vec![]);
        };
        let seen: HashSet<u32> = self
            .store
            .setting("imap-seen")?
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        let mails = mail::fetch_imap(&cfg, &pw, oldest - Duration::days(1), &seen)?;
        let mut seen = seen;
        let mut out = Vec::new();
        let ref_re = regex::Regex::new(r"404ME-[2-9A-HJ-NP-Z]{6}").expect("valid regex");
        for m in mails {
            seen.insert(m.uid);
            let mut target = None;
            for id in &m.in_reply_to {
                if let Some(r) = self.store.by_message_id(id)? {
                    target = Some(r);
                    break;
                }
            }
            if target.is_none() {
                if let Some(cap) = ref_re.find(&format!("{} {}", m.subject, m.text)) {
                    target = self.store.by_reference(cap.as_str())?;
                }
            }
            let Some(r) = target else { continue };
            let case_id = r.parent_id.clone().unwrap_or(r.id.clone());
            let case = self.store.request(&case_id)?;
            let suggestion = classify(&m.subject, &m.text);
            self.store_evidence(&case.id, "mail_received", &format!("reply-{}.eml", m.uid), &m.raw)?;
            self.store.log(
                &case.id,
                "reply",
                json!({"from": m.from, "subject": m.subject, "suggestion": suggestion, "date": m.date}),
            )?;
            out.push(SyncedReply {
                reference: case.reference.clone(),
                broker_id: case.broker_id.clone(),
                from: m.from,
                subject: m.subject,
                suggestion,
            });
        }
        self.store.set_setting("imap-seen", &serde_json::to_string(&seen)?)?;
        Ok(out)
    }

    /// Save a reply the user pasted or forwarded manually (no IMAP).
    pub fn add_reply_manually(&self, case_id: &str, raw_eml: &[u8]) -> Result<ReplyClass> {
        let case = self.store.request(case_id)?;
        let m = mail::parse_incoming(0, raw_eml)?;
        let suggestion = classify(&m.subject, &m.text);
        self.store_evidence(
            &case.id,
            "mail_received",
            &format!("reply-{}.eml", Utc::now().timestamp()),
            raw_eml,
        )?;
        self.store.log(
            &case.id,
            "reply",
            json!({"from": m.from, "subject": m.subject, "suggestion": suggestion, "date": m.date}),
        )?;
        Ok(suggestion)
    }

    /// Attach a screenshot or other file (e.g. after a web-form submission).
    pub fn attach_file(&self, case_id: &str, kind: &str, file_name: &str, bytes: &[u8]) -> Result<Evidence> {
        self.store.request(case_id)?;
        self.store_evidence(case_id, kind, file_name, bytes)
    }

    // ------------------------------------------------------------ overview

    /// Primary cases with their next step in `lang`.
    pub fn summaries(&self, profile_id: Option<&str>, lang: &str) -> Result<Vec<CaseSummary>> {
        let mut out = Vec::new();
        for r in self.store.requests()? {
            if !r.kind.is_primary() || profile_id.is_some_and(|p| p != r.profile_id) {
                continue;
            }
            let broker_name = self
                .catalog
                .broker(&r.broker_id)
                .map(|b| b.name.clone())
                .unwrap_or(r.broker_id.clone());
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
        let broker_name = self
            .catalog
            .broker(&case.broker_id)
            .map(|b| b.name.clone())
            .unwrap_or_default();
        // The dossier accompanies a complaint to the authority of the person's country.
        let p = self.store.profile(&case.profile_id)?;
        let lang = p.letter_language_for(&p.country);
        let timeline = self.case_timeline(&case, &lang)?;
        dossier::export(
            &dossier::DossierInput {
                case: &case,
                related: &related,
                events: &events,
                evidence: &evidence,
                broker_name: &broker_name,
                lang: &lang,
                timeline: &timeline,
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
            .ok_or_else(|| Error::NotFound(format!("evidence {evidence_id}")))?;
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
            return Err(Error::Policy(format!(
                "{} was already sent and stays in the record",
                r.reference
            )));
        }
        if let Some(pid) = &r.parent_id {
            self.store.log(
                pid,
                "discarded",
                json!({"kind": r.kind.as_str(), "reference": r.reference}),
            )?;
        }
        let _ = std::fs::remove_file(self.paths.outbox_dir().join(format!("{}.eml", r.reference)));
        self.store.delete_request(&r.id)
    }

    /// Delete a person with all cases, evidence and exported files.
    pub fn delete_profile(&self, profile_id: &str) -> Result<()> {
        let requests = self.store.requests_for_profile(profile_id)?;
        self.store.delete_profile(profile_id)?;
        for r in requests {
            let _ = std::fs::remove_dir_all(self.paths.evidence_dir().join(&r.id));
            let _ = std::fs::remove_dir_all(self.paths.export_dir().join(&r.id));
            let _ = std::fs::remove_file(self.paths.outbox_dir().join(format!("{}.eml", r.reference)));
            let _ = std::fs::remove_file(self.paths.export_dir().join(format!("{}-dossier.zip", r.reference)));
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

    /// Drafts that can be sent by SMTP right now (no complaints – those are filed by the user).
    pub fn sendable_drafts(&self) -> Result<Vec<Request>> {
        Ok(self
            .store
            .requests()?
            .into_iter()
            .filter(|r| {
                r.status == Status::Draft
                    && r.channel == Channel::Smtp
                    && r.kind != RequestKind::Complaint
                    && r.recipient.as_deref().is_some_and(|t| t.contains('@'))
            })
            .collect())
    }

    /// Test the stored mail account.
    pub fn test_mail(&self) -> Result<()> {
        let cfg = self
            .mail_config()?
            .ok_or_else(|| Error::Invalid("no mail account configured".into()))?;
        mail::test_smtp(&cfg, &self.mail_password(&cfg)?)
    }

    /// Fetch a newer signed catalog from the project's releases.
    pub fn update_catalog(&mut self) -> Result<Option<String>> {
        let Some(pk) = crate::catalog::CATALOG_PUBLIC_KEY else {
            return Err(Error::Signature(
                "online catalog updates are disabled in this build (no signing key configured)".into(),
            ));
        };
        let base = "https://github.com/DamienDrash/404me/releases/latest/download";
        let client = reqwest::blocking::Client::builder()
            .user_agent(search::USER_AGENT)
            .build()
            .map_err(|e| Error::Net(e.to_string()))?;
        let get = |name: &str| -> Result<Vec<u8>> {
            let r = client
                .get(format!("{base}/{name}"))
                .send()
                .map_err(|e| Error::Net(e.to_string()))?;
            if !r.status().is_success() {
                return Err(Error::Net(format!("{name}: HTTP {}", r.status())));
            }
            Ok(r.bytes().map_err(|e| Error::Net(e.to_string()))?.to_vec())
        };
        let json = get("catalog.json")?;
        let sig = String::from_utf8(get("catalog.json.minisig")?).map_err(|e| Error::Signature(e.to_string()))?;
        crate::catalog::verify_signed(&json, &sig, pk)?;
        let cat = Catalog::from_json(std::str::from_utf8(&json).map_err(|e| Error::Invalid(e.to_string()))?)?;
        if cat.version <= self.catalog.version {
            return Ok(None);
        }
        std::fs::write(self.paths.catalog_cache(), &json)?;
        std::fs::write(self.paths.catalog_cache().with_extension("json.minisig"), sig)?;
        let v = cat.version.clone();
        self.catalog = cat;
        Ok(Some(v))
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
        Some(c) if c.version > embedded.version => Ok(c),
        _ => Ok(embedded),
    }
}

fn letter_label(kind: RequestKind, lang: &str) -> Option<String> {
    match kind {
        RequestKind::Bundle | RequestKind::Access | RequestKind::Reminder | RequestKind::IdentityReply => {
            Some(t(lang, &format!("letter.{}", kind.as_str())))
        }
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
            case.effective_deadline().filter(|d| *d <= e.at).unwrap_or(e.at)
        }
        _ => e.at,
    }
}

fn describe_event(e: &crate::store::Event, lang: &str) -> Option<String> {
    let p = &e.payload;
    let s = |k: &str| p.get(k).and_then(|v| v.as_str()).unwrap_or_default().to_string();
    Some(match e.kind.as_str() {
        "reply" => tf(lang, "event.reply", &[("from", &s("from")), ("subject", &s("subject"))]),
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
            let d = until.map(|d| fmt_date(d.with_timezone(&Utc), lang)).unwrap_or_default();
            tf(lang, "event.extension", &[("date", &d)])
        }
        "found" => tf(lang, "event.found", &[("url", &s("url"))]),
        _ => return None,
    })
}
