//! Tauri commands. Errors are returned as [`AppError`] (code, arguments and the
//! English message) so the UI can translate them (M2.4).
//!
//! All commands are `async` so they run off the main thread (SMTP, IMAP and file
//! dialogs block). The engine lock is never held while a dialog is open.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use four04me_core::catalog::{Authority, Broker, Category};
use four04me_core::classify::ReplyClass;
use four04me_core::engine::{
    CaseSummary, CreateOptions, LeakCheck, LeakSearchStatus, LeakView, ServicePickup, SyncedReply, TickReport,
};
use four04me_core::leak_services::{self, ImportCandidate, MailService};
use four04me_core::leaks::{self, Controller, Leak, LeakState};
use four04me_core::mail::{self, MailConfig};
use four04me_core::model::{Channel, Profile, Request, Status};
use four04me_core::search::SearchOutcome;
use four04me_core::store::{Event, Evidence, Finding};
use four04me_core::templates::Letter;
use four04me_core::{Engine, i18n, secrets};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

use crate::state::{self, Boot, Db, NoticeState, Notices, lock};

type Res<T> = Result<T, AppError>;

/// An error as the UI receives it. `code` is the stable message code (the key
/// `errors.<code>` in the app's locales) or `None`; `kind` is the error kind for
/// the translated prefix; `args` fill `{a}`, `{b}`, `{c}`; `message` is the
/// English text, used when the UI has no translation for the code.
#[derive(Debug, Serialize)]
pub struct AppError {
    code: Option<&'static str>,
    kind: &'static str,
    args: Vec<String>,
    message: String,
}

impl AppError {
    fn coded<const N: usize>(code: &'static str, args: [String; N], message: impl Into<String>) -> Self {
        AppError {
            code: Some(code),
            kind: "app",
            args: args.into(),
            message: message.into(),
        }
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl From<four04me_core::Error> for AppError {
    fn from(e: four04me_core::Error) -> Self {
        AppError {
            code: e.code(),
            kind: e.kind(),
            args: e.args().to_vec(),
            message: e.detail(),
        }
    }
}

impl From<String> for AppError {
    fn from(message: String) -> Self {
        AppError {
            code: None,
            kind: "app",
            args: Vec::new(),
            message,
        }
    }
}

impl From<&str> for AppError {
    fn from(message: &str) -> Self {
        message.to_string().into()
    }
}

fn not_ready() -> AppError {
    AppError::coded("notReady", [], "404ME is not set up yet")
}
const FORM_WINDOW: &str = "form-assistant";
/// Upper bound for files the user attaches (screenshots, PDFs, .eml).
const MAX_ATTACHMENT: u64 = 50 * 1024 * 1024;

/// UI language passed by the frontend; anything unknown becomes English.
fn ui_lang(lang: Option<String>) -> &'static str {
    i18n::normalize(lang.as_deref().unwrap_or("en"))
}

/// Plain errors from libraries (I/O, dialogs, threads) carry no code.
fn err(e: impl std::fmt::Display) -> AppError {
    e.to_string().into()
}

/// Run `f` with the open engine.
fn with<T>(db: &State<'_, Db>, f: impl FnOnce(&Engine) -> four04me_core::Result<T>) -> Res<T> {
    let g = lock(&db.0);
    let e = g.as_ref().ok_or_else(not_ready)?;
    f(e).map_err(AppError::from)
}

/// Run network work off the async runtime and without the database lock,
/// so the rest of the app stays usable while a server is slow (M2.3).
async fn offline<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Res<T> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(err)
}

/// Send one draft: build under the lock, deliver without it, record under it.
async fn send_one(db: &State<'_, Db>, id: &str) -> Res<Request> {
    let p = with(db, |e| e.prepare_send(id))?;
    let (p, delivered) = offline(move || {
        let r = Engine::deliver(&p);
        (p, r)
    })
    .await?;
    with(db, |e| {
        let r = e.finish_send(p, delivered)?;
        e.after_child_sent(&r.id)?;
        Ok(r)
    })
}

fn parse_day(s: &str, hour: u32, min: u32) -> Res<DateTime<Utc>> {
    let d = NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d")
        .map_err(|_| AppError::coded("invalidDate", [s.to_string()], format!("invalid date: {s}")))?;
    let t = d
        .and_hms_opt(hour, min, 0)
        .ok_or_else(|| AppError::coded("invalidTime", [], "invalid time"))?;
    Ok(Utc.from_utc_datetime(&t))
}

fn opt_day(s: Option<String>) -> Res<Option<DateTime<Utc>>> {
    s.filter(|x| !x.trim().is_empty())
        .map(|x| parse_day(&x, 12, 0))
        .transpose()
}

fn https_url(s: &str) -> Res<tauri::Url> {
    let u: tauri::Url = s
        .trim()
        .parse()
        .map_err(|_| AppError::coded("invalidAddress", [s.to_string()], format!("invalid address: {s}")))?;
    if u.scheme() != "https" {
        return Err(AppError::coded("httpsOnly", [], "only https addresses can be opened"));
    }
    Ok(u)
}

// ------------------------------------------------------------------ status

#[derive(Serialize)]
pub struct AppStatus {
    initialized: bool,
    db_exists: bool,
    data_dir: Option<String>,
    open_error: Option<String>,
    has_profiles: bool,
    mail_configured: bool,
    catalog_version: Option<String>,
    version: &'static str,
    /// Release stage derived from the version (docs/VERSIONING.md).
    stage: &'static str,
}

#[tauri::command]
pub async fn app_status(db: State<'_, Db>, boot: State<'_, Boot>) -> Res<AppStatus> {
    let paths = four04me_core::paths::Paths::resolve().ok();
    let g = lock(&db.0);
    let (has_profiles, mail_configured, catalog_version) = match g.as_ref() {
        Some(e) => (
            !e.store.profiles().map_err(err)?.is_empty(),
            e.mail_config().map_err(err)?.is_some(),
            Some(e.catalog.version.clone()),
        ),
        None => (false, false, None),
    };
    Ok(AppStatus {
        initialized: g.is_some(),
        db_exists: paths.as_ref().is_some_and(|p| p.db().exists()),
        data_dir: paths.map(|p| p.root.display().to_string()),
        open_error: lock(&boot.0).clone(),
        has_profiles,
        mail_configured,
        catalog_version,
        version: four04me_core::version::VERSION,
        stage: four04me_core::version::stage().as_str(),
    })
}

/// First run: create the encrypted database (key goes into the OS keychain).
#[tauri::command]
pub async fn init_app(app: AppHandle, db: State<'_, Db>, boot: State<'_, Boot>) -> Res<()> {
    {
        let mut g = lock(&db.0);
        if g.is_none() {
            *g = Some(Engine::open_default(true).map_err(err)?);
        }
    }
    *lock(&boot.0) = None;
    state::run_tick(&app);
    Ok(())
}

/// Retry opening existing data (e.g. after the keychain prompt was denied).
#[tauri::command]
pub async fn retry_open(app: AppHandle) -> Res<()> {
    state::open_existing(&app);
    if let Some(e) = lock(&app.state::<Boot>().0).clone() {
        return Err(e.into());
    }
    state::run_tick(&app);
    Ok(())
}

// ------------------------------------------------------------------ profiles

#[tauri::command]
pub async fn list_profiles(db: State<'_, Db>) -> Res<Vec<Profile>> {
    with(&db, |e| e.store.profiles())
}

/// Add (empty id) or update a profile.
#[tauri::command]
pub async fn save_profile(db: State<'_, Db>, profile: Profile) -> Res<Profile> {
    profile.validate().map_err(err)?;
    with(&db, |e| e.add_profile(profile))
}

/// Delete a profile with all cases; also removes the files that belong to them.
#[tauri::command]
pub async fn delete_profile(db: State<'_, Db>, id: String) -> Res<()> {
    with(&db, |e| e.delete_profile(&id))
}

// ------------------------------------------------------------------ catalog

#[derive(Serialize)]
pub struct BrokerView {
    #[serde(flatten)]
    broker: Broker,
    /// "smtp" | "web_form" | "letter" – the channel a new request would use.
    channel: &'static str,
    channel_address: Option<String>,
    /// Category labels in the UI language (the frontend maps the ids itself as well).
    category_labels: Vec<String>,
    stale: bool,
}

fn broker_view(b: &Broker, lang: &str) -> BrokerView {
    let (channel, channel_address) = match b.email() {
        Some(e) => ("smtp", Some(e.to_string())),
        None if b.contacts.web_form.is_some() => ("web_form", b.contacts.web_form.clone()),
        None => ("letter", b.contacts.postal.clone()),
    };
    BrokerView {
        broker: b.clone(),
        channel,
        channel_address,
        category_labels: b.categories.iter().map(|c| c.label(lang)).collect(),
        stale: b.is_stale(Utc::now().date_naive()),
    }
}

#[tauri::command]
pub async fn list_brokers(db: State<'_, Db>, lang: Option<String>) -> Res<Vec<BrokerView>> {
    let lang = ui_lang(lang);
    with(&db, |e| {
        Ok(e.catalog.brokers.iter().map(|b| broker_view(b, lang)).collect())
    })
}

#[derive(Serialize)]
pub struct CategoryView {
    id: Category,
    label: String,
}

#[tauri::command]
pub async fn list_categories(lang: Option<String>) -> Res<Vec<CategoryView>> {
    let lang = ui_lang(lang);
    use Category::*;
    Ok([
        AddressBroker,
        CreditAgency,
        Lettershop,
        MarketResearch,
        PeopleSearch,
        Directory,
        DataMarketplace,
        Adtech,
    ]
    .into_iter()
    .map(|c| CategoryView {
        id: c,
        label: c.label(lang),
    })
    .collect())
}

#[tauri::command]
pub async fn list_authorities(db: State<'_, Db>) -> Res<Vec<Authority>> {
    with(&db, |e| Ok(e.catalog.authorities.clone()))
}

#[derive(Serialize)]
pub struct CatalogInfo {
    version: String,
    brokers: usize,
    authorities: usize,
}

#[tauri::command]
pub async fn catalog_info(db: State<'_, Db>) -> Res<CatalogInfo> {
    with(&db, |e| {
        Ok(CatalogInfo {
            version: e.catalog.version.clone(),
            brokers: e.catalog.brokers.len(),
            authorities: e.catalog.authorities.len(),
        })
    })
}

/// Returns the new version, or `None` when the catalog is current.
#[tauri::command]
pub async fn update_catalog(db: State<'_, Db>) -> Res<Option<String>> {
    if lock(&db.0).is_none() {
        return Err(not_ready());
    }
    let fetched = offline(Engine::fetch_catalog).await?.map_err(err)?;
    let mut g = lock(&db.0);
    let e = g.as_mut().ok_or_else(not_ready)?;
    e.apply_catalog(fetched).map_err(err)
}

// ------------------------------------------------------------------ mail

#[derive(Serialize)]
pub struct MailSettings {
    config: Option<MailConfig>,
    has_password: bool,
    has_imap_password: bool,
}

#[tauri::command]
pub async fn get_mail_config(db: State<'_, Db>) -> Res<MailSettings> {
    let config = with(&db, |e| e.mail_config())?;
    let (has_password, has_imap_password) = match &config {
        Some(c) => (
            secrets::get(&secrets::smtp_password_name(&c.username))
                .ok()
                .flatten()
                .is_some(),
            secrets::get(&secrets::imap_password_name(&c.username))
                .ok()
                .flatten()
                .is_some(),
        ),
        None => (false, false),
    };
    Ok(MailSettings {
        config,
        has_password,
        has_imap_password,
    })
}

/// Store the account; passwords go to the OS keychain, never into the database.
#[tauri::command]
pub async fn set_mail_config(
    db: State<'_, Db>,
    config: MailConfig,
    password: Option<String>,
    imap_password: Option<String>,
) -> Res<()> {
    let pw = password.filter(|p| !p.is_empty());
    let ip = imap_password.filter(|p| !p.is_empty());
    with(&db, |e| {
        e.check_host_change(&config, pw.is_some(), ip.is_some())?;
        e.set_mail_config(&config, pw.as_deref())
    })?;
    if let Some(ip) = ip {
        secrets::set(&secrets::imap_password_name(&config.username), &ip).map_err(err)?;
    }
    Ok(())
}

/// Test the SMTP login. Uses the given password or the one in the keychain.
#[tauri::command]
pub async fn test_smtp(db: State<'_, Db>, config: MailConfig, password: Option<String>) -> Res<()> {
    let pw = match password.filter(|p| !p.is_empty()) {
        Some(p) => p,
        None => {
            // The stored password only goes to the host it was saved for (L6). Without an
            // open database that host is unknown, so the password must be typed.
            if lock(&db.0).is_none() {
                return Err(AppError::coded("noPassword", [], "no password stored"));
            }
            with(&db, |e| e.check_host_change(&config, false, true))?;
            secrets::get(&secrets::smtp_password_name(&config.username))
                .map_err(err)?
                .ok_or_else(|| AppError::coded("noPassword", [], "no password stored"))?
        }
    };
    mail::test_smtp(&config, &pw).map_err(err)
}

// ------------------------------------------------------------------ requests

#[derive(Serialize)]
pub struct Skipped {
    broker_id: String,
    broker_name: String,
    reason: String,
    /// Message code and arguments of the reason (M2.4), see [`AppError`].
    code: Option<&'static str>,
    args: Vec<String>,
}

#[derive(Serialize)]
pub struct CreateResult {
    created: Vec<Request>,
    skipped: Vec<Skipped>,
}

#[tauri::command]
pub async fn create_requests(
    db: State<'_, Db>,
    profile_id: String,
    broker_ids: Vec<String>,
    options: CreateOptions,
) -> Res<CreateResult> {
    with(&db, |e| {
        let (created, skipped) = e.create_many(&profile_id, &broker_ids, &options)?;
        let skipped = skipped
            .into_iter()
            .map(|(id, reason)| Skipped {
                broker_name: e.broker_name(&id),
                broker_id: id,
                code: Some(reason.code).filter(|c| !c.is_empty()),
                args: reason.args,
                reason: reason.text,
            })
            .collect();
        Ok(CreateResult { created, skipped })
    })
}

#[tauri::command]
pub async fn list_cases(db: State<'_, Db>, profile_id: Option<String>, lang: Option<String>) -> Res<Vec<CaseSummary>> {
    let lang = ui_lang(lang);
    with(&db, |e| e.summaries(profile_id.as_deref(), lang))
}

/// Where the person is listed, progress and history (docs/DASHBOARD.md).
#[tauri::command]
pub async fn get_dashboard(
    db: State<'_, Db>,
    profile_id: Option<String>,
    lang: Option<String>,
) -> Res<four04me_core::dashboard::Dashboard> {
    let lang = ui_lang(lang);
    with(&db, |e| e.dashboard(profile_id.as_deref(), lang))
}

/// Correct how a completed case ended: "deleted" or "no_data".
#[tauri::command]
pub async fn set_outcome(db: State<'_, Db>, id: String, outcome: String) -> Res<Request> {
    let o = four04me_core::dashboard::Outcome::parse(&outcome).ok_or_else(|| format!("unknown outcome {outcome}"))?;
    with(&db, |e| e.set_outcome(&id, o))
}

#[tauri::command]
pub async fn get_recheck_months(db: State<'_, Db>) -> Res<u32> {
    with(&db, |e| e.recheck_months())
}

#[tauri::command]
pub async fn search_sites(db: State<'_, Db>) -> Res<Vec<four04me_core::engine::SearchSite>> {
    with(&db, |e| e.search_sites())
}

/// Switch searching a site that is not cleared on or off (M1.11). The frontend asks the
/// user first whether they have that site's permission.
#[tauri::command]
pub async fn set_search_opt_in(db: State<'_, Db>, broker_id: String, on: bool) -> Res<()> {
    with(&db, |e| e.set_search_opt_in(&broker_id, on))
}

#[tauri::command]
pub async fn set_recheck_months(db: State<'_, Db>, months: u32) -> Res<()> {
    with(&db, |e| e.set_recheck_months(months))
}

#[derive(Serialize)]
pub struct CaseDetail {
    case: Request,
    next_step: String,
    due: Option<DateTime<Utc>>,
    children: Vec<Request>,
    events: Vec<Event>,
    evidence: Vec<Evidence>,
    findings: Vec<Finding>,
    broker: Option<BrokerView>,
    profile: Option<Profile>,
    authority: Option<Authority>,
    mail_configured: bool,
    /// Statuses the case may move to from here (core status machine).
    transitions: Vec<Status>,
    /// Ids of letters (case and children) whose template has no legal review yet,
    /// with the letter language (release criterion A5).
    unreviewed: Vec<(String, String)>,
    /// Language of every letter (case and children), so the app can mark the
    /// letter text with `lang` and screen readers use the right voice (B6).
    languages: Vec<(String, String)>,
}

/// A case with everything belonging to it. Accepts a child id and resolves its parent.
#[tauri::command]
pub async fn get_case(db: State<'_, Db>, id: String, lang: Option<String>) -> Res<CaseDetail> {
    let lang = ui_lang(lang);
    with(&db, |e| {
        let mut case = e.store.request(&id)?;
        if let Some(pid) = case.parent_id.clone() {
            case = e.store.request(&pid)?;
        }
        // A draft shown here may be printed or copied: state the deadline from today.
        let case = e.refresh_draft(&case.id)?;
        let children = e.store.children(&case.id)?;
        let events = e.store.events(&case.id)?;
        let mut evidence = e.store.evidence(&case.id)?;
        for c in &children {
            evidence.extend(e.store.evidence(&c.id)?);
        }
        evidence.sort_by_key(|x| x.at);
        let profile = e.store.profile(&case.profile_id).ok();
        let authority = profile
            .as_ref()
            .and_then(|p| e.catalog.authority_for(&p.country, p.region.as_deref()).cloned());
        let summary = e.summaries(None, lang)?.into_iter().find(|s| s.case.id == case.id);
        let mut unreviewed = Vec::new();
        let mut languages = Vec::new();
        for r in std::iter::once(&case).chain(children.iter()) {
            let l = e.language_of(r)?;
            if four04me_core::templates::review(&l).is_none() {
                unreviewed.push((r.id.clone(), l.clone()));
            }
            languages.push((r.id.clone(), l));
        }
        let transitions = Status::ALL
            .into_iter()
            .filter(|s| case.status.can_set_manually(*s))
            .collect();
        Ok(CaseDetail {
            next_step: summary.as_ref().map(|s| s.next_step.clone()).unwrap_or_default(),
            due: summary.and_then(|s| s.due),
            findings: e.store.findings(&case.profile_id, &case.broker_id)?,
            // Leak cases (`leak:<name>`) resolve to the company behind the leak.
            broker: e.broker(&case.broker_id).ok().map(|b| broker_view(&b, lang)),
            mail_configured: e.mail_config()?.is_some(),
            children,
            events,
            evidence,
            profile,
            authority,
            transitions,
            unreviewed,
            languages,
            case,
        })
    })
}

#[tauri::command]
pub async fn get_request(db: State<'_, Db>, id: String) -> Res<Request> {
    with(&db, |e| e.store.request(&id))
}

#[derive(Serialize)]
pub struct DraftItem {
    id: String,
    reference: String,
    kind: String,
    broker_name: String,
    recipient: String,
}

/// Drafts that can go out by SMTP in one batch. Complaints are excluded – the
/// user files those themselves after reading them.
#[tauri::command]
pub async fn sendable_drafts(db: State<'_, Db>) -> Res<Vec<DraftItem>> {
    with(&db, |e| {
        Ok(e.sendable_drafts()?
            .into_iter()
            .map(|r| DraftItem {
                broker_name: e.broker_name(&r.broker_id),
                id: r.id,
                reference: r.reference,
                kind: r.kind.as_str().into(),
                recipient: r.recipient.unwrap_or_default(),
            })
            .collect())
    })
}

#[tauri::command]
pub async fn send_request(db: State<'_, Db>, id: String) -> Res<Request> {
    send_one(&db, &id).await
}

#[derive(Serialize)]
pub struct SendResult {
    id: String,
    reference: Option<String>,
    ok: bool,
    error: Option<AppError>,
}

/// Send several drafts one by one (the engine enforces the hourly limit).
#[tauri::command]
pub async fn send_requests(db: State<'_, Db>, ids: Vec<String>) -> Res<Vec<SendResult>> {
    let mut out = Vec::new();
    for id in ids {
        // The lock is held only to prepare and record each mail, never during SMTP.
        let res = send_one(&db, &id).await;
        out.push(match res {
            Ok(r) => SendResult {
                id,
                reference: Some(r.reference),
                ok: true,
                error: None,
            },
            Err(m) => SendResult {
                id,
                reference: None,
                ok: false,
                error: Some(m),
            },
        });
    }
    Ok(out)
}

/// Write the draft as .eml and show it in the file manager.
#[tauri::command]
pub async fn export_eml(app: AppHandle, db: State<'_, Db>, id: String) -> Res<String> {
    let path = with(&db, |e| e.export_eml(&id))?;
    let _ = app.opener().reveal_item_in_dir(&path);
    Ok(path.display().to_string())
}

#[tauri::command]
pub async fn mark_sent_manually(
    db: State<'_, Db>,
    id: String,
    channel: Channel,
    date: Option<String>,
    note: Option<String>,
) -> Res<Request> {
    let at = opt_day(date)?;
    let note = note.filter(|n| !n.trim().is_empty());
    with(&db, |e| {
        let r = e.mark_sent_manually(&id, channel, at, note.as_deref())?;
        e.after_child_sent(&r.id)?;
        Ok(r)
    })
}

#[tauri::command]
pub async fn set_status(db: State<'_, Db>, id: String, status: Status, note: Option<String>) -> Res<Request> {
    let note = note.filter(|n| !n.trim().is_empty());
    with(&db, |e| e.set_status(&id, status, note.as_deref()))
}

/// `until`: YYYY-MM-DD. The engine caps it at three months after sending.
#[tauri::command]
pub async fn record_extension(db: State<'_, Db>, id: String, until: String) -> Res<Request> {
    let until = parse_day(&until, 23, 59)?;
    with(&db, |e| e.record_extension(&id, until))
}

#[tauri::command]
pub async fn draft_reminder(db: State<'_, Db>, id: String) -> Res<Request> {
    with(&db, |e| e.draft_reminder(&id))
}

#[tauri::command]
pub async fn draft_identity_reply(db: State<'_, Db>, id: String) -> Res<Request> {
    with(&db, |e| e.draft_identity_reply(&id))
}

/// `reason`: no_response | rejected | obstruction | refound
#[tauri::command]
pub async fn draft_complaint(db: State<'_, Db>, id: String, reason: String) -> Res<Request> {
    with(&db, |e| e.draft_complaint(&id, &reason))
}

#[tauri::command]
pub async fn mark_complaint_filed(db: State<'_, Db>, complaint_id: String, date: Option<String>) -> Res<Request> {
    let at = opt_day(date)?;
    with(&db, |e| e.mark_complaint_filed(&complaint_id, at))
}

#[tauri::command]
pub async fn escalate(db: State<'_, Db>, id: String, to: String) -> Res<Request> {
    if to.trim().is_empty() {
        return Err(AppError::coded(
            "escalateTo",
            [],
            "please state who the case is handed over to",
        ));
    }
    with(&db, |e| e.escalate(&id, to.trim()))
}

#[tauri::command]
pub async fn record_finding(db: State<'_, Db>, profile_id: String, broker_id: String, url: String) -> Res<Finding> {
    let url = https_or_http(&url)?;
    with(&db, |e| e.record_finding(&profile_id, &broker_id, &url, "manual"))
}

fn https_or_http(s: &str) -> Res<String> {
    let u: tauri::Url = s
        .trim()
        .parse()
        .map_err(|_| AppError::coded("invalidAddress", [s.to_string()], format!("invalid address: {s}")))?;
    if !matches!(u.scheme(), "https" | "http") {
        return Err(AppError::coded(
            "webAddress",
            [],
            "please enter a web address (https://…)",
        ));
    }
    Ok(u.to_string())
}

#[derive(Serialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum SearchView {
    Found { url: String },
    NotFound { url: String },
    NotAllowed { reason: String },
    Blocked { url: String, status: u16 },
}

#[tauri::command]
pub async fn run_search(db: State<'_, Db>, profile_id: String, broker_id: String) -> Res<SearchView> {
    let p = with(&db, |e| e.prepare_search(&profile_id, &broker_id))?;
    let (p, res) = offline(move || {
        let r = Engine::search_remote(&p);
        (p, r)
    })
    .await?;
    let out = with(&db, |e| e.finish_search(p, res))?;
    Ok(match out {
        SearchOutcome::Found { url, .. } => SearchView::Found { url },
        SearchOutcome::NotFound { url } => SearchView::NotFound { url },
        SearchOutcome::NotAllowed { reason } => SearchView::NotAllowed { reason },
        SearchOutcome::Blocked { url, status } => SearchView::Blocked { url, status },
    })
}

// ------------------------------------------------------------------ deadlines

#[tauri::command]
pub async fn tick_now(app: AppHandle, db: State<'_, Db>) -> Res<TickReport> {
    if lock(&db.0).is_none() {
        return Err(not_ready());
    }
    match state::run_tick(&app) {
        Some(r) => Ok(r),
        None => Err(match lock(&app.state::<NoticeState>().0).last_error.clone() {
            Some(m) => m.into(),
            None => AppError::coded("tickFailed", [], "deadlines could not be checked"),
        }),
    }
}

#[tauri::command]
pub async fn get_notices(ns: State<'_, NoticeState>) -> Res<Notices> {
    Ok(lock(&ns.0).clone())
}

/// The user has seen the notices: clear the badge.
#[tauri::command]
pub async fn ack_notices(app: AppHandle, ns: State<'_, NoticeState>) -> Res<Notices> {
    let n = {
        let mut n = lock(&ns.0);
        n.overdue.clear();
        n.reminders.clear();
        n.complaints.clear();
        n.authority_silent.clear();
        n.recheck.clear();
        n.clone()
    };
    state::publish(&app, &n);
    Ok(n)
}

// ------------------------------------------------------------------ evidence

#[tauri::command]
pub async fn export_dossier(app: AppHandle, db: State<'_, Db>, id: String) -> Res<String> {
    let path = with(&db, |e| {
        let r = e.store.request(&id)?;
        e.export_dossier(r.parent_id.as_deref().unwrap_or(&r.id))
    })?;
    let _ = app.opener().reveal_item_in_dir(&path);
    Ok(path.display().to_string())
}

fn read_picked(path: &Path) -> Res<(String, Vec<u8>)> {
    let meta = std::fs::metadata(path).map_err(err)?;
    if meta.len() > MAX_ATTACHMENT {
        return Err(AppError::coded("fileTooLarge", [], "the file is larger than 50 MB"));
    }
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().replace(['/', '\\'], "_"))
        .unwrap_or_else(|| "file".into());
    Ok((name, std::fs::read(path).map_err(err)?))
}

fn pick_file(app: &AppHandle, title: &str, filter_name: &str, ext: &[&str]) -> Res<Option<PathBuf>> {
    let picked = app
        .dialog()
        .file()
        .set_title(title)
        .add_filter(filter_name, ext)
        .blocking_pick_file();
    picked.map(|p| p.into_path().map_err(err)).transpose()
}

/// Texts for a native file dialog, localised by the frontend.
#[derive(Deserialize, Default)]
pub struct DialogText {
    title: Option<String>,
    filter: Option<String>,
}

impl DialogText {
    fn title<'a>(&'a self, fallback: &'a str) -> &'a str {
        self.title
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(fallback)
    }
    fn filter<'a>(&'a self, fallback: &'a str) -> &'a str {
        self.filter
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(fallback)
    }
}

/// Let the user pick a screenshot/PDF and store it as evidence. `None` if cancelled.
#[tauri::command]
pub async fn attach_file(
    app: AppHandle,
    db: State<'_, Db>,
    id: String,
    kind: Option<String>,
    dialog: Option<DialogText>,
) -> Res<Option<Evidence>> {
    let dialog = dialog.unwrap_or_default();
    let Some(path) = pick_file(
        &app,
        dialog.title("Attach evidence"),
        dialog.filter("Images and PDF"),
        &["png", "jpg", "jpeg", "webp", "heic", "gif", "pdf"],
    )?
    else {
        return Ok(None);
    };
    let (name, bytes) = read_picked(&path)?;
    let kind = match kind.as_deref() {
        Some("screenshot") => "screenshot",
        Some("letter_receipt") => "letter_receipt",
        _ => "attachment",
    };
    with(&db, |e| e.attach_file(&id, kind, &name, &bytes)).map(Some)
}

/// Let the user pick a reply saved as .eml. Returns the suggested classification.
#[tauri::command]
pub async fn add_reply_manually(
    app: AppHandle,
    db: State<'_, Db>,
    id: String,
    dialog: Option<DialogText>,
) -> Res<Option<ReplyClass>> {
    let dialog = dialog.unwrap_or_default();
    let Some(path) = pick_file(
        &app,
        dialog.title("Choose reply (.eml file)"),
        dialog.filter("Email"),
        &["eml"],
    )?
    else {
        return Ok(None);
    };
    let (_, bytes) = read_picked(&path)?;
    with(&db, |e| e.add_reply_manually(&id, &bytes)).map(Some)
}

#[tauri::command]
pub async fn sync_replies(db: State<'_, Db>) -> Res<Vec<SyncedReply>> {
    let Some(p) = with(&db, |e| e.prepare_sync())? else {
        return Ok(vec![]);
    };
    let (p, fetched) = offline(move || {
        let r = Engine::fetch_replies(&p);
        (p, r)
    })
    .await?;
    with(&db, |e| e.finish_sync(p, fetched))
}

#[tauri::command]
pub async fn mandate_text(
    db: State<'_, Db>,
    profile_id: String,
    broker_id: String,
    with_access: bool,
    valid_until: String,
) -> Res<Letter> {
    let d = NaiveDate::parse_from_str(valid_until.trim(), "%Y-%m-%d")
        .map_err(|_| format!("invalid date: {valid_until}"))?;
    with(&db, |e| {
        e.mandate_text(&profile_id, &broker_id, with_access, &d.format("%d.%m.%Y").to_string())
    })
}

/// Save a text (letter, mandate) where the user chooses. Returns the path or `None`.
#[tauri::command]
pub async fn save_text_file(
    app: AppHandle,
    file_name: String,
    content: String,
    dialog: Option<DialogText>,
) -> Res<Option<String>> {
    let dialog = dialog.unwrap_or_default();
    let safe: String = file_name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || "-_. ".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect();
    let picked = app
        .dialog()
        .file()
        .set_title(dialog.title("Save as"))
        .set_file_name(&safe)
        .add_filter(dialog.filter("Text"), &["txt"])
        .blocking_save_file();
    let Some(p) = picked else { return Ok(None) };
    let path = p.into_path().map_err(err)?;
    std::fs::write(&path, content).map_err(err)?;
    Ok(Some(path.display().to_string()))
}

// ------------------------------------------------------------------ data leaks

/// State of the downloaded leak list and of the HIBP search.
#[derive(Serialize)]
pub struct BreachListInfo {
    /// When the list was downloaded; `None` = not downloaded yet.
    fetched_at: Option<DateTime<Utc>>,
    count: usize,
    /// Consent given and a key stored: the HIBP account search can run.
    hibp_ready: bool,
    /// CC BY 4.0 attribution, shown wherever leak data are shown.
    attribution: &'static str,
    license_url: &'static str,
}

#[tauri::command]
pub async fn breach_list_info(db: State<'_, Db>) -> Res<BreachListInfo> {
    with(&db, |e| {
        let list = e.breach_list()?;
        Ok(BreachListInfo {
            fetched_at: list.as_ref().map(|l| l.fetched_at),
            count: list.as_ref().map_or(0, |l| l.breaches.len()),
            hibp_ready: e.hibp_ready().unwrap_or(false),
            attribution: leaks::ATTRIBUTION,
            license_url: leaks::LICENSE_URL,
        })
    })
}

/// Download the public leak list (no personal data is sent) without holding the lock.
#[tauri::command]
pub async fn update_breach_list(db: State<'_, Db>) -> Res<usize> {
    if lock(&db.0).is_none() {
        return Err(not_ready());
    }
    let fetched = offline(Engine::fetch_breach_list).await??;
    with(&db, |e| e.save_breach_list(&fetched))
}

#[tauri::command]
pub async fn list_leaks(db: State<'_, Db>, profile_id: Option<String>, lang: Option<String>) -> Res<Vec<LeakView>> {
    let lang = ui_lang(lang);
    with(&db, |e| e.leak_views(profile_id.as_deref(), lang))
}

#[tauri::command]
pub async fn get_leak(db: State<'_, Db>, id: String, lang: Option<String>) -> Res<LeakView> {
    let lang = ui_lang(lang);
    with(&db, |e| e.leak_view(&id, lang))
}

/// Match services the person names against the list, on the device.
#[tauri::command]
pub async fn check_leaks_by_domain(db: State<'_, Db>, profile_id: String, domains: Vec<String>) -> Res<LeakCheck> {
    with(&db, |e| e.check_leaks_by_domain(&profile_id, &domains))
}

/// Read the senders of the INBOX (read-only) and keep only the matches.
#[tauri::command]
pub async fn scan_mailbox_leaks(db: State<'_, Db>, profile_id: String) -> Res<LeakCheck> {
    let p = with(&db, |e| e.prepare_mailbox_scan(&profile_id))?;
    let (p, res) = offline(move || {
        let r = p.run();
        (p, r)
    })
    .await?;
    with(&db, |e| e.finish_mailbox_scan(p, res))
}

/// Search the person's addresses at HIBP with the stored key (after consent).
#[tauri::command]
pub async fn check_leaks_hibp(db: State<'_, Db>, profile_id: String) -> Res<LeakCheck> {
    let p = with(&db, |e| e.prepare_hibp_check(&profile_id))?;
    let (p, res) = offline(move || {
        let r = p.run();
        (p, r)
    })
    .await?;
    with(&db, |e| e.finish_hibp_check(p, res))
}

/// Store the person's own HIBP key; `consent` must be the ticked consent box.
#[tauri::command]
pub async fn set_hibp_key(db: State<'_, Db>, key: String, consent: bool) -> Res<()> {
    with(&db, |e| e.set_hibp_key(&key, consent))
}

#[tauri::command]
pub async fn remove_hibp_key(db: State<'_, Db>) -> Res<()> {
    with(&db, |e| e.remove_hibp_key())
}

// ---------------------------------------------- free leak searches (docs/LEAKS.md)

/// Results of the free searches (HPI, Uni Bonn, HIBP notifications) and the opt-ins.
#[tauri::command]
pub async fn leak_search_status(db: State<'_, Db>, profile_id: String) -> Res<LeakSearchStatus> {
    with(&db, |e| e.leak_search_status(&profile_id))
}

/// Open a free leak search's own page in the form window: the person submits it
/// themselves (both checkers forbid automated requests). `service` is `hpi`,
/// `uni_bonn`, `hibp_notify` or `hibp_search` (HIBP's free search, no mail).
#[tauri::command]
pub async fn open_leak_service(
    app: AppHandle,
    db: State<'_, Db>,
    profile_id: String,
    service: String,
    title: Option<String>,
    leave: Option<LeaveText>,
) -> Res<()> {
    let url = if service == "hibp_search" {
        leak_services::HIBP_SEARCH_URL.to_string()
    } else {
        let s = MailService::parse(&service).map_err(err)?;
        with(&db, |e| e.note_service_opened(&profile_id, s))?;
        s.form_url().to_string()
    };
    open_form_assistant(
        app,
        FormWindowArgs {
            url,
            title,
            leave: leave.unwrap_or_default(),
        },
    )
    .await
}

/// Pick up the services' result mails (only mails from their domains, read-only).
#[tauri::command]
pub async fn pick_up_leak_results(db: State<'_, Db>, profile_id: String) -> Res<ServicePickup> {
    let p = with(&db, |e| e.prepare_service_pickup(&profile_id))?;
    let (p, res) = offline(move || {
        let r = p.run();
        (p, r)
    })
    .await?;
    with(&db, |e| e.finish_service_pickup(p, res))
}

/// Leaks named in a copied result (HIBP's free search); nothing is recorded yet.
#[tauri::command]
pub async fn leak_import_preview(db: State<'_, Db>, text: String) -> Res<Vec<ImportCandidate>> {
    with(&db, |e| e.leak_import_preview(&text))
}

/// Record the leaks the person picked for one of their addresses.
#[tauri::command]
pub async fn import_leaks(
    db: State<'_, Db>,
    profile_id: String,
    email: String,
    breaches: Vec<String>,
) -> Res<LeakCheck> {
    with(&db, |e| e.import_leaks(&profile_id, &email, &breaches))
}

/// Record (`true`) or withdraw the consent to send addresses to XposedOrNot.
#[tauri::command]
pub async fn set_xon_consent(db: State<'_, Db>, consent: bool) -> Res<()> {
    with(&db, |e| e.set_xon_consent(consent))
}

/// Search the person's addresses at XposedOrNot (after consent).
#[tauri::command]
pub async fn check_leaks_xon(db: State<'_, Db>, profile_id: String) -> Res<LeakCheck> {
    let p = with(&db, |e| e.prepare_xon_check(&profile_id))?;
    let (p, res) = offline(move || {
        let r = p.run();
        (p, r)
    })
    .await?;
    with(&db, |e| e.finish_xon_check(p, res))
}

/// How often a password appears in known leaks (Pwned Passwords, k-anonymity: only
/// five characters of its SHA-1 hash are sent). The password is neither stored nor logged.
#[tauri::command]
pub async fn check_password(password: String) -> Res<u64> {
    Ok(offline(move || leak_services::pwned_password_count(&password)).await??)
}

#[tauri::command]
pub async fn set_leak_step(db: State<'_, Db>, id: String, step: String, done: bool) -> Res<Leak> {
    with(&db, |e| e.set_leak_step(&id, &step, done))
}

#[tauri::command]
pub async fn set_leak_state(db: State<'_, Db>, id: String, state: LeakState) -> Res<Leak> {
    with(&db, |e| e.set_leak_state(&id, state))
}

#[tauri::command]
pub async fn confirm_leak(db: State<'_, Db>, id: String) -> Res<Leak> {
    with(&db, |e| e.confirm_leak(&id))
}

#[tauri::command]
pub async fn set_leak_controller(db: State<'_, Db>, id: String, controller: Controller) -> Res<Controller> {
    with(&db, |e| e.set_leak_controller(&id, controller))
}

/// Draft the access request (optionally with erasure) to the company behind a leak.
#[tauri::command]
pub async fn draft_leak_request(db: State<'_, Db>, id: String, with_erasure: bool) -> Res<Request> {
    with(&db, |e| e.draft_leak_request(&id, with_erasure))
}

/// Draft a claim for compensation (Art. 82 GDPR) after a confirmed leak.
#[tauri::command]
pub async fn draft_leak_damages(
    db: State<'_, Db>,
    id: String,
    amount_eur: Option<u32>,
    impact: Option<String>,
) -> Res<Request> {
    with(&db, |e| e.draft_leak_damages(&id, amount_eur, impact.as_deref()))
}

// ------------------------------------------------------------------ windows & links

#[derive(Deserialize)]
pub struct FormWindowArgs {
    url: String,
    title: Option<String>,
    /// Texts of the question asked before the window leaves the broker's site.
    #[serde(default)]
    leave: LeaveText,
}

/// Localised by the frontend; `question` may contain `{host}`.
#[derive(Deserialize, Clone)]
#[serde(default)]
pub struct LeaveText {
    question: String,
    here: String,
    browser: String,
    cancel: String,
}

impl Default for LeaveText {
    fn default() -> Self {
        Self {
            question: "This link leads away from the broker's site to {host}. Where should it open?".into(),
            here: "Open here".into(),
            browser: "Open in browser".into(),
            cancel: "Cancel".into(),
        }
    }
}

/// R20: the form window stays on the broker's site. A link to another site – a
/// navigation or a pop-up – first asks the user: open it here (that site is then
/// allowed for this window), in the system browser, or not at all.
fn ask_before_leaving(app: &AppHandle, url: tauri::Url, allowed: Arc<Mutex<HashSet<String>>>, text: &LeaveText) {
    let host = url.host_str().unwrap_or_default().to_string();
    let here = text.here.clone();
    let browser = text.browser.clone();
    let app2 = app.clone();
    app.dialog()
        .message(text.question.replace("{host}", &host))
        .kind(tauri_plugin_dialog::MessageDialogKind::Warning)
        .buttons(tauri_plugin_dialog::MessageDialogButtons::YesNoCancelCustom(
            text.here.clone(),
            text.browser.clone(),
            text.cancel.clone(),
        ))
        .show_with_result(move |r| {
            use tauri_plugin_dialog::MessageDialogResult as R;
            let choice = match r {
                R::Yes => Some(true),
                R::No => Some(false),
                R::Custom(label) if label == here => Some(true),
                R::Custom(label) if label == browser => Some(false),
                _ => None,
            };
            match choice {
                Some(true) => {
                    allowed
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .insert(four04me_core::catalog::base_domain(&host));
                    if let Some(w) = app2.get_webview_window(FORM_WINDOW) {
                        let _ = w.navigate(url);
                    }
                }
                Some(false) => {
                    let _ = app2.opener().open_url(url.as_str(), None::<&str>);
                }
                None => {}
            }
        });
}

/// Embedded widgets that broker forms commonly use (captchas), loaded as frames. On macOS
/// WebKit reports frame loads to `on_navigation` like page changes and the callback cannot
/// tell them apart, so each frame raised the "leaves the broker's site" question before any
/// click (security arena A4). These load without asking; `about:blank` / `about:srcdoc`
/// frames belong to the page itself. Other third-party frames are still blocked.
const EMBED_WIDGETS: &[(&str, &str)] = &[
    ("www.google.com", "/recaptcha/"),
    ("www.recaptcha.net", "/recaptcha/"),
    ("www.gstatic.com", "/recaptcha/"),
    ("hcaptcha.com", "/"),
    ("newassets.hcaptcha.com", "/"),
    ("js.hcaptcha.com", "/"),
    ("challenges.cloudflare.com", "/"),
];

fn is_embedded_widget(u: &tauri::Url) -> bool {
    if u.scheme() == "about" {
        return matches!(u.path(), "blank" | "srcdoc");
    }
    u.scheme() == "https"
        && u.host_str().is_some_and(|h| {
            EMBED_WIDGETS
                .iter()
                .any(|(host, path)| h.eq_ignore_ascii_case(host) && u.path().starts_with(path))
        })
}

fn on_allowed_site(u: &tauri::Url, allowed: &Mutex<HashSet<String>>) -> bool {
    u.scheme() == "https"
        && u.host_str().is_some_and(|h| {
            allowed
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .contains(&four04me_core::catalog::base_domain(h))
        })
}

/// Open a broker's web form in a separate window. That window loads a remote
/// page, so it gets no IPC access (no capability is granted to it) and may only
/// navigate to https pages. The user fills in and submits the form themselves.
#[tauri::command]
pub async fn open_form_assistant(app: AppHandle, args: FormWindowArgs) -> Res<()> {
    let url = https_url(&args.url)?;
    // The frontend passes the complete, localised window title.
    let title = args
        .title
        .filter(|t| !t.trim().is_empty())
        .unwrap_or_else(|| url.host_str().unwrap_or_default().to_string());
    // A fresh window per form: its private browsing data (cookies, typed input)
    // ends with it and is never shared with the next broker's page.
    if let Some(w) = app.get_webview_window(FORM_WINDOW) {
        w.destroy().map_err(err)?;
    }
    let base_title = title.clone();
    let allowed: Arc<Mutex<HashSet<String>>> = Arc::new(Mutex::new(
        url.host_str()
            .map(four04me_core::catalog::base_domain)
            .into_iter()
            .collect(),
    ));
    WebviewWindowBuilder::new(&app, FORM_WINDOW, WebviewUrl::External(url))
        .title(title)
        .inner_size(1000.0, 820.0)
        .min_inner_size(600.0, 400.0)
        // Ephemeral profile: no cookies or form data from or for other sites survive.
        .incognito(true)
        .on_navigation({
            let (app, allowed, text) = (app.clone(), allowed.clone(), args.leave.clone());
            move |u| {
                if on_allowed_site(u, &allowed) || is_embedded_widget(u) {
                    return true;
                }
                if u.scheme() == "https" {
                    ask_before_leaving(&app, u.clone(), allowed.clone(), &text);
                }
                false
            }
        })
        // The window has no address bar, so its title always names the site that is
        // actually shown – a jump to another site is visible before the user types.
        .on_page_load(move |w, payload| {
            if let Some(host) = payload.url().host_str() {
                let _ = w.set_title(&format!("{base_title} – {host}"));
            }
        })
        // Pop-ups (target=_blank, window.open) never become app windows: on the broker's
        // site they open in this window, elsewhere only after asking; non-https is refused.
        .on_new_window({
            let (app, allowed, text) = (app.clone(), allowed.clone(), args.leave.clone());
            move |u, _| {
                if on_allowed_site(&u, &allowed) {
                    if let Some(w) = app.get_webview_window(FORM_WINDOW) {
                        let _ = w.navigate(u);
                    }
                } else if u.scheme() == "https" {
                    ask_before_leaving(&app, u, allowed.clone(), &text);
                }
                tauri::webview::NewWindowResponse::Deny
            }
        })
        .build()
        .map_err(err)?;
    Ok(())
}

#[tauri::command]
pub async fn close_form_assistant(app: AppHandle) -> Res<()> {
    if let Some(w) = app.get_webview_window(FORM_WINDOW) {
        w.close().map_err(err)?;
    }
    Ok(())
}

/// Open an https link (documentation, authority portal) in the default browser.
#[tauri::command]
pub async fn open_external(app: AppHandle, url: String) -> Res<()> {
    let u = https_url(&url)?;
    app.opener().open_url(u.as_str(), None::<&str>).map_err(err)
}

#[tauri::command]
pub async fn open_data_dir(app: AppHandle) -> Res<()> {
    let root = four04me_core::paths::Paths::resolve().map_err(err)?.root;
    app.opener()
        .open_path(root.display().to_string(), None::<&str>)
        .map_err(err)
}

/// Write an evidence item from the encrypted database to the export folder and show it.
#[tauri::command]
pub async fn reveal_evidence(app: AppHandle, db: State<'_, Db>, request_id: String, evidence_id: String) -> Res<()> {
    let path = with(&db, |e| e.export_evidence(&request_id, &evidence_id))?;
    app.opener().reveal_item_in_dir(&path).map_err(err)
}

/// Delete a draft that has not been sent.
#[tauri::command]
pub async fn discard_draft(db: State<'_, Db>, id: String) -> Res<()> {
    with(&db, |e| e.discard_draft(&id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captcha_frames_load_but_other_sites_do_not() {
        let u = |s: &str| tauri::Url::parse(s).unwrap();
        assert!(is_embedded_widget(&u(
            "https://www.google.com/recaptcha/api2/anchor?k=x"
        )));
        assert!(is_embedded_widget(&u(
            "https://challenges.cloudflare.com/cdn-cgi/challenge-platform/x"
        )));
        assert!(is_embedded_widget(&u("about:blank")));
        assert!(!is_embedded_widget(&u("https://www.google.com/search?q=x")));
        assert!(!is_embedded_widget(&u("https://consent.tracker.example/cmp?uid=1")));
        assert!(!is_embedded_widget(&u("http://www.google.com/recaptcha/api2/anchor")));
        assert!(!is_embedded_widget(&u(
            "https://www.google.com.evil.example/recaptcha/"
        )));
        let allowed = Mutex::new(HashSet::from(["broker.de".to_string()]));
        assert!(on_allowed_site(&u("https://www.broker.de/optout"), &allowed));
        assert!(!on_allowed_site(&u("https://evil.example/"), &allowed));
    }
}
