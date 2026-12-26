//! `404me` – command-line front end for 404ME.

mod mcp;

use std::path::PathBuf;

use anyhow::{Context, Result, anyhow, bail};
use chrono::{NaiveDate, Utc};
use clap::{CommandFactory, FromArgMatches, Parser, Subcommand, ValueEnum};
use comfy_table::Table;
use dialoguer::{Confirm, Input, Password, Select};
use four04me_core::catalog::{Catalog, Category};
use four04me_core::engine::{CreateOptions, LeakCheck, LeakView};
use four04me_core::i18n::{self, fmt_date};
use four04me_core::leak_services::{self, MailService, ServiceReport};
use four04me_core::leaks::{self, Controller, Leak, LeakState};
use four04me_core::mail::{MailConfig, Security};
use four04me_core::model::{Agent, Channel, Profile, RequestKind, Status};
use four04me_core::{Engine, secrets};

static LANG: std::sync::OnceLock<&'static str> = std::sync::OnceLock::new();

/// Output language: --lang, then FOUR04ME_LANG, then the system locale, else English.
fn lang() -> &'static str {
    LANG.get().copied().unwrap_or("en")
}

/// One line for stderr when `--lang`/FOUR04ME_LANG names no supported language. In
/// English: the requested language is exactly the one that is not available.
fn unsupported_lang_warning(source: &str, value: &str) -> String {
    // Short and without control characters: the value comes from outside.
    let shown: String = value.chars().take(40).flat_map(char::escape_debug).collect();
    let cut = if value.chars().count() > 40 { "…" } else { "" };
    format!(
        "404me: warning: unsupported language \"{shown}{cut}\" ({source}) – using English. Valid values: {}",
        i18n::LANGUAGES.join(", ")
    )
}

fn t(key: &str) -> String {
    i18n::t(lang(), key)
}

fn tf(key: &str, args: &[(&str, &str)]) -> String {
    i18n::tf(lang(), key, args)
}

/// The app's error texts (`errors.<code>`, `errors.prefix.<kind>`), shared with the CLI
/// so coded core errors read in the user's language (B2 round 1, #37).
const APP_LOCALES: [(&str, &str); 8] = [
    ("de", include_str!("../../../app/src/locales/de.json")),
    ("en", include_str!("../../../app/src/locales/en.json")),
    ("fr", include_str!("../../../app/src/locales/fr.json")),
    ("es", include_str!("../../../app/src/locales/es.json")),
    ("it", include_str!("../../../app/src/locales/it.json")),
    ("ru", include_str!("../../../app/src/locales/ru.json")),
    ("bg", include_str!("../../../app/src/locales/bg.json")),
    ("tr", include_str!("../../../app/src/locales/tr.json")),
];

/// Error codes whose app text points to the app's screens; the CLI names its command
/// instead (`cli.err.<code>`).
const CLI_ERROR_OVERRIDES: [&str; 10] = [
    "noMailAccount",
    "noMailPassword",
    "breachListMissing",
    "notReady",
    "hibpKeyMissing",
    "hibpConsent",
    "xonConsent",
    "leakUnknown",
    "caseCompleted",
    "draftNotSent",
];

/// `errors.<path>` from the app texts of `lang`, falling back to English.
fn app_error_text(lang: &str, path: &[&str]) -> Option<String> {
    let lookup = |l: &str| -> Option<String> {
        let json = APP_LOCALES.iter().find(|(c, _)| *c == l)?.1;
        let v: serde_json::Value = serde_json::from_str(json).ok()?;
        let mut node = v.get("errors")?;
        for p in path {
            node = node.get(p)?;
        }
        node.as_str().map(str::to_string)
    };
    lookup(lang).or_else(|| lookup("en"))
}

/// A core error in the user's language: translated kind prefix and, for coded
/// messages, the translated text with `{a}`, `{b}`, `{c}` filled in. `None` when the
/// error has no known kind text (then the English text stays).
fn localized_core_error(e: &four04me_core::Error, lang: &str) -> Option<String> {
    localized_error(e.kind(), e.code(), e.args(), &e.detail(), lang)
}

fn localized_error(kind: &str, code: Option<&str>, args: &[String], detail: &str, lang: &str) -> Option<String> {
    let prefix = app_error_text(lang, &["prefix", kind])?;
    let text = match code {
        Some(code) => {
            let template = if CLI_ERROR_OVERRIDES.contains(&code) {
                Some(i18n::t(lang, &format!("cli.err.{code}")))
            } else {
                app_error_text(lang, &[code])
            };
            match template {
                Some(mut s) => {
                    for (name, value) in ["a", "b", "c"].iter().zip(args) {
                        s = s.replace(&format!("{{{name}}}"), value);
                    }
                    s
                }
                None => detail.to_string(),
            }
        }
        None => detail.to_string(),
    };
    Some(format!("{prefix}: {text}"))
}

/// The error chain as `{:#}` prints it, with core errors in the user's language.
fn error_line(e: &anyhow::Error, lang: &str) -> String {
    // A prompt without a terminal that no command-specific check caught (dialoguer
    // reports it as an I/O error): say what to do instead of "not a terminal".
    if e.chain().any(|c| {
        c.downcast_ref::<std::io::Error>()
            .is_some_and(|io| io.to_string() == "not a terminal")
            || c.downcast_ref::<dialoguer::Error>()
                .is_some_and(|d| d.to_string().ends_with("not a terminal"))
    }) {
        return i18n::t(lang, "cli.needs_terminal_only");
    }
    e.chain()
        .map(|c| {
            c.downcast_ref::<four04me_core::Error>()
                .and_then(|ce| localized_core_error(ce, lang))
                .unwrap_or_else(|| c.to_string())
        })
        .collect::<Vec<_>>()
        .join(": ")
}

/// One catalog entry in the user's language (B2 round 1, #37). The catalog's own
/// notes exist only in English and are labelled as such.
fn print_broker(b: &four04me_core::catalog::Broker) {
    let nday = |d: chrono::NaiveDate| i18n::local_day(d, 12, 0).map(day).unwrap_or_else(|| d.to_string());
    let yes_no = |v: bool| t(if v { "cli.b_yes" } else { "cli.b_no" });
    let mut rows: Vec<(String, String)> = vec![
        (t("cli.col_name"), format!("{} ({})", b.name, b.id)),
        (t("cli.col_seat"), b.jurisdiction.clone()),
        (t("cli.b_eu"), yes_no(b.eu_establishment)),
        (
            t("cli.col_category"),
            b.categories
                .iter()
                .map(|c| t(&format!("category.{}", c.as_str())))
                .collect::<Vec<_>>()
                .join(", "),
        ),
    ];
    let mut opt = |key: &str, v: &Option<String>| {
        if let Some(v) = v.as_deref().filter(|v| !v.is_empty()) {
            rows.push((t(key), v.to_string()));
        }
    };
    opt("cli.b_privacy_email", &b.contacts.privacy_email);
    opt("cli.b_dpo_email", &b.contacts.dpo_email);
    opt("cli.col_address", &b.contacts.postal);
    opt("cli.b_web_form", &b.contacts.web_form);
    opt("cli.b_art27", &b.art27_representative);
    opt("cli.b_authority", &b.supervisory_authority);
    if !b.identity.matching_fields.is_empty() {
        let fields = b
            .identity
            .matching_fields
            .iter()
            .map(|f| {
                let key = format!("cli.field_{f}");
                let s = t(&key);
                if s == key { f.clone() } else { s }
            })
            .collect::<Vec<_>>()
            .join(", ");
        rows.push((t("cli.b_matching"), fields));
    }
    rows.push((t("cli.b_id_demand"), yes_no(b.identity.known_id_demand)));
    if let Some(s) = &b.search {
        let on = s.robots_ok == Some(true);
        rows.push((
            t("cli.b_search"),
            t(if on { "cli.b_search_on" } else { "cli.b_search_off" }),
        ));
    }
    if let Some(d) = b.behaviour.avg_response_days {
        rows.push((t("cli.b_response"), tf("cli.b_days", &[("days", &d.to_string())])));
    }
    if !b.behaviour.known_tactics.is_empty() {
        rows.push((t("cli.b_tactics"), b.behaviour.known_tactics.join("; ")));
    }
    if let Some(n) = b.notes.as_deref().filter(|n| !n.is_empty()) {
        rows.push((t("cli.b_notes"), n.to_string()));
    }
    rows.push((
        t("cli.b_source"),
        tf(
            "cli.b_source_value",
            &[("url", &b.source.url), ("date", &nday(b.source.retrieved))],
        ),
    ));
    rows.push((t("cli.b_verified"), nday(b.last_verified)));
    let width = rows.iter().map(|(k, _)| k.chars().count()).max().unwrap_or(0);
    for (k, v) in rows {
        let pad = width - k.chars().count();
        println!("{k}:{} {v}", " ".repeat(pad));
    }
    println!("\n{}", tf("cli.b_yaml_hint", &[("id", &b.id)]));
}

fn day(d: chrono::DateTime<Utc>) -> String {
    fmt_date(d, lang())
}

#[derive(Parser)]
#[command(
    name = "404me",
    about = "404ME – Person not found. Ask data brokers to delete your data, track deadlines, prepare complaints.",
    after_help = "404ME is free and stays free. Support development and catalog maintenance: https://github.com/sponsors/DamienDrash"
)]
struct Cli {
    /// Output language: de, en, fr, es, it, ru, bg, tr (default: FOUR04ME_LANG or system locale).
    #[arg(long, global = true)]
    lang: Option<String>,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Clone, Copy, ValueEnum)]
enum Cat {
    AddressBroker,
    CreditAgency,
    Lettershop,
    MarketResearch,
    PeopleSearch,
    Directory,
    DataMarketplace,
    Adtech,
}

impl From<Cat> for Category {
    fn from(c: Cat) -> Self {
        match c {
            Cat::AddressBroker => Category::AddressBroker,
            Cat::CreditAgency => Category::CreditAgency,
            Cat::Lettershop => Category::Lettershop,
            Cat::MarketResearch => Category::MarketResearch,
            Cat::PeopleSearch => Category::PeopleSearch,
            Cat::Directory => Category::Directory,
            Cat::DataMarketplace => Category::DataMarketplace,
            Cat::Adtech => Category::Adtech,
        }
    }
}

#[derive(Clone, Copy, ValueEnum)]
enum ManualChannel {
    Draft,
    Letter,
    WebForm,
}

#[derive(Clone, Copy, ValueEnum)]
enum OutcomeArg {
    Deleted,
    NoData,
}

#[derive(Clone, Copy, ValueEnum)]
enum Reason {
    NoResponse,
    Rejected,
    Obstruction,
    Refound,
    /// Data leak: only for a request about a confirmed leak (`404me leaks request`).
    Breach,
}

#[derive(Clone, Copy, ValueEnum)]
enum LeakStateArg {
    Open,
    Done,
    Dismissed,
}

impl From<LeakStateArg> for LeakState {
    fn from(s: LeakStateArg) -> Self {
        match s {
            LeakStateArg::Open => LeakState::Open,
            LeakStateArg::Done => LeakState::Done,
            LeakStateArg::Dismissed => LeakState::Dismissed,
        }
    }
}

#[derive(Subcommand)]
enum Cmd {
    /// Create the encrypted local database (key goes into the OS keychain).
    Init,
    /// Manage the people whose data should be removed.
    #[command(subcommand)]
    Profile(ProfileCmd),
    /// List brokers in the catalog.
    Brokers {
        #[arg(long, value_enum)]
        category: Option<Cat>,
        /// Filter by name.
        #[arg(long)]
        search: Option<String>,
    },
    /// Show one broker.
    Broker {
        id: String,
        /// Print the catalog entry as YAML.
        #[arg(long)]
        yaml: bool,
    },
    /// Configure the mail account used for sending.
    #[command(subcommand)]
    Mail(MailCmd),
    /// Create request drafts.
    Request {
        #[arg(long)]
        profile: Option<String>,
        /// Broker ids (repeatable).
        #[arg(long = "broker")]
        brokers: Vec<String>,
        /// All brokers of a category.
        #[arg(long, value_enum)]
        category: Option<Cat>,
        /// All brokers in the catalog.
        #[arg(long)]
        all: bool,
        /// Add an Art. 15 access request.
        #[arg(long)]
        with_access: bool,
        /// Only Art. 15 access, no objection/erasure.
        #[arg(long)]
        access_only: bool,
        /// Your own grounds for an additional Art. 21(1) objection (your particular situation).
        #[arg(long)]
        objection_reasons: Option<String>,
    },
    /// Show a request with its letter and history.
    Show { reference: String },
    /// Send drafts by SMTP.
    Send {
        /// Reference(s); omit with --all-drafts.
        references: Vec<String>,
        #[arg(long)]
        all_drafts: bool,
        #[arg(long)]
        yes: bool,
    },
    /// Write a draft as .eml to send from your own mail program.
    Draft { reference: String },
    /// Confirm that you sent a request yourself.
    MarkSent {
        reference: String,
        #[arg(long, value_enum)]
        channel: ManualChannel,
        /// Date sent (YYYY-MM-DD), default today.
        #[arg(long)]
        date: Option<NaiveDate>,
        #[arg(long)]
        note: Option<String>,
    },
    /// Overview of all cases.
    Status {
        #[arg(long)]
        profile: Option<String>,
    },
    /// Where you are listed, progress and what needs attention.
    Dashboard {
        #[arg(long)]
        profile: Option<String>,
        /// Machine-readable output.
        #[arg(long)]
        json: bool,
    },
    /// What happened when, newest first.
    History {
        #[arg(long)]
        profile: Option<String>,
        /// Only this broker.
        #[arg(long)]
        broker: Option<String>,
        #[arg(long, default_value_t = 30)]
        limit: usize,
    },
    /// Correct how a completed case ended: deleted, or the broker holds no data.
    Outcome {
        reference: String,
        #[arg(value_enum)]
        outcome: OutcomeArg,
    },
    /// Months after a deletion until 404ME reminds you to search again (1–24).
    Recheck { months: Option<u32> },
    /// Set a case status after reading the broker's reply.
    SetStatus {
        reference: String,
        #[arg(value_parser = parse_status)]
        status: Status,
        #[arg(long)]
        note: Option<String>,
    },
    /// Record an extension announced by the broker (max. 3 months total).
    Extend { reference: String, until: NaiveDate },
    /// Replies from brokers.
    #[command(subcommand)]
    Reply(ReplyCmd),
    /// Attach a file (e.g. screenshot after a web form) as evidence.
    Attach { reference: String, file: PathBuf },
    /// Draft a reminder.
    Remind { reference: String },
    /// Draft an answer to an identity query (no ID copy).
    IdentityReply { reference: String },
    /// Draft a complaint to the supervisory authority (Art. 77 GDPR).
    Complain {
        reference: String,
        #[arg(long, value_enum, default_value = "no-response")]
        reason: Reason,
    },
    /// Confirm that you filed the complaint.
    ComplaintFiled { reference: String },
    /// Hand a case over for individual advice (consumer centre, lawyer).
    Escalate {
        reference: String,
        #[arg(long)]
        to: String,
    },
    /// Record that your data is visible again after completion.
    Found {
        broker: String,
        #[arg(long)]
        url: String,
        #[arg(long)]
        profile: Option<String>,
    },
    /// Check people-search sites for your own entry (only cleared brokers).
    Search {
        #[arg(long)]
        profile: Option<String>,
        #[arg(long = "broker")]
        brokers: Vec<String>,
        /// List the sites, whether they are cleared and what you switched on.
        #[arg(long)]
        sites: bool,
        /// Switch on a site that is not cleared – only with that site's permission.
        #[arg(long, value_name = "BROKER")]
        allow: Option<String>,
        /// Switch such a site off again.
        #[arg(long, value_name = "BROKER")]
        revoke: Option<String>,
    },
    /// Process deadlines: overdue cases, reminders, complaint drafts.
    Tick,
    /// Export a case dossier (ZIP) for a complaint or lawyer.
    Dossier { reference: String },
    /// Print a written mandate for a represented profile.
    Mandate {
        broker: String,
        #[arg(long)]
        profile: Option<String>,
        #[arg(long)]
        valid_until: NaiveDate,
        #[arg(long)]
        with_access: bool,
    },
    /// Catalog maintenance.
    #[command(subcommand)]
    Catalog(CatalogCmd),
    /// Data leaks: find the leaks that concern you, what to do, and letters to the
    /// company that leaked (leak data: Have I Been Pwned, CC BY 4.0).
    #[command(subcommand)]
    Leaks(LeaksCmd),
    /// Run a local MCP server (stdio) for your own AI assistant. It reads cases and
    /// prepares drafts; it never sends, deletes or assesses anything legally.
    Mcp {
        /// Offer only the reading tools.
        #[arg(long)]
        read_only: bool,
    },
}

#[derive(Subcommand)]
enum ProfileCmd {
    /// Add a profile interactively.
    Add,
    List,
    /// Import one profile or a list of profiles from a JSON file (for organisations).
    Import {
        file: PathBuf,
    },
    /// Delete a profile and all its cases, letters and evidence references.
    Delete {
        id: String,
    },
}

#[derive(Subcommand)]
enum MailCmd {
    Setup,
    Test,
}

#[derive(Subcommand)]
enum ReplyCmd {
    /// Fetch replies via IMAP and attach them to cases.
    Sync,
    /// Add a reply saved as .eml.
    Add { reference: String, file: PathBuf },
}

#[derive(Clone, Copy, ValueEnum)]
enum ServiceArg {
    Hpi,
    Bonn,
    HibpNotify,
}

impl From<ServiceArg> for MailService {
    fn from(s: ServiceArg) -> Self {
        match s {
            ServiceArg::Hpi => MailService::Hpi,
            ServiceArg::Bonn => MailService::UniBonn,
            ServiceArg::HibpNotify => MailService::HibpNotify,
        }
    }
}

#[derive(Subcommand)]
enum LeaksCmd {
    /// Download the public leak list from Have I Been Pwned (no personal data is sent).
    Update,
    /// Search the downloaded leak list by name, title or domain (on this device).
    Search {
        query: String,
        #[arg(long, default_value_t = 20)]
        limit: usize,
        /// Machine-readable output.
        #[arg(long)]
        json: bool,
    },
    /// Find the leaks that concern a person.
    Check {
        #[arg(long)]
        profile: Option<String>,
        /// A service you have an account with: domain, web or email address (repeatable).
        /// Matched on this device; nothing is sent.
        #[arg(long = "domain", value_name = "DOMAIN")]
        domains: Vec<String>,
        /// Send the person's email addresses to Have I Been Pwned (needs `leaks hibp-key`).
        #[arg(long)]
        hibp: bool,
        /// Match the sender domains in the configured IMAP inbox (headers only, read-only).
        #[arg(long)]
        mailbox: bool,
        /// Pick up the result mails of the HPI and Uni Bonn leak checkers and of HIBP's
        /// notifications from the IMAP inbox (only mails from those services, read-only).
        #[arg(long)]
        results: bool,
        /// Send the person's email addresses to XposedOrNot in plain text (needs `leaks xon`).
        #[arg(long)]
        xon: bool,
        /// Machine-readable output.
        #[arg(long)]
        json: bool,
    },
    /// Free check by mail: open the HPI or Uni Bonn leak checker (or HIBP's free
    /// notifications) and submit the form yourself; then `leaks check --results`.
    Service {
        #[arg(value_enum)]
        service: ServiceArg,
        #[arg(long)]
        profile: Option<String>,
    },
    /// The results of the free checks by mail (HPI, Uni Bonn, HIBP notifications).
    Results {
        #[arg(long)]
        profile: Option<String>,
        /// Machine-readable output.
        #[arg(long)]
        json: bool,
    },
    /// Record leaks from a copied result of HIBP's free search
    /// (https://haveibeenpwned.com): a file, or `-` for standard input.
    Import {
        file: PathBuf,
        /// The address the result is for (one of the person's addresses).
        #[arg(long)]
        email: String,
        #[arg(long)]
        profile: Option<String>,
        /// Record every leak found without asking.
        #[arg(long)]
        yes: bool,
    },
    /// Check whether a password appears in known leaks (Pwned Passwords). Only the
    /// first 5 characters of its SHA-1 hash are sent; read from a hidden prompt, or
    /// from standard input when it is not a terminal.
    Password,
    /// Allow (interactive) or withdraw the search at XposedOrNot.
    Xon {
        /// Withdraw the consent.
        #[arg(long)]
        remove: bool,
    },
    /// The leaks recorded for a person (or everyone).
    List {
        #[arg(long)]
        profile: Option<String>,
        /// Machine-readable output.
        #[arg(long)]
        json: bool,
    },
    /// One leak: what leaked, the steps, whom to write to and the request.
    Show {
        /// Leak id, its first characters, or the leak's name.
        leak: String,
        /// Machine-readable output.
        #[arg(long)]
        json: bool,
    },
    /// Whom to write to about a leak (from the company's privacy notice).
    Controller {
        leak: String,
        /// The company's name as in its privacy notice.
        #[arg(long)]
        name: String,
        /// Privacy contact email address.
        #[arg(long)]
        email: Option<String>,
        /// Postal address.
        #[arg(long)]
        postal: Option<String>,
        /// Country of the company's seat (2 letters, selects the letter language).
        #[arg(long)]
        country: Option<String>,
    },
    /// Draft the access request (Art. 15 GDPR) to the company behind a leak.
    Request {
        leak: String,
        /// Also ask for erasure (Art. 17 GDPR).
        #[arg(long)]
        erase: bool,
    },
    /// Draft a compensation claim (Art. 82 GDPR) after a confirmed leak.
    Damages {
        leak: String,
        /// The sum you ask for in euros; without it the company is asked for an offer.
        #[arg(long, value_name = "EUR")]
        amount: Option<u32>,
        /// The consequences in your own words (time spent, phishing, worry).
        #[arg(long, value_name = "TEXT")]
        impact: Option<String>,
    },
    /// Mark a recommended step as done (or open again with --undo).
    Step {
        leak: String,
        /// Step key as shown by `leaks show`, e.g. change-password.
        step: String,
        #[arg(long)]
        undo: bool,
    },
    /// Record that your data were in the leak (e.g. the company's answer said so).
    Confirm { leak: String },
    /// Set the state of a leak.
    State {
        leak: String,
        #[arg(value_enum)]
        state: LeakStateArg,
    },
    /// Store your own Have I Been Pwned API key and your consent (interactive).
    HibpKey {
        /// Remove the key and the consent.
        #[arg(long)]
        remove: bool,
    },
}

#[derive(Subcommand)]
enum CatalogCmd {
    /// Validate a catalog directory (default: ./catalog).
    Validate {
        #[arg(default_value = "catalog")]
        dir: PathBuf,
    },
    /// Build catalog.json for a release.
    Build {
        #[arg(default_value = "catalog")]
        dir: PathBuf,
        #[arg(long, default_value = "dist/catalog.json")]
        out: PathBuf,
    },
    /// Download a newer signed catalog.
    Update,
}

fn parse_status(s: &str) -> Result<Status, String> {
    Status::parse(s).map_err(|_| {
        let valid: Vec<_> = Status::ALL.iter().map(|x| x.as_str()).collect();
        tf("cli.unknown_status", &[("value", s), ("list", &valid.join(", "))])
    })
}

/// Stack for the command thread. The argument parser for all subcommands needs more
/// than the 1 MiB main-thread stack Windows gives (debug builds overflowed there).
const STACK_SIZE: usize = 8 * 1024 * 1024;

fn main() {
    // `404me show X | head`: when the reader closes the pipe, end quietly instead of
    // panicking in println! (B2 round 1, P14).
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let msg = info
            .payload()
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| info.payload().downcast_ref::<&str>().copied())
            .unwrap_or("");
        // Only a closed pipe (Unix EPIPE; Windows "pipe is being closed"/"has been
        // ended"): any other write error, e.g. a full disk, must still fail loudly.
        let closed_pipe = ["Broken pipe", "os error 32)", "os error 232)", "os error 109)"]
            .iter()
            .any(|p| msg.contains(p));
        if msg.contains("failed printing to stdout") && closed_pipe {
            std::process::exit(0);
        }
        default_hook(info);
    }));
    let worker = std::thread::Builder::new()
        .name("404me".into())
        .stack_size(STACK_SIZE)
        .spawn(run)
        .expect("start command thread");
    match worker.join() {
        Ok(Ok(())) => {}
        Ok(Err(e)) => {
            eprintln!("{}: {}", t("cli.error"), error_line(&e, lang()));
            std::process::exit(1);
        }
        Err(panic) => std::panic::resume_unwind(panic),
    }
}

fn engine() -> Result<Engine> {
    Engine::open_default(false).with_context(|| t("cli.open_db"))
}

/// Compact table for terminal output: rounded frame, header rule, no lines between rows.
fn new_table() -> Table {
    let mut table = Table::new();
    table
        .load_style(comfy_table::presets::UTF8_FULL_CONDENSED.with_rounded_corners())
        .set_content_arrangement(comfy_table::ContentArrangement::Dynamic);
    table
}

/// Release criterion A5: say when a letter's template has not been legally reviewed.
fn unreviewed_note(e: &Engine, r: &four04me_core::model::Request) -> Result<()> {
    // Only before sending: a sent letter is evidence and can no longer change.
    if r.status != four04me_core::model::Status::Draft {
        return Ok(());
    }
    let l = e.language_of(r)?;
    if four04me_core::templates::review(&l).is_none() {
        let name = i18n::LANGUAGES
            .iter()
            .position(|x| *x == l)
            .map(|i| i18n::LANGUAGE_NAMES[i])
            .unwrap_or(l.as_str());
        eprintln!("{}", tf("cli.unreviewed", &[("language", name)]));
    }
    // A represented person: the letter says the signed mandate is enclosed (#35).
    if r.kind.is_primary()
        && let Ok(p) = e.store.profile(&r.profile_id)
        && p.agent.is_some()
    {
        eprintln!("{}", tf("cli.mandate_attach", &[("name", &p.full_name)]));
    }
    Ok(())
}

fn pick_profile(e: &Engine, id: Option<String>) -> Result<Profile> {
    let mut ps = e.store.profiles()?;
    if let Some(id) = id {
        // Accept the short id shown by `404me profile list`.
        let mut hits: Vec<_> = ps.into_iter().filter(|p| p.id.starts_with(&id)).collect();
        return match hits.len() {
            1 => Ok(hits.remove(0)),
            0 => bail!(tf("cli.profile_not_found", &[("id", &id)])),
            _ => bail!(tf("cli.profile_ambiguous", &[("id", &id)])),
        };
    }
    match ps.len() {
        0 => bail!(t("cli.no_profile")),
        1 => Ok(ps.remove(0)),
        _ => {
            require_terminal("--profile <id>")?;
            let names: Vec<_> = ps.iter().map(|p| format!("{} ({})", p.full_name, &p.id[..8])).collect();
            let i = Select::new()
                .with_prompt(t("cli.which_person"))
                .items(&names)
                .default(0)
                .interact()?;
            Ok(ps.remove(i))
        }
    }
}

/// A question needs a terminal; without one, name the flag that answers it (B2 round 1).
fn require_terminal(flag: &str) -> Result<()> {
    use std::io::IsTerminal;
    // dialoguer asks on stderr and fails with "not a terminal" when that is redirected.
    if std::io::stderr().is_terminal() {
        Ok(())
    } else {
        bail!(tf("cli.needs_terminal", &[("flag", flag)]))
    }
}

fn list_input(prompt: &str) -> Result<Vec<String>> {
    let s: String = Input::new()
        .with_prompt(tf("cli.list_hint", &[("prompt", prompt)]))
        .allow_empty(true)
        .interact_text()?;
    Ok(s.split(';')
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .map(str::to_string)
        .collect())
}

fn run() -> Result<()> {
    // Version with release stage, e.g. "0.1.0 (pre-alpha)" (docs/VERSIONING.md).
    let version: &'static str = Box::leak(four04me_core::version::display().into_boxed_str());
    let cli = Cli::from_arg_matches(&Cli::command().version(version).get_matches())?;
    let chosen = cli
        .lang
        .clone()
        .or_else(|| std::env::var("FOUR04ME_LANG").ok())
        .or_else(|| std::env::var("LC_ALL").ok().filter(|v| !v.is_empty()))
        .or_else(|| std::env::var("LANG").ok())
        .unwrap_or_default();
    // A language chosen on purpose (flag or FOUR04ME_LANG) that 404ME does not speak:
    // say so instead of silently switching to English. The system locale (often "C"
    // or "POSIX") falls back quietly as before.
    let explicit = match &cli.lang {
        Some(v) => Some(("--lang", v.clone())),
        None => std::env::var("FOUR04ME_LANG")
            .ok()
            .filter(|v| !v.is_empty())
            .map(|v| ("FOUR04ME_LANG", v)),
    };
    if let Some((source, value)) = explicit
        && i18n::recognize(&value).is_none()
    {
        eprintln!("{}", unsupported_lang_warning(source, &value));
    }
    let _ = LANG.set(i18n::normalize(&chosen));
    match cli.cmd {
        Cmd::Init => {
            let e = Engine::open_default(true)?;
            println!(
                "{}",
                tf("cli.init_done", &[("path", &e.paths.root.display().to_string())])
            );
            if std::env::var("FOUR04ME_DB_KEY").is_ok() {
                println!("{}", t("cli.key_env"));
            } else {
                println!("{}", t("cli.key_keychain"));
            }
            println!("{}", t("cli.next_profile"));
        }
        Cmd::Profile(ProfileCmd::Add) => {
            require_terminal("`404me profile import <file.json>`")?;
            let e = engine()?;
            let full_name: String = Input::new().with_prompt(t("cli.p_full_name")).interact_text()?;
            let address: String = Input::new().with_prompt(t("cli.p_address")).interact_text()?;
            let previous_addresses = list_input(&t("cli.p_prev_addresses"))?;
            let emails = list_input(&t("cli.p_emails"))?;
            let phones = list_input(&t("cli.p_phones"))?;
            let birthdate: String = Input::new()
                .with_prompt(t("cli.p_birthdate"))
                .allow_empty(true)
                .interact_text()?;
            let country: String = Input::new()
                .with_prompt(t("cli.p_country"))
                .default("DE".into())
                .interact_text()?;
            let region: String = Input::new()
                .with_prompt(t("cli.p_region"))
                .allow_empty(true)
                .interact_text()?;
            let ui = i18n::LANGUAGES.iter().position(|l| *l == lang()).unwrap_or(1);
            let language = i18n::LANGUAGES[Select::new()
                .with_prompt(t("cli.p_language"))
                .items(i18n::LANGUAGE_NAMES)
                .default(ui)
                .interact()?];
            let mut letter_items = vec![t("cli.letter_auto")];
            letter_items.extend(i18n::LANGUAGE_NAMES.iter().map(|n| n.to_string()));
            let li = Select::new()
                .with_prompt(t("cli.p_letter_language"))
                .items(&letter_items)
                .default(0)
                .interact()?;
            let letter_language = li.checked_sub(1).map(|i| i18n::LANGUAGES[i].to_string());
            let agent = if Confirm::new()
                .with_prompt(t("cli.p_agent_q"))
                .default(false)
                .interact()?
            {
                println!("{}", t("cli.p_agent_note"));
                Some(Agent {
                    name: Input::new().with_prompt(t("cli.p_agent_name")).interact_text()?,
                    address: Input::new().with_prompt(t("cli.p_agent_address")).interact_text()?,
                    email: Input::new().with_prompt(t("cli.p_agent_email")).interact_text()?,
                })
            } else {
                None
            };
            let p = e.add_profile(Profile {
                id: String::new(),
                full_name,
                address,
                previous_addresses,
                emails,
                phones,
                birthdate: Some(birthdate).filter(|b| !b.is_empty()),
                country,
                region: Some(region).filter(|r| !r.is_empty()),
                language: language.into(),
                letter_language,
                agent,
            })?;
            println!("{}", tf("cli.profile_created", &[("id", &p.id)]));
        }
        Cmd::Profile(ProfileCmd::Import { file }) => {
            let e = engine()?;
            let text = std::fs::read_to_string(&file)?;
            let value: serde_json::Value = serde_json::from_str(&text)?;
            let items = match value {
                serde_json::Value::Array(a) => a,
                v => vec![v],
            };
            for mut v in items {
                if v.get("id").is_none() {
                    v["id"] = serde_json::Value::String(String::new());
                }
                let p: Profile = serde_json::from_value(v)?;
                let p = e.add_profile(p)?;
                println!(
                    "{}",
                    tf("cli.profile_imported", &[("name", &p.full_name), ("id", &p.id[..8])])
                );
            }
        }
        Cmd::Profile(ProfileCmd::List) => {
            let e = engine()?;
            let mut table = new_table();
            table.set_header([
                t("cli.col_id"),
                t("cli.col_name"),
                t("cli.col_address"),
                t("cli.col_country"),
                t("cli.col_agent"),
            ]);
            for p in e.store.profiles()? {
                table.add_row([
                    p.id[..8].to_string(),
                    p.full_name,
                    p.address,
                    format!("{}{}", p.country, p.region.map(|r| format!("-{r}")).unwrap_or_default()),
                    p.agent.map(|a| a.name).unwrap_or_default(),
                ]);
            }
            println!("{table}");
        }
        Cmd::Profile(ProfileCmd::Delete { id }) => {
            let e = engine()?;
            let full = e
                .store
                .profiles()?
                .into_iter()
                .find(|p| p.id.starts_with(&id))
                .ok_or_else(|| anyhow!(tf("cli.profile_not_found", &[("id", &id)])))?;
            if Confirm::new()
                .with_prompt(tf("cli.profile_delete_q", &[("name", &full.full_name)]))
                .default(false)
                .interact()?
            {
                e.store.delete_profile(&full.id)?;
                println!("{}", t("cli.deleted"));
            }
        }
        Cmd::Brokers { category, search } => {
            let cat = Catalog::embedded()?;
            let mut table = new_table();
            table.set_header([
                t("cli.col_id"),
                t("cli.col_name"),
                t("cli.col_category"),
                t("cli.col_channel"),
                t("cli.col_seat"),
            ]);
            let mut shown = 0;
            for b in &cat.brokers {
                if category.is_some_and(|c| !b.categories.contains(&c.into())) {
                    continue;
                }
                if search
                    .as_ref()
                    .is_some_and(|s| !b.name.to_lowercase().contains(&s.to_lowercase()))
                {
                    continue;
                }
                let channel = if b.email().is_some() {
                    t("cli.ch_email")
                } else if b.contacts.web_form.is_some() {
                    t("cli.ch_form")
                } else {
                    t("cli.ch_letter")
                };
                table.add_row([
                    b.id.clone(),
                    b.name.clone(),
                    b.categories
                        .iter()
                        .map(|c| c.label(lang()))
                        .collect::<Vec<_>>()
                        .join(", "),
                    channel,
                    b.jurisdiction.clone(),
                ]);
                shown += 1;
            }
            // An empty search says so instead of printing an empty table (B2 round 1).
            let table = if shown == 0 {
                t("cli.brokers_none")
            } else {
                table.to_string()
            };
            println!(
                "{table}\n{}",
                tf(
                    "cli.catalog_summary",
                    &[
                        ("version", &cat.version.to_string()),
                        ("count", &cat.brokers.len().to_string())
                    ]
                )
            );
        }
        Cmd::Broker { id, yaml } => {
            let cat = Catalog::embedded()?;
            let b = cat
                .broker(&id)
                .ok_or_else(|| anyhow!(tf("cli.broker_not_found", &[("id", &id)])))?;
            if yaml {
                println!("{}", serde_yaml::to_string(b)?);
            } else {
                print_broker(b);
            }
        }
        Cmd::Mail(MailCmd::Setup) => {
            let e = engine()?;
            let old = e.mail_config()?;
            let from_name: String = Input::new()
                .with_prompt(t("cli.m_from_name"))
                .with_initial_text(old.as_ref().map(|c| c.from_name.clone()).unwrap_or_default())
                .interact_text()?;
            let from_email: String = Input::new()
                .with_prompt(t("cli.m_from_email"))
                .with_initial_text(old.as_ref().map(|c| c.from_email.clone()).unwrap_or_default())
                .interact_text()?;
            let smtp_host: String = Input::new()
                .with_prompt(t("cli.m_smtp_host"))
                .with_initial_text(old.as_ref().map(|c| c.smtp_host.clone()).unwrap_or_default())
                .interact_text()?;
            let sec = Select::new()
                .with_prompt(t("cli.m_security"))
                .items(["STARTTLS (Port 587)", "TLS (Port 465)"])
                .default(0)
                .interact()?;
            let (smtp_security, port) = if sec == 0 {
                (Security::Starttls, 587)
            } else {
                (Security::Tls, 465)
            };
            let smtp_port: u16 = Input::new()
                .with_prompt(t("cli.m_smtp_port"))
                .default(port)
                .interact_text()?;
            let username: String = Input::new()
                .with_prompt(t("cli.m_username"))
                .with_initial_text(from_email.clone())
                .interact_text()?;
            let imap_host: String = Input::new()
                .with_prompt(t("cli.m_imap_host"))
                .allow_empty(true)
                .interact_text()?;
            let password = Password::new().with_prompt(t("cli.m_password")).interact()?;
            let cfg = MailConfig {
                from_name,
                from_email,
                smtp_host,
                smtp_port,
                smtp_security,
                username,
                imap_host: Some(imap_host).filter(|h| !h.is_empty()),
                imap_port: 993,
                max_per_hour: 20,
            };
            // The CLI asks for one password; IMAP then uses it too. A separate IMAP
            // password saved earlier (in the app) may belong to an old host (L6).
            e.check_host_change(&cfg, true, false).or_else(|err| {
                if err.code() == Some("passwordForNewHost") {
                    secrets::delete(&secrets::imap_password_name(&cfg.username))
                } else {
                    Err(err)
                }
            })?;
            e.set_mail_config(&cfg, Some(&password))?;
            print!("{}", t("cli.m_testing"));
            match four04me_core::mail::test_smtp(&cfg, &password) {
                Ok(()) => println!("{}", t("cli.ok")),
                Err(err) => println!("{}", tf("cli.failed", &[("error", &err.to_string())])),
            }
        }
        Cmd::Mail(MailCmd::Test) => {
            let e = engine()?;
            let cfg = e.mail_config()?.ok_or_else(|| anyhow!(t("cli.no_account")))?;
            let pw = secrets::get(&secrets::smtp_password_name(&cfg.username))?
                .ok_or_else(|| anyhow!(t("cli.no_password")))?;
            four04me_core::mail::test_smtp(&cfg, &pw)?;
            println!("{}", t("cli.smtp_ok"));
        }
        Cmd::Request {
            profile,
            brokers,
            category,
            all,
            with_access,
            access_only,
            objection_reasons,
        } => {
            let e = engine()?;
            let p = pick_profile(&e, profile)?;
            let mut ids = brokers;
            if all {
                ids.extend(e.catalog.brokers.iter().map(|b| b.id.clone()));
            } else if let Some(c) = category {
                let c: Category = c.into();
                ids.extend(
                    e.catalog
                        .brokers
                        .iter()
                        .filter(|b| b.categories.contains(&c))
                        .map(|b| b.id.clone()),
                );
            }
            // `dedup` alone only drops neighbours; `--broker x --all` would list x twice.
            let mut seen = std::collections::HashSet::new();
            ids.retain(|id| seen.insert(id.clone()));
            if ids.is_empty() {
                bail!(t("cli.no_brokers"));
            }
            let (ok, skipped) = e.create_many(
                &p.id,
                &ids,
                &CreateOptions {
                    with_access,
                    access_only,
                    objection_reasons,
                },
            )?;
            for r in &ok {
                println!(
                    "{}",
                    tf(
                        "cli.draft_line",
                        &[
                            ("ref", &r.reference),
                            ("broker", &r.broker_id),
                            ("channel", r.channel.as_str())
                        ]
                    )
                );
            }
            for (id, why) in &skipped {
                println!("{}", tf("cli.skipped", &[("id", id), ("reason", &why.to_string())]));
            }
            println!("{}", tf("cli.drafts_done", &[("count", &ok.len().to_string())]));
            // How each draft goes out depends on its channel (#36).
            let by_mail = ok.iter().filter(|r| r.channel == Channel::Smtp).count();
            let manual = ok.len() - by_mail;
            if by_mail > 0 {
                println!("{}", tf("cli.drafts_mail", &[("count", &by_mail.to_string())]));
            }
            if manual > 0 {
                println!("{}", tf("cli.drafts_manual", &[("count", &manual.to_string())]));
            }
            // Nothing created because of a mistyped broker id: the reason is printed
            // above, the exit code says it failed (B2 round 1, P6). An existing open
            // case is not an error.
            if ok.is_empty() && skipped.iter().any(|(id, _)| e.broker(id).is_err()) {
                std::process::exit(1);
            }
            // One note per letter language that has no legal review yet.
            let mut seen = std::collections::BTreeSet::new();
            for r in &ok {
                if seen.insert(e.language_of(r)?) {
                    unreviewed_note(&e, r)?;
                }
            }
        }
        Cmd::Show { reference } => {
            let e = engine()?;
            // A draft shown here may be copied: state the deadline from today.
            let r = e.refresh_draft(&e.store.request(&reference)?.id)?;
            println!(
                "{} · {} · {} · {}",
                r.reference,
                e.broker_name(&r.broker_id),
                r.kind.as_str(),
                r.status.label(lang())
            );
            if let Some(d) = r.effective_deadline() {
                println!("{}", tf("cli.deadline", &[("date", &day(d))]));
            }
            unreviewed_note(&e, &r)?;
            println!(
                "{}: {}\n{}: {}\n\n{}",
                t("cli.to"),
                r.recipient.clone().unwrap_or_default(),
                t("cli.subject"),
                r.subject,
                r.body
            );
            for c in e.store.children(&r.id)? {
                println!("→ {} {} ({})", c.reference, c.kind.as_str(), c.status.as_str());
            }
            println!("\n{}", t("cli.history"));
            for ev in e.store.events(&r.id)? {
                println!(
                    "  {}  {}  {}",
                    ev.at.with_timezone(&chrono::Local).format("%Y-%m-%d %H:%M"),
                    ev.kind,
                    ev.payload
                );
            }
        }
        Cmd::Send {
            references,
            all_drafts,
            yes,
        } => {
            let e = engine()?;
            let mut targets = references;
            if all_drafts {
                targets.extend(
                    e.store
                        .requests()?
                        .into_iter()
                        .filter(|r| {
                            r.status == Status::Draft && r.channel == Channel::Smtp && r.kind != RequestKind::Complaint
                        })
                        .map(|r| r.reference),
                );
            }
            if targets.is_empty() {
                bail!(t("cli.nothing_to_send"));
            }
            if !yes {
                require_terminal("--yes")?;
            }
            if !yes
                && !Confirm::new()
                    .with_prompt(tf("cli.send_q", &[("count", &targets.len().to_string())]))
                    .default(false)
                    .interact()?
            {
                return Ok(());
            }
            let mut failed = 0usize;
            for t in targets {
                match e.send(&t) {
                    Ok(r) => {
                        e.after_child_sent(&r.id)?;
                        println!(
                            "{}",
                            tf(
                                "cli.sent",
                                &[("ref", &r.reference), ("to", &r.recipient.clone().unwrap_or_default())]
                            )
                        );
                    }
                    Err(err) => {
                        failed += 1;
                        let why = localized_core_error(&err, lang()).unwrap_or_else(|| err.to_string());
                        println!("{}", tf("cli.not_sent", &[("ref", &t), ("error", &why)]));
                    }
                }
            }
            // Scripts must be able to tell that something did not go out.
            if failed > 0 {
                bail!(tf("cli.send_failed", &[("count", &failed.to_string())]));
            }
        }
        Cmd::Draft { reference } => {
            let e = engine()?;
            let r = e.store.request(&reference)?;
            unreviewed_note(&e, &r)?;
            // Mail cases as .eml; letters and web forms as text to print or copy (#36).
            if r.channel == Channel::Smtp || r.recipient.as_deref().is_some_and(|t| t.contains('@')) {
                let path = e.export_eml(&reference)?;
                println!(
                    "{}",
                    tf(
                        "cli.draft_saved",
                        &[("path", &path.display().to_string()), ("ref", &reference)]
                    )
                );
            } else {
                let path = e.export_text(&reference)?;
                if r.kind == RequestKind::Complaint {
                    let saved = tf("cli.text_saved", &[("path", &path.display().to_string())]);
                    println!("{}", saved.lines().next().unwrap_or_default());
                    println!("{}", tf("cli.complaint_after", &[("ref", &reference)]));
                    return Ok(());
                }
                let channel = if r.channel == Channel::WebForm {
                    "web-form"
                } else {
                    "letter"
                };
                println!(
                    "{}",
                    tf(
                        "cli.text_saved",
                        &[
                            ("path", &path.display().to_string()),
                            ("ref", &reference),
                            ("channel", channel)
                        ]
                    )
                );
            }
        }
        Cmd::MarkSent {
            reference,
            channel,
            date,
            note,
        } => {
            let e = engine()?;
            let ch = match channel {
                ManualChannel::Draft => Channel::Draft,
                ManualChannel::Letter => Channel::Letter,
                ManualChannel::WebForm => Channel::WebForm,
            };
            let at = date.map(|d| four04me_core::i18n::local_day(d, 12, 0).unwrap());
            let r = e.mark_sent_manually(&reference, ch, at, note.as_deref())?;
            e.after_child_sent(&r.id)?;
            let d = r.effective_deadline().map(day).unwrap_or("–".into());
            println!("{}", tf("cli.marked_sent", &[("ref", &r.reference), ("date", &d)]));
        }
        Cmd::Status { profile } => {
            let e = engine()?;
            let mut table = new_table();
            table.set_header([
                t("cli.col_ref"),
                t("cli.col_broker"),
                t("cli.col_status"),
                t("cli.col_next"),
                t("cli.col_due"),
            ]);
            // Accept the short id from `404me profile list`, like dashboard and history.
            let pid = match profile {
                Some(p) => Some(pick_profile(&e, Some(p))?.id),
                None => None,
            };
            let list = e.summaries(pid.as_deref(), lang())?;
            for s in &list {
                table.add_row([
                    s.case.reference.clone(),
                    s.broker_name.clone(),
                    s.case.status.label(lang()),
                    s.next_step.clone(),
                    s.due.map(day).unwrap_or_default(),
                ]);
            }
            println!(
                "{table}\n{}",
                tf("cli.cases_count", &[("count", &list.len().to_string())])
            );
        }
        Cmd::Dashboard { profile, json } => {
            let e = engine()?;
            let pid = match profile {
                Some(p) => Some(pick_profile(&e, Some(p))?.id),
                None => None,
            };
            let d = e.dashboard(pid.as_deref(), lang())?;
            if json {
                println!("{}", serde_json::to_string_pretty(&d)?);
                return Ok(());
            }
            match d.totals.progress {
                Some(p) => println!(
                    "{}",
                    tf(
                        "cli.progress",
                        &[
                            ("done", &d.totals.done.to_string()),
                            ("contacted", &d.totals.contacted.to_string()),
                            ("percent", &format!("{:.0}", p * 100.0)),
                        ]
                    )
                ),
                None => println!("{}", t("cli.no_progress")),
            }
            let counts: Vec<String> = d
                .totals
                .counts
                .iter()
                .filter(|(_, n)| *n > 0)
                .map(|(s, n)| format!("{} {n}", s.label(lang())))
                .collect();
            if !counts.is_empty() {
                println!("{}", counts.join(" · "));
            }
            if d.totals.attention > 0 {
                println!("{}", tf("cli.attention", &[("count", &d.totals.attention.to_string())]));
            }
            // Rows of several people: say whose row it is (B2 round 1).
            let names: std::collections::HashMap<String, String> =
                e.store.profiles()?.into_iter().map(|p| (p.id, p.full_name)).collect();
            let several = pid.is_none() && names.len() > 1;
            let mut table = new_table();
            let mut header = vec![
                t("cli.col_broker"),
                t("cli.col_country"),
                t("cli.col_state"),
                t("cli.col_since"),
                t("cli.col_source"),
                t("cli.col_next"),
            ];
            if several {
                header.insert(0, t("cli.col_person"));
            }
            table.set_header(header);
            for r in &d.brokers {
                let source = match (r.source.kind.as_str(), r.source.at) {
                    ("none", _) | (_, None) => String::new(),
                    (k, Some(at)) => tf(&format!("source.{k}"), &[("date", &day(at))]),
                };
                let mut row = vec![];
                if several {
                    row.push(names.get(&r.profile_id).cloned().unwrap_or_default());
                }
                row.extend([
                    r.broker_name.clone(),
                    r.country.clone(),
                    r.state_label.clone(),
                    r.since.map(day).unwrap_or_default(),
                    source,
                    r.next_step.clone().unwrap_or_default(),
                ]);
                table.add_row(row);
            }
            println!("{table}");
            let now = Utc::now();
            let due: Vec<String> = d
                .brokers
                .iter()
                .filter(|r| r.recheck_at.is_some_and(|t| t <= now))
                .map(|r| r.broker_name.clone())
                .collect();
            if !due.is_empty() {
                println!("{}", tf("cli.recheck_list", &[("list", &due.join(", "))]));
            }
        }
        Cmd::History { profile, broker, limit } => {
            let e = engine()?;
            let pid = match profile {
                Some(p) => Some(pick_profile(&e, Some(p))?.id),
                None => None,
            };
            let d = e.dashboard(pid.as_deref(), lang())?;
            let items: Vec<_> = d
                .feed
                .iter()
                .filter(|f| broker.as_ref().is_none_or(|b| &f.broker_id == b))
                .take(limit)
                .collect();
            if items.is_empty() {
                println!("{}", t("cli.history_empty"));
            }
            for f in items {
                println!("{}  {}  {}", day(f.at), f.broker_name, f.text);
            }
        }
        Cmd::Outcome { reference, outcome } => {
            let e = engine()?;
            let r = e.store.request(&reference)?;
            let o = match outcome {
                OutcomeArg::Deleted => four04me_core::dashboard::Outcome::Deleted,
                OutcomeArg::NoData => four04me_core::dashboard::Outcome::NoData,
            };
            let r = e.set_outcome(&r.id, o)?;
            let label = match o {
                four04me_core::dashboard::Outcome::Deleted => t("event.outcome_deleted"),
                four04me_core::dashboard::Outcome::NoData => t("event.outcome_no_data"),
            };
            println!(
                "{}",
                tf("cli.outcome_set", &[("ref", &r.reference), ("outcome", &label)])
            );
        }
        Cmd::Recheck { months } => {
            let e = engine()?;
            if let Some(m) = months {
                e.set_recheck_months(m)?;
            }
            println!(
                "{}",
                tf("cli.recheck_current", &[("months", &e.recheck_months()?.to_string())])
            );
        }
        Cmd::SetStatus {
            reference,
            status,
            note,
        } => {
            let e = engine()?;
            let r = e.set_status(&reference, status, note.as_deref())?;
            println!("{} → {}", r.reference, r.status.label(lang()));
            if status == Status::Rejected {
                println!("{}", tf("cli.rejected_hint", &[("ref", &reference)]));
            }
        }
        Cmd::Extend { reference, until } => {
            let e = engine()?;
            let r = e.record_extension(&reference, four04me_core::i18n::local_day(until, 23, 59).unwrap())?;
            let d = r.effective_deadline().map(day).unwrap_or_default();
            println!("{}", tf("cli.extended", &[("date", &d)]));
        }
        Cmd::Reply(ReplyCmd::Sync) => {
            let e = engine()?;
            let replies = e.sync_replies()?;
            for r in &replies {
                println!(
                    "{}",
                    tf(
                        "cli.reply_line",
                        &[
                            ("ref", &r.reference),
                            ("broker", &e.broker_name(&r.broker_id)),
                            ("subject", &r.subject),
                            ("suggestion", &t(&format!("reply.{}", r.suggestion.as_str()))),
                        ]
                    )
                );
                if let Some(w) = &r.sender_warning {
                    println!("  ⚠ {}", t(&format!("sender.{w}")));
                }
            }
            println!("{}", tf("cli.replies_done", &[("count", &replies.len().to_string())]));
        }
        Cmd::Reply(ReplyCmd::Add { reference, file }) => {
            let e = engine()?;
            let raw = std::fs::read(&file)?;
            let r = e.store.request(&reference)?;
            let s = e.add_reply_manually(&r.id, &raw)?;
            println!(
                "{}",
                tf(
                    "cli.reply_saved",
                    &[("suggestion", &t(&format!("reply.{}", s.as_str())))]
                )
            );
        }
        Cmd::Attach { reference, file } => {
            let e = engine()?;
            let r = e.store.request(&reference)?;
            let bytes = std::fs::read(&file)?;
            let name = file
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or("file".into());
            let ev = e.attach_file(&r.id, "attachment", &name, &bytes)?;
            println!("{}", tf("cli.evidence_saved", &[("hash", &ev.sha256[..16])]));
        }
        Cmd::Remind { reference } => {
            let e = engine()?;
            let r = e.store.request(&reference)?;
            // `tick` may have drafted one already: the engine returns it (B2 round 1).
            let before: Vec<String> = e.store.children(&r.id)?.into_iter().map(|c| c.id).collect();
            let c = e.draft_reminder(&r.id)?;
            let key = if before.contains(&c.id) {
                "cli.reminder_exists"
            } else {
                "cli.reminder_created"
            };
            println!("{}", tf(key, &[("ref", &c.reference)]));
        }
        Cmd::IdentityReply { reference } => {
            let e = engine()?;
            let r = e.store.request(&reference)?;
            let c = e.draft_identity_reply(&r.id)?;
            println!("{}", tf("cli.identity_created", &[("ref", &c.reference)]));
        }
        Cmd::Complain { reference, reason } => {
            let e = engine()?;
            let r = e.store.request(&reference)?;
            let reason = match reason {
                Reason::NoResponse => "no_response",
                Reason::Rejected => "rejected",
                Reason::Obstruction => "obstruction",
                Reason::Refound => "refound",
                Reason::Breach => "breach",
            };
            let c = e.draft_complaint(&r.id, reason)?;
            let to = c.recipient.clone().unwrap_or_default();
            println!("{}", tf("cli.complaint_created", &[("ref", &c.reference), ("to", &to)]));
            println!(
                "{}",
                tf("cli.complaint_view", &[("ref", &c.reference), ("case", &reference)])
            );
            println!("{}", tf("cli.complaint_after", &[("ref", &c.reference)]));
        }
        Cmd::ComplaintFiled { reference } => {
            let e = engine()?;
            let p = e.mark_complaint_filed(&reference, None)?;
            println!("{} → {}", p.reference, p.status.label(lang()));
        }
        Cmd::Escalate { reference, to } => {
            let e = engine()?;
            let r = e.escalate(&reference, &to)?;
            println!("{}", tf("cli.escalated", &[("ref", &r.reference), ("to", to.trim())]));
        }
        Cmd::Found { broker, url, profile } => {
            let e = engine()?;
            let p = pick_profile(&e, profile)?;
            e.record_finding(&p.id, &broker, &url, "manual")?;
            if e.check_may_create(&p.id, &broker).is_ok() {
                println!(
                    "{}",
                    tf("cli.found_saved", &[("broker", &broker), ("profile", &p.id[..8])])
                );
            } else if let Some(c) = e
                .store
                .cases(&p.id, &broker)?
                .into_iter()
                .rfind(|c| c.kind.is_primary())
            {
                let status = c.status.label(lang());
                println!(
                    "{}",
                    tf("cli.found_logged", &[("ref", &c.reference), ("status", &status)])
                );
            }
        }
        Cmd::Search {
            profile,
            brokers,
            sites,
            allow,
            revoke,
        } => {
            let e = engine()?;
            if let Some(id) = revoke {
                e.set_search_opt_in(&id, false)?;
                println!("{}", tf("cli.search_revoked", &[("id", &id)]));
                return Ok(());
            }
            if let Some(id) = allow {
                let site = e.search_sites()?.into_iter().find(|s| s.broker_id == id);
                let Some(site) = site else {
                    bail!(tf("cli.broker_not_found", &[("id", &id)]));
                };
                if site.cleared {
                    println!("{}", tf("cli.search_already_cleared", &[("name", &site.name)]));
                    return Ok(());
                }
                if !Confirm::new()
                    .with_prompt(tf("cli.search_allow_confirm", &[("name", &site.name)]))
                    .default(false)
                    .interact()?
                {
                    return Ok(());
                }
                e.set_search_opt_in(&id, true)?;
                println!("{}", tf("cli.search_allowed", &[("name", &site.name)]));
                return Ok(());
            }
            if sites {
                for s in e.search_sites()? {
                    let state = if s.cleared {
                        t("cli.search_state_cleared")
                    } else if s.opted_in {
                        t("cli.search_state_opted_in")
                    } else {
                        t("cli.search_state_off")
                    };
                    println!("{:<26} {:<34} {state}", s.broker_id, s.name);
                }
                return Ok(());
            }
            let p = pick_profile(&e, profile)?;
            let ids: Vec<String> = if brokers.is_empty() {
                e.search_sites()?
                    .into_iter()
                    .filter(|s| s.cleared || s.opted_in)
                    .map(|s| s.broker_id)
                    .collect()
            } else {
                brokers
            };
            if ids.is_empty() {
                println!("{}", t("cli.no_search"));
            }
            for id in ids {
                match e.run_search(&p.id, &id) {
                    Ok(o) => println!("{id}: {o:?}"),
                    Err(err) => println!("{id}: {err}"),
                }
            }
        }
        Cmd::Tick => {
            fn list_or_none(v: &[String]) -> String {
                if v.is_empty() { t("cli.none") } else { v.join(", ") }
            }
            let e = engine()?;
            let r = e.tick(Utc::now())?;
            println!(
                "{}",
                tf(
                    "cli.tick",
                    &[
                        ("overdue", &list_or_none(&r.overdue)),
                        ("reminders", &list_or_none(&r.reminders_drafted)),
                        ("complaints", &list_or_none(&r.complaints_drafted)),
                        ("silent", &list_or_none(&r.authority_silent)),
                    ]
                )
            );
            for f in &r.failed {
                let why = localized_error(&f.kind, f.code.as_deref(), &f.args, &f.text, lang())
                    .unwrap_or_else(|| f.text.clone());
                println!("{}", tf("cli.tick_failed", &[("ref", &f.reference), ("error", &why)]));
            }
            if !r.recheck_due.is_empty() {
                println!("{}", tf("cli.tick_recheck", &[("list", &r.recheck_due.join(", "))]));
            }
        }
        Cmd::Dossier { reference } => {
            let e = engine()?;
            let r = e.store.request(&reference)?;
            let case = r.parent_id.unwrap_or(r.id);
            println!("{}", e.export_dossier(&case)?.display());
        }
        Cmd::Mandate {
            broker,
            profile,
            valid_until,
            with_access,
        } => {
            let e = engine()?;
            let p = pick_profile(&e, profile)?;
            let b = e.broker(&broker)?;
            if valid_until < chrono::Local::now().date_naive() {
                bail!(t("cli.mandate_past"));
            }
            let until = four04me_core::i18n::local_day(valid_until, 12, 0).unwrap();
            let until = fmt_date(until, &e.letter_language(&p, &b));
            let l = e.mandate_text(&p.id, &broker, with_access, &until)?;
            println!("{}", l.body);
        }
        Cmd::Catalog(CatalogCmd::Validate { dir }) => {
            let c = Catalog::load_dir(&dir)?;
            let issues = c.validate();
            let today = Utc::now().date_naive();
            for b in c.brokers.iter().filter(|b| b.is_stale(today)) {
                println!("{}", tf("cli.stale", &[("id", &b.id)]));
            }
            if issues.is_empty() {
                println!(
                    "{}",
                    tf(
                        "cli.catalog_valid",
                        &[
                            ("brokers", &c.brokers.len().to_string()),
                            ("authorities", &c.authorities.len().to_string()),
                        ]
                    )
                );
            } else {
                for i in &issues {
                    println!("✗ {i}");
                }
                bail!(tf("cli.problems", &[("count", &issues.len().to_string())]));
            }
        }
        Cmd::Catalog(CatalogCmd::Build { dir, out }) => {
            let c = Catalog::load_dir(&dir)?;
            let issues = c.validate();
            if !issues.is_empty() {
                bail!(tf("cli.catalog_invalid", &[("issues", &issues.join("\n"))]));
            }
            if let Some(p) = out.parent() {
                std::fs::create_dir_all(p)?;
            }
            std::fs::write(&out, c.to_json()?)?;
            println!(
                "{}",
                tf(
                    "cli.written",
                    &[
                        ("path", &out.display().to_string()),
                        ("version", &c.version.to_string())
                    ]
                )
            );
        }
        Cmd::Mcp { read_only } => mcp::serve(read_only, lang())?,
        Cmd::Leaks(cmd) => leaks_cmd(cmd)?,
        Cmd::Catalog(CatalogCmd::Update) => {
            let mut e = engine()?;
            match e.update_catalog()? {
                Some(v) => println!("{}", tf("cli.catalog_updated", &[("version", &v.to_string())])),
                None => println!(
                    "{}",
                    tf("cli.catalog_current", &[("version", &e.catalog.version.to_string())])
                ),
            }
        }
    }
    Ok(())
}

/// First 8 characters of a leak id, as `leaks list` shows it.
fn short_id(id: &str) -> &str {
    id.get(..8).unwrap_or(id)
}

/// A leak by id, unique id prefix or the leak's name (e.g. `Adobe`).
fn pick_leak(e: &Engine, s: &str) -> Result<Leak> {
    let all = e.store.leaks(None)?;
    let mut hits: Vec<Leak> = all.iter().filter(|l| l.id.starts_with(s)).cloned().collect();
    if hits.is_empty() && !s.is_empty() {
        hits = all.into_iter().filter(|l| l.breach.eq_ignore_ascii_case(s)).collect();
    }
    match hits.len() {
        1 => Ok(hits.remove(0)),
        0 => bail!(tf("cli.leaks_not_found", &[("id", s)])),
        _ => bail!(tf("cli.leaks_ambiguous", &[("id", s)])),
    }
}

fn yes_no(b: bool) -> String {
    t(if b { "cli.leaks_yes" } else { "cli.leaks_no" })
}

fn leak_flags(flags: &[String]) -> String {
    flags
        .iter()
        .map(|f| t(&format!("leakflag.{f}")))
        .collect::<Vec<_>>()
        .join(" · ")
}

fn breach_flags(b: &leaks::Breach) -> Vec<String> {
    [
        (!b.is_verified, "unverified"),
        (b.is_fabricated, "fabricated"),
        (b.is_sensitive, "sensitive"),
        (b.is_retired, "retired"),
        (b.is_spam_list, "spam_list"),
        (b.is_malware, "malware"),
        (b.is_stealer_log, "stealer_log"),
    ]
    .into_iter()
    .filter(|(on, _)| *on)
    .map(|(_, f)| f.to_string())
    .collect()
}

fn leak_title(list: Option<&leaks::BreachList>, name: &str) -> String {
    list.and_then(|l| l.get(name))
        .map(|b| b.title.clone())
        .unwrap_or_else(|| name.to_string())
}

fn merge_check(total: &mut LeakCheck, r: LeakCheck) {
    for l in r.found {
        total.found.retain(|x| x.id != l.id);
        total.found.push(l);
    }
    total.known += r.known;
    for u in r.unknown_breaches {
        if !total.unknown_breaches.contains(&u) {
            total.unknown_breaches.push(u);
        }
    }
    for u in r.unmatched {
        if !total.unmatched.contains(&u) {
            total.unmatched.push(u);
        }
    }
}

/// `404me leaks results`: one stored result of a free check by mail.
fn print_report(r: &ServiceReport) {
    let state = if r.found {
        t("cli.leaks_report_found")
    } else {
        t("cli.leaks_report_clean")
    };
    println!(
        "{}",
        tf(
            "cli.leaks_report_line",
            &[
                ("service", r.service.name()),
                ("email", &r.email),
                ("date", &fmt_date(r.received_at, lang())),
                ("state", &state),
            ]
        )
    );
    if !r.sender_verified {
        println!("  {}", t("cli.leaks_report_unverified"));
    }
    for e in &r.entries {
        let mut facts: Vec<String> = Vec::new();
        if let Some(d) = &e.date {
            facts.push(d.clone());
        }
        if let Some(v) = e.verified {
            facts.push(tf("cli.leaks_report_verified", &[("value", &yes_no(v))]));
        }
        if !e.data.is_empty() {
            facts.push(
                e.data
                    .iter()
                    .map(|c| leaks::class_label(c, lang()))
                    .collect::<Vec<_>>()
                    .join(", "),
            );
        }
        let matched = match &e.breach {
            Some(b) => tf("cli.leaks_report_matched", &[("name", b)]),
            None => t("cli.leaks_report_unmatched"),
        };
        println!("  · {} – {} ({})", e.name, facts.join(" · "), matched);
    }
}

fn leaks_cmd(cmd: LeaksCmd) -> Result<()> {
    match cmd {
        LeaksCmd::Update => {
            let e = engine()?;
            let n = e.update_breach_list()?;
            println!("{}", tf("cli.leaks_updated", &[("count", &n.to_string())]));
            println!("{}", leaks::ATTRIBUTION);
        }
        LeaksCmd::Search { query, limit, json } => {
            let e = engine()?;
            let list = e.breach_list()?.ok_or_else(|| anyhow!(t("cli.leaks_no_list")))?;
            let hits = list.search(&query, limit);
            if json {
                let v = serde_json::json!({
                    "breaches": hits,
                    "fetched_at": list.fetched_at,
                    "attribution": leaks::ATTRIBUTION,
                });
                println!("{}", serde_json::to_string_pretty(&v)?);
                return Ok(());
            }
            if hits.is_empty() {
                println!("{}", tf("cli.leaks_search_none", &[("query", &query)]));
            }
            for b in &hits {
                let domain = if b.domain.is_empty() { "–" } else { b.domain.as_str() };
                println!("{}  ({})  {}  {}", b.title, b.name, b.breach_date, domain);
                let classes: Vec<String> = b.data_classes.iter().map(|c| leaks::class_label(c, lang())).collect();
                if !classes.is_empty() {
                    println!("  {}: {}", t("cli.leaks_h_what"), classes.join(", "));
                }
                let flags = breach_flags(b);
                if !flags.is_empty() {
                    println!("  {}: {}", t("cli.leaks_h_flags"), leak_flags(&flags));
                }
            }
            println!("{}", leaks::ATTRIBUTION);
        }
        LeaksCmd::Check {
            profile,
            domains,
            hibp,
            mailbox,
            results,
            xon,
            json,
        } => {
            if domains.is_empty() && !hibp && !mailbox && !results && !xon {
                bail!(t("cli.leaks_check_need"));
            }
            let e = engine()?;
            let p = pick_profile(&e, profile)?;
            let mut total = LeakCheck::default();
            if !domains.is_empty() {
                merge_check(&mut total, e.check_leaks_by_domain(&p.id, &domains)?);
            }
            if mailbox {
                let prep = e.prepare_mailbox_scan(&p.id)?;
                eprintln!("{}", t("cli.leaks_mailbox_scanning"));
                let found = prep.run();
                merge_check(&mut total, e.finish_mailbox_scan(prep, found)?);
            }
            if hibp {
                let prep = e.prepare_hibp_check(&p.id)?;
                eprintln!(
                    "{}",
                    tf("cli.leaks_hibp_sending", &[("count", &prep.emails.len().to_string())])
                );
                let found = prep.run();
                merge_check(&mut total, e.finish_hibp_check(prep, found)?);
            }
            if results {
                let prep = e.prepare_service_pickup(&p.id)?;
                eprintln!("{}", t("cli.leaks_results_reading"));
                let mails = prep.run();
                let pickup = e.finish_service_pickup(prep, mails)?;
                for r in &pickup.reports {
                    print_report(r);
                }
                if pickup.reports.is_empty() {
                    eprintln!("{}", t("cli.leaks_results_none"));
                }
                merge_check(&mut total, pickup.check);
            }
            if xon {
                let prep = e.prepare_xon_check(&p.id)?;
                eprintln!(
                    "{}",
                    tf("cli.leaks_xon_sending", &[("count", &prep.emails.len().to_string())])
                );
                let found = prep.run();
                merge_check(&mut total, e.finish_xon_check(prep, found)?);
            }
            if json {
                let mut v = serde_json::to_value(&total)?;
                v["attribution"] = serde_json::json!(leaks::ATTRIBUTION);
                println!("{}", serde_json::to_string_pretty(&v)?);
                return Ok(());
            }
            let list = e.breach_list()?;
            if total.found.is_empty() {
                println!("{}", t("cli.leaks_found_none"));
            }
            for l in &total.found {
                let status = if l.confirmed {
                    t("cli.leaks_confirmed")
                } else {
                    t("cli.leaks_new")
                };
                println!(
                    "{}",
                    tf(
                        "cli.leaks_found_line",
                        &[
                            ("status", &status),
                            ("title", &leak_title(list.as_ref(), &l.breach)),
                            ("source", &t(&format!("leaksource.{}", l.source.as_str()))),
                            ("id", short_id(&l.id)),
                        ]
                    )
                );
            }
            if total.known > 0 {
                println!("{}", tf("cli.leaks_known", &[("count", &total.known.to_string())]));
            }
            if !total.unknown_breaches.is_empty() {
                println!(
                    "{}",
                    tf("cli.leaks_unknown", &[("list", &total.unknown_breaches.join(", "))])
                );
            }
            if !total.unmatched.is_empty() {
                println!(
                    "{}",
                    tf("cli.leaks_unmatched", &[("list", &total.unmatched.join(", "))])
                );
            }
            println!("{}", t("cli.leaks_check_next"));
            println!("{}", leaks::ATTRIBUTION);
        }
        LeaksCmd::Service { service, profile } => {
            let e = engine()?;
            let p = pick_profile(&e, profile)?;
            let s: MailService = service.into();
            e.note_service_opened(&p.id, s)?;
            println!(
                "{}",
                tf(
                    "cli.leaks_service_open",
                    &[("service", s.name()), ("operator", s.operator()), ("url", s.form_url())]
                )
            );
            if !p.emails.is_empty() {
                println!(
                    "{}",
                    tf("cli.leaks_service_addresses", &[("list", &p.emails.join(", "))])
                );
            }
            println!("{}", t("cli.leaks_service_next"));
        }
        LeaksCmd::Results { profile, json } => {
            let e = engine()?;
            let p = pick_profile(&e, profile)?;
            let reports = e.service_reports(&p.id)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&reports)?);
                return Ok(());
            }
            if reports.is_empty() {
                println!("{}", t("cli.leaks_results_empty"));
            }
            for r in &reports {
                print_report(r);
            }
        }
        LeaksCmd::Import {
            file,
            email,
            profile,
            yes,
        } => {
            let e = engine()?;
            let p = pick_profile(&e, profile)?;
            let mut text = String::new();
            if file.as_os_str() == "-" {
                use std::io::Read;
                std::io::stdin()
                    .take(leak_services::MAX_IMPORT_CHARS as u64 * 4 + 1)
                    .read_to_string(&mut text)?;
            } else {
                text = std::fs::read_to_string(&file)?;
            }
            let found = e.leak_import_preview(&text)?;
            if found.is_empty() {
                println!("{}", t("cli.leaks_import_none"));
                return Ok(());
            }
            let mut chosen = Vec::new();
            for c in &found {
                let line = format!(
                    "{} ({}{})",
                    c.title,
                    c.breach_date.as_deref().unwrap_or("?"),
                    if c.domain.is_empty() {
                        String::new()
                    } else {
                        format!(", {}", c.domain)
                    }
                );
                if !yes {
                    require_terminal("--yes")?;
                }
                if yes {
                    println!("  · {line}");
                    chosen.push(c.breach.clone());
                } else if Confirm::new()
                    .with_prompt(tf("cli.leaks_import_q", &[("leak", &line)]))
                    .default(true)
                    .interact()?
                {
                    chosen.push(c.breach.clone());
                }
            }
            let out = e.import_leaks(&p.id, &email, &chosen)?;
            println!(
                "{}",
                tf(
                    "cli.leaks_import_done",
                    &[("new", &out.found.len().to_string()), ("known", &out.known.to_string())]
                )
            );
            println!("{}", t("cli.leaks_check_next"));
        }
        LeaksCmd::Password => {
            use std::io::IsTerminal;
            let pw = if std::io::stdin().is_terminal() {
                println!("{}", t("cli.leaks_password_explain"));
                Password::new().with_prompt(t("cli.leaks_password_prompt")).interact()?
            } else {
                let mut line = String::new();
                std::io::stdin().read_line(&mut line)?;
                line.trim_end_matches(['\r', '\n']).to_string()
            };
            let n = leak_services::pwned_password_count(&pw)?;
            drop(pw);
            if n == 0 {
                println!("{}", t("cli.leaks_password_clean"));
            } else {
                println!("{}", tf("cli.leaks_password_found", &[("count", &n.to_string())]));
            }
        }
        LeaksCmd::Xon { remove } => {
            let e = engine()?;
            if remove {
                e.set_xon_consent(false)?;
                println!("{}", t("cli.leaks_xon_removed"));
                return Ok(());
            }
            println!(
                "{}",
                tf("cli.leaks_xon_explain", &[("url", leak_services::XON_PRIVACY_URL)])
            );
            if !Confirm::new()
                .with_prompt(t("cli.leaks_xon_consent_q"))
                .default(false)
                .interact()?
            {
                println!("{}", t("cli.leaks_hibp_declined"));
                return Ok(());
            }
            e.set_xon_consent(true)?;
            println!("{}", t("cli.leaks_xon_saved"));
        }
        LeaksCmd::List { profile, json } => {
            let e = engine()?;
            let pid = match profile {
                Some(p) => Some(pick_profile(&e, Some(p))?.id),
                None => None,
            };
            let views = e.leak_views(pid.as_deref(), lang())?;
            if json {
                let v = serde_json::json!({"leaks": views, "attribution": leaks::ATTRIBUTION});
                println!("{}", serde_json::to_string_pretty(&v)?);
                return Ok(());
            }
            if views.is_empty() {
                println!("{}", t("cli.leaks_list_empty"));
                return Ok(());
            }
            let mut table = new_table();
            table.set_header([
                t("cli.col_id"),
                t("cli.leaks_col_leak"),
                t("cli.leaks_col_date"),
                t("cli.col_state"),
                t("cli.leaks_col_confirmed"),
                t("cli.col_source"),
                t("cli.leaks_col_steps"),
                t("cli.leaks_col_case"),
            ]);
            for v in &views {
                table.add_row([
                    short_id(&v.leak.id).to_string(),
                    v.title.clone(),
                    v.breach_date.clone().unwrap_or_default(),
                    t(&format!("leakstate.{}", v.leak.state.as_str())),
                    yes_no(v.leak.confirmed),
                    t(&format!("leaksource.{}", v.leak.source.as_str())),
                    v.steps.iter().filter(|s| !s.done).count().to_string(),
                    v.case
                        .as_ref()
                        .map(|c| format!("{} · {}", c.case.reference, c.case.status.label(lang())))
                        .unwrap_or_default(),
                ]);
            }
            println!("{table}");
            println!("{}", tf("cli.leaks_count", &[("count", &views.len().to_string())]));
            println!("{}", leaks::ATTRIBUTION);
        }
        LeaksCmd::Show { leak, json } => {
            let e = engine()?;
            let l = pick_leak(&e, &leak)?;
            let v = e.leak_view(&l.id, lang())?;
            if json {
                println!("{}", serde_json::to_string_pretty(&v)?);
                return Ok(());
            }
            print_leak(&v);
        }
        LeaksCmd::Controller {
            leak,
            name,
            email,
            postal,
            country,
        } => {
            let e = engine()?;
            let l = pick_leak(&e, &leak)?;
            let c = e.set_leak_controller(
                &l.id,
                Controller {
                    name,
                    email,
                    postal,
                    country,
                },
            )?;
            let contact = c.email.clone().or(c.postal.clone()).unwrap_or_default();
            println!(
                "{}",
                tf(
                    "cli.leaks_controller_saved",
                    &[("name", &c.name), ("contact", &contact), ("id", short_id(&l.id))]
                )
            );
        }
        LeaksCmd::Request { leak, erase } => {
            let e = engine()?;
            let l = pick_leak(&e, &leak)?;
            let r = e.draft_leak_request(&l.id, erase)?;
            println!(
                "{}",
                tf(
                    "cli.leaks_request_created",
                    &[
                        ("ref", &r.reference),
                        ("name", &e.broker_name(&r.broker_id)),
                        ("channel", r.channel.as_str()),
                    ]
                )
            );
            println!("{}", tf("cli.leaks_request_next", &[("ref", &r.reference)]));
            unreviewed_note(&e, &r)?;
        }
        LeaksCmd::Damages { leak, amount, impact } => {
            let e = engine()?;
            let l = pick_leak(&e, &leak)?;
            let r = e.draft_leak_damages(&l.id, amount, impact.as_deref())?;
            println!(
                "{}",
                tf(
                    "cli.leaks_damages_created",
                    &[("ref", &r.reference), ("name", &e.broker_name(&r.broker_id))]
                )
            );
            println!("{}", tf("cli.leaks_letter_next", &[("ref", &r.reference)]));
            unreviewed_note(&e, &r)?;
        }
        LeaksCmd::Step { leak, step, undo } => {
            let e = engine()?;
            let l = pick_leak(&e, &leak)?;
            e.set_leak_step(&l.id, &step, !undo)?;
            let title = t(&format!("leakstep.{step}"));
            let key = if undo {
                "cli.leaks_step_undone"
            } else {
                "cli.leaks_step_done"
            };
            println!("{}", tf(key, &[("step", &title)]));
        }
        LeaksCmd::Confirm { leak } => {
            let e = engine()?;
            let l = pick_leak(&e, &leak)?;
            let l = e.confirm_leak(&l.id)?;
            let title = leak_title(e.breach_list()?.as_ref(), &l.breach);
            println!("{}", tf("cli.leaks_confirmed_set", &[("title", &title)]));
        }
        LeaksCmd::State { leak, state } => {
            let e = engine()?;
            let l = pick_leak(&e, &leak)?;
            let l = e.set_leak_state(&l.id, state.into())?;
            let title = leak_title(e.breach_list()?.as_ref(), &l.breach);
            println!(
                "{}",
                tf(
                    "cli.leaks_state_set",
                    &[
                        ("title", &title),
                        ("state", &t(&format!("leakstate.{}", l.state.as_str())))
                    ]
                )
            );
        }
        LeaksCmd::HibpKey { remove } => {
            let e = engine()?;
            if remove {
                e.remove_hibp_key()?;
                println!("{}", t("cli.leaks_hibp_removed"));
                return Ok(());
            }
            println!("{}", t("cli.leaks_hibp_explain"));
            if !Confirm::new()
                .with_prompt(t("cli.leaks_hibp_consent_q"))
                .default(false)
                .interact()?
            {
                println!("{}", t("cli.leaks_hibp_declined"));
                return Ok(());
            }
            let key = Password::new().with_prompt(t("cli.leaks_hibp_key_prompt")).interact()?;
            e.set_hibp_key(&key, true)?;
            println!("{}", t("cli.leaks_hibp_saved"));
        }
    }
    Ok(())
}

/// `404me leaks show`: everything about one leak.
fn print_leak(v: &LeakView) {
    let id = short_id(&v.leak.id).to_string();
    println!("{}  ({})  {}", v.title, v.leak.breach, id);
    let mut facts = Vec::new();
    if let Some(d) = &v.breach_date {
        facts.push(d.clone());
    }
    if !v.domain.is_empty() {
        facts.push(v.domain.clone());
    }
    if v.pwn_count > 0 {
        facts.push(tf("cli.leaks_affected", &[("count", &v.pwn_count.to_string())]));
    }
    if !facts.is_empty() {
        println!("{}", facts.join(" · "));
    }
    if v.unknown {
        println!("{}", t("cli.leaks_unknown_one"));
    }
    println!(
        "{}",
        tf(
            "cli.leaks_state_line",
            &[
                ("state", &t(&format!("leakstate.{}", v.leak.state.as_str()))),
                ("confirmed", &yes_no(v.leak.confirmed)),
            ]
        )
    );
    println!(
        "{}",
        tf(
            "cli.leaks_source",
            &[
                ("source", &t(&format!("leaksource.{}", v.leak.source.as_str()))),
                ("matched", &v.leak.matched),
                ("date", &day(v.leak.found_at)),
            ]
        )
    );
    if !v.description.is_empty() {
        println!("\n{}", v.description);
    }
    if !v.data_classes.is_empty() {
        println!("\n{}: {}", t("cli.leaks_h_what"), v.data_classes.join(", "));
    }
    if !v.flags.is_empty() {
        println!("{}: {}", t("cli.leaks_h_flags"), leak_flags(&v.flags));
    }
    for (group, head) in [("protect", "cli.leaks_h_protect"), ("rights", "cli.leaks_h_rights")] {
        let steps: Vec<_> = v.steps.iter().filter(|s| s.group == group).collect();
        if steps.is_empty() {
            continue;
        }
        println!("\n{}", t(head));
        for s in steps {
            let mark = if s.done { "[x]" } else { "[ ]" };
            println!("  {mark} {} ({})", s.title, s.key);
            println!("      {}", s.help);
        }
    }
    println!("\n{}", t("cli.leaks_h_controller"));
    match (&v.controller, v.can_write) {
        (Some(c), _) => {
            let contact: Vec<&str> = [c.email.as_deref(), c.postal.as_deref(), c.country.as_deref()]
                .into_iter()
                .flatten()
                .collect();
            println!("  {} ({})", c.name, contact.join(", "));
        }
        (None, true) => println!("  {}", tf("cli.leaks_controller_missing", &[("id", &id)])),
        (None, false) => println!("  {}", t("cli.leaks_no_company")),
    }
    println!("\n{}", t("cli.leaks_h_case"));
    match &v.case {
        Some(c) => {
            println!(
                "  {}",
                tf(
                    "cli.leaks_case_line",
                    &[
                        ("ref", &c.case.reference),
                        ("status", &c.case.status.label(lang())),
                        ("next", &c.next_step),
                    ]
                )
            );
            if let Some(d) = c.due {
                println!("  {}", tf("cli.deadline", &[("date", &day(d))]));
            }
        }
        None if v.can_write => println!("  {}", tf("cli.leaks_case_none", &[("id", &id)])),
        None => println!("  {}", t("cli.none")),
    }
    if v.can_claim_damages {
        println!("{}", tf("cli.leaks_damages_possible", &[("id", &id)]));
    } else if v.can_write {
        println!("{}", t("cli.leaks_damages_not_yet"));
    }
    if v.can_complain
        && let Some(c) = &v.case
    {
        println!("{}", tf("cli.leaks_complaint_possible", &[("ref", &c.case.reference)]));
    }
    println!("\n{}", tf("cli.leaks_more", &[("url", &v.url)]));
    println!("{}", v.attribution);
}
