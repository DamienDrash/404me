//! Optional search for the user's own entry on public people-search pages.
//!
//! Legal guard rails (docs/legal/LEGAL-FRAMEWORK.md): only the user's own name, robots.txt
//! respected, slow rate, no login/CAPTCHA/IP-block circumvention, and only URL,
//! time and a hash of the matching snippet are stored — never third-party data.

use std::time::Duration;

use sha2::{Digest, Sha256};

use crate::catalog::Broker;
use crate::error::{Error, Result};
use crate::model::Profile;

pub const USER_AGENT: &str = concat!(
    "404ME/",
    env!("CARGO_PKG_VERSION"),
    " (+https://github.com/DamienDrash/404me)"
);

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SearchOutcome {
    Found {
        url: String,
        snippet_hash: String,
    },
    NotFound {
        url: String,
    },
    /// robots.txt disallows the page, or maintainers have not cleared the broker.
    NotAllowed {
        reason: String,
    },
    /// The site answered with a challenge (CAPTCHA, login, block). The user can check manually.
    Blocked {
        url: String,
        status: u16,
    },
}

fn enc(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(*b as char),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Fill the URL template with the profile's name and city.
pub fn build_url(template: &str, p: &Profile) -> String {
    let mut parts = p.full_name.split_whitespace();
    let first = parts.next().unwrap_or_default().to_string();
    let last = parts.last().unwrap_or_default().to_string();
    let (zip, city) = zip_city(&p.address);
    template
        .replace("{first}", &enc(&first))
        .replace("{last}", &enc(&last))
        .replace("{name}", &enc(&p.full_name))
        .replace("{city}", &enc(&city))
        .replace("{zip}", &enc(&zip))
}

/// Extract "12345 Ort" from a one-line address.
pub fn zip_city(address: &str) -> (String, String) {
    static RE: once_cell::sync::Lazy<regex::Regex> =
        once_cell::sync::Lazy::new(|| regex::Regex::new(r"(\d{4,5})\s+([^,\d][^,]*)").unwrap());
    RE.captures(address)
        .map(|c| (c[1].to_string(), c[2].trim().to_string()))
        .unwrap_or_default()
}

/// Largest page or robots.txt a search reads (security review L2).
const MAX_PAGE_BYTES: u64 = 5 * 1024 * 1024;

/// Redirects stay on https and on the host the catalog named, at most three
/// (security review L2): a cleared site cannot send the search to another
/// host, plain http or a device in the local network.
fn client() -> Result<reqwest::blocking::Client> {
    let policy = reqwest::redirect::Policy::custom(|attempt| {
        let first_host = attempt
            .previous()
            .first()
            .and_then(|u| u.host_str())
            .map(str::to_string);
        if attempt.previous().len() > 3 {
            attempt.error("too many redirects")
        } else if attempt.url().scheme() != "https" || attempt.url().host_str().map(str::to_string) != first_host {
            attempt.error("redirect leaves the site")
        } else {
            attempt.follow()
        }
    });
    reqwest::blocking::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(20))
        .redirect(policy)
        .build()
        .map_err(|e| Error::Net(e.to_string()))
}

/// Read a response body, but at most `max` bytes (larger bodies are an error).
pub(crate) fn read_capped(resp: reqwest::blocking::Response, max: u64) -> Result<Vec<u8>> {
    use std::io::Read;
    if resp.content_length().is_some_and(|n| n > max) {
        return Err(Error::Net(format!("response larger than {} MB", max / 1024 / 1024)));
    }
    let mut buf = Vec::new();
    resp.take(max + 1)
        .read_to_end(&mut buf)
        .map_err(|e| Error::Net(e.to_string()))?;
    if buf.len() as u64 > max {
        return Err(Error::Net(format!("response larger than {} MB", max / 1024 / 1024)));
    }
    Ok(buf)
}

fn robots_allows(client: &reqwest::blocking::Client, url: &str) -> Result<bool> {
    let parsed = reqwest::Url::parse(url).map_err(|e| Error::Invalid(e.to_string().into()))?;
    let robots_url = format!(
        "{}://{}/robots.txt",
        parsed.scheme(),
        parsed.host_str().unwrap_or_default()
    );
    let resp = client.get(&robots_url).send().map_err(|e| Error::Net(e.to_string()))?;
    if resp.status().as_u16() >= 400 && resp.status().as_u16() < 500 {
        return Ok(true); // no robots.txt
    }
    if !resp.status().is_success() {
        return Ok(false); // be conservative on server errors
    }
    let body = read_capped(resp, MAX_PAGE_BYTES)?;
    let robot = texting_robots::Robot::new("404ME", &body).map_err(|e| Error::Net(e.to_string()))?;
    Ok(robot.allowed(url))
}

/// Does the page text mention the person? Requires the full name, and the city if known.
pub fn page_mentions(text: &str, p: &Profile) -> Option<String> {
    let t = text.to_lowercase();
    let name = p.full_name.to_lowercase();
    let idx = t.find(&name)?;
    let (_, city) = zip_city(&p.address);
    if !city.is_empty() {
        let window_start = idx.saturating_sub(400);
        let window_end = (idx + name.len() + 400).min(t.len());
        let window = t.get(window_start..window_end).unwrap_or(&t);
        if !window.contains(&city.to_lowercase()) {
            return None;
        }
    }
    let end = (idx + name.len() + 200).min(t.len());
    Some(t.get(idx..end).unwrap_or(&name).to_string())
}

pub fn hash_snippet(s: &str) -> String {
    hex::encode(Sha256::digest(s.as_bytes()))
}

/// `opted_in`: the user switched this site on in the settings although the maintainers did
/// not clear it (its terms forbid automated queries or are unclear) – they state that they
/// have the site's permission. robots.txt is obeyed either way.
pub fn search(broker: &Broker, profile: &Profile, opted_in: bool) -> Result<SearchOutcome> {
    let Some(spec) = &broker.search else {
        return Ok(SearchOutcome::NotAllowed {
            reason: "no search configured for this broker".into(),
        });
    };
    if spec.robots_ok != Some(true) && !opted_in {
        return Ok(SearchOutcome::NotAllowed {
            reason: "search not cleared by catalog maintainers".into(),
        });
    }
    let url = build_url(&spec.url_template, profile);
    let client = client()?;
    if !robots_allows(&client, &url)? {
        return Ok(SearchOutcome::NotAllowed {
            reason: "robots.txt disallows this page".into(),
        });
    }
    let resp = client.get(&url).send().map_err(|e| Error::Net(e.to_string()))?;
    let status = resp.status().as_u16();
    if matches!(status, 401 | 403 | 429 | 503) {
        return Ok(SearchOutcome::Blocked { url, status });
    }
    let html = String::from_utf8_lossy(&read_capped(resp, MAX_PAGE_BYTES)?).into_owned();
    let lower = html.to_lowercase();
    if lower.contains("captcha") || lower.contains("cf-challenge") || lower.contains("are you a robot") {
        return Ok(SearchOutcome::Blocked { url, status });
    }
    let text = crate::mail::strip_html(&html);
    // The page body is dropped here; only the hash of the matching snippet is kept.
    Ok(match page_mentions(&text, profile) {
        Some(snippet) => SearchOutcome::Found {
            url,
            snippet_hash: hash_snippet(&snippet),
        },
        None => SearchOutcome::NotFound { url },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p() -> Profile {
        Profile {
            id: "p".into(),
            full_name: "Erika Mustermann".into(),
            address: "Musterstr. 1, 12345 Köln".into(),
            previous_addresses: vec![],
            emails: vec![],
            phones: vec![],
            birthdate: None,
            country: "DE".into(),
            region: Some("NW".into()),
            language: "de".into(),
            letter_language: None,
            agent: None,
        }
    }

    #[test]
    fn url_template() {
        let u = build_url("https://x.example/s?n={name}&c={city}&z={zip}", &p());
        assert_eq!(u, "https://x.example/s?n=Erika+Mustermann&c=K%C3%B6ln&z=12345");
    }

    #[test]
    fn mention_requires_city() {
        assert!(page_mentions("Erika Mustermann, 12345 Köln, Tel", &p()).is_some());
        assert!(page_mentions("Erika Mustermann, Hamburg", &p()).is_none());
    }
}
