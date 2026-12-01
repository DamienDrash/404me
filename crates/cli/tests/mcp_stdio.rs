//! `404me mcp` spoken to over stdio, as an AI client would: newline-delimited
//! JSON-RPC on stdin, one answer per line on stdout.

mod common;

use common::{Home, Out};
use serde_json::{Value, json};

fn session(h: &Home, args: &[&str], msgs: &[Value]) -> (Out, Vec<Value>) {
    let input: String = msgs.iter().map(|m| format!("{m}\n")).collect();
    let mut all = vec!["mcp"];
    all.extend_from_slice(args);
    let out = h.run_stdin(&all, &input);
    out.ok();
    let replies = out
        .stdout
        .lines()
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("not JSON ({e}): {l}")))
        .collect();
    (out, replies)
}

fn by_id(replies: &[Value], id: u64) -> &Value {
    replies
        .iter()
        .find(|r| r["id"] == id)
        .unwrap_or_else(|| panic!("no reply {id} in {replies:?}"))
}

fn call(id: u64, name: &str, args: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {"name": name, "arguments": args}})
}

/// (isError, structuredContent or error text)
fn result(replies: &[Value], id: u64) -> (bool, Value) {
    let r = &by_id(replies, id)["result"];
    let err = r["isError"].as_bool().unwrap();
    if err {
        (true, r["content"][0]["text"].clone())
    } else {
        // The text content mirrors the structured content.
        let text: Value = serde_json::from_str(r["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(text, r["structuredContent"]);
        (false, r["structuredContent"].clone())
    }
}

fn err_text(replies: &[Value], id: u64) -> String {
    let (err, v) = result(replies, id);
    assert!(err, "expected a tool error for {id}: {v}");
    v.as_str().unwrap().to_string()
}

#[test]
fn protocol_handshake_and_framing() {
    let h = Home::new();
    h.init();
    let input = [
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2024-11-05"}})
            .to_string(),
        // Unknown protocol version: the newest one is offered.
        json!({"jsonrpc": "2.0", "id": 2, "method": "initialize", "params": {"protocolVersion": "1999-01-01"}})
            .to_string(),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}).to_string(),
        String::new(),
        "   ".into(),
        json!({"jsonrpc": "2.0", "id": 3, "method": "ping"}).to_string(),
        json!({"jsonrpc": "2.0", "id": 4, "method": "resources/list"}).to_string(),
        "{ this is not json".into(),
        // Batch: two requests and a notification.
        json!([
            {"jsonrpc": "2.0", "id": 5, "method": "ping"},
            {"jsonrpc": "2.0", "method": "notifications/cancelled"},
            {"jsonrpc": "2.0", "id": 6, "method": "tools/list"}
        ])
        .to_string(),
        // A batch of notifications only gets no answer at all.
        json!([{"jsonrpc": "2.0", "method": "notifications/initialized"}]).to_string(),
        json!({"jsonrpc": "2.0", "id": "str-id", "method": "ping"}).to_string(),
    ]
    .join("\n");
    let out = h.run_stdin(&["mcp"], &format!("{input}\n"));
    out.ok();
    let lines: Vec<Value> = out.stdout.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    // 1, 2, 3, 4, parse error, batch, str-id.
    assert_eq!(lines.len(), 7, "{}", out.stdout);

    let init = &by_id(&lines, 1)["result"];
    assert_eq!(init["protocolVersion"], "2024-11-05");
    assert_eq!(init["serverInfo"]["name"], "404me");
    assert_eq!(init["serverInfo"]["version"], env!("CARGO_PKG_VERSION"));
    assert!(init["instructions"].as_str().unwrap().contains("cannot send"));
    assert_eq!(by_id(&lines, 2)["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(by_id(&lines, 3)["result"], json!({}));
    assert_eq!(by_id(&lines, 4)["error"]["code"], -32601);

    let parse = lines.iter().find(|l| l["error"]["code"] == -32700).unwrap();
    assert!(parse["id"].is_null());

    let batch = lines.iter().find(|l| l.is_array()).unwrap().as_array().unwrap();
    assert_eq!(batch.len(), 2);
    assert_eq!(batch[0]["id"], 5);
    assert_eq!(batch[1]["result"]["tools"].as_array().unwrap().len(), 20);

    assert_eq!(lines.last().unwrap()["id"], "str-id");
}

#[test]
fn tool_list_full_and_read_only() {
    let h = Home::new();
    h.init();
    let list = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"});
    let (_, r) = session(&h, &[], std::slice::from_ref(&list));
    let tools = by_id(&r, 1)["result"]["tools"].as_array().unwrap().clone();
    assert_eq!(tools.len(), 20);
    for t in &tools {
        let name = t["name"].as_str().unwrap();
        assert!(!name.contains("send") && !name.contains("delete"), "{name}");
        assert_eq!(t["inputSchema"]["type"], "object");
        assert_eq!(t["annotations"]["destructiveHint"], false);
    }
    // Statuses with legal weight are not offered to the assistant.
    let set = tools.iter().find(|t| t["name"] == "set_status").unwrap();
    let statuses = set["inputSchema"]["properties"]["status"]["enum"].as_array().unwrap();
    assert!(statuses.contains(&json!("query")));
    for s in [
        "completed",
        "rejected",
        "complaint_filed",
        "escalated",
        "refound",
        "overdue",
    ] {
        assert!(!statuses.contains(&json!(s)), "{s}");
    }

    let (_, r) = session(&h, &["--read-only"], &[list]);
    let tools = by_id(&r, 1)["result"]["tools"].as_array().unwrap().clone();
    assert_eq!(tools.len(), 9);
    assert!(tools.iter().all(|t| t["annotations"]["readOnlyHint"] == true));
}

#[test]
fn read_only_refuses_writing_tools() {
    let (h, pid) = Home::with_profile();
    let (_, r) = session(
        &h,
        &["--read-only"],
        &[
            call(1, "create_requests", json!({"profile": pid, "brokers": ["schufa"]})),
            call(2, "check_deadlines", json!({})),
            call(3, "set_status", json!({"reference": "404ME-AAAAAA", "status": "query"})),
            call(4, "list_profiles", json!({})),
        ],
    );
    for id in 1..=3 {
        assert!(err_text(&r, id).contains("--read-only"));
    }
    let (err, v) = result(&r, 4);
    assert!(!err);
    assert_eq!(v["profiles"][0]["name"], "Erika Mustermann");
    // Nothing was created.
    h.run(&["status"]).ok().has("0 cases");
}

#[test]
fn without_database_tools_report_it() {
    let h = Home::new();
    let (out, r) = session(
        &h,
        &[],
        &[
            json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {}}),
            call(2, "list_cases", json!({})),
        ],
    );
    assert!(out.stderr.contains("database not available"), "{}", out.stderr);
    assert_eq!(by_id(&r, 1)["result"]["serverInfo"]["name"], "404me");
    assert!(err_text(&r, 2).contains("404me init"));
}

#[test]
fn reading_tools() {
    let (h, pid) = Home::with_profile();
    let reference = h.run(&["request", "--broker", "schufa"]).refs().remove(0);
    let short = &pid[..4];
    let (_, r) = session(
        &h,
        &[],
        &[
            call(1, "list_profiles", json!({})),
            call(2, "list_cases", json!({})),
            call(3, "list_cases", json!({"profile": short, "status": "draft"})),
            call(4, "list_cases", json!({"status": "sent"})),
            call(5, "list_cases", json!({"status": "bogus"})),
            call(6, "list_cases", json!({"profile": "zzzz"})),
            call(7, "get_case", json!({"reference": reference})),
            call(8, "get_case", json!({})),
            call(9, "get_case", json!({"reference": "404ME-ZZZZZZ"})),
            call(10, "list_brokers", json!({"category": "credit-agency"})),
            call(11, "list_brokers", json!({"search": "ACXIOM"})),
            call(12, "list_brokers", json!({"category": "spaceships"})),
            call(13, "get_dashboard", json!({})),
            call(14, "get_dashboard", json!({"profile": short})),
            call(15, "no_such_tool", json!({})),
            // Arguments missing entirely.
            json!({"jsonrpc": "2.0", "id": 16, "method": "tools/call", "params": {"name": "list_cases"}}),
        ],
    );

    let (_, v) = result(&r, 1);
    let p = &v["profiles"][0];
    assert_eq!(p["letter_language"], "auto");
    assert_eq!(p["represented"], false);
    // No address or birth date for the AI provider.
    let text = v.to_string();
    assert!(!text.contains("Musterstr") && !text.contains("1980"), "{text}");

    let (_, v) = result(&r, 2);
    assert_eq!(v["cases"][0]["reference"], reference.as_str());
    assert_eq!(v["cases"][0]["status"], "draft");
    let (_, v) = result(&r, 3);
    assert_eq!(v["cases"].as_array().unwrap().len(), 1);
    let (_, v) = result(&r, 4);
    assert!(v["cases"].as_array().unwrap().is_empty());
    assert!(err_text(&r, 5).contains("bogus"));
    assert!(err_text(&r, 6).contains("no profile zzzz"));

    let (_, v) = result(&r, 7);
    assert_eq!(v["broker_id"], "schufa");
    assert_eq!(v["letters"][0]["kind"], "bundle");
    assert!(v["letters"][0]["body"].as_str().unwrap().len() > 100);
    assert!(err_text(&r, 8).contains("missing argument `reference`"));
    assert!(err_text(&r, 9).contains("not found"));

    let (_, v) = result(&r, 10);
    let brokers = v["brokers"].as_array().unwrap();
    assert!(brokers.iter().any(|b| b["id"] == "schufa"));
    assert!(brokers.iter().all(|b| b["id"] != "acxiom-de"));
    assert!(v["catalog_version"].is_string());
    let (_, v) = result(&r, 11);
    assert_eq!(v["brokers"][0]["id"], "acxiom-de");
    assert!(["email", "web_form", "letter"].contains(&v["brokers"][0]["channel"].as_str().unwrap()));
    assert!(err_text(&r, 12).contains("unknown category spaceships"));

    let (_, v) = result(&r, 13);
    assert!(v["counts"].is_object());
    assert_eq!(v["contacted"], 0);
    let (_, v) = result(&r, 14);
    assert!(v["brokers"].is_array());

    assert!(err_text(&r, 15).contains("unknown tool no_such_tool"));
    let (err, _) = result(&r, 16);
    assert!(!err);
}

#[test]
fn writing_tools_draft_but_never_send() {
    let (h, pid) = Home::with_profile();
    let why = "Ich werde seit Jahren mit Werbung belaestigt.";
    let (_, r) = session(
        &h,
        &[],
        &[
            call(
                1,
                "create_requests",
                json!({"profile": &pid, "brokers": ["schufa", "schufa", "no-such-broker"], "with_access": true, "objection_reasons": why}),
            ),
            call(2, "create_requests", json!({"profile": &pid})),
            call(3, "create_requests", json!({"brokers": ["schufa"]})),
            call(4, "create_requests", json!({"profile": "zzzz", "brokers": ["schufa"]})),
            call(
                5,
                "create_requests",
                json!({"profile": &pid, "category": "credit-agency"}),
            ),
            call(6, "create_requests", json!({"profile": &pid, "category": "spaceships"})),
        ],
    );
    let (err, v) = result(&r, 1);
    assert!(!err);
    let drafts = v["drafts"].as_array().unwrap();
    assert_eq!(drafts.len(), 1, "duplicate ids are drafted once");
    assert_eq!(drafts[0]["broker"], "schufa");
    assert!(v["skipped"][0]["reason"].as_str().unwrap().contains("unknown broker"));
    assert!(v["note"].as_str().unwrap().contains("Drafts only"));
    let reference = drafts[0]["reference"].as_str().unwrap().to_string();
    assert!(err_text(&r, 2).contains("`brokers` or `category`"));
    assert!(err_text(&r, 3).contains("missing argument `profile`"));
    assert!(err_text(&r, 4).contains("no profile"));
    let (_, v) = result(&r, 5);
    // schufa is a credit agency and already open: skipped.
    assert!(v["skipped"].as_array().unwrap().iter().any(|s| s["broker"] == "schufa"));
    assert!(err_text(&r, 6).contains("unknown category"));
    h.run(&["show", &reference]).ok().has(why).has("Draft");

    // Status changes, follow-up drafts and findings.
    h.run(&["mark-sent", &reference, "--channel", "letter", "--date", "2025-01-02"])
        .ok();
    let (_, r) = session(
        &h,
        &[],
        &[
            call(1, "set_status", json!({"reference": reference, "status": "completed"})),
            call(2, "set_status", json!({"reference": reference, "status": "rejected"})),
            call(3, "set_status", json!({"reference": reference, "status": "nonsense"})),
            call(4, "set_status", json!({"reference": reference})),
            call(
                5,
                "set_status",
                json!({"reference": reference, "status": "query", "note": "ID asked"}),
            ),
            call(6, "draft_identity_reply", json!({"reference": reference})),
            call(7, "draft_reminder", json!({"reference": reference})),
            call(8, "draft_complaint", json!({"reference": reference})),
            call(
                9,
                "draft_complaint",
                json!({"reference": reference, "reason": "no_response"}),
            ),
            call(10, "draft_reminder", json!({"reference": "404ME-ZZZZZZ"})),
            call(11, "check_deadlines", json!({})),
            call(
                12,
                "record_finding",
                json!({"profile": &pid, "broker": "no-such-broker", "url": "https://x.example"}),
            ),
            call(13, "record_finding", json!({"profile": &pid, "broker": "schufa"})),
            call(
                14,
                "record_finding",
                json!({"profile": &pid, "broker": "schufa", "url": "https://people.example/e"}),
            ),
            call(15, "get_case", json!({"reference": reference})),
        ],
    );
    assert!(err_text(&r, 1).contains("legal weight"));
    assert!(err_text(&r, 2).contains("legal weight"));
    assert!(err_text(&r, 3).contains("nonsense"));
    assert!(err_text(&r, 4).contains("missing argument `status`"));
    let (_, v) = result(&r, 5);
    assert_eq!(v["status"], "query");
    for id in [6, 7, 9] {
        let (err, v) = result(&r, id);
        assert!(!err, "{id}: {v}");
        assert!(v["note"].as_str().unwrap().contains("Draft only"));
        assert!(v["reference"].as_str().unwrap().starts_with("404ME-"));
    }
    assert!(err_text(&r, 8).contains("missing argument `reason`"));
    assert!(err_text(&r, 10).contains("not found"));
    let (err, v) = result(&r, 11);
    assert!(!err);
    // Sent in 2025, so the deadline has passed.
    assert!(v["overdue"].as_array().unwrap().contains(&json!(reference)), "{v}");
    assert!(err_text(&r, 12).contains("no-such-broker"));
    assert!(err_text(&r, 13).contains("missing argument `url`"));
    let (_, v) = result(&r, 14);
    assert_eq!(v["recorded"], true);
    assert_eq!(v["new_request_possible"], false, "the case is still open");
    let (_, v) = result(&r, 15);
    assert_eq!(v["status"], "overdue");
    assert!(v["letters"].as_array().unwrap().len() >= 4, "{v}");
    assert!(!v["history"].as_array().unwrap().is_empty());

    // Nothing was sent: every follow-up letter is still a draft.
    let (_, r) = session(&h, &[], &[call(1, "get_case", json!({"reference": reference}))]);
    let (_, v) = result(&r, 1);
    for l in v["letters"].as_array().unwrap().iter().skip(1) {
        assert_eq!(l["status"], "draft", "{l}");
    }
}

/// Malformed input never stops the server: every bad line gets a JSON-RPC error
/// (with `id: null` where none can be read) and the next request is still answered.
#[test]
fn malformed_input_gets_errors_and_the_server_keeps_running() {
    use std::io::Write;
    use std::process::Stdio;
    let h = Home::new();
    h.init();
    let huge = "x".repeat(10_000);
    let mut huge_key = json!({"reference": "404ME-AAAAAA"});
    huge_key[huge.as_str()] = json!(1);
    let mut input: Vec<u8> = Vec::new();
    // Invalid UTF-8.
    input.extend_from_slice(b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\",\"x\":\"\xff\xfe\"}\n");
    // Valid JSON, but no request object: 42, "hello", null, an empty batch, [7].
    input.extend_from_slice(b"42\n\"hello\"\nnull\n[]\n[7]\n");
    for m in [
        // `arguments` not an object.
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {"name": "list_cases", "arguments": [1]}}),
        json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": "get_case", "arguments": "404ME-AAAAAA"}}),
        // A property the schema does not declare (additionalProperties: false).
        call(4, "list_cases", json!({"profile": "x", "sneaky": true})),
        call(5, "get_case", huge_key),
        // Huge values are not echoed in full.
        call(6, &huge, json!({})),
        json!({"jsonrpc": "2.0", "id": 7, "method": huge}),
        call(8, "get_case", json!({"reference": huge})),
        // Still alive.
        json!({"jsonrpc": "2.0", "id": 9, "method": "ping"}),
    ] {
        input.extend_from_slice(format!("{m}\n").as_bytes());
    }
    let mut child = h
        .cmd()
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(&input).unwrap();
    let out = child.wait_with_output().unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    for l in stdout.lines() {
        assert!(l.len() < 1000, "an error echoes too much: {} chars", l.len());
    }
    let lines: Vec<Value> = stdout.lines().map(|l| serde_json::from_str(l).unwrap()).collect();

    // Invalid UTF-8: parse error, the server goes on.
    assert_eq!(lines[0]["error"]["code"], -32700, "{stdout}");
    assert!(lines[0]["id"].is_null());
    // 42, "hello", null: invalid request.
    for l in &lines[1..4] {
        assert_eq!(l["error"]["code"], -32600, "{l}");
        assert!(l["id"].is_null());
    }
    assert_eq!(lines[4]["error"]["code"], -32600, "empty batch: {}", lines[4]);
    assert_eq!(lines[5][0]["error"]["code"], -32600, "batch element: {}", lines[5]);

    for id in [2, 3] {
        let e = &by_id(&lines, id)["error"];
        assert_eq!(e["code"], -32602, "{e}");
        assert!(e["message"].as_str().unwrap().contains("must be an object"), "{e}");
    }
    let e = &by_id(&lines, 4)["error"];
    assert_eq!(e["code"], -32602);
    assert!(e["message"].as_str().unwrap().contains("`sneaky`"), "{e}");
    let e = by_id(&lines, 5)["error"]["message"].as_str().unwrap().to_string();
    assert!(
        e.contains("unknown argument") && e.contains('…') && e.len() < 400,
        "{e}"
    );
    let e = err_text(&lines, 6);
    assert!(e.contains("unknown tool") && e.len() < 400, "{}", e.len());
    let e = by_id(&lines, 7)["error"].clone();
    assert_eq!(e["code"], -32601);
    assert!(e["message"].as_str().unwrap().len() < 400);
    assert!(err_text(&lines, 8).len() < 400);
    assert_eq!(by_id(&lines, 9)["result"], json!({}));
}

/// The assistant cannot draft letters that claim a request was sent when it was not.
#[test]
fn follow_up_drafts_need_a_sent_request() {
    let (h, pid) = Home::with_profile();
    let (_, r) = session(
        &h,
        &[],
        &[call(
            1,
            "create_requests",
            json!({"profile": pid, "brokers": ["schufa"]}),
        )],
    );
    let (_, v) = result(&r, 1);
    let reference = v["drafts"][0]["reference"].as_str().unwrap().to_string();
    let mut msgs = vec![
        call(2, "draft_reminder", json!({"reference": reference})),
        call(3, "draft_identity_reply", json!({"reference": reference})),
        call(
            4,
            "record_finding",
            json!({"profile": pid, "broker": "schufa", "url": "https://people.example/e"}),
        ),
    ];
    for (id, reason) in [(5, "no_response"), (6, "rejected"), (7, "obstruction"), (8, "refound")] {
        msgs.push(call(
            id,
            "draft_complaint",
            json!({"reference": reference, "reason": reason}),
        ));
    }
    msgs.push(call(9, "get_case", json!({"reference": reference})));
    let (_, r) = session(&h, &[], &msgs);
    for id in [2, 3, 5, 6, 7, 8] {
        assert!(err_text(&r, id).contains("has not been sent yet"), "{id}");
    }
    // The finding is accepted.
    let (err, v) = result(&r, 4);
    assert!(!err, "{v}");
    assert_eq!(v["recorded"], true);
    // No follow-up letter was drafted; the case is still a draft without a "found" entry.
    let (_, v) = result(&r, 9);
    assert_eq!(v["status"], "draft");
    assert_eq!(v["letters"].as_array().unwrap().len(), 1, "{v}");
    assert!(!v["history"].to_string().contains("people.example"), "{v}");
}

// ---------------------------------------------------------------- data leaks

fn invalid_params(replies: &[Value], id: u64) -> String {
    let e = &by_id(replies, id)["error"];
    assert_eq!(e["code"], -32602, "{id}: {}", by_id(replies, id));
    e["message"].as_str().unwrap().to_string()
}

fn has_attribution(v: &Value) {
    assert!(v["attribution"].as_str().unwrap().contains("Have I Been Pwned"), "{v}");
}

#[test]
fn leak_tools_are_offered_read_only_and_full() {
    let h = Home::new();
    h.init();
    let list = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"});
    let names = |args: &[&str]| -> Vec<String> {
        let (_, r) = session(&h, args, std::slice::from_ref(&list));
        by_id(&r, 1)["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap().to_string())
            .collect()
    };
    let read = names(&["--read-only"]);
    for n in ["list_leaks", "get_leak", "search_breaches", "leak_check_results"] {
        assert!(read.contains(&n.to_string()), "{n}");
    }
    let all = names(&[]);
    for n in [
        "check_leaks_by_domain",
        "draft_leak_request",
        "draft_leak_damages",
        "update_leak",
    ] {
        assert!(all.contains(&n.to_string()) && !read.contains(&n.to_string()), "{n}");
    }
    // Nothing that reaches the network.
    for n in &all {
        assert!(
            !n.contains("hibp")
                && !n.contains("mailbox")
                && !n.contains("update_breach")
                && !n.contains("xon")
                && !n.contains("password")
                && !n.contains("pick_up"),
            "{n}"
        );
    }
}

#[test]
fn free_check_results_are_read_only() {
    let (h, pid) = Home::with_profile();
    let (_, r) = session(
        &h,
        &["--read-only"],
        &[
            call(1, "leak_check_results", json!({"profile_id": pid})),
            call(2, "leak_check_results", json!({})),
        ],
    );
    let (_, v) = result(&r, 1);
    assert_eq!(v["results"], json!([]));
    assert!(v["attribution"].as_str().unwrap().contains("CC BY 4.0"));
    assert!(err_text(&r, 2).contains("profile_id"));
}

#[test]
fn leak_tools_match_and_draft_on_the_device() {
    let (h, pid) = Home::with_profile();
    // Without the downloaded list: a clear error, nothing else.
    let (_, r) = session(
        &h,
        &[],
        &[
            call(1, "search_breaches", json!({"query": "adobe"})),
            call(
                2,
                "check_leaks_by_domain",
                json!({"profile_id": pid, "domains": ["adobe.com"]}),
            ),
            call(3, "list_leaks", json!({})),
        ],
    );
    assert!(err_text(&r, 1).contains("leaks update"));
    assert!(err_text(&r, 2).contains("leaks update"));
    let (_, v) = result(&r, 3);
    assert!(v["leaks"].as_array().unwrap().is_empty());
    has_attribution(&v);

    h.with_breaches();
    let (_, r) = session(
        &h,
        &[],
        &[
            call(1, "search_breaches", json!({"query": "adobe"})),
            call(2, "search_breaches", json!({})),
            call(3, "search_breaches", json!({"query": "  "})),
            call(4, "search_breaches", json!({"query": 5})),
            call(
                5,
                "check_leaks_by_domain",
                json!({"profile_id": &pid[..6], "domains": ["https://www.adobe.com/x", "nothing.example"]}),
            ),
            call(
                6,
                "check_leaks_by_domain",
                json!({"profile_id": pid, "domains": "adobe.com"}),
            ),
            call(7, "check_leaks_by_domain", json!({"profile_id": pid, "domains": []})),
            call(8, "check_leaks_by_domain", json!({"domains": ["adobe.com"]})),
            call(
                9,
                "check_leaks_by_domain",
                json!({"profile_id": "zzzz", "domains": ["adobe.com"]}),
            ),
            call(
                10,
                "check_leaks_by_domain",
                json!({"profile_id": pid, "domains": ["adobe.com"]}),
            ),
            call(11, "list_leaks", json!({"profile_id": &pid[..6]})),
            call(12, "list_leaks", json!({"profile_id": 5})),
            call(13, "list_leaks", json!({"profile_id": pid, "extra": 1})),
        ],
    );
    let (_, v) = result(&r, 1);
    assert_eq!(v["breaches"][0]["name"], "Adobe");
    assert_eq!(v["breaches"][0]["names_a_company"], true);
    assert_eq!(v["breaches"][0]["data_classes"][0], "Email addresses");
    has_attribution(&v);
    assert!(invalid_params(&r, 2).contains("missing argument `query`"));
    assert!(invalid_params(&r, 3).contains("must not be empty"));
    assert!(invalid_params(&r, 4).contains("must be a string"));
    let (_, v) = result(&r, 5);
    let found = v["found"].as_array().unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["name"], "Adobe");
    assert_eq!(found[0]["confirmed"], false);
    assert_eq!(found[0]["source"], "domain");
    assert!(v["note"].as_str().unwrap().contains("nothing was sent"));
    has_attribution(&v);
    let id = found[0]["leak_id"].as_str().unwrap().to_string();
    assert!(invalid_params(&r, 6).contains("must be a list of strings"));
    assert!(invalid_params(&r, 7).contains("must not be empty"));
    assert!(invalid_params(&r, 8).contains("missing argument `profile_id`"));
    assert!(err_text(&r, 9).contains("no profile"));
    let (_, v) = result(&r, 10);
    assert_eq!(v["already_known"], 1);
    assert!(v["found"].as_array().unwrap().is_empty());
    let (_, v) = result(&r, 11);
    assert_eq!(v["leaks"][0]["leak_id"], id.as_str());
    assert_eq!(v["leaks"][0]["state"], "open");
    assert_eq!(v["leaks"][0]["open_steps"], 5);
    has_attribution(&v);
    assert!(invalid_params(&r, 12).contains("must be a string"));
    assert!(invalid_params(&r, 13).contains("`extra`"));

    let (_, r) = session(
        &h,
        &[],
        &[
            call(1, "get_leak", json!({"leak_id": &id[..8]})),
            call(2, "get_leak", json!({})),
            call(3, "get_leak", json!({"leak_id": "zzzz"})),
            call(4, "update_leak", json!({"leak_id": id})),
            call(5, "update_leak", json!({"leak_id": id, "confirm": false})),
            call(6, "update_leak", json!({"leak_id": id, "done": true})),
            call(7, "update_leak", json!({"leak_id": id, "state": "gone"})),
            call(8, "update_leak", json!({"leak_id": id, "step": "fly-away"})),
            call(9, "update_leak", json!({"leak_id": id, "step": "credit-report"})),
            call(10, "update_leak", json!({"leak_id": id, "step": "change-password"})),
            call(
                11,
                "update_leak",
                json!({"leak_id": id, "step": "change-password", "done": false, "state": "dismissed"}),
            ),
            call(12, "update_leak", json!({"leak_id": id, "state": "open"})),
            call(13, "draft_leak_request", json!({"leak_id": id})),
            call(14, "draft_leak_request", json!({"leak_id": id, "with_erasure": "yes"})),
            call(15, "draft_leak_damages", json!({"leak_id": id, "amount_eur": 0})),
            call(16, "draft_leak_damages", json!({"leak_id": id, "amount_eur": 1.5})),
            call(
                17,
                "draft_leak_damages",
                json!({"leak_id": id, "impact": "x".repeat(2001)}),
            ),
            call(18, "draft_leak_damages", json!({"leak_id": id})),
        ],
    );
    let (_, v) = result(&r, 1);
    let leak = &v["leak"];
    assert!(leak["description"].as_str().unwrap().contains("153 million"));
    assert!(leak["steps"][0]["help"].as_str().unwrap().len() > 20);
    assert_eq!(leak["controller"], Value::Null);
    assert_eq!(leak["can_write"], true);
    assert_eq!(leak["can_claim_damages"], false);
    has_attribution(&v);
    assert!(invalid_params(&r, 2).contains("missing argument `leak_id`"));
    assert!(err_text(&r, 3).contains("no leak zzzz"));
    assert!(invalid_params(&r, 4).contains("at least one change"));
    assert!(invalid_params(&r, 5).contains("at least one change"));
    assert!(invalid_params(&r, 6).contains("`done` needs `step`"));
    assert!(invalid_params(&r, 7).contains("must be one of open, done, dismissed"));
    assert!(invalid_params(&r, 8).contains("must be one of"));
    assert!(err_text(&r, 9).contains("not a step for this leak"));
    let (_, v) = result(&r, 10);
    assert_eq!(v["leak"]["steps"][0]["key"], "change-password");
    assert_eq!(v["leak"]["steps"][0]["done"], true);
    has_attribution(&v);
    let (_, v) = result(&r, 11);
    assert_eq!(v["leak"]["steps"][0]["done"], false);
    assert_eq!(v["leak"]["state"], "dismissed");
    let (_, v) = result(&r, 12);
    assert_eq!(v["leak"]["state"], "open");
    assert!(err_text(&r, 13).contains("whom to write to"));
    assert!(invalid_params(&r, 14).contains("must be true or false"));
    assert!(invalid_params(&r, 15).contains("between 1 and"));
    assert!(invalid_params(&r, 16).contains("whole number"));
    assert!(invalid_params(&r, 17).contains("too long"));
    assert!(err_text(&r, 18).contains("send the access request"));

    // The person enters whom to write to; the assistant drafts.
    h.run(&[
        "leaks",
        "controller",
        &id,
        "--name",
        "Adobe Systems Software Ireland Ltd",
        "--email",
        "privacy@adobe.example",
    ])
    .ok();
    let (_, r) = session(
        &h,
        &[],
        &[
            call(1, "draft_leak_request", json!({"leak_id": id, "with_erasure": true})),
            call(2, "draft_leak_damages", json!({"leak_id": id})),
            call(3, "get_leak", json!({"leak_id": id})),
        ],
    );
    let (_, v) = result(&r, 1);
    let reference = v["reference"].as_str().unwrap().to_string();
    assert_eq!(v["company"], "Adobe Systems Software Ireland Ltd");
    assert_eq!(v["to"], "privacy@adobe.example");
    assert!(v["body"].as_str().unwrap().len() > 100);
    assert!(v["note"].as_str().unwrap().contains("Draft only"));
    has_attribution(&v);
    assert!(err_text(&r, 2).contains("has not been sent yet"));
    let (_, v) = result(&r, 3);
    assert_eq!(v["leak"]["request"]["reference"], reference.as_str());
    assert_eq!(v["leak"]["request"]["status"], "draft");
    assert_eq!(v["leak"]["controller"]["name"], "Adobe Systems Software Ireland Ltd");

    h.run(&["mark-sent", &reference, "--channel", "letter", "--date", "2025-01-02"])
        .ok();
    let (_, r) = session(
        &h,
        &[],
        &[
            call(1, "draft_leak_damages", json!({"leak_id": id})),
            call(
                2,
                "draft_complaint",
                json!({"reference": reference, "reason": "breach"}),
            ),
            call(3, "update_leak", json!({"leak_id": id, "confirm": true})),
            call(
                4,
                "draft_leak_damages",
                json!({"leak_id": id, "amount_eur": 300, "impact": "Phishing mails every week since the leak."}),
            ),
            call(
                5,
                "draft_complaint",
                json!({"reference": reference, "reason": "breach"}),
            ),
            call(6, "get_case", json!({"reference": reference})),
        ],
    );
    assert!(err_text(&r, 1).contains("confirm it first"));
    assert!(err_text(&r, 2).contains("confirm it first"));
    let (_, v) = result(&r, 3);
    assert_eq!(v["leak"]["confirmed"], true);
    assert_eq!(v["leak"]["can_claim_damages"], true);
    assert_eq!(v["leak"]["can_complain"], true);
    let (_, v) = result(&r, 4);
    assert!(v["body"].as_str().unwrap().contains("Phishing mails every week"));
    has_attribution(&v);
    let (err, v) = result(&r, 5);
    assert!(!err, "{v}");
    assert!(v["note"].as_str().unwrap().contains("Draft only"));
    let (_, v) = result(&r, 6);
    // Nothing was sent: the claim and the complaint are drafts.
    let letters = v["letters"].as_array().unwrap();
    assert!(letters.len() >= 3, "{v}");
    for l in letters.iter().skip(1) {
        assert_eq!(l["status"], "draft", "{l}");
    }
}

#[test]
fn read_only_reads_leaks_but_changes_nothing() {
    let (h, pid) = Home::with_profile();
    h.with_breaches();
    h.run(&["leaks", "check", "--domain", "adobe.com"]).ok();
    let (_, r) = session(
        &h,
        &["--read-only", "--lang", "de"],
        &[
            call(1, "list_leaks", json!({})),
            call(2, "search_breaches", json!({"query": "shop"})),
            call(
                3,
                "check_leaks_by_domain",
                json!({"profile_id": pid, "domains": ["shop.co.uk"]}),
            ),
            call(4, "update_leak", json!({"leak_id": "Adobe", "state": "done"})),
            call(5, "draft_leak_request", json!({"leak_id": "Adobe"})),
            call(6, "draft_leak_damages", json!({"leak_id": "Adobe"})),
        ],
    );
    let (_, v) = result(&r, 1);
    let leak = &v["leaks"][0];
    let id = leak["leak_id"].as_str().unwrap().to_string();
    assert_eq!(leak["data_classes"][0], "E-Mail-Adressen", "labels follow --lang");
    has_attribution(&v);
    let (_, v) = result(&r, 2);
    assert_eq!(v["breaches"][0]["name"], "Shop");
    for id in 3..=6 {
        assert!(err_text(&r, id).contains("--read-only"), "{id}");
    }
    let (_, r) = session(&h, &["--read-only"], &[call(1, "get_leak", json!({"leak_id": id}))]);
    let (_, v) = result(&r, 1);
    assert_eq!(v["leak"]["state"], "open");
    h.run(&["leaks", "list"]).ok().lacks("Shop GmbH");
}
