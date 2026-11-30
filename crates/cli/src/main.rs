//! `404me` – command-line front end for 404ME.

use std::path::PathBuf;

use anyhow::{Context, Result, anyhow, bail};
use chrono::{NaiveDate, TimeZone, Utc};
use clap::{Parser, Subcommand, ValueEnum};
use comfy_table::Table;
use dialoguer::{Confirm, Input, Password, Select};
use four04me_core::catalog::{Catalog, Category};
use four04me_core::engine::CreateOptions;
use four04me_core::mail::{MailConfig, Security};
use four04me_core::model::{Agent, Channel, Profile, RequestKind, Status};
use four04me_core::{Engine, secrets};

#[derive(Parser)]
#[command(
    name = "404me",
    version,
    about = "404ME – Person not found. Datenbroker zur Löschung auffordern, Fristen verfolgen, Beschwerden vorbereiten."
)]
struct Cli {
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
enum Reason {
    NoResponse,
    Rejected,
    Obstruction,
    Refound,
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
    Broker { id: String },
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
    Status::parse(s).map_err(|e| e.to_string())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Fehler: {e:#}");
        std::process::exit(1);
    }
}

fn engine() -> Result<Engine> {
    Engine::open_default(false).context("Datenbank öffnen")
}

fn pick_profile(e: &Engine, id: Option<String>) -> Result<Profile> {
    if let Some(id) = id {
        return Ok(e.store.profile(&id)?);
    }
    let mut ps = e.store.profiles()?;
    match ps.len() {
        0 => bail!("Noch kein Profil – `404me profile add`"),
        1 => Ok(ps.remove(0)),
        _ => {
            let names: Vec<_> = ps.iter().map(|p| format!("{} ({})", p.full_name, &p.id[..8])).collect();
            let i = Select::new()
                .with_prompt("Für welche Person?")
                .items(&names)
                .default(0)
                .interact()?;
            Ok(ps.remove(i))
        }
    }
}

fn list_input(prompt: &str) -> Result<Vec<String>> {
    let s: String = Input::new()
        .with_prompt(format!("{prompt} (mehrere mit ; trennen, leer lassen = keine)"))
        .allow_empty(true)
        .interact_text()?;
    Ok(s.split(';')
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .map(str::to_string)
        .collect())
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Init => {
            let e = Engine::open_default(true)?;
            println!("404ME ist eingerichtet. Daten: {}", e.paths.root.display());
            if std::env::var("FOUR04ME_DB_KEY").is_ok() {
                println!("Der Datenbankschlüssel kommt aus FOUR04ME_DB_KEY.");
            } else {
                println!("Der Datenbankschlüssel liegt im Schlüsselbund des Betriebssystems.");
            }
            println!("Nächster Schritt: `404me profile add`");
        }
        Cmd::Profile(ProfileCmd::Add) => {
            let e = engine()?;
            let full_name: String = Input::new().with_prompt("Vollständiger Name").interact_text()?;
            let address: String = Input::new()
                .with_prompt("Aktuelle Anschrift (Straße Nr, PLZ Ort)")
                .interact_text()?;
            let previous_addresses = list_input("Frühere Anschriften")?;
            let emails = list_input("E-Mail-Adressen")?;
            let phones = list_input("Telefonnummern")?;
            let birthdate: String = Input::new()
                .with_prompt("Geburtsdatum JJJJ-MM-TT (optional, wird nur Brokern genannt, die es kennen)")
                .allow_empty(true)
                .interact_text()?;
            let country: String = Input::new()
                .with_prompt("Land (ISO, z. B. DE)")
                .default("DE".into())
                .interact_text()?;
            let region: String = Input::new()
                .with_prompt("Bundesland-Kürzel (z. B. NW, BY, BE) – bestimmt die Aufsichtsbehörde")
                .allow_empty(true)
                .interact_text()?;
            let lang = ["de", "en"][Select::new()
                .with_prompt("Sprache der Schreiben")
                .items(["Deutsch", "English"])
                .default(0)
                .interact()?];
            let agent = if Confirm::new()
                .with_prompt("Handelt jemand anderes mit Vollmacht für diese Person (z. B. Familie, Verein)?")
                .default(false)
                .interact()?
            {
                println!(
                    "Hinweis: Vertretung braucht eine schriftliche Vollmacht je Broker (`404me mandate`). Lies docs/recht/Rechtsrahmen.md (RDG)."
                );
                Some(Agent {
                    name: Input::new()
                        .with_prompt("Name der bevollmächtigten Person/Organisation")
                        .interact_text()?,
                    address: Input::new().with_prompt("Anschrift").interact_text()?,
                    email: Input::new().with_prompt("E-Mail für Antworten").interact_text()?,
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
                language: lang.into(),
                agent,
            })?;
            println!("Profil angelegt: {}", p.id);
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
                println!("Profil importiert: {} ({})", p.full_name, &p.id[..8]);
            }
        }
        Cmd::Profile(ProfileCmd::List) => {
            let e = engine()?;
            let mut t = Table::new();
            t.set_content_arrangement(comfy_table::ContentArrangement::Dynamic)
                .set_header(["ID", "Name", "Anschrift", "Land", "Vertretung"]);
            for p in e.store.profiles()? {
                t.add_row([
                    p.id[..8].to_string(),
                    p.full_name,
                    p.address,
                    format!("{}{}", p.country, p.region.map(|r| format!("-{r}")).unwrap_or_default()),
                    p.agent.map(|a| a.name).unwrap_or_default(),
                ]);
            }
            println!("{t}");
        }
        Cmd::Profile(ProfileCmd::Delete { id }) => {
            let e = engine()?;
            let full = e
                .store
                .profiles()?
                .into_iter()
                .find(|p| p.id.starts_with(&id))
                .ok_or_else(|| anyhow!("Profil {id} nicht gefunden"))?;
            if Confirm::new()
                .with_prompt(format!(
                    "Profil {} mit allen Vorgängen endgültig löschen?",
                    full.full_name
                ))
                .default(false)
                .interact()?
            {
                e.store.delete_profile(&full.id)?;
                println!("Gelöscht.");
            }
        }
        Cmd::Brokers { category, search } => {
            let cat = Catalog::embedded()?;
            let mut t = Table::new();
            t.set_content_arrangement(comfy_table::ContentArrangement::Dynamic)
                .set_header(["ID", "Name", "Kategorie", "Kanal", "Sitz"]);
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
                    "E-Mail"
                } else if b.contacts.web_form.is_some() {
                    "Formular"
                } else {
                    "Brief"
                };
                t.add_row([
                    b.id.clone(),
                    b.name.clone(),
                    b.categories.iter().map(|c| c.label_de()).collect::<Vec<_>>().join(", "),
                    channel.into(),
                    b.jurisdiction.clone(),
                ]);
            }
            println!("{t}\nKatalog-Version {} · {} Broker", cat.version, cat.brokers.len());
        }
        Cmd::Broker { id } => {
            let cat = Catalog::embedded()?;
            let b = cat.broker(&id).ok_or_else(|| anyhow!("Broker {id} nicht im Katalog"))?;
            println!("{}", serde_yaml::to_string(b)?);
        }
        Cmd::Mail(MailCmd::Setup) => {
            let e = engine()?;
            let old = e.mail_config()?;
            let from_name: String = Input::new()
                .with_prompt("Absendername")
                .with_initial_text(old.as_ref().map(|c| c.from_name.clone()).unwrap_or_default())
                .interact_text()?;
            let from_email: String = Input::new()
                .with_prompt("Absender-E-Mail")
                .with_initial_text(old.as_ref().map(|c| c.from_email.clone()).unwrap_or_default())
                .interact_text()?;
            let smtp_host: String = Input::new()
                .with_prompt("SMTP-Server")
                .with_initial_text(old.as_ref().map(|c| c.smtp_host.clone()).unwrap_or_default())
                .interact_text()?;
            let sec = Select::new()
                .with_prompt("Verschlüsselung")
                .items(["STARTTLS (Port 587)", "TLS (Port 465)"])
                .default(0)
                .interact()?;
            let (smtp_security, port) = if sec == 0 {
                (Security::Starttls, 587)
            } else {
                (Security::Tls, 465)
            };
            let smtp_port: u16 = Input::new().with_prompt("SMTP-Port").default(port).interact_text()?;
            let username: String = Input::new()
                .with_prompt("Benutzername")
                .with_initial_text(from_email.clone())
                .interact_text()?;
            let imap_host: String = Input::new()
                .with_prompt("IMAP-Server für Antworten (optional)")
                .allow_empty(true)
                .interact_text()?;
            let password = Password::new()
                .with_prompt("Passwort (am besten ein App-Passwort; wird im Schlüsselbund gespeichert)")
                .interact()?;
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
            e.set_mail_config(&cfg, Some(&password))?;
            print!("Verbindung wird getestet … ");
            match four04me_core::mail::test_smtp(&cfg, &password) {
                Ok(()) => println!("OK"),
                Err(err) => println!("fehlgeschlagen: {err}"),
            }
        }
        Cmd::Mail(MailCmd::Test) => {
            let e = engine()?;
            let cfg = e.mail_config()?.ok_or_else(|| anyhow!("Kein Konto eingerichtet"))?;
            let pw = secrets::get(&secrets::smtp_password_name(&cfg.username))?
                .ok_or_else(|| anyhow!("Kein Passwort gespeichert"))?;
            four04me_core::mail::test_smtp(&cfg, &pw)?;
            println!("SMTP-Verbindung OK");
        }
        Cmd::Request {
            profile,
            brokers,
            category,
            all,
            with_access,
            access_only,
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
            ids.dedup();
            if ids.is_empty() {
                bail!("Keine Broker gewählt – --broker, --category oder --all");
            }
            let (ok, skipped) = e.create_many(
                &p.id,
                &ids,
                &CreateOptions {
                    with_access,
                    access_only,
                },
            )?;
            for r in &ok {
                println!("Entwurf {}  {}  ({})", r.reference, r.broker_id, r.channel.as_str());
            }
            for (id, why) in &skipped {
                println!("übersprungen {id}: {why}");
            }
            println!(
                "{} Entwürfe. Prüfen mit `404me show <Ref>`, versenden mit `404me send --all-drafts`.",
                ok.len()
            );
        }
        Cmd::Show { reference } => {
            let e = engine()?;
            let r = e.store.request(&reference)?;
            println!(
                "{} · {} · {} · {}",
                r.reference,
                r.broker_id,
                r.kind.as_str(),
                r.status.label_de()
            );
            if let Some(d) = r.effective_deadline() {
                println!("Frist: {}", d.format("%d.%m.%Y"));
            }
            println!(
                "An: {}\nBetreff: {}\n\n{}",
                r.recipient.clone().unwrap_or_default(),
                r.subject,
                r.body
            );
            for c in e.store.children(&r.id)? {
                println!("→ {} {} ({})", c.reference, c.kind.as_str(), c.status.as_str());
            }
            println!("\nVerlauf:");
            for ev in e.store.events(&r.id)? {
                println!("  {}  {}  {}", ev.at.format("%Y-%m-%d %H:%M"), ev.kind, ev.payload);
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
                bail!("Nichts zu senden");
            }
            if !yes
                && !Confirm::new()
                    .with_prompt(format!("{} E-Mail(s) jetzt über dein Konto senden?", targets.len()))
                    .default(false)
                    .interact()?
            {
                return Ok(());
            }
            for t in targets {
                match e.send(&t) {
                    Ok(r) => {
                        e.after_child_sent(&r.id)?;
                        println!("gesendet {} → {}", r.reference, r.recipient.unwrap_or_default());
                    }
                    Err(err) => println!("nicht gesendet {t}: {err}"),
                }
            }
        }
        Cmd::Draft { reference } => {
            let e = engine()?;
            let path = e.export_eml(&reference)?;
            println!(
                "Entwurf gespeichert: {}\nNach dem Versand: `404me mark-sent {reference} --channel draft`",
                path.display()
            );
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
            let at = date.map(|d| Utc.from_utc_datetime(&d.and_hms_opt(12, 0, 0).unwrap()));
            let r = e.mark_sent_manually(&reference, ch, at, note.as_deref())?;
            e.after_child_sent(&r.id)?;
            println!(
                "{} als versendet markiert. Frist: {}",
                r.reference,
                r.effective_deadline()
                    .map(|d| d.format("%d.%m.%Y").to_string())
                    .unwrap_or("–".into())
            );
        }
        Cmd::Status { profile } => {
            let e = engine()?;
            let mut t = Table::new();
            t.set_content_arrangement(comfy_table::ContentArrangement::Dynamic)
                .set_header(["Ref", "Broker", "Status", "Nächster Schritt", "Fällig"]);
            let list = e.summaries(profile.as_deref())?;
            for s in &list {
                t.add_row([
                    s.case.reference.clone(),
                    s.broker_name.clone(),
                    s.case.status.label_de().into(),
                    s.next_step.clone(),
                    s.due.map(|d| d.format("%d.%m.%Y").to_string()).unwrap_or_default(),
                ]);
            }
            println!("{t}\n{} Vorgänge", list.len());
        }
        Cmd::SetStatus {
            reference,
            status,
            note,
        } => {
            let e = engine()?;
            let r = e.set_status(&reference, status, note.as_deref())?;
            println!("{} → {}", r.reference, r.status.label_de());
            if status == Status::Rejected {
                println!(
                    "Hinweis: 404ME bewertet Ablehnungen nicht rechtlich. Optionen: `404me complain {reference} --reason rejected` oder `404me escalate {reference} --to \"Verbraucherzentrale\"`."
                );
            }
        }
        Cmd::Extend { reference, until } => {
            let e = engine()?;
            let r = e.record_extension(
                &reference,
                Utc.from_utc_datetime(&until.and_hms_opt(23, 59, 0).unwrap()),
            )?;
            println!(
                "Frist verlängert bis {}",
                r.effective_deadline().unwrap().format("%d.%m.%Y")
            );
        }
        Cmd::Reply(ReplyCmd::Sync) => {
            let e = engine()?;
            let replies = e.sync_replies()?;
            for r in &replies {
                println!(
                    "{}  {}  {}  Vorschlag: {:?}",
                    r.reference, r.broker_id, r.subject, r.suggestion
                );
            }
            println!(
                "{} Antworten zugeordnet. Status setzen mit `404me set-status <Ref> <status>`.",
                replies.len()
            );
        }
        Cmd::Reply(ReplyCmd::Add { reference, file }) => {
            let e = engine()?;
            let raw = std::fs::read(&file)?;
            let r = e.store.request(&reference)?;
            let s = e.add_reply_manually(&r.id, &raw)?;
            println!("Antwort gespeichert. Vorschlag: {s:?}");
        }
        Cmd::Attach { reference, file } => {
            let e = engine()?;
            let r = e.store.request(&reference)?;
            let bytes = std::fs::read(&file)?;
            let name = file
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or("datei".into());
            let ev = e.attach_file(&r.id, "attachment", &name, &bytes)?;
            println!("Nachweis gespeichert (SHA-256 {})", &ev.sha256[..16]);
        }
        Cmd::Remind { reference } => {
            let e = engine()?;
            let r = e.store.request(&reference)?;
            let c = e.draft_reminder(&r.id)?;
            println!(
                "Erinnerung {} erstellt. Senden: `404me send {}`",
                c.reference, c.reference
            );
        }
        Cmd::IdentityReply { reference } => {
            let e = engine()?;
            let r = e.store.request(&reference)?;
            let c = e.draft_identity_reply(&r.id)?;
            println!("Antwort {} erstellt. Senden: `404me send {}`", c.reference, c.reference);
        }
        Cmd::Complain { reference, reason } => {
            let e = engine()?;
            let r = e.store.request(&reference)?;
            let reason = match reason {
                Reason::NoResponse => "no_response",
                Reason::Rejected => "rejected",
                Reason::Obstruction => "obstruction",
                Reason::Refound => "refound",
            };
            let c = e.draft_complaint(&r.id, reason)?;
            println!(
                "Beschwerde {} vorbereitet ({}).",
                c.reference,
                c.recipient.clone().unwrap_or_default()
            );
            println!(
                "Text ansehen: `404me show {}` · Anlagen: `404me dossier {reference}`",
                c.reference
            );
            println!("Nach dem Einreichen: `404me complaint-filed {}`", c.reference);
        }
        Cmd::ComplaintFiled { reference } => {
            let e = engine()?;
            let p = e.mark_complaint_filed(&reference, None)?;
            println!("{} → {}", p.reference, p.status.label_de());
        }
        Cmd::Escalate { reference, to } => {
            let e = engine()?;
            let r = e.escalate(&reference, &to)?;
            println!(
                "{} übergeben an {to}. Mappe: `404me dossier {}`",
                r.reference, r.reference
            );
        }
        Cmd::Found { broker, url, profile } => {
            let e = engine()?;
            let p = pick_profile(&e, profile)?;
            e.record_finding(&p.id, &broker, &url, "manual")?;
            println!("Wiederfund gespeichert. Ein neuer Antrag ist jetzt möglich: `404me request --broker {broker}`");
        }
        Cmd::Search { profile, brokers } => {
            let e = engine()?;
            let p = pick_profile(&e, profile)?;
            let ids: Vec<String> = if brokers.is_empty() {
                e.catalog
                    .brokers
                    .iter()
                    .filter(|b| b.search.is_some())
                    .map(|b| b.id.clone())
                    .collect()
            } else {
                brokers
            };
            for id in ids {
                match e.run_search(&p.id, &id) {
                    Ok(o) => println!("{id}: {o:?}"),
                    Err(err) => println!("{id}: {err}"),
                }
            }
        }
        Cmd::Tick => {
            let e = engine()?;
            let r = e.tick(Utc::now())?;
            println!(
                "Überfällig: {:?}\nErinnerungen vorbereitet: {:?}\nBeschwerden vorbereitet: {:?}\nBehörde schweigt > 3 Monate (Art. 78 Abs. 2): {:?}",
                r.overdue, r.reminders_drafted, r.complaints_drafted, r.authority_silent
            );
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
            let l = e.mandate_text(&p.id, &broker, with_access, &valid_until.format("%d.%m.%Y").to_string())?;
            println!("{}", l.body);
        }
        Cmd::Catalog(CatalogCmd::Validate { dir }) => {
            let c = Catalog::load_dir(&dir)?;
            let issues = c.validate();
            let today = Utc::now().date_naive();
            for b in c.brokers.iter().filter(|b| b.is_stale(today)) {
                println!("Warnung: {} seit über 12 Monaten nicht geprüft", b.id);
            }
            if issues.is_empty() {
                println!(
                    "Katalog gültig: {} Broker, {} Behörden",
                    c.brokers.len(),
                    c.authorities.len()
                );
            } else {
                for i in &issues {
                    println!("✗ {i}");
                }
                bail!("{} Probleme", issues.len());
            }
        }
        Cmd::Catalog(CatalogCmd::Build { dir, out }) => {
            let c = Catalog::load_dir(&dir)?;
            let issues = c.validate();
            if !issues.is_empty() {
                bail!("Katalog ungültig:\n{}", issues.join("\n"));
            }
            if let Some(p) = out.parent() {
                std::fs::create_dir_all(p)?;
            }
            std::fs::write(&out, c.to_json()?)?;
            println!("{} geschrieben (Version {})", out.display(), c.version);
        }
        Cmd::Catalog(CatalogCmd::Update) => {
            let mut e = engine()?;
            match e.update_catalog()? {
                Some(v) => println!("Katalog aktualisiert auf {v}"),
                None => println!("Katalog ist aktuell ({})", e.catalog.version),
            }
        }
    }
    Ok(())
}
