//! Sending through the user's own mailbox (SMTP), .eml drafts, and reading
//! replies via IMAP. Nothing passes through a 404ME server.

use std::collections::HashSet;

use chrono::{DateTime, Utc};
use lettre::message::{Mailbox, header::ContentType};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{Message, SmtpTransport, Transport};
use serde::{Deserialize, Serialize};

use crate::error::{Error, Msg, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Security {
    /// Implicit TLS (usually port 465).
    Tls,
    /// STARTTLS (usually port 587).
    Starttls,
}

/// Mail account settings (password is stored in the OS keychain, not here).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MailConfig {
    pub from_name: String,
    pub from_email: String,
    pub smtp_host: String,
    pub smtp_port: u16,
    pub smtp_security: Security,
    pub username: String,
    #[serde(default)]
    pub imap_host: Option<String>,
    #[serde(default = "default_imap_port")]
    pub imap_port: u16,
    /// Max messages per hour, to avoid provider rate limits.
    #[serde(default = "default_rate")]
    pub max_per_hour: u32,
}

fn default_imap_port() -> u16 {
    993
}
fn default_rate() -> u32 {
    20
}

pub struct OutgoingMail<'a> {
    pub to: &'a str,
    pub subject: &'a str,
    pub body: &'a str,
    pub message_id: &'a str,
    pub in_reply_to: Option<&'a str>,
}

fn mailbox(name: &str, email: &str) -> Result<Mailbox> {
    format!("{name} <{email}>")
        .parse()
        .or_else(|_| email.parse())
        .map_err(|e: lettre::address::AddressError| Error::Mail(format!("invalid address {email}: {e}").into()))
}

/// Build an RFC 5322 message.
pub fn build(cfg: &MailConfig, m: &OutgoingMail<'_>) -> Result<Message> {
    let mut b = Message::builder()
        .from(mailbox(&cfg.from_name, &cfg.from_email)?)
        .to(m
            .to
            .parse()
            .map_err(|e| Error::Mail(format!("invalid recipient {}: {e}", m.to).into()))?)
        .subject(m.subject)
        .message_id(Some(m.message_id.to_string()))
        .header(ContentType::TEXT_PLAIN);
    if let Some(r) = m.in_reply_to {
        b = b.in_reply_to(r.to_string()).references(r.to_string());
    }
    b.body(m.body.to_string())
        .map_err(|e| Error::Mail(e.to_string().into()))
}

/// Generate a Message-ID in the sender's domain.
pub fn message_id(from_email: &str, reference: &str) -> String {
    let domain = from_email.rsplit_once('@').map(|(_, d)| d).unwrap_or("localhost");
    format!(
        "<{}.{}@{}>",
        reference.to_lowercase(),
        uuid::Uuid::new_v4().simple(),
        domain
    )
}

/// Certificate (DER) the end-to-end tests trust in addition to nothing else;
/// only compiled into test builds (see `e2e_tests.rs`).
#[cfg(test)]
pub(crate) static TEST_ROOT: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();

fn smtp_transport(cfg: &MailConfig, password: &str) -> Result<SmtpTransport> {
    let creds = Credentials::new(cfg.username.clone(), password.to_string());
    #[cfg(test)]
    if let Some(der) = TEST_ROOT.get() {
        use lettre::transport::smtp::client::{Certificate, Tls, TlsParameters};
        let mail_err = |e: lettre::transport::smtp::Error| Error::Mail(e.to_string().into());
        let params = TlsParameters::builder(cfg.smtp_host.clone())
            .add_root_certificate(Certificate::from_der(der.clone()).map_err(mail_err)?)
            .build_rustls()
            .map_err(mail_err)?;
        let tls = match cfg.smtp_security {
            Security::Tls => Tls::Wrapper(params),
            Security::Starttls => Tls::Required(params),
        };
        return Ok(SmtpTransport::builder_dangerous(&cfg.smtp_host)
            .port(cfg.smtp_port)
            .tls(tls)
            .hello_name(ehlo_name())
            .credentials(creds)
            .build());
    }
    let builder = match cfg.smtp_security {
        Security::Tls => SmtpTransport::relay(&cfg.smtp_host),
        Security::Starttls => SmtpTransport::starttls_relay(&cfg.smtp_host),
    }
    .map_err(|e| Error::Mail(e.to_string().into()))?;
    Ok(builder
        .port(cfg.smtp_port)
        .hello_name(ehlo_name())
        .credentials(creds)
        .build())
}

/// The name sent in EHLO. Not the device's hostname: providers copy it into the
/// `Received:` header, which would tell every broker the user's device name.
fn ehlo_name() -> lettre::transport::smtp::extension::ClientId {
    lettre::transport::smtp::extension::ClientId::Domain("localhost".to_string())
}

pub fn send_smtp(cfg: &MailConfig, password: &str, msg: &Message) -> Result<()> {
    smtp_transport(cfg, password)?
        .send(msg)
        .map_err(|e| Error::Mail(e.to_string().into()))?;
    Ok(())
}

pub fn test_smtp(cfg: &MailConfig, password: &str) -> Result<()> {
    let ok = smtp_transport(cfg, password)?
        .test_connection()
        .map_err(|e| Error::Mail(e.to_string().into()))?;
    if ok {
        Ok(())
    } else {
        Err(Error::Mail("SMTP server rejected the connection".into()))
    }
}

/// A reply fetched from the mailbox.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncomingMail {
    pub uid: u32,
    pub message_id: Option<String>,
    pub in_reply_to: Vec<String>,
    pub from: String,
    pub subject: String,
    pub date: Option<DateTime<Utc>>,
    pub text: String,
    pub raw: Vec<u8>,
    /// What the receiving mail provider found when it checked the sender (security review R19).
    #[serde(default)]
    pub auth: SenderAuth,
}

/// Sender checks from the receiving provider's `Authentication-Results` header (RFC 8601).
/// `None`: the provider did not report that check. Only the topmost header counts: it is the
/// one the user's own provider added on receipt; lower ones could come from the sender.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SenderAuth {
    pub dkim: Option<bool>,
    pub spf: Option<bool>,
    pub dmarc: Option<bool>,
    /// Domains with a passing DKIM signature (`header.d` / `header.i`) or SPF check
    /// (`smtp.mailfrom`): a pass only verifies the sender if it is for the From domain
    /// (security arena A9).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub passed: Vec<String>,
}

impl SenderAuth {
    pub fn parse(header: &str) -> Self {
        // Compiled once: replies are checked one after another during every mail fetch.
        static METHODS: once_cell::sync::Lazy<[regex::Regex; 3]> = once_cell::sync::Lazy::new(|| {
            ["dkim", "spf", "dmarc"]
                .map(|m| regex::Regex::new(&format!(r"(?i)(?:^|[;\s]){m}\s*=\s*([a-z]+)")).expect("valid regex"))
        });
        static PROP: once_cell::sync::Lazy<regex::Regex> = once_cell::sync::Lazy::new(|| {
            regex::Regex::new(
                r"(?i)^\s*(dkim|spf)\s*=\s*pass\b.*?\b(?:header\.d|header\.i|smtp\.mailfrom)\s*=\s*([^\s;]+)",
            )
            .expect("valid regex")
        });
        let result = |i: usize| -> Option<bool> {
            let re = &METHODS[i];
            // A message can carry several signatures: one pass is enough for DKIM.
            let verdicts: Vec<String> = re.captures_iter(header).map(|c| c[1].to_ascii_lowercase()).collect();
            if verdicts.is_empty() {
                None
            } else if verdicts.iter().any(|v| v == "pass") {
                Some(true)
            } else if verdicts
                .iter()
                .any(|v| matches!(v.as_str(), "fail" | "softfail" | "permerror"))
            {
                Some(false)
            } else {
                None
            }
        };
        let mut passed: Vec<String> = header
            .split(';')
            .filter_map(|seg| PROP.captures(seg))
            .filter_map(|c| {
                let v = c[2].trim_matches('"').to_ascii_lowercase();
                let d = v.rsplit_once('@').map_or(v.as_str(), |(_, d)| d).to_string();
                (!d.is_empty()).then_some(d)
            })
            .collect();
        passed.sort();
        passed.dedup();
        Self {
            dkim: result(0),
            spf: result(1),
            dmarc: result(2),
            passed,
        }
    }

    /// The provider reported no check at all.
    pub fn is_empty(&self) -> bool {
        self.dkim.is_none() && self.spf.is_none() && self.dmarc.is_none()
    }
}

/// The address of a `From` value with exactly one mailbox: `Name <a@b.c>` → `a@b.c`.
/// Parsed per RFC 5322, so an address inside a comment or a second mailbox cannot stand
/// in for the real sender (security arena A8). Groups and several mailboxes → `None`.
pub fn address_of(from: &str) -> Option<String> {
    let list = mailparse::addrparse(from).ok()?;
    let [mailparse::MailAddr::Single(one)] = &list[..] else {
        return None;
    };
    let addr = one.addr.trim().to_ascii_lowercase();
    (addr.contains('@') && !addr.contains(char::is_whitespace)).then_some(addr)
}

/// Largest message downloaded in full; bigger ones are read as headers only
/// (security review M2). Replies from brokers are rarely larger.
pub const MAX_MAIL_BYTES: u32 = 25 * 1024 * 1024;
/// At most this many replies, and this many bytes of them, are kept per sync;
/// the rest is fetched by the next sync.
pub const MAX_KEPT_MAILS: usize = 100;
pub const MAX_KEPT_BYTES: usize = 100 * 1024 * 1024;

/// What the sync looks for: Message-IDs and references of our own requests.
#[derive(Debug, Clone, Default)]
pub struct ReplyFilter {
    pub message_ids: HashSet<String>,
    pub references: HashSet<String>,
}

impl ReplyFilter {
    /// Does this mail answer one of our requests? Same rules as the matching
    /// after the download: a known Message-ID in In-Reply-To/References, or a
    /// known `404ME-XXXXXX` reference in subject or text.
    pub fn matches(&self, m: &IncomingMail) -> bool {
        if m.in_reply_to.iter().any(|id| self.message_ids.contains(id)) {
            return true;
        }
        static REF: once_cell::sync::Lazy<regex::Regex> =
            once_cell::sync::Lazy::new(|| regex::Regex::new(r"404ME-[2-9A-HJ-NP-Z]{6}").expect("valid regex"));
        REF.find_iter(&m.subject)
            .chain(REF.find_iter(&m.text))
            .any(|r| self.references.contains(r.as_str()))
    }
}

/// Result of one IMAP pass.
#[derive(Debug, Default)]
pub struct ImapFetch {
    /// UIDVALIDITY of INBOX; when it changes, earlier UIDs mean nothing.
    pub uid_validity: Option<u32>,
    /// Every UID looked at (kept or not), so the next sync skips them.
    pub scanned: Vec<u32>,
    /// Only the mails that answer one of our requests.
    pub mails: Vec<IncomingMail>,
}

/// Fetch replies received since `since` from INBOX (read-only, nothing is changed).
///
/// Memory stays bounded (security review M2): first only the sizes are fetched;
/// messages above [`MAX_MAIL_BYTES`] are read as headers only; every message
/// is checked against `filter` right away and dropped unless it is a reply.
/// `skip_uids` are ignored when the mailbox's UIDVALIDITY differs from
/// `known_validity`.
pub fn fetch_imap(
    cfg: &MailConfig,
    password: &str,
    since: DateTime<Utc>,
    skip_uids: &HashSet<u32>,
    known_validity: Option<u32>,
    filter: &ReplyFilter,
) -> Result<ImapFetch> {
    let host = cfg
        .imap_host
        .as_deref()
        .ok_or_else(|| Error::Invalid(Msg::code("noImap", "no IMAP host configured")))?;
    let mut client = imap::Client::new(tls_stream(host, cfg.imap_port)?);
    client.read_greeting().map_err(|e| Error::Mail(e.to_string().into()))?;
    let mut session = client.login(&cfg.username, password).map_err(|(e, _)| {
        Error::Mail(Msg::new(
            "imapLogin",
            [e.to_string()],
            format!("IMAP login failed: {e}"),
        ))
    })?;
    let mailbox = session
        .examine("INBOX")
        .map_err(|e| Error::Mail(e.to_string().into()))?;
    let reset = known_validity.is_some() && mailbox.uid_validity != known_validity;
    let query = format!("SINCE {}", since.format("%d-%b-%Y"));
    let uids = session
        .uid_search(query)
        .map_err(|e| Error::Mail(e.to_string().into()))?;
    let mut wanted: Vec<u32> = uids.into_iter().filter(|u| reset || !skip_uids.contains(u)).collect();
    wanted.sort_unstable();
    let mut out = ImapFetch {
        uid_validity: mailbox.uid_validity,
        ..ImapFetch::default()
    };
    let uid_set = |uids: &[u32]| uids.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
    // Kept replies are bounded per sync (internal review): what does not fit stays
    // unscanned and is fetched by the next sync, so a flood of large mails that carry
    // a known reference cannot exhaust memory, and progress is never lost.
    let mut kept_bytes = 0usize;
    let mut full = false;
    let mut keep = |m: IncomingMail, out: &mut ImapFetch, uid: u32| -> bool {
        let size = m.raw.len() + m.text.len();
        if !out.mails.is_empty() && (out.mails.len() >= MAX_KEPT_MAILS || kept_bytes + size > MAX_KEPT_BYTES) {
            return false;
        }
        kept_bytes += size;
        out.mails.push(m);
        out.scanned.push(uid);
        true
    };
    'chunks: for chunk in wanted.chunks(200) {
        let sizes = session
            .uid_fetch(uid_set(chunk), "(UID RFC822.SIZE)")
            .map_err(|e| Error::Mail(e.to_string().into()))?;
        let (mut small, mut large) = (Vec::new(), Vec::new());
        for f in sizes.iter() {
            if let Some(uid) = f.uid {
                if f.size.is_some_and(|n| n > MAX_MAIL_BYTES) {
                    large.push(uid);
                } else {
                    small.push(uid);
                }
            }
        }
        drop(sizes);
        // UIDs the server did not report are done (deleted in between).
        for uid in chunk {
            if !small.contains(uid) && !large.contains(uid) {
                out.scanned.push(*uid);
            }
        }
        // Full messages in small batches, so at most a few are in memory at once.
        for part in small.chunks(10) {
            let fetches = session
                .uid_fetch(uid_set(part), "(UID BODY.PEEK[])")
                .map_err(|e| Error::Mail(e.to_string().into()))?;
            let mut done: Vec<u32> = Vec::new();
            for f in fetches.iter() {
                let Some(uid) = f.uid else { continue };
                match f.body().map(|b| parse_incoming(uid, b)) {
                    Some(Ok(m)) if filter.matches(&m) => {
                        if !keep(m, &mut out, uid) {
                            full = true;
                            break;
                        }
                    }
                    _ => out.scanned.push(uid),
                }
                done.push(uid);
            }
            if full {
                break 'chunks;
            }
            // A UID missing from the answer counts as scanned, as before.
            for uid in part {
                if !done.contains(uid) && !out.scanned.contains(uid) {
                    out.scanned.push(*uid);
                }
            }
        }
        if !large.is_empty() {
            let fetches = session
                .uid_fetch(uid_set(&large), "(UID BODY.PEEK[HEADER])")
                .map_err(|e| Error::Mail(e.to_string().into()))?;
            for f in fetches.iter() {
                let Some(uid) = f.uid else { continue };
                match f.header().map(|h| parse_incoming(uid, h)) {
                    Some(Ok(m)) if filter.matches(&m) => {
                        if !keep(m, &mut out, uid) {
                            full = true;
                            break;
                        }
                    }
                    _ => out.scanned.push(uid),
                }
            }
            if full {
                break 'chunks;
            }
            for uid in &large {
                if !out.scanned.contains(uid) {
                    out.scanned.push(*uid);
                }
            }
        }
    }
    let _ = session.logout();
    Ok(out)
}

/// At most this many result mails of leak search services are read per pickup.
pub const MAX_SERVICE_MAILS: usize = 50;
/// Result mails larger than this are skipped (real ones are a few dozen KB).
const MAX_SERVICE_MAIL_BYTES: u32 = 2 * 1024 * 1024;

/// Mails received since `since` whose sender is in one of `domains` (subdomains
/// included), from INBOX, read-only. The server does the selection (`SEARCH FROM`),
/// so no other mail is ever downloaded; the sender is checked again here, because
/// `FROM` is a substring match. Newest first, at most [`MAX_SERVICE_MAILS`].
pub fn fetch_from_domains(
    cfg: &MailConfig,
    password: &str,
    since: DateTime<Utc>,
    domains: &[&str],
) -> Result<Vec<IncomingMail>> {
    let host = cfg
        .imap_host
        .as_deref()
        .ok_or_else(|| Error::Invalid(Msg::code("noImap", "no IMAP host configured")))?;
    let mut client = imap::Client::new(tls_stream(host, cfg.imap_port)?);
    client.read_greeting().map_err(|e| Error::Mail(e.to_string().into()))?;
    let mut session = client.login(&cfg.username, password).map_err(|(e, _)| {
        Error::Mail(Msg::new(
            "imapLogin",
            [e.to_string()],
            format!("IMAP login failed: {e}"),
        ))
    })?;
    session
        .examine("INBOX")
        .map_err(|e| Error::Mail(e.to_string().into()))?;
    let mut uids = std::collections::BTreeSet::new();
    for d in domains {
        // Domains are constants of 404ME, never user input; quoted for IMAP anyway.
        if !d.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-') {
            continue;
        }
        let q = format!("SINCE {} FROM \"{d}\"", since.format("%d-%b-%Y"));
        uids.extend(session.uid_search(q).map_err(|e| Error::Mail(e.to_string().into()))?);
    }
    let newest: Vec<u32> = uids.into_iter().rev().take(MAX_SERVICE_MAILS).collect();
    let mut out = Vec::new();
    if newest.is_empty() {
        let _ = session.logout();
        return Ok(out);
    }
    let set = newest.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
    let sizes = session
        .uid_fetch(&set, "(UID RFC822.SIZE)")
        .map_err(|e| Error::Mail(e.to_string().into()))?;
    let small: Vec<u32> = sizes
        .iter()
        .filter(|f| f.size.is_some_and(|n| n <= MAX_SERVICE_MAIL_BYTES))
        .filter_map(|f| f.uid)
        .collect();
    drop(sizes);
    for part in small.chunks(10) {
        let set = part.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
        let fetches = session
            .uid_fetch(set, "(UID BODY.PEEK[])")
            .map_err(|e| Error::Mail(e.to_string().into()))?;
        for f in fetches.iter() {
            let (Some(uid), Some(body)) = (f.uid, f.body()) else {
                continue;
            };
            if let Ok(m) = parse_incoming(uid, body) {
                let ok = address_of(&m.from).is_some_and(|a| {
                    let host = a.rsplit('@').next().unwrap_or("").to_string();
                    domains.iter().any(|d| host == *d || host.ends_with(&format!(".{d}")))
                });
                if ok {
                    out.push(m);
                }
            }
        }
    }
    let _ = session.logout();
    out.sort_by_key(|m| std::cmp::Reverse(m.uid));
    Ok(out)
}

/// Most recent messages looked at by a mailbox scan for leaks.
pub const MAX_SCANNED_SENDERS: usize = 20_000;

/// Sender domains in INBOX, for matching against the leak list (read-only; only the
/// envelope's From is read, never a body). At most the newest
/// [`MAX_SCANNED_SENDERS`] messages.
pub fn fetch_sender_domains(cfg: &MailConfig, password: &str) -> Result<std::collections::BTreeSet<String>> {
    let host = cfg
        .imap_host
        .as_deref()
        .ok_or_else(|| Error::Invalid(Msg::code("noImap", "no IMAP host configured")))?;
    let mut client = imap::Client::new(tls_stream(host, cfg.imap_port)?);
    client.read_greeting().map_err(|e| Error::Mail(e.to_string().into()))?;
    let mut session = client.login(&cfg.username, password).map_err(|(e, _)| {
        Error::Mail(Msg::new(
            "imapLogin",
            [e.to_string()],
            format!("IMAP login failed: {e}"),
        ))
    })?;
    session
        .examine("INBOX")
        .map_err(|e| Error::Mail(e.to_string().into()))?;
    let mut uids: Vec<u32> = session
        .uid_search("ALL")
        .map_err(|e| Error::Mail(e.to_string().into()))?
        .into_iter()
        .collect();
    uids.sort_unstable();
    let newest = &uids[uids.len().saturating_sub(MAX_SCANNED_SENDERS)..];
    let mut domains = std::collections::BTreeSet::new();
    for chunk in newest.chunks(500) {
        let set = chunk.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
        let fetches = session
            .uid_fetch(set, "(UID ENVELOPE)")
            .map_err(|e| Error::Mail(e.to_string().into()))?;
        for f in fetches.iter() {
            let Some(env) = f.envelope() else { continue };
            for a in env.from.iter().flatten() {
                if let Some(h) = a.host.as_deref().and_then(|h| std::str::from_utf8(h).ok())
                    && let Some(d) = crate::leaks::normalize_domain(h)
                {
                    domains.insert(d);
                }
            }
        }
    }
    let _ = session.logout();
    Ok(domains)
}

/// Implicit-TLS connection (IMAPS) with rustls, certificates checked against the
/// operating system's trust store (same trust as the system mail client).
fn tls_stream(host: &str, port: u16) -> Result<rustls::StreamOwned<rustls::ClientConnection, std::net::TcpStream>> {
    use rustls_platform_verifier::BuilderVerifierExt;
    let mail_err = |e: &dyn std::fmt::Display| Error::Mail(format!("IMAP TLS: {e}").into());
    let provider = std::sync::Arc::new(rustls::crypto::ring::default_provider());
    let builder = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| mail_err(&e))?;
    #[cfg(test)]
    let config = match TEST_ROOT.get() {
        Some(der) => {
            let mut roots = rustls::RootCertStore::empty();
            roots
                .add(rustls::pki_types::CertificateDer::from(der.clone()))
                .map_err(|e| mail_err(&e))?;
            builder.with_root_certificates(roots).with_no_client_auth()
        }
        None => builder
            .with_platform_verifier()
            .map_err(|e| mail_err(&e))?
            .with_no_client_auth(),
    };
    #[cfg(not(test))]
    let config = builder
        .with_platform_verifier()
        .map_err(|e| mail_err(&e))?
        .with_no_client_auth();
    let name = rustls::pki_types::ServerName::try_from(host.to_string()).map_err(|e| mail_err(&e))?;
    let conn = rustls::ClientConnection::new(std::sync::Arc::new(config), name).map_err(|e| mail_err(&e))?;
    // Timeouts so a stalled server cannot block the sync forever (security review M2).
    let timeout = std::time::Duration::from_secs(60);
    // Try every address of the host (IPv6 and IPv4), like TcpStream::connect.
    let mut last = None;
    let mut tcp = None;
    for addr in std::net::ToSocketAddrs::to_socket_addrs(&(host, port)).map_err(|e| mail_err(&e))? {
        match std::net::TcpStream::connect_timeout(&addr, std::time::Duration::from_secs(20)) {
            Ok(s) => {
                tcp = Some(s);
                break;
            }
            Err(e) => last = Some(e),
        }
    }
    let tcp = match (tcp, last) {
        (Some(s), _) => s,
        (None, Some(e)) => return Err(mail_err(&e)),
        (None, None) => return Err(mail_err(&"host not found")),
    };
    tcp.set_read_timeout(Some(timeout)).map_err(|e| mail_err(&e))?;
    tcp.set_write_timeout(Some(timeout)).map_err(|e| mail_err(&e))?;
    Ok(rustls::StreamOwned::new(conn, tcp))
}

/// Longest header text kept from incoming mail (From, Subject).
const MAX_HEADER_CHARS: usize = 200;

/// Untrusted header text as a single short line: control characters (also
/// decoded line breaks from encoded words) become spaces and the text is cut
/// to [`MAX_HEADER_CHARS`]. It ends up in the complaint timeline, the dossier
/// and the MCP, where line breaks could inject content (security review L3).
pub fn one_line(v: &str) -> String {
    let mut s = one_line_unbounded(v);
    if s.chars().count() > MAX_HEADER_CHARS {
        s = s.chars().take(MAX_HEADER_CHARS - 1).collect::<String>() + "…";
    }
    s
}

/// Like [`one_line`], without the length limit.
pub fn one_line_unbounded(v: &str) -> String {
    v.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn split_ids(v: &str) -> Vec<String> {
    v.split_whitespace()
        .filter(|s| s.starts_with('<'))
        .map(str::to_string)
        .collect()
}

pub fn parse_incoming(uid: u32, raw: &[u8]) -> Result<IncomingMail> {
    use mailparse::MailHeaderMap;
    let parsed = mailparse::parse_mail(raw).map_err(|e| Error::Mail(e.to_string().into()))?;
    let h = &parsed.headers;
    let mut refs = Vec::new();
    for name in ["In-Reply-To", "References"] {
        for v in h.get_all_values(name) {
            refs.extend(split_ids(&v));
        }
    }
    let date = h
        .get_first_value("Date")
        .and_then(|d| mailparse::dateparse(&d).ok())
        .and_then(|t| DateTime::from_timestamp(t, 0));
    Ok(IncomingMail {
        uid,
        message_id: h.get_first_value("Message-ID").map(|s| s.trim().to_string()),
        in_reply_to: refs,
        from: one_line(&h.get_first_value("From").unwrap_or_default()),
        subject: one_line(&h.get_first_value("Subject").unwrap_or_default()),
        date,
        text: text_of(&parsed),
        raw: raw.to_vec(),
        auth: h
            .get_first_value("Authentication-Results")
            .map(|v| SenderAuth::parse(&v))
            .unwrap_or_default(),
    })
}

fn text_of(m: &mailparse::ParsedMail<'_>) -> String {
    if m.subparts.is_empty() {
        return match m.ctype.mimetype.as_str() {
            "text/html" => strip_html(&body_text(m)),
            t if t.starts_with("text/") => body_text(m),
            // Attachments (PDF, images, …) are not text; decoding them would only cost memory.
            _ => String::new(),
        };
    }
    if let Some(p) = m.subparts.iter().find(|p| p.ctype.mimetype == "text/plain") {
        return body_text(p);
    }
    m.subparts.iter().map(text_of).collect::<Vec<_>>().join("\n")
}

/// The decoded text of one part. With a declared charset, that charset. Without one
/// (a pasted reply, a sloppy mailer), mailparse would assume US-ASCII and drop every
/// umlaut ("gelöscht" no longer matches): UTF-8 when the bytes are valid UTF-8,
/// else Windows-1252 (the superset of Latin-1 that mailers mean by it).
fn body_text(m: &mailparse::ParsedMail<'_>) -> String {
    if m.ctype.params.contains_key("charset") {
        return m.get_body().unwrap_or_default();
    }
    let raw = m.get_body_raw().unwrap_or_default();
    match String::from_utf8(raw) {
        Ok(s) => s,
        Err(e) => encoding_rs::WINDOWS_1252.decode(e.as_bytes()).0.into_owned(),
    }
}

pub fn strip_html(s: &str) -> String {
    static TAG: once_cell::sync::Lazy<regex::Regex> = once_cell::sync::Lazy::new(|| {
        regex::Regex::new(r"(?is)<(script|style)[^>]*>.*?</(script|style)>|<[^>]+>").unwrap()
    });
    TAG.replace_all(s, " ")
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reply_filter_keeps_only_answers_to_our_requests() {
        let f = ReplyFilter {
            message_ids: ["<abc@404me>".to_string()].into(),
            references: ["404ME-AB2CDE".to_string()].into(),
        };
        let mail = |irt: &[&str], subject: &str, text: &str| IncomingMail {
            uid: 1,
            message_id: None,
            in_reply_to: irt.iter().map(|s| s.to_string()).collect(),
            from: String::new(),
            subject: subject.into(),
            date: None,
            text: text.into(),
            auth: SenderAuth::default(),
            raw: Vec::new(),
        };
        assert!(f.matches(&mail(&["<abc@404me>"], "Re: hello", "")));
        assert!(f.matches(&mail(&[], "Ihre Anfrage 404ME-AB2CDE", "")));
        assert!(f.matches(&mail(&[], "Antwort", "Bezug: 404ME-AB2CDE")));
        // Newsletters and private mail are dropped, also unknown references.
        assert!(!f.matches(&mail(&["<other@x>"], "Newsletter", "Angebot")));
        assert!(!f.matches(&mail(&[], "Re: 404ME-ZZZZZZ", "")));
    }

    #[test]
    fn header_text_becomes_one_short_line() {
        assert_eq!(
            one_line("Re: 404ME-AB12CD\r\n| injected | row |"),
            "Re: 404ME-AB12CD | injected | row |"
        );
        assert_eq!(one_line("a\tb\u{0}c"), "a b c");
        let long = "x".repeat(500);
        assert_eq!(one_line(&long).chars().count(), MAX_HEADER_CHARS);
    }

    #[test]
    fn encoded_word_line_breaks_are_removed() {
        // "Subject: =?utf-8?q?Hallo=0A## Injected?=" decodes to a line break.
        let raw = b"From: a@example.org\r\nSubject: =?utf-8?q?Hallo=0A##_Injected?=\r\n\r\nText";
        let m = parse_incoming(1, raw).unwrap();
        assert!(!m.subject.contains('\n'), "{:?}", m.subject);
        assert!(m.subject.starts_with("Hallo"));
    }

    fn cfg() -> MailConfig {
        MailConfig {
            from_name: "Erika Mustermann".into(),
            from_email: "erika@example.org".into(),
            smtp_host: "smtp.example.org".into(),
            smtp_port: 587,
            smtp_security: Security::Starttls,
            username: "erika".into(),
            imap_host: None,
            imap_port: 993,
            max_per_hour: 20,
        }
    }

    #[test]
    fn builds_message_with_umlauts() {
        let id = message_id("erika@example.org", "404ME-ABCDEF");
        let m = build(
            &cfg(),
            &OutgoingMail {
                to: "datenschutz@example.com",
                subject: "Widerspruch – Löschung",
                body: "Grüße",
                message_id: &id,
                in_reply_to: None,
            },
        )
        .unwrap();
        let raw = String::from_utf8(m.formatted()).unwrap();
        assert!(raw.contains("Message-ID: <404me-abcdef."));
        assert!(raw.contains("@example.org>"));
    }

    #[test]
    fn parses_reply_headers() {
        let raw = b"Message-ID: <r1@broker.example>\r\nIn-Reply-To: <404me-abc.1@example.org>\r\nFrom: DS <ds@broker.example>\r\nSubject: AW: Widerspruch\r\nDate: Mon, 30 Nov 2026 10:00:00 +0100\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nIhre Daten wurden gel\xc3\xb6scht.\r\n";
        let m = parse_incoming(7, raw).unwrap();
        assert_eq!(m.in_reply_to, vec!["<404me-abc.1@example.org>"]);
        assert!(m.text.contains("gelöscht"));
        assert!(m.date.is_some());
    }

    /// No charset declared (a pasted reply): UTF-8 first, Windows-1252 only for bytes
    /// that are not UTF-8; the classification must not depend on the header.
    #[test]
    fn replies_without_charset_keep_their_umlauts() {
        use crate::classify::{ReplyClass, classify};
        let head = "From: ds@broker.example\r\nSubject: AW: Widerspruch\r\n";
        let body_utf8 = "Ihre Daten wurden gel\u{f6}scht.\r\n".as_bytes();
        for raw in [
            [head.as_bytes(), b"\r\n", body_utf8].concat(),
            [head.as_bytes(), b"Content-Type: text/plain\r\n\r\n", body_utf8].concat(),
            [
                head.as_bytes(),
                b"Content-Type: text/plain; charset=utf-8\r\n\r\n",
                body_utf8,
            ]
            .concat(),
            // Latin-1 / Windows-1252 bytes without a charset.
            [head.as_bytes(), b"\r\nIhre Daten wurden gel\xf6scht.\r\n"].concat(),
            [
                head.as_bytes(),
                b"Content-Type: text/plain; charset=iso-8859-1\r\n\r\nIhre Daten wurden gel\xf6scht.\r\n",
            ]
            .concat(),
        ] {
            let m = parse_incoming(1, &raw).unwrap();
            assert!(m.text.contains("gelöscht"), "{:?}", m.text);
            assert_eq!(classify(&m.subject, &m.text), ReplyClass::Confirmed, "{:?}", m.text);
        }
        // Windows-1252 specials (here the euro sign 0x80) are decoded as such.
        let m = parse_incoming(1, b"From: a@b.example\r\n\r\nKosten: 5 \x80, gel\xf6scht\r\n").unwrap();
        assert!(m.text.contains("5 €, gelöscht"), "{:?}", m.text);
        // A multipart reply: the text part without a charset as well.
        let multi = [
            b"From: a@b.example\r\nContent-Type: multipart/alternative; boundary=XX\r\n\r\n--XX\r\nContent-Type: text/plain\r\n\r\n".as_slice(),
            body_utf8,
            b"--XX--\r\n",
        ]
        .concat();
        assert!(parse_incoming(1, &multi).unwrap().text.contains("gelöscht"));
    }

    #[test]
    fn stored_settings_get_defaults() {
        let c: MailConfig = serde_json::from_str(
            r#"{"from_name":"E","from_email":"e@example.org","smtp_host":"smtp.example.org",
                "smtp_port":465,"smtp_security":"tls","username":"e"}"#,
        )
        .unwrap();
        assert_eq!((c.imap_host, c.imap_port, c.max_per_hour), (None, 993, 20));
        assert_eq!(c.smtp_security, Security::Tls);
    }

    #[test]
    fn addresses_are_checked_when_building() {
        let out = |cfg: &MailConfig, to: &str, irt: Option<&str>| {
            build(
                cfg,
                &OutgoingMail {
                    to,
                    subject: "S",
                    body: "B",
                    message_id: "<m1@example.org>",
                    in_reply_to: irt,
                },
            )
        };
        // A display name that is not a valid phrase falls back to the bare address.
        let mut odd = cfg();
        odd.from_name = "Erika <\"Mustermann".into();
        let raw = String::from_utf8(out(&odd, "a@example.com", None).unwrap().formatted()).unwrap();
        assert!(raw.contains("From: erika@example.org"), "{raw}");
        // Invalid sender or recipient: a mail error naming the address.
        let mut bad = cfg();
        bad.from_email = "not an address".into();
        let err = out(&bad, "a@example.com", None).unwrap_err();
        assert!(err.to_string().contains("invalid address not an address"), "{err}");
        let err = out(&cfg(), "nobody", None).unwrap_err();
        assert_eq!(err.kind(), "mail");
        assert!(err.to_string().contains("invalid recipient nobody"), "{err}");
        // Replies point at the mail they answer.
        let raw = String::from_utf8(
            out(&cfg(), "a@example.com", Some("<parent@example.org>"))
                .unwrap()
                .formatted(),
        )
        .unwrap();
        assert!(raw.contains("In-Reply-To: <parent@example.org>"), "{raw}");
        assert!(raw.contains("References: <parent@example.org>"), "{raw}");
    }

    #[test]
    fn message_ids_live_in_the_sender_domain() {
        let a = message_id("erika@example.org", "404ME-ABCDEF");
        let b = message_id("erika@example.org", "404ME-ABCDEF");
        assert_ne!(a, b, "unique");
        assert!(a.starts_with("<404me-abcdef.") && a.ends_with("@example.org>"), "{a}");
        assert!(message_id("no-at-sign", "404ME-ABCDEF").ends_with("@localhost>"));
    }

    #[test]
    fn imap_needs_a_host() {
        let err = fetch_imap(&cfg(), "pw", Utc::now(), &HashSet::new(), None, &ReplyFilter::default()).unwrap_err();
        assert_eq!(err.code(), Some("noImap"));
    }

    #[test]
    fn unreachable_imap_server_is_an_error() {
        // Bound and released again: nothing listens there, nothing leaves the machine.
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let err = tls_stream("127.0.0.1", port).unwrap_err();
        assert_eq!(err.kind(), "mail");
        assert!(err.to_string().contains("IMAP TLS"), "{err}");
    }

    #[test]
    fn sender_checks_come_from_the_topmost_header() {
        let raw = b"From: a@broker.example\r\nAuthentication-Results: mx.mine.example; dmarc=pass header.from=broker.example\r\nAuthentication-Results: forged; dmarc=fail\r\nSubject: x\r\n\r\nText";
        let m = parse_incoming(1, raw).unwrap();
        assert_eq!(m.auth.dmarc, Some(true));
        assert!(!m.auth.is_empty());
        let m = parse_incoming(1, b"From: a@b.example\r\n\r\nx").unwrap();
        assert!(m.auth.is_empty());
        assert_eq!(m.date, None);
        assert_eq!(m.subject, "");
    }

    #[test]
    fn text_is_taken_from_plain_html_or_parts() {
        let html = b"From: a@b.example\r\nContent-Type: text/html; charset=utf-8\r\n\r\n<html><style>p{}</style><p>Daten&nbsp;gel&ouml;scht &amp; gesperrt</p><script>x()</script></html>";
        let t = parse_incoming(1, html).unwrap().text;
        assert!(t.contains("Daten gel&ouml;scht & gesperrt"), "{t:?}");
        assert!(!t.contains("x()") && !t.contains("p{}"), "{t:?}");

        let alt = b"From: a@b.example\r\nContent-Type: multipart/alternative; boundary=XX\r\n\r\n--XX\r\nContent-Type: text/html\r\n\r\n<b>html</b>\r\n--XX\r\nContent-Type: text/plain\r\n\r\nplain text\r\n--XX--\r\n";
        assert_eq!(parse_incoming(1, alt).unwrap().text.trim(), "plain text");

        let mixed = b"From: a@b.example\r\nContent-Type: multipart/mixed; boundary=YY\r\n\r\n--YY\r\nContent-Type: text/html\r\n\r\n<i>Antwort</i>\r\n--YY\r\nContent-Type: application/pdf\r\nContent-Transfer-Encoding: base64\r\n\r\nJVBERi0x\r\n--YY--\r\n";
        let t = parse_incoming(1, mixed).unwrap().text;
        assert!(t.contains("Antwort"), "{t:?}");
        assert!(
            !t.contains("JVBER") && !t.contains("%PDF"),
            "attachments are not text: {t:?}"
        );

        let pdf_only = b"From: a@b.example\r\nContent-Type: application/pdf\r\n\r\n%PDF-1.4";
        assert_eq!(parse_incoming(1, pdf_only).unwrap().text, "");
    }

    #[test]
    fn single_sender_address_only() {
        assert_eq!(
            address_of("DS <DS@Broker.Example>").as_deref(),
            Some("ds@broker.example")
        );
        assert_eq!(address_of("a@x.example, b@y.example"), None);
        assert_eq!(address_of("Team: a@x.example;"), None);
        assert_eq!(address_of("kein absender"), None);
    }
}
