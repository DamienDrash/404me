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

pub fn send_smtp(cfg: &MailConfig, password: &str, msg: &Message) -> Result<()> {
    let creds = Credentials::new(cfg.username.clone(), password.to_string());
    let builder = match cfg.smtp_security {
        Security::Tls => SmtpTransport::relay(&cfg.smtp_host),
        Security::Starttls => SmtpTransport::starttls_relay(&cfg.smtp_host),
    }
    .map_err(|e| Error::Mail(e.to_string().into()))?;
    let transport = builder.port(cfg.smtp_port).credentials(creds).build();
    transport.send(msg).map_err(|e| Error::Mail(e.to_string().into()))?;
    Ok(())
}

pub fn test_smtp(cfg: &MailConfig, password: &str) -> Result<()> {
    let creds = Credentials::new(cfg.username.clone(), password.to_string());
    let builder = match cfg.smtp_security {
        Security::Tls => SmtpTransport::relay(&cfg.smtp_host),
        Security::Starttls => SmtpTransport::starttls_relay(&cfg.smtp_host),
    }
    .map_err(|e| Error::Mail(e.to_string().into()))?;
    let ok = builder
        .port(cfg.smtp_port)
        .credentials(creds)
        .build()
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
}

/// Fetch messages received since `since` from INBOX (read-only, nothing is changed).
pub fn fetch_imap(
    cfg: &MailConfig,
    password: &str,
    since: DateTime<Utc>,
    skip_uids: &HashSet<u32>,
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
    let query = format!("SINCE {}", since.format("%d-%b-%Y"));
    let uids = session
        .uid_search(query)
        .map_err(|e| Error::Mail(e.to_string().into()))?;
    let mut wanted: Vec<u32> = uids.into_iter().filter(|u| !skip_uids.contains(u)).collect();
    wanted.sort_unstable();
    let mut out = Vec::new();
    for chunk in wanted.chunks(50) {
        let set = chunk.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
        let fetches = session
            .uid_fetch(set, "(UID BODY.PEEK[])")
            .map_err(|e| Error::Mail(e.to_string().into()))?;
        for f in fetches.iter() {
            if let (Some(uid), Some(body)) = (f.uid, f.body())
                && let Ok(m) = parse_incoming(uid, body)
            {
                out.push(m);
            }
        }
    }
    let _ = session.logout();
    Ok(out)
}

/// Implicit-TLS connection (IMAPS) with rustls, certificates checked against the
/// operating system's trust store (same trust as the system mail client).
fn tls_stream(host: &str, port: u16) -> Result<rustls::StreamOwned<rustls::ClientConnection, std::net::TcpStream>> {
    use rustls_platform_verifier::BuilderVerifierExt;
    let mail_err = |e: &dyn std::fmt::Display| Error::Mail(format!("IMAP TLS: {e}").into());
    let provider = std::sync::Arc::new(rustls::crypto::ring::default_provider());
    let config = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| mail_err(&e))?
        .with_platform_verifier()
        .map_err(|e| mail_err(&e))?
        .with_no_client_auth();
    let name = rustls::pki_types::ServerName::try_from(host.to_string()).map_err(|e| mail_err(&e))?;
    let conn = rustls::ClientConnection::new(std::sync::Arc::new(config), name).map_err(|e| mail_err(&e))?;
    let tcp = std::net::TcpStream::connect((host, port)).map_err(|e| mail_err(&e))?;
    Ok(rustls::StreamOwned::new(conn, tcp))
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
        from: h.get_first_value("From").unwrap_or_default(),
        subject: h.get_first_value("Subject").unwrap_or_default(),
        date,
        text: text_of(&parsed),
        raw: raw.to_vec(),
    })
}

fn text_of(m: &mailparse::ParsedMail<'_>) -> String {
    if m.subparts.is_empty() {
        let body = m.get_body().unwrap_or_default();
        return if m.ctype.mimetype == "text/html" {
            strip_html(&body)
        } else {
            body
        };
    }
    if let Some(p) = m.subparts.iter().find(|p| p.ctype.mimetype == "text/plain") {
        return p.get_body().unwrap_or_default();
    }
    m.subparts.iter().map(text_of).collect::<Vec<_>>().join("\n")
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
}
