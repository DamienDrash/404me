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
use four04me_core::engine::{CreateOptions, LeakView};
use four04me_core::i18n;
use four04me_core::leaks::{self, LeakState};
use four04me_core::model::Status;
use four04me_core::version;

/// MCP protocol revisions this server speaks (newest first).
const PROTOCOLS: [&str; 3] = ["2025-06-18", "2025-03-26", "2024-11-05"];

const INSTRUCTIONS: &str = "404ME helps a person ask data brokers to delete their data under the GDPR. \
These tools read the person's cases and prepare drafts; they cannot send anything. \
Tell the person to review and send drafts themselves in the 404ME app or with `404me send`. \
Do not give legal assessments of a broker's rejection: 404ME offers a complaint to the data \
protection authority or a hand-over to a consumer advice centre or lawyer instead. \
One open request per broker; a new one only after the data was found again. \
Data leak tools work on this device only: they match against the leak list the person downloaded \
with `404me leaks update` (leak data: Have I Been Pwned, CC BY 4.0 – keep the attribution when you show it).";

/// Tools that check every argument against the schema (type, required, enum, bounds).
const STRICT_TOOLS: [&str; 7] = [
    "list_leaks",
    "get_leak",
    "search_breaches",
    "check_leaks_by_domain",
    "draft_leak_request",
    "draft_leak_damages",
    "update_leak",
];

/// Keys of all steps 404ME recommends after a leak (`leaks::steps_for`).
const STEP_KEYS: [&str; 10] = [
    "change-password",
    "reused-passwords",
    "enable-2fa",
    "security-questions",
    "check-payments",
    "identity-theft",
    "credit-report",
    "phishing-email",
    "phishing-sms",
    "request-access",
];

/// Most leaks a search returns.
const SEARCH_LIMIT: usize = 20;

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

fn leak_id() -> Value {
    json!({"type": "string", "minLength": 1, "maxLength": 100, "description": "Leak id from list_leaks, or its first characters"})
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
        tool(
            "list_leaks",
            "Data leaks recorded for the person (or everyone): leak title and date, what leaked, state (open, done, dismissed), whether it is confirmed that the person's data were in the leak, how it was found, open steps and the request to the company. Includes the attribution for the leak data (Have I Been Pwned, CC BY 4.0), which must be shown with it.",
            obj(
                json!({"profile_id": {"type": "string", "minLength": 1, "maxLength": 100, "description": "Profile id or its first characters (optional; default: everyone)"}}),
                &[],
            ),
            true,
        ),
        tool(
            "get_leak",
            "One data leak in full: description, what leaked, warnings, the recommended steps with help text and done marks, whom to write to, the request to the company with its status and next step, and whether a compensation claim or a complaint can be drafted now. Includes the attribution for the leak data.",
            obj(json!({"leak_id": leak_id()}), &["leak_id"]),
            true,
        ),
        tool(
            "leak_check_results",
            "Stored results of the person's free leak checks by mail (HPI Identity Leak Checker, Uni Bonn Leak Checker, Have I Been Pwned notifications): per service and address, when the result arrived, whether the address was found, whether the sender was confirmed by the mail provider, and the leaks named (with the matching leak of the list, if any). Read-only; nothing is sent. Starting a check, picking up result mails, XposedOrNot and password checks are done by the person in the app or CLI, never through this interface.",
            obj(
                json!({"profile_id": {"type": "string", "minLength": 1, "maxLength": 100, "description": "Profile id or its first characters"}}),
                &["profile_id"],
            ),
            true,
        ),
        tool(
            "search_breaches",
            "Search the leak list downloaded on this device (Have I Been Pwned) by leak name, title or domain, newest first, at most 20. Nothing is sent anywhere. Includes the attribution for the leak data.",
            obj(
                json!({"query": {"type": "string", "minLength": 1, "maxLength": 100, "description": "Part of the leak's name, title or domain, e.g. adobe"}}),
                &["query"],
            ),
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
                    "reason": {"type": "string", "enum": ["no_response", "rejected", "obstruction", "refound", "breach"], "description": "breach: only for a request about a data leak whose leak is confirmed"}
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
        tool(
            "check_leaks_by_domain",
            "Match services the person has an account with (domains, web addresses or email addresses) against the downloaded leak list, on this device; nothing is sent. Records each match as a leak (not confirmed: a match shows the person had an account with a company that had a leak, not that their data were in it). Returns new and already known leaks with the attribution.",
            obj(
                json!({
                    "profile_id": {"type": "string", "minLength": 1, "maxLength": 100, "description": "Profile id or its first characters"},
                    "domains": {"type": "array", "minItems": 1, "maxItems": 200, "items": {"type": "string", "minLength": 1, "maxLength": 253}, "description": "Services the person named, e.g. adobe.com"}
                }),
                &["profile_id", "domains"],
            ),
            false,
        ),
        tool(
            "draft_leak_request",
            "Draft the access request (Art. 15 GDPR) to the company behind a leak, optionally with erasure (Art. 17). Needs whom to write to, entered by the person (`404me leaks controller`). It becomes a case with the usual one-month deadline. Nothing is sent.",
            obj(
                json!({
                    "leak_id": leak_id(),
                    "with_erasure": {"type": "boolean", "description": "Also ask for erasure (default false)"}
                }),
                &["leak_id"],
            ),
            false,
        ),
        tool(
            "draft_leak_damages",
            "Draft a compensation claim (Art. 82 GDPR) to the company behind a leak. Only for the person's own profile, after the access request was sent and when it is confirmed that their data were in the leak. Nothing is sent.",
            obj(
                json!({
                    "leak_id": leak_id(),
                    "amount_eur": {"type": "integer", "minimum": 1, "maximum": 1000000, "description": "The sum the person asks for, in euros; without it the company is asked for an offer. Only a sum the person named."},
                    "impact": {"type": "string", "maxLength": 2000, "description": "The consequences in the person's own words (time spent, phishing, worry). Only what the person said; never invent or embellish."}
                }),
                &["leak_id"],
            ),
            false,
        ),
        tool(
            "update_leak",
            "Record what the person did about a leak: mark a recommended step done (or not), set the state, or record that their data were in the leak (confirm: true – only when the person says HIBP or the company confirmed it). At least one change.",
            obj(
                json!({
                    "leak_id": leak_id(),
                    "step": {"type": "string", "enum": STEP_KEYS, "description": "Step key as listed by get_leak"},
                    "done": {"type": "boolean", "description": "With step: done (default true) or open again"},
                    "state": {"type": "string", "enum": ["open", "done", "dismissed"]},
                    "confirm": {"type": "boolean", "description": "true: the person's data were in the leak"}
                }),
                &["leak_id"],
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
    if let Some(k) = given.keys().find(|k| declared.get(k.as_str()).is_none()) {
        return Err(format!(
            "invalid params: unknown argument `{}` for tool {name}",
            clip(k)
        ));
    }
    for (k, v) in given.iter().filter(|(_, v)| !v.is_null()) {
        let schema = &declared[k.as_str()];
        if !type_ok(schema, v) {
            return Err(format!("invalid params: `{k}` must be {}", type_name(schema)));
        }
    }
    if !STRICT_TOOLS.contains(&name) {
        return Ok(());
    }
    let present = |k: &str| given.get(k).is_some_and(|v| !v.is_null());
    for r in tool["inputSchema"]["required"].as_array().into_iter().flatten() {
        let r = r.as_str().unwrap_or_default();
        if !present(r) {
            return Err(format!("invalid params: missing argument `{r}`"));
        }
    }
    for (k, v) in given.iter().filter(|(_, v)| !v.is_null()) {
        bounds_ok(k, &declared[k.as_str()], v)?;
    }
    if name == "update_leak" {
        if present("done") && !present("step") {
            return Err("invalid params: `done` needs `step`".into());
        }
        let confirm = given.get("confirm").and_then(Value::as_bool) == Some(true);
        if !present("step") && !present("state") && !confirm {
            return Err("invalid params: give at least one change: `step`, `state` or `confirm: true`".into());
        }
    }
    Ok(())
}

fn type_ok(schema: &Value, v: &Value) -> bool {
    match schema["type"].as_str() {
        Some("string") => v.is_string(),
        Some("boolean") => v.is_boolean(),
        Some("integer") => v.is_i64() || v.is_u64(),
        Some("array") => v
            .as_array()
            .is_some_and(|a| a.iter().all(|x| type_ok(&schema["items"], x))),
        _ => true,
    }
}

fn type_name(schema: &Value) -> String {
    match schema["type"].as_str() {
        Some("string") => "a string".into(),
        Some("boolean") => "true or false".into(),
        Some("integer") => "a whole number".into(),
        Some("array") => format!("a list of {}s", schema["items"]["type"].as_str().unwrap_or("value")),
        _ => "valid".into(),
    }
}

/// Enum, length, size and range limits of one (already type-checked) argument.
fn bounds_ok(key: &str, schema: &Value, v: &Value) -> Result<(), String> {
    let n = |k: &str| schema[k].as_u64();
    if let Some(allowed) = schema["enum"].as_array()
        && !allowed.contains(v)
    {
        let list: Vec<&str> = allowed.iter().filter_map(Value::as_str).collect();
        return Err(format!(
            "invalid params: `{key}` must be one of {}, not {}",
            list.join(", "),
            clip(&v.to_string())
        ));
    }
    if let Some(s) = v.as_str() {
        if n("minLength").is_some_and(|m| (s.trim().chars().count() as u64) < m) {
            return Err(format!("invalid params: `{key}` must not be empty"));
        }
        if let Some(m) = n("maxLength")
            && s.chars().count() as u64 > m
        {
            return Err(format!("invalid params: `{key}` is too long (at most {m} characters)"));
        }
    }
    if let Some(a) = v.as_array() {
        if n("minItems").is_some_and(|m| (a.len() as u64) < m) {
            return Err(format!("invalid params: `{key}` must not be empty"));
        }
        if let Some(m) = n("maxItems")
            && a.len() as u64 > m
        {
            return Err(format!("invalid params: `{key}` has too many items (at most {m})"));
        }
        for x in a {
            bounds_ok(key, &schema["items"], x)?;
        }
    }
    if v.is_number() {
        let x = v.as_i64().unwrap_or(i64::MAX);
        let min = schema["minimum"].as_i64();
        let max = schema["maximum"].as_i64();
        if min.is_some_and(|m| x < m) || max.is_some_and(|m| x > m) {
            return Err(format!(
                "invalid params: `{key}` must be between {} and {}",
                min.unwrap_or(i64::MIN),
                max.unwrap_or(i64::MAX)
            ));
        }
    }
    Ok(())
}

/// A leak as the tools return it. `full`: with description, step help and whom to write to.
fn leak_json(v: &LeakView, lang: &str, full: bool) -> Value {
    let l = &v.leak;
    let steps: Vec<Value> = v
        .steps
        .iter()
        .map(|s| {
            let mut j = json!({"key": s.key, "group": s.group, "title": s.title, "done": s.done});
            if full {
                j["help"] = json!(s.help);
            }
            j
        })
        .collect();
    let mut j = json!({
        "leak_id": l.id,
        "profile_id": l.profile_id,
        "name": l.breach,
        "title": v.title,
        "domain": v.domain,
        "breach_date": v.breach_date,
        "pwn_count": v.pwn_count,
        "data_classes": v.data_classes,
        "flags": v.flags,
        "flag_labels": v.flags.iter().map(|f| i18n::t(lang, &format!("leakflag.{f}"))).collect::<Vec<_>>(),
        "state": l.state.as_str(),
        "state_label": i18n::t(lang, &format!("leakstate.{}", l.state.as_str())),
        "confirmed": l.confirmed,
        "source": l.source.as_str(),
        "source_label": i18n::t(lang, &format!("leaksource.{}", l.source.as_str())),
        "found_at": l.found_at,
        "open_steps": v.steps.iter().filter(|s| !s.done).count(),
        "steps": steps,
        "can_write": v.can_write,
        "can_claim_damages": v.can_claim_damages,
        "can_complain": v.can_complain,
        "in_leak_list": !v.unknown,
        "request": v.case.as_ref().map(|c| json!({
            "reference": c.case.reference,
            "to": c.broker_name,
            "status": c.case.status.as_str(),
            "status_label": c.case.status.label(lang),
            "next_step": c.next_step,
            "due": c.due,
            "sent_at": c.case.sent_at,
        })),
        "url": v.url,
    });
    // The address HIBP matched is the person's own; the assistant does not need it.
    if l.source != leaks::LeakSource::HibpAccount {
        j["matched"] = json!(l.matched);
    }
    if full {
        j["description"] = json!(v.description);
        j["controller"] = json!(v.controller);
    }
    j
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

    /// A leak by id, unique id prefix or the leak's name.
    fn leak_id(&self, prefix: &str) -> Result<String, String> {
        let e = self.engine()?;
        let all = e.store.leaks(None).map_err(|e| e.to_string())?;
        let mut hits: Vec<_> = all.iter().filter(|l| l.id.starts_with(prefix)).collect();
        if hits.is_empty() {
            hits = all.iter().filter(|l| l.breach.eq_ignore_ascii_case(prefix)).collect();
        }
        match hits.as_slice() {
            [l] => Ok(l.id.clone()),
            [] => Err(format!("no leak {}", clip(prefix))),
            _ => Err(format!("leak id {} is ambiguous", clip(prefix))),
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
            "list_leaks" => {
                let profile = arg(args, "profile_id").map(|p| self.profile_id(p)).transpose()?;
                let leaks: Vec<Value> = e
                    .leak_views(profile.as_deref(), l)
                    .map_err(err)?
                    .iter()
                    .map(|v| leak_json(v, l, false))
                    .collect();
                Ok(json!({"leaks": leaks, "attribution": leaks::ATTRIBUTION}))
            }
            "get_leak" => {
                let id = self.leak_id(need(args, "leak_id")?)?;
                let v = e.leak_view(&id, l).map_err(err)?;
                Ok(json!({"leak": leak_json(&v, l, true), "attribution": leaks::ATTRIBUTION}))
            }
            "leak_check_results" => {
                let pid = self.profile_id(need(args, "profile_id")?)?;
                let reports = e.service_reports(&pid).map_err(err)?;
                Ok(json!({"results": reports, "attribution": leaks::ATTRIBUTION}))
            }
            "search_breaches" => {
                let list = e.breach_list().map_err(err)?.ok_or_else(|| {
                    "the leak list has not been downloaded yet – the person runs `404me leaks update`".to_string()
                })?;
                let breaches: Vec<Value> = list
                    .search(need(args, "query")?, SEARCH_LIMIT)
                    .into_iter()
                    .map(|b| {
                        json!({
                            "name": b.name,
                            "title": b.title,
                            "domain": b.domain,
                            "breach_date": b.breach_date,
                            "pwn_count": b.pwn_count,
                            "data_classes": b.data_classes.iter().map(|c| leaks::class_label(c, l)).collect::<Vec<_>>(),
                            "verified": b.is_verified,
                            "names_a_company": b.has_controller(),
                            "url": b.url(),
                        })
                    })
                    .collect();
                Ok(json!({
                    "breaches": breaches,
                    "list_fetched_at": list.fetched_at,
                    "attribution": leaks::ATTRIBUTION,
                }))
            }
            "check_leaks_by_domain" => {
                let profile = self.profile_id(need(args, "profile_id")?)?;
                let domains: Vec<String> = args
                    .get("domains")
                    .and_then(|v| v.as_array())
                    .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
                    .unwrap_or_default();
                let r = e.check_leaks_by_domain(&profile, &domains).map_err(err)?;
                let found = r
                    .found
                    .iter()
                    .map(|x| e.leak_view(&x.id, l).map(|v| leak_json(&v, l, false)))
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(err)?;
                Ok(json!({
                    "found": found,
                    "already_known": r.known,
                    "note": "Matched on this device against the downloaded leak list; nothing was sent. A match means the person had an account with a company that had a leak, not that their data were in it.",
                    "attribution": leaks::ATTRIBUTION,
                }))
            }
            "draft_leak_request" | "draft_leak_damages" => {
                let id = self.leak_id(need(args, "leak_id")?)?;
                let r = if name == "draft_leak_request" {
                    let erase = args.get("with_erasure").and_then(Value::as_bool).unwrap_or(false);
                    e.draft_leak_request(&id, erase)
                } else {
                    let amount = args
                        .get("amount_eur")
                        .and_then(Value::as_u64)
                        .map(|a| u32::try_from(a).unwrap_or(u32::MAX));
                    e.draft_leak_damages(&id, amount, arg(args, "impact"))
                }
                .map_err(err)?;
                Ok(json!({
                    "reference": r.reference,
                    "to": r.recipient,
                    "company": e.broker_name(&r.broker_id),
                    "channel": r.channel.as_str(),
                    "subject": r.subject,
                    "body": r.body,
                    "note": "Draft only. The person reviews and sends it themselves in the 404ME app or with `404me send`.",
                    "attribution": leaks::ATTRIBUTION,
                }))
            }
            "update_leak" => {
                let id = self.leak_id(need(args, "leak_id")?)?;
                if let Some(step) = arg(args, "step") {
                    let done = args.get("done").and_then(Value::as_bool).unwrap_or(true);
                    e.set_leak_step(&id, step, done).map_err(err)?;
                }
                if let Some(state) = arg(args, "state") {
                    e.set_leak_state(&id, LeakState::parse(state).map_err(err)?)
                        .map_err(err)?;
                }
                if args.get("confirm").and_then(Value::as_bool) == Some(true) {
                    e.confirm_leak(&id).map_err(err)?;
                }
                let v = e.leak_view(&id, l).map_err(err)?;
                Ok(json!({"leak": leak_json(&v, l, false), "attribution": leaks::ATTRIBUTION}))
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
        assert_eq!(tools, 9);
        let (err, r) = call(&s, "get_dashboard", json!({}));
        assert!(!err);
        assert!(r["structuredContent"]["counts"].is_object());
        let (err, _) = call(&s, "create_requests", json!({"profile": pid, "brokers": ["schufa"]}));
        assert!(err);
        let (err, _) = call(&s, "list_cases", json!({}));
        assert!(!err);
    }
}
