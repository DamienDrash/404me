//! `404me mcp` – a local Model Context Protocol server over stdio.
//!
//! Lets the user's own AI assistant read cases and prepare drafts through the same
//! core functions (and legal guard rails) as the app and the command line.
//! Deliberately absent: sending, deleting and any legal assessment. Sending stays
//! a click by the person in the app or CLI – they are the sender.
//! Data the tools return goes to whichever AI provider the client uses; profile
//! listings therefore carry no address or birth date.

use std::io::{BufRead, Write};

use chrono::Utc;
use serde_json::{Value, json};

use four04me_core::Engine;
use four04me_core::catalog::Category;
use four04me_core::engine::CreateOptions;
use four04me_core::model::Status;
use four04me_core::version;

/// MCP protocol revisions this server speaks (newest first).
const PROTOCOLS: [&str; 3] = ["2025-06-18", "2025-03-26", "2024-11-05"];

const INSTRUCTIONS: &str = "404ME helps a person ask data brokers to delete their data under the GDPR. \
These tools read the person's cases and prepare drafts; they cannot send anything. \
Tell the person to review and send drafts themselves in the 404ME app or with `404me send`. \
Do not give legal assessments of a broker's rejection: 404ME offers a complaint to the data \
protection authority or a hand-over to a consumer advice centre or lawyer instead. \
One open request per broker; a new one only after the data was found again.";

pub struct Server {
    engine: Option<Engine>,
    open_error: Option<String>,
    read_only: bool,
    lang: String,
}

fn tool(name: &str, description: &str, schema: Value, read_only: bool) -> Value {
    json!({
        "name": name,
        "description": description,
        "inputSchema": schema,
        "annotations": {
            "readOnlyHint": read_only,
            "destructiveHint": false,
            "idempotentHint": read_only,
            "openWorldHint": false
        }
    })
}

fn obj(props: Value, required: &[&str]) -> Value {
    json!({"type": "object", "properties": props, "required": required, "additionalProperties": false})
}

fn reference() -> Value {
    json!({"type": "string", "description": "Case reference such as 404ME-AB12CD"})
}

fn tools(read_only: bool) -> Vec<Value> {
    // Statuses that end deadline tracking or carry legal weight are set by the person
    // in the app or CLI, never by an assistant that may have read a hostile reply.
    let statuses: Vec<&str> = Status::ALL
        .iter()
        .filter(|s| !assistant_may_not_set(**s))
        .map(|s| s.as_str())
        .collect();
    let categories = [
        "address-broker",
        "credit-agency",
        "lettershop",
        "market-research",
        "people-search",
        "directory",
        "data-marketplace",
        "adtech",
    ];
    let mut t = vec![
        tool(
            "list_cases",
            "List the person's requests to data brokers with status, next step and due date.",
            obj(
                json!({
                    "profile": {"type": "string", "description": "Profile id or its first characters (optional)"},
                    "status": {"type": "string", "enum": statuses, "description": "Only cases in this status (optional)"}
                }),
                &[],
            ),
            true,
        ),
        tool(
            "get_case",
            "One case: letter text, follow-up letters and a dated history.",
            obj(json!({"reference": reference()}), &["reference"]),
            true,
        ),
        tool(
            "list_brokers",
            "Data brokers in the catalog with category, contact channel and country.",
            obj(
                json!({
                    "category": {"type": "string", "enum": categories},
                    "search": {"type": "string", "description": "Part of the broker name"}
                }),
                &[],
            ),
            true,
        ),
        tool(
            "get_dashboard",
            "Where the person is listed and how far the removal has got: per broker a state (unknown, listed, in_progress, removed, not_listed, listed_again, stuck) with its source and date, totals and progress. States are only given when a finding or a broker reply supports them.",
            obj(
                json!({"profile": {"type": "string", "description": "Profile id or its first characters (optional)"}}),
                &[],
            ),
            true,
        ),
        tool(
            "list_profiles",
            "People 404ME acts for (id, name, country, languages). No addresses or birth dates.",
            obj(json!({}), &[]),
            true,
        ),
    ];
    if read_only {
        return t;
    }
    t.extend([
        tool(
            "create_requests",
            "Create request drafts (objection + erasure, optionally access) for brokers. Nothing is sent.",
            obj(
                json!({
                    "profile": {"type": "string", "description": "Profile id or its first characters"},
                    "brokers": {"type": "array", "items": {"type": "string"}, "description": "Broker ids"},
                    "category": {"type": "string", "enum": categories, "description": "All brokers of a category"},
                    "with_access": {"type": "boolean", "description": "Add an Art. 15 access request"},
                    "objection_reasons": {"type": "string", "description": "The person's own grounds relating to their particular situation, in their words (adds an Art. 21(1) objection). Only what the person said; never invent or embellish grounds."}
                }),
                &["profile"],
            ),
            false,
        ),
        tool(
            "check_deadlines",
            "Mark overdue cases and draft reminders and complaints where deadlines have passed. Nothing is sent.",
            obj(json!({}), &[]),
            false,
        ),
        tool(
            "draft_reminder",
            "Draft a reminder for an overdue case. Nothing is sent.",
            obj(json!({"reference": reference()}), &["reference"]),
            false,
        ),
        tool(
            "draft_identity_reply",
            "Draft an answer to a broker's identity query (without an ID copy). Nothing is sent.",
            obj(json!({"reference": reference()}), &["reference"]),
            false,
        ),
        tool(
            "draft_complaint",
            "Draft a complaint to the data protection authority (Art. 77 GDPR). Nothing is filed.",
            obj(
                json!({
                    "reference": reference(),
                    "reason": {"type": "string", "enum": ["no_response", "rejected", "obstruction", "refound"]}
                }),
                &["reference", "reason"],
            ),
            false,
        ),
        tool(
            "set_status",
            "Record the status the person decided after reading a broker's reply.",
            obj(
                json!({
                    "reference": reference(),
                    "status": {"type": "string", "enum": statuses},
                    "note": {"type": "string"}
                }),
                &["reference", "status"],
            ),
            false,
        ),
        tool(
            "record_finding",
            "Record that the person's data is visible again at a broker after deletion.",
            obj(
                json!({
                    "profile": {"type": "string"},
                    "broker": {"type": "string", "description": "Broker id"},
                    "url": {"type": "string"}
                }),
                &["profile", "broker", "url"],
            ),
            false,
        ),
    ]);
    t
}

fn arg<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key).and_then(|v| v.as_str()).filter(|s| !s.is_empty())
}

fn need<'a>(args: &'a Value, key: &str) -> Result<&'a str, String> {
    arg(args, key).ok_or_else(|| format!("missing argument `{key}`"))
}

/// `arguments` must be an object with only the properties the tool's input schema
/// declares (every schema sets `additionalProperties: false`). Unknown tools pass here
/// and are reported by the call itself.
fn check_arguments(name: &str, args: &Value) -> Result<(), String> {
    let Some(given) = args.as_object() else {
        return Err("invalid params: `arguments` must be an object".into());
    };
    let Some(tool) = tools(false).into_iter().find(|t| t["name"] == name) else {
        return Ok(());
    };
    let declared = &tool["inputSchema"]["properties"];
    match given.keys().find(|k| declared.get(k.as_str()).is_none()) {
        Some(k) => Err(format!(
            "invalid params: unknown argument `{}` for tool {name}",
            clip(k)
        )),
        None => Ok(()),
    }
}

fn category(s: &str) -> Result<Category, String> {
    serde_json::from_value(json!(s)).map_err(|_| format!("unknown category {}", clip(s)))
}

impl Server {
    pub fn new(read_only: bool, lang: &str) -> Self {
        let (engine, open_error) = match Engine::open_default(false) {
            Ok(e) => (Some(e), None),
            Err(e) => (None, Some(e.to_string())),
        };
        Self {
            engine,
            open_error,
            read_only,
            lang: lang.to_string(),
        }
    }

    /// For tests: serve an already opened engine.
    #[cfg(test)]
    pub fn with_engine(engine: Engine, read_only: bool, lang: &str) -> Self {
        Self {
            engine: Some(engine),
            open_error: None,
            read_only,
            lang: lang.to_string(),
        }
    }

    fn engine(&self) -> Result<&Engine, String> {
        self.engine.as_ref().ok_or_else(|| {
            format!(
                "404ME database not available: {}",
                self.open_error.clone().unwrap_or_default()
            )
        })
    }

    fn profile_id(&self, prefix: &str) -> Result<String, String> {
        let e = self.engine()?;
        let hits: Vec<_> = e
            .store
            .profiles()
            .map_err(|e| e.to_string())?
            .into_iter()
            .filter(|p| p.id.starts_with(prefix))
            .collect();
        match hits.as_slice() {
            [p] => Ok(p.id.clone()),
            [] => Err(format!("no profile {}", clip(prefix))),
            _ => Err(format!("profile id {} is ambiguous", clip(prefix))),
        }
    }

    fn call(&self, name: &str, args: &Value) -> Result<Value, String> {
        let is_write = !tools(true).iter().any(|t| t["name"] == name);
        if is_write && self.read_only {
            return Err(format!("{} is not available: server runs with --read-only", clip(name)));
        }
        let e = self.engine()?;
        let l = self.lang.as_str();
        let err = |x: four04me_core::Error| x.to_string();
        match name {
            "list_cases" => {
                let profile = arg(args, "profile").map(|p| self.profile_id(p)).transpose()?;
                let status = arg(args, "status").map(Status::parse).transpose().map_err(err)?;
                let cases: Vec<Value> = e
                    .summaries(profile.as_deref(), l)
                    .map_err(err)?
                    .into_iter()
                    .filter(|s| status.is_none_or(|st| s.case.status == st))
                    .map(|s| {
                        json!({
                            "reference": s.case.reference,
                            "broker": s.broker_name,
                            "status": s.case.status.as_str(),
                            "status_label": s.case.status.label(l),
                            "next_step": s.next_step,
                            "due": s.due,
                            "deadline": s.case.effective_deadline(),
                            "sent_at": s.case.sent_at,
                            "profile_id": s.case.profile_id,
                        })
                    })
                    .collect();
                Ok(json!({"cases": cases}))
            }
            "get_case" => {
                let r = e.store.request(need(args, "reference")?).map_err(err)?;
                let case = match &r.parent_id {
                    Some(p) => e.store.request(p).map_err(err)?,
                    None => r,
                };
                let case = e.refresh_draft(&case.id).map_err(err)?;
                let history: Vec<Value> = e
                    .case_timeline(&case, l)
                    .map_err(err)?
                    .into_iter()
                    .map(|(at, text)| json!({"date": at, "event": text}))
                    .collect();
                let letters: Vec<Value> = std::iter::once(case.clone())
                    .chain(e.store.children(&case.id).map_err(err)?)
                    .map(|c| {
                        json!({
                            "reference": c.reference,
                            "kind": c.kind.as_str(),
                            "status": c.status.as_str(),
                            "to": c.recipient,
                            "subject": c.subject,
                            "body": c.body,
                            "sent_at": c.sent_at,
                        })
                    })
                    .collect();
                Ok(json!({
                    "reference": case.reference,
                    "broker_id": case.broker_id,
                    "status": case.status.as_str(),
                    "status_label": case.status.label(l),
                    "next_step": case.status.next_step(l),
                    "deadline": case.effective_deadline(),
                    "letters": letters,
                    "history": history,
                }))
            }
            "list_brokers" => {
                let cat = arg(args, "category").map(category).transpose()?;
                let search = arg(args, "search").map(str::to_lowercase);
                let brokers: Vec<Value> = e
                    .catalog
                    .brokers
                    .iter()
                    .filter(|b| cat.is_none_or(|c| b.categories.contains(&c)))
                    .filter(|b| search.as_ref().is_none_or(|s| b.name.to_lowercase().contains(s)))
                    .map(|b| {
                        let channel = if b.email().is_some() {
                            "email"
                        } else if b.contacts.web_form.is_some() {
                            "web_form"
                        } else {
                            "letter"
                        };
                        json!({
                            "id": b.id,
                            "name": b.name,
                            "categories": b.categories.iter().map(|c| c.label(l)).collect::<Vec<_>>(),
                            "channel": channel,
                            "country": b.jurisdiction,
                        })
                    })
                    .collect();
                Ok(json!({"catalog_version": e.catalog.version, "brokers": brokers}))
            }
            "get_dashboard" => {
                let profile = arg(args, "profile").map(|p| self.profile_id(p)).transpose()?;
                let d = e.dashboard(profile.as_deref(), l).map_err(err)?;
                // Smallest useful answer: no letter text, no addresses, no mail subjects.
                let brokers: Vec<Value> = d
                    .brokers
                    .iter()
                    .map(|r| {
                        json!({
                            "broker": r.broker_name,
                            "broker_id": r.broker_id,
                            "country": r.country,
                            "reference": r.reference,
                            "state": r.state.as_str(),
                            "state_label": r.state_label,
                            "since": r.since,
                            "source": r.source.kind,
                            "source_date": r.source.at,
                            "next_step": r.next_step,
                            "due": r.due,
                            "recheck_at": r.recheck_at,
                        })
                    })
                    .collect();
                let counts: serde_json::Map<String, Value> = d
                    .totals
                    .counts
                    .iter()
                    .map(|(s, n)| (s.as_str().to_string(), json!(n)))
                    .collect();
                Ok(json!({
                    "contacted": d.totals.contacted,
                    "done": d.totals.done,
                    "attention": d.totals.attention,
                    "progress": d.totals.progress,
                    "counts": counts,
                    "brokers": brokers,
                    "recheck_months": d.recheck_months,
                }))
            }
            "list_profiles" => {
                let profiles: Vec<Value> = e
                    .store
                    .profiles()
                    .map_err(err)?
                    .into_iter()
                    .map(|p| {
                        json!({
                            "id": p.id,
                            "name": p.full_name,
                            "country": p.country,
                            "language": p.language,
                            "letter_language": p.letter_language.unwrap_or_else(|| "auto".into()),
                            "represented": p.agent.is_some(),
                        })
                    })
                    .collect();
                Ok(json!({"profiles": profiles}))
            }
            "create_requests" => {
                let profile = self.profile_id(need(args, "profile")?)?;
                let mut ids: Vec<String> = args
                    .get("brokers")
                    .and_then(|v| v.as_array())
                    .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
                    .unwrap_or_default();
                if let Some(c) = arg(args, "category").map(category).transpose()? {
                    ids.extend(
                        e.catalog
                            .brokers
                            .iter()
                            .filter(|b| b.categories.contains(&c))
                            .map(|b| b.id.clone()),
                    );
                }
                let mut seen = std::collections::HashSet::new();
                ids.retain(|id| seen.insert(id.clone()));
                if ids.is_empty() {
                    return Err("give `brokers` or `category`".into());
                }
                let opts = CreateOptions {
                    with_access: args.get("with_access").and_then(|v| v.as_bool()).unwrap_or(false),
                    access_only: false,
                    objection_reasons: arg(args, "objection_reasons").map(str::to_string),
                };
                let (ok, skipped) = e.create_many(&profile, &ids, &opts).map_err(err)?;
                Ok(json!({
                    "drafts": ok.iter().map(|r| json!({"reference": r.reference, "broker": r.broker_id, "channel": r.channel.as_str()})).collect::<Vec<_>>(),
                    "skipped": skipped.iter().map(|(id, why)| json!({"broker": id, "reason": why.to_string()})).collect::<Vec<_>>(),
                    "note": "Drafts only. The person reviews and sends them in the 404ME app or with `404me send`.",
                }))
            }
            "check_deadlines" => Ok(serde_json::to_value(e.tick(Utc::now()).map_err(err)?).unwrap_or_default()),
            "draft_reminder" | "draft_identity_reply" | "draft_complaint" => {
                let r = e.store.request(need(args, "reference")?).map_err(err)?;
                let case = r.parent_id.clone().unwrap_or(r.id);
                let c = match name {
                    "draft_reminder" => e.draft_reminder(&case),
                    "draft_identity_reply" => e.draft_identity_reply(&case),
                    _ => e.draft_complaint(&case, need(args, "reason")?),
                }
                .map_err(err)?;
                Ok(json!({
                    "reference": c.reference,
                    "to": c.recipient,
                    "subject": c.subject,
                    "body": c.body,
                    "note": "Draft only. The person reviews and sends or files it themselves.",
                }))
            }
            "set_status" => {
                let status = Status::parse(need(args, "status")?).map_err(err)?;
                if assistant_may_not_set(status) {
                    return Err(format!(
                        "status '{}' ends deadline tracking or has legal weight; the person sets it in the 404ME app or CLI",
                        status.as_str()
                    ));
                }
                let r = e
                    .set_status(need(args, "reference")?, status, arg(args, "note"))
                    .map_err(err)?;
                Ok(json!({"reference": r.reference, "status": r.status.as_str(), "status_label": r.status.label(l)}))
            }
            "record_finding" => {
                let profile = self.profile_id(need(args, "profile")?)?;
                let broker = need(args, "broker")?;
                e.broker(broker).map_err(err)?;
                e.record_finding(&profile, broker, need(args, "url")?, "mcp")
                    .map_err(err)?;
                Ok(json!({"recorded": true, "new_request_possible": e.check_may_create(&profile, broker).is_ok()}))
            }
            other => Err(format!("unknown tool {}", clip(other))),
        }
    }

    /// Handle one JSON-RPC message; `None` for notifications.
    pub fn handle(&self, msg: &Value) -> Option<Value> {
        // `42`, `"hello"`, `null`: not a request object at all (JSON-RPC 2.0 §5).
        if !msg.is_object() {
            return Some(rpc_error(
                Value::Null,
                -32600,
                "invalid request: a message must be a JSON object",
            ));
        }
        let id = msg.get("id").cloned();
        let method = msg.get("method").and_then(|m| m.as_str()).unwrap_or_default();
        let id = id?; // notifications get no answer
        let params = msg.get("params").cloned().unwrap_or(Value::Null);
        let result = match method {
            "initialize" => {
                let asked = params.get("protocolVersion").and_then(|v| v.as_str()).unwrap_or("");
                let proto = PROTOCOLS.iter().find(|p| **p == asked).copied().unwrap_or(PROTOCOLS[0]);
                Ok(json!({
                    "protocolVersion": proto,
                    "capabilities": {"tools": {"listChanged": false}},
                    "serverInfo": {"name": "404me", "title": "404ME – Person not found", "version": version::VERSION},
                    "instructions": INSTRUCTIONS,
                }))
            }
            "ping" => Ok(json!({})),
            "tools/list" => Ok(json!({"tools": tools(self.read_only)})),
            "tools/call" => {
                let name = params.get("name").and_then(|v| v.as_str()).unwrap_or_default();
                let args = match params.get("arguments") {
                    None | Some(Value::Null) => json!({}),
                    Some(a) => a.clone(),
                };
                match check_arguments(name, &args) {
                    Err(message) => Err(json!({"code": -32602, "message": message})),
                    Ok(()) => Ok(match self.call(name, &args) {
                        Ok(v) => json!({
                            "content": [{"type": "text", "text": serde_json::to_string_pretty(&v).unwrap_or_default()}],
                            "structuredContent": v,
                            "isError": false
                        }),
                        Err(e) => json!({"content": [{"type": "text", "text": clip_message(&e)}], "isError": true}),
                    }),
                }
            }
            _ => Err(json!({"code": -32601, "message": format!("method not found: {}", clip(method))})),
        };
        Some(match result {
            Ok(r) => json!({"jsonrpc": "2.0", "id": id, "result": r}),
            Err(e) => json!({"jsonrpc": "2.0", "id": id, "error": e}),
        })
    }
}

/// Serve newline-delimited JSON-RPC on stdin/stdout until stdin closes.
pub fn serve(read_only: bool, lang: &str) -> anyhow::Result<()> {
    let server = Server::new(read_only, lang);
    if let Some(e) = &server.open_error {
        eprintln!("404me mcp: database not available ({e}); tools will report this");
    }
    serve_io(&server, std::io::stdin().lock(), std::io::stdout().lock())
}

/// The message loop. A bad line (invalid UTF-8, invalid JSON) is answered with a
/// parse error and the server keeps running; only a closed input or a broken
/// output ends it.
fn serve_io(server: &Server, mut input: impl BufRead, mut out: impl Write) -> anyhow::Result<()> {
    let mut buf = Vec::new();
    loop {
        buf.clear();
        if input.read_until(b'\n', &mut buf)? == 0 {
            return Ok(());
        }
        let reply = match std::str::from_utf8(&buf) {
            Err(_) => Some(rpc_error(
                Value::Null,
                -32700,
                "parse error: the line is not valid UTF-8",
            )),
            Ok(line) if line.trim().is_empty() => continue,
            Ok(line) => match serde_json::from_str::<Value>(line) {
                Ok(Value::Array(batch)) if batch.is_empty() => {
                    Some(rpc_error(Value::Null, -32600, "invalid request: empty batch"))
                }
                Ok(Value::Array(batch)) => {
                    let r: Vec<Value> = batch.iter().filter_map(|m| server.handle(m)).collect();
                    (!r.is_empty()).then_some(Value::Array(r))
                }
                Ok(msg) => server.handle(&msg),
                Err(e) => Some(rpc_error(Value::Null, -32700, &format!("parse error: {e}"))),
            },
        };
        if let Some(r) = reply {
            writeln!(out, "{r}")?;
            out.flush()?;
        }
    }
}

fn rpc_error(id: Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

/// Longest piece of client input echoed in an error message.
const ECHO_MAX: usize = 200;

/// Client input as it may appear in an error message: at most [`ECHO_MAX`]
/// characters, cut with "…".
fn clip(s: &str) -> String {
    clip_to(s, ECHO_MAX)
}

/// A whole tool error message: messages from the core may quote an argument (an
/// unknown reference or status); a fixed text plus one clipped value fits easily.
fn clip_message(s: &str) -> String {
    clip_to(s, ECHO_MAX + 100)
}

fn clip_to(s: &str, max: usize) -> String {
    match s.char_indices().nth(max) {
        Some((i, _)) => format!("{}…", &s[..i]),
        None => s.to_string(),
    }
}

/// Statuses an AI assistant may not set through MCP (internal review: text in a
/// broker reply could talk it into closing a case or recording a complaint). "Found
/// again" comes only from `record_finding`, "overdue" only from the deadline check
/// (security arena A1, A3).
fn assistant_may_not_set(s: Status) -> bool {
    matches!(
        s,
        Status::Completed
            | Status::ComplaintFiled
            | Status::Escalated
            | Status::Rejected
            | Status::Refound
            | Status::Overdue
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use four04me_core::catalog::Catalog;
    use four04me_core::model::Profile;
    use four04me_core::paths::Paths;
    use four04me_core::store::Store;

    fn server(read_only: bool) -> (Server, String, tempfile::TempDir) {
        let dir = tempfile::tempdir().unwrap();
        let e = Engine::with_parts(
            Store::in_memory().unwrap(),
            Catalog::embedded().unwrap(),
            Paths::at(dir.path().to_path_buf()),
        )
        .unwrap();
        let p = e
            .add_profile(Profile {
                id: String::new(),
                full_name: "Erika Mustermann".into(),
                address: "Musterstr. 1, 50667 Köln".into(),
                previous_addresses: vec![],
                emails: vec!["erika@example.org".into()],
                phones: vec![],
                birthdate: Some("1980-01-01".into()),
                country: "DE".into(),
                region: Some("NW".into()),
                language: "de".into(),
                letter_language: None,
                agent: None,
            })
            .unwrap();
        (Server::with_engine(e, read_only, "en"), p.id, dir)
    }

    fn rpc(s: &Server, id: u64, method: &str, params: Value) -> Value {
        s.handle(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))
            .unwrap()
    }

    fn call(s: &Server, name: &str, args: Value) -> (bool, Value) {
        let r = rpc(s, 9, "tools/call", json!({"name": name, "arguments": args}))["result"].clone();
        (r["isError"].as_bool().unwrap(), r)
    }

    #[test]
    fn handshake_and_tool_list() {
        let (s, _, _d) = server(false);
        let init = rpc(&s, 1, "initialize", json!({"protocolVersion": "2025-03-26"}));
        assert_eq!(init["result"]["protocolVersion"], "2025-03-26");
        assert_eq!(init["result"]["serverInfo"]["version"], version::VERSION);
        assert!(
            s.handle(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}))
                .is_none()
        );
        let names: Vec<String> = rpc(&s, 2, "tools/list", json!({}))["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap().to_string())
            .collect();
        assert!(names.contains(&"create_requests".to_string()));
        // Never a tool that sends, deletes or assesses.
        for n in &names {
            assert!(
                !n.contains("send") && !n.contains("delete") && !n.contains("assess"),
                "{n}"
            );
        }
        assert_eq!(rpc(&s, 3, "nope", json!({}))["error"]["code"], -32601);
    }

    #[test]
    fn drafts_but_keeps_guard_rails() {
        let (s, pid, _d) = server(false);
        let (err, r) = call(
            &s,
            "create_requests",
            json!({"profile": &pid[..8], "brokers": ["schufa", "nope"]}),
        );
        assert!(!err);
        let drafts = r["structuredContent"]["drafts"].as_array().unwrap();
        assert_eq!(drafts.len(), 1);
        let reference = drafts[0]["reference"].as_str().unwrap().to_string();
        assert!(
            r["structuredContent"]["skipped"][0]["reason"]
                .as_str()
                .unwrap()
                .contains("unknown broker")
        );
        // No duplicate request while the case is open.
        let (_, r) = call(&s, "create_requests", json!({"profile": pid, "brokers": ["schufa"]}));
        assert!(r["structuredContent"]["drafts"].as_array().unwrap().is_empty());
        // Status changes follow the case rules.
        let (err, _) = call(&s, "set_status", json!({"reference": reference, "status": "completed"}));
        assert!(err);
        let (err, r) = call(&s, "get_case", json!({"reference": reference}));
        assert!(!err);
        assert_eq!(r["structuredContent"]["status"], "draft");
        // Profiles are listed without address or birth date.
        let (_, r) = call(&s, "list_profiles", json!({}));
        let text = r["content"][0]["text"].as_str().unwrap();
        assert!(!text.contains("Musterstr") && !text.contains("1980"));
    }

    #[test]
    fn objection_reasons_reach_the_letter() {
        let (s, pid, _d) = server(false);
        let why = "Ich werde seit Jahren von Werbung belästigt.";
        let (err, r) = call(
            &s,
            "create_requests",
            json!({"profile": pid, "brokers": ["schufa", "schufa"], "objection_reasons": why}),
        );
        assert!(!err);
        let drafts = r["structuredContent"]["drafts"].as_array().unwrap();
        assert_eq!(drafts.len(), 1, "duplicate ids are created once");
        let (_, r) = call(&s, "get_case", json!({"reference": drafts[0]["reference"]}));
        assert!(r.to_string().contains(why));
    }

    #[test]
    fn bad_lines_do_not_end_the_loop() {
        let (s, _, _d) = server(false);
        let input: &[u8] = b"\xff\xfe\n42\n\n{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n";
        let mut out = Vec::new();
        serve_io(&s, input, &mut out).unwrap();
        let lines: Vec<Value> = String::from_utf8(out)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(lines.len(), 3, "{lines:?}");
        assert_eq!(lines[0]["error"]["code"], -32700);
        assert_eq!(lines[1]["error"]["code"], -32600);
        assert_eq!(lines[2]["id"], 1);
        assert_eq!(lines[2]["result"], json!({}));
    }

    #[test]
    fn arguments_follow_the_schema() {
        let (s, pid, _d) = server(false);
        let r = rpc(&s, 1, "tools/call", json!({"name": "list_cases", "arguments": 5}));
        assert_eq!(r["error"]["code"], -32602);
        let r = rpc(
            &s,
            2,
            "tools/call",
            json!({"name": "list_cases", "arguments": {"profile": pid, "x": 1}}),
        );
        assert_eq!(r["error"]["code"], -32602);
        assert!(r["error"]["message"].as_str().unwrap().contains("`x`"));
        // Missing or null arguments are an empty object.
        let r = rpc(&s, 3, "tools/call", json!({"name": "list_profiles"}));
        assert_eq!(r["result"]["isError"], false);
        let r = rpc(&s, 4, "tools/call", json!({"name": "list_profiles", "arguments": null}));
        assert_eq!(r["result"]["isError"], false);
        // Every declared property passes.
        let (err, _) = call(&s, "list_cases", json!({"profile": pid, "status": "draft"}));
        assert!(!err);
        assert_eq!(clip(&"ä".repeat(500)).chars().count(), ECHO_MAX + 1);
        assert_eq!(clip("short"), "short");
    }

    #[test]
    fn read_only_offers_and_allows_only_reading() {
        let (s, pid, _d) = server(true);
        let tools = rpc(&s, 1, "tools/list", json!({}))["result"]["tools"]
            .as_array()
            .unwrap()
            .len();
        assert_eq!(tools, 5);
        let (err, r) = call(&s, "get_dashboard", json!({}));
        assert!(!err);
        assert!(r["structuredContent"]["counts"].is_object());
        let (err, _) = call(&s, "create_requests", json!({"profile": pid, "brokers": ["schufa"]}));
        assert!(err);
        let (err, _) = call(&s, "list_cases", json!({}));
        assert!(!err);
    }
}
