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
    let mut robots_url = reqwest::Url::parse(url).map_err(|e| Error::Invalid(e.to_string().into()))?;
    // Same scheme, host and port as the page (a non-default port used to be dropped,
    // so robots.txt was read from another server than the page).
    robots_url.set_path("/robots.txt");
    robots_url.set_query(None);
    robots_url.set_fragment(None);
    let resp = client.get(robots_url).send().map_err(|e| Error::Net(e.to_string()))?;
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

    #[test]
    fn mention_without_known_city_needs_only_the_name() {
        let mut q = p();
        q.address = "Musterstr. 1".into();
        assert_eq!(zip_city(&q.address), (String::new(), String::new()));
        let s = page_mentions("Treffer: ERIKA MUSTERMANN, Hamburg", &q).unwrap();
        assert_eq!(s, "erika mustermann, hamburg");
        assert!(page_mentions("Max Mustermann", &q).is_none());
        // The snippet is cut 200 bytes after the name.
        let long = format!("Erika Mustermann {}", "x".repeat(500));
        assert_eq!(page_mentions(&long, &q).unwrap().len(), "erika mustermann".len() + 200);
    }

    #[test]
    fn url_placeholders_and_encoding() {
        let mut q = p();
        q.full_name = "Anna Maria O'Neil".into();
        let u = build_url("https://x.example/{first}/{last}?q={name}", &q);
        assert_eq!(u, "https://x.example/Anna/O%27Neil?q=Anna+Maria+O%27Neil");
        assert_eq!(enc("a-b_c.d~e/f&g"), "a-b_c.d~e%2Ff%26g");
    }

    #[test]
    fn snippet_hash_is_sha256_hex() {
        assert_eq!(
            hash_snippet("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    // ------------------------------------------------------------ local web server

    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    /// A reply of the fake site: status, extra header lines, body.
    type Reply = (u16, &'static str, String);

    /// Plain HTTP on 127.0.0.1 (never a real host); `route` maps the request
    /// target to a reply. Returns the port and the requested targets.
    fn serve(route: impl Fn(&str) -> Reply + Send + Sync + 'static) -> (u16, Arc<Mutex<Vec<String>>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = seen.clone();
        let route = Arc::new(route);
        std::thread::spawn(move || {
            for tcp in listener.incoming().flatten() {
                let (route, log) = (route.clone(), log.clone());
                std::thread::spawn(move || {
                    let mut r = BufReader::new(tcp);
                    let mut first = String::new();
                    if r.read_line(&mut first).is_err() {
                        return;
                    }
                    loop {
                        let mut l = String::new();
                        if r.read_line(&mut l).unwrap_or(0) == 0 || l == "\r\n" {
                            break;
                        }
                    }
                    let target = first.split_whitespace().nth(1).unwrap_or("/").to_string();
                    log.lock().unwrap().push(target.clone());
                    let (status, headers, body) = route(&target);
                    let head = format!("HTTP/1.1 {status} X\r\n{headers}Connection: close\r\n\r\n");
                    let s = r.get_mut();
                    let _ = s.write_all(head.as_bytes());
                    let _ = s.write_all(body.as_bytes());
                    let _ = s.flush();
                });
            }
        });
        (port, seen)
    }

    fn ok(body: &str) -> Reply {
        (200, "", body.to_string())
    }

    fn status(code: u16) -> Reply {
        (code, "", String::new())
    }

    fn broker(port: u16, robots_ok: Option<bool>) -> Broker {
        let cleared = match robots_ok {
            Some(b) => format!(", robots_ok: {b}"),
            None => String::new(),
        };
        serde_yaml::from_str(&format!(
            "id: b\nname: B\njurisdiction: DE\ncategories: [people-search]\n\
             contacts: {{web_form: 'https://b.example/form'}}\n\
             source: {{url: 'https://b.example', retrieved: 2026-11-30}}\nlast_verified: 2026-11-30\n\
             search: {{url_template: 'http://127.0.0.1:{port}/s?n={{name}}&c={{city}}'{cleared}}}\n"
        ))
        .unwrap()
    }

    #[test]
    fn search_needs_an_entry_and_clearance() {
        let mut b = broker(1, Some(true));
        b.search = None;
        assert!(matches!(
            search(&b, &p(), true).unwrap(),
            SearchOutcome::NotAllowed { reason } if reason.contains("no search")
        ));
        // Not cleared and not switched on: no request at all.
        let (port, seen) = serve(|_| ok("Erika Mustermann Köln"));
        for robots_ok in [None, Some(false)] {
            let out = search(&broker(port, robots_ok), &p(), false).unwrap();
            assert!(matches!(out, SearchOutcome::NotAllowed { reason } if reason.contains("not cleared")));
        }
        assert!(seen.lock().unwrap().is_empty());
    }

    #[test]
    fn search_finds_the_person_and_keeps_only_a_hash() {
        let page = "<html><body><h1>Treffer</h1><p>Erika Mustermann</p><p>12345 Köln</p></body></html>";
        let (port, seen) = serve(move |t| match t {
            "/robots.txt" => status(404),
            _ => ok(page),
        });
        let out = search(&broker(port, Some(true)), &p(), false).unwrap();
        let SearchOutcome::Found { url, snippet_hash } = out else {
            panic!("{out:?}")
        };
        assert_eq!(url, format!("http://127.0.0.1:{port}/s?n=Erika+Mustermann&c=K%C3%B6ln"));
        let snippet = page_mentions(&crate::mail::strip_html(page), &p()).unwrap();
        assert_eq!(snippet_hash, hash_snippet(&snippet));
        // robots.txt is read first, from the same server and port as the page.
        let seen = seen.lock().unwrap().clone();
        assert_eq!(seen[0], "/robots.txt");
        assert!(seen[1].starts_with("/s?n=Erika+Mustermann"), "{seen:?}");
    }

    #[test]
    fn search_reports_not_found() {
        let (port, _) = serve(|t| match t {
            "/robots.txt" => ok("User-agent: *\nAllow: /\n"),
            _ => ok("<p>Max Mustermann, 12345 Köln</p>"),
        });
        // Switched on by the user although not cleared.
        let out = search(&broker(port, None), &p(), true).unwrap();
        assert!(matches!(out, SearchOutcome::NotFound { .. }), "{out:?}");
    }

    #[test]
    fn robots_txt_is_obeyed() {
        let (port, seen) = serve(|t| match t {
            "/robots.txt" => ok("User-agent: *\nDisallow: /s\n"),
            _ => ok("Erika Mustermann 12345 Köln"),
        });
        let out = search(&broker(port, Some(true)), &p(), false).unwrap();
        assert!(matches!(out, SearchOutcome::NotAllowed { reason } if reason.contains("robots.txt")));
        assert_eq!(seen.lock().unwrap().as_slice(), ["/robots.txt"], "page never requested");
        // A server error on robots.txt counts as "no".
        let (port, seen) = serve(|t| match t {
            "/robots.txt" => (500, "", "oops".into()),
            _ => ok("Erika Mustermann 12345 Köln"),
        });
        let out = search(&broker(port, Some(true)), &p(), false).unwrap();
        assert!(matches!(out, SearchOutcome::NotAllowed { .. }), "{out:?}");
        assert_eq!(seen.lock().unwrap().len(), 1);
    }

    #[test]
    fn challenges_and_blocks_are_reported() {
        for code in [401u16, 403, 429, 503] {
            let (port, _) = serve(move |t| match t {
                "/robots.txt" => status(404),
                _ => (code, "", "Erika Mustermann 12345 Köln".into()),
            });
            let out = search(&broker(port, Some(true)), &p(), false).unwrap();
            assert!(
                matches!(out, SearchOutcome::Blocked { status: s, .. } if s == code),
                "{out:?}"
            );
        }
        for page in [
            "Please solve the CAPTCHA",
            "<div id=cf-challenge></div>",
            "Are you a robot?",
        ] {
            let (port, _) = serve(move |t| match t {
                "/robots.txt" => status(404),
                _ => ok(page),
            });
            let out = search(&broker(port, Some(true)), &p(), false).unwrap();
            assert!(
                matches!(out, SearchOutcome::Blocked { status: 200, .. }),
                "{page}: {out:?}"
            );
        }
    }

    #[test]
    fn redirects_off_https_are_refused() {
        let (port, _) = serve(move |t| match t {
            "/robots.txt" => status(404),
            "/elsewhere" => ok("Erika Mustermann 12345 Köln"),
            _ => (302, "Location: /elsewhere\r\n", String::new()),
        });
        let err = search(&broker(port, Some(true)), &p(), false).unwrap_err();
        assert!(matches!(err, Error::Net(_)), "{err:?}");
    }

    #[test]
    fn unreachable_site_is_a_network_error() {
        // Bind and drop: nothing listens on this port any more.
        let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let err = search(&broker(port, Some(true)), &p(), false).unwrap_err();
        assert_eq!(err.kind(), "network");
    }

    #[test]
    fn bodies_are_capped() {
        let (port, _) = serve(|t| match t {
            "/declared" => (200, "Content-Length: 20\r\n", "x".repeat(20)),
            _ => ok(&"y".repeat(20)),
        });
        let c = client().unwrap();
        let get = |path: &str| c.get(format!("http://127.0.0.1:{port}{path}")).send().unwrap();
        // Declared too large: refused before reading.
        let err = read_capped(get("/declared"), 10).unwrap_err();
        assert!(err.to_string().contains("larger than"), "{err}");
        // Not declared: refused once more than the cap arrived.
        assert!(matches!(read_capped(get("/streamed"), 10), Err(Error::Net(_))));
        assert_eq!(read_capped(get("/streamed"), 20).unwrap(), b"y".repeat(20));
    }
}
