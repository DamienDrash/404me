//! End-to-end tests of the `404me` command line: each test runs the real binary
//! against its own temporary data directory. Nothing here sends mail, opens a
//! network connection or touches the OS keychain: sending and syncing are only
//! run without a mail account, searches only on sites that are not cleared (which
//! stop before any request), and `catalog update` / `mail setup` are not run.

mod common;

use common::{ERIKA, Home, REPRESENTED, refs_in, repo_root};

// ---------------------------------------------------------------- basics

#[test]
fn help_and_version() {
    let h = Home::new();
    let out = h.run(&["--help"]);
    out.ok();
    for cmd in [
        "init", "profile", "brokers", "request", "send", "status", "search", "mcp", "catalog",
    ] {
        out.has(cmd);
    }
    out.has("--lang").has("github.com/sponsors");

    let out = h.run(&["--version"]);
    out.ok().has(env!("CARGO_PKG_VERSION"));
    assert!(out.stdout.starts_with("404me "), "{}", out.stdout);
    assert!(out.stdout.contains('('), "release stage is shown: {}", out.stdout);

    h.run(&["request", "--help"])
        .ok()
        .has("--with-access")
        .has("--access-only");
    h.run(&["mcp", "--help"]).ok().has("--read-only");
}

#[test]
fn bad_arguments_are_usage_errors() {
    let h = Home::new();
    // No subcommand, unknown subcommand, unknown flag.
    h.run(&[]).usage_error();
    h.run(&["frobnicate"]).usage_error();
    h.run(&["status", "--bogus"]).usage_error();
    // Values the parser rejects.
    h.run(&["brokers", "--category", "nope"]).usage_error();
    h.run(&["set-status", "404ME-AAAAAA", "not-a-status"]).usage_error();
    h.run(&["extend", "404ME-AAAAAA", "31.12.2026"]).usage_error();
    h.run(&["recheck", "six"]).usage_error();
    h.run(&["mark-sent", "404ME-AAAAAA", "--channel", "pigeon"])
        .usage_error();
    h.run(&["complain", "404ME-AAAAAA", "--reason", "boredom"])
        .usage_error();
    // Missing required arguments.
    h.run(&["show"]).usage_error();
    h.run(&["mandate", "schufa"]).usage_error();
    h.run(&["escalate", "404ME-AAAAAA"]).usage_error();
    // None of this created any data.
    assert!(!h.data().exists());
}

#[test]
fn commands_need_init_first() {
    let h = Home::new();
    for args in [
        &["status"][..],
        &["profile", "list"],
        &["dashboard"],
        &["history"],
        &["tick"],
        &["recheck"],
        &["show", "404ME-AAAAAA"],
    ] {
        h.run(args).fails_with("404me init");
    }
    assert!(!h.data().join("404me.db").exists());
}

#[test]
fn init_is_idempotent_and_uses_the_env_key() {
    let h = Home::new();
    let out = h.run(&["init"]);
    out.ok().has("FOUR04ME_DB_KEY").has("404me profile add");
    assert!(h.data().join("404me.db").exists());
    // Again: same database, still fine.
    h.run(&["init"]).ok();
    h.run(&["status"]).ok().has("0 cases");
}

#[test]
fn bad_or_wrong_database_key_is_refused() {
    let h = Home::new();
    h.run_with(&["init"], |c| {
        c.env("FOUR04ME_DB_KEY", "not hex");
    })
    .fails_with("hex");
    h.run_with(&["init"], |c| {
        c.env("FOUR04ME_DB_KEY", "abcd");
    })
    .fails_with("32 bytes");

    h.init();
    h.import(ERIKA);
    // Another key cannot read the database.
    let out = h.run_with(&["profile", "list"], |c| {
        c.env("FOUR04ME_DB_KEY", "11".repeat(32));
    });
    assert_eq!(out.code, Some(1), "{}", out.stdout);
    assert!(!out.stdout.contains("Erika"));
}

#[test]
fn language_from_flag_env_and_locale() {
    let h = Home::new();
    h.run(&["--lang", "de", "init"]).ok().has("eingerichtet");
    // Global flag after the subcommand.
    h.run(&["init", "--lang", "fr"]).ok().has("configuré");
    // FOUR04ME_LANG.
    h.run_with(&["init"], |c| {
        c.env("FOUR04ME_LANG", "de");
    })
    .ok()
    .has("eingerichtet");
    // The flag wins over the environment.
    h.run_with(&["--lang", "en", "init"], |c| {
        c.env("FOUR04ME_LANG", "de");
    })
    .ok()
    .has("is set up");
    // System locale when nothing else is set; LC_ALL before LANG.
    h.run_with(&["init"], |c| {
        c.env_remove("FOUR04ME_LANG").env("LANG", "de_DE.UTF-8");
    })
    .ok()
    .has("eingerichtet");
    h.run_with(&["init"], |c| {
        c.env_remove("FOUR04ME_LANG")
            .env("LC_ALL", "fr_FR.UTF-8")
            .env("LANG", "de_DE.UTF-8");
    })
    .ok()
    .has("configuré");
    // Unknown languages fall back to English, with a one-line warning on stderr.
    let out = h.run(&["--lang", "xx", "init"]);
    out.ok().has("is set up");
    assert!(
        out.stderr.contains("unsupported language \"xx\" (--lang)")
            && out.stderr.contains("de, en, fr, es, it, ru, bg, tr"),
        "{}",
        out.stderr
    );
    assert_eq!(out.stderr.lines().count(), 1, "{}", out.stderr);
    let out = h.run_with(&["init"], |c| {
        c.env("FOUR04ME_LANG", "klingon");
    });
    out.ok().has("is set up");
    assert!(out.stderr.contains("(FOUR04ME_LANG)"), "{}", out.stderr);
    // Supported languages, also as a locale string, and the system locale: no warning.
    for args in [["--lang", "de_DE.UTF-8"], ["--lang", "EN"]] {
        let out = h.run(&[args[0], args[1], "init"]);
        out.ok();
        assert!(out.stderr.is_empty(), "{}", out.stderr);
    }
    let out = h.run_with(&["init"], |c| {
        c.env_remove("FOUR04ME_LANG").env("LANG", "C");
    });
    out.ok().has("is set up");
    assert!(out.stderr.is_empty(), "{}", out.stderr);
    // A huge value is not echoed in full.
    let long = "x".repeat(5000);
    let out = h.run(&["--lang", &long, "init"]);
    out.ok();
    assert!(out.stderr.len() < 300, "{}", out.stderr.len());
    // Errors are translated too.
    let h2 = Home::new();
    h2.run(&["--lang", "de", "status"]).fails_with("Fehler");
}

// ---------------------------------------------------------------- catalog

#[test]
fn brokers_list_filter_and_show() {
    // Works without a database: the catalog is embedded.
    let h = Home::new();
    let all = h.run(&["brokers"]);
    all.ok().has("acxiom-de").has("schufa").has("Catalog version");

    let credit = h.run(&["brokers", "--category", "credit-agency"]);
    credit.ok().has("schufa").lacks("acxiom-de");

    let search = h.run(&["brokers", "--search", "ACXIOM"]);
    search.ok().has("acxiom-de").lacks("schufa");

    h.run(&["brokers", "--search", "no-such-broker-name"])
        .ok()
        .lacks("schufa")
        .has("Catalog version");

    h.run(&["broker", "schufa", "--yaml"])
        .ok()
        .has("id: schufa")
        .has("jurisdiction: DE");
    // Without --yaml: labelled fields in the user's language, no raw YAML (#37).
    h.run(&["--lang", "de", "broker", "schufa"])
        .ok()
        .has("Niederlassung in der EU")
        .has("Kategorie:")
        .has("Auskunftei")
        .has("--yaml")
        .lacks("jurisdiction:");
    h.run(&["broker", "no-such-broker"]).fails_with("not in the catalog");
    h.run(&["--lang", "de", "brokers", "--category", "credit-agency"])
        .ok()
        .has("Katalog Version");
}

#[test]
fn catalog_validate_and_build() {
    let h = Home::new();
    let catalog = repo_root().join("catalog");
    let out = h.run(&["catalog", "validate", catalog.to_str().unwrap()]);
    out.ok().has("Catalog valid");

    // Build writes a JSON catalog with the same brokers.
    let target = h.dir.path().join("dist").join("catalog.json");
    h.run(&[
        "catalog",
        "build",
        catalog.to_str().unwrap(),
        "--out",
        target.to_str().unwrap(),
    ])
    .ok()
    .has("written");
    let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&target).unwrap()).unwrap();
    let n = json["brokers"].as_array().unwrap().len();
    assert!(out.stdout.contains(&format!("{n} brokers")), "{}", out.stdout);

    // Default directory is ./catalog relative to the working directory.
    h.run(&["catalog", "validate"]).fails_with("Error");

    // A broken catalog: issues are listed and the exit code is 1.
    let bad = h.dir.path().join("bad");
    std::fs::create_dir_all(bad.join("brokers")).unwrap();
    std::fs::write(
        bad.join("brokers").join("Not_Kebab.yaml"),
        "id: Not_Kebab\nname: \"Broken\"\njurisdiction: germany\ncategories: []\ncontacts: {}\n\
         source:\n  url: \"https://broken.example\"\n  retrieved: 2026-01-01\n\
         identity:\n  matching_fields: [name]\nlast_verified: 2026-01-01\n",
    )
    .unwrap();
    std::fs::write(bad.join("VERSION"), "2026.01.01\n").unwrap();
    let out = h.run(&["catalog", "validate", bad.to_str().unwrap()]);
    out.fails_with("problems")
        .has("kebab-case")
        .has("no category")
        .has("contact channel");
    let out2 = h.dir.path().join("out.json");
    h.run(&[
        "catalog",
        "build",
        bad.to_str().unwrap(),
        "--out",
        out2.to_str().unwrap(),
    ])
    .fails_with("Catalog invalid");
    assert!(!out2.exists());
}

// ---------------------------------------------------------------- profiles

#[test]
fn profile_import_list_and_delete() {
    let h = Home::new();
    h.init();
    // No profile yet.
    h.run(&["profile", "list"]).ok().lacks("Erika");
    h.run(&["request", "--broker", "schufa"]).fails_with("No profile yet");

    // One object and an array.
    let erika = h.import(ERIKA);
    assert_eq!(erika.len(), 8);
    let list = format!("[{REPRESENTED}, {}]", ERIKA.replace("Erika", "Erika2"));
    let f = h.file("list.json", list.as_bytes());
    let out = h.run(&["profile", "import", f.to_str().unwrap()]);
    out.ok().has("Max Muster").has("Erika2 Mustermann");

    let out = h.run(&["profile", "list"]);
    out.ok()
        .has(&erika)
        .has("Erika Mustermann")
        .has("DE-NW")
        .has("Verein Beispiel e.V.");

    // Broken input.
    let f = h.file("bad.json", b"{ not json");
    h.run(&["profile", "import", f.to_str().unwrap()]).fails_with("Error");
    let f = h.file("incomplete.json", br#"{"full_name": "No Address"}"#);
    h.run(&["profile", "import", f.to_str().unwrap()]).fails_with("address");
    let missing = h.dir.path().join("missing.json");
    h.run(&["profile", "import", missing.to_str().unwrap()])
        .fails_with("Error");

    // Several profiles: the CLI would have to ask which one; without a terminal it fails.
    let out = h.run(&["request", "--broker", "schufa"]);
    assert_eq!(out.code, Some(1));
    // An id prefix that matches several profiles is ambiguous; an unknown one not found.
    h.run(&["request", "--profile", "", "--broker", "schufa"])
        .fails_with("ambiguous");
    h.run(&["request", "--profile", "zzzzzzzz", "--broker", "schufa"])
        .fails_with("not found");

    // Delete: unknown id; known id needs a confirmation that cannot be given here.
    h.run(&["profile", "delete", "zzzzzzzz"]).fails_with("not found");
    let out = h.run(&["profile", "delete", &erika]);
    assert_eq!(out.code, Some(1));
    h.run(&["profile", "list"]).ok().has(&erika);

    // Interactive add needs a terminal.
    let out = h.run(&["profile", "add"]);
    assert_eq!(out.code, Some(1));
    assert!(out.stdout.is_empty());
}

// ---------------------------------------------------------------- requests and cases

#[test]
fn request_creation_and_its_errors() {
    let (h, pid) = Home::with_profile();
    h.run(&["request"]).fails_with("No brokers selected");

    let out = h.run(&[
        "request",
        "--profile",
        &pid,
        "--broker",
        "schufa",
        "--broker",
        "no-such-broker",
        "--with-access",
    ]);
    out.ok().has("schufa").has("skipped no-such-broker").has("1 drafts");
    let r = out.refs();
    assert_eq!(r.len(), 1);

    // One open case per broker.
    h.run(&["request", "--broker", "schufa"])
        .ok()
        .has(&format!("case {}", r[0]))
        .has("0 drafts");

    // A whole category; schufa is skipped once, not twice although named again.
    let out = h.run(&["request", "--category", "credit-agency", "--broker", "schufa"]);
    out.ok();
    assert_eq!(out.stdout.matches("skipped schufa").count(), 1, "{}", out.stdout);
    let created = out.stdout.lines().filter(|l| l.starts_with("Draft ")).count();
    assert!(created >= 1, "{}", out.stdout);

    // Access only and own grounds for an objection.
    let why = "Ich werde seit Jahren mit Werbung belaestigt.";
    let out = h.run(&[
        "request",
        "--broker",
        "acxiom-de",
        "--access-only",
        "--objection-reasons",
        why,
    ]);
    out.ok().has("acxiom-de");
    let r2 = out.refs();
    h.run(&["show", &r2[0]]).ok().has(&r2[0]).has("access");

    // Status lists every case.
    let status = h.run(&["status"]);
    status.ok().has(&r[0]).has(&r2[0]).has("SCHUFA");
    h.run(&["status", "--profile", &pid]).ok().has(&r[0]);
}

#[test]
fn all_brokers_at_once() {
    let (h, _) = Home::with_profile();
    let out = h.run(&["request", "--all", "--broker", "schufa"]);
    out.ok();
    // Every catalog broker is either drafted or skipped once, schufa not twice.
    let drafted = out.stdout.lines().filter(|l| l.starts_with("Draft ")).count();
    let skipped = out.stdout.lines().filter(|l| l.starts_with("skipped ")).count();
    let total = h.run(&["brokers"]);
    let n: usize = total
        .stdout
        .rsplit("· ")
        .next()
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap()
        .parse()
        .unwrap();
    assert_eq!(drafted + skipped, n, "{}", out.stdout);
    assert_eq!(out.stdout.matches(" schufa ").count(), 1, "{}", out.stdout);
}

#[test]
fn show_draft_send_without_account() {
    let (h, _) = Home::with_profile();
    let r = h.run(&["request", "--broker", "schufa"]).refs().remove(0);

    let show = h.run(&["show", &r]);
    show.ok()
        .has(&format!("{r} · SCHUFA Holding AG · bundle · Draft"))
        .has("To: ")
        .has("Subject: ")
        .has("History:");
    h.run(&["show", "404ME-ZZZZZZ"])
        .fails_with("Not found: Request 404ME-ZZZZZZ");

    // Sending: nothing selected; confirmation needs a terminal; no mail account.
    h.run(&["send"]).fails_with("Nothing to send");
    assert_eq!(h.run(&["send", &r]).code, Some(1));
    // The exit code says that nothing went out (RC/1, M12).
    let out = h.run(&["send", &r, "--yes"]);
    assert_eq!(out.code, Some(1));
    out.has(&format!("not sent {r}")).has("mail setup");
    let out = h.run(&["send", "--all-drafts", "--yes"]);
    assert_eq!(out.code, Some(1));
    out.has(&format!("not sent {r}"));
    // Still a draft.
    h.run(&["show", &r]).ok().has("Draft");

    // Draft as .eml for the user's own mail program.
    let out = h.run(&["draft", &r]);
    out.ok()
        .has("Draft saved")
        .has(&format!("mark-sent {r} --channel draft"));
    let path = out
        .stdout
        .lines()
        .next()
        .unwrap()
        .trim_start_matches("Draft saved: ")
        .trim();
    let eml = std::fs::read_to_string(path).unwrap();
    assert!(eml.contains(&r), "subject carries the reference");
    h.run(&["draft", "404ME-ZZZZZZ"]).fails_with("Not found");

    // Exported for the user's own mail program: no longer among the drafts 404ME sends.
    h.run(&["send", "--all-drafts", "--yes"]).fails_with("Nothing to send");

    h.run(&["mail", "test"]).fails_with("No mail account");
    h.run(&["reply", "sync"]).fails_with("No mail account");
    assert_eq!(h.run(&["mail", "setup"]).code, Some(1));
}

#[test]
fn case_lifecycle_after_manual_sending() {
    let (h, _) = Home::with_profile();
    let r = h.run(&["request", "--broker", "schufa"]).refs().remove(0);

    h.run(&["history"]).ok().has("No history yet");
    h.run(&["dashboard"]).ok().has("Nothing sent yet");

    // Sent by post on a fixed date: deadline one month later.
    h.run(&[
        "mark-sent",
        &r,
        "--channel",
        "letter",
        "--date",
        "2026-01-02",
        "--note",
        "registered mail",
    ])
    .ok()
    .has(&format!("{r} marked as sent"))
    .has("2026-02-02");
    h.run(&["mark-sent", &r, "--channel", "letter"])
        .fails_with("has already been sent");
    h.run(&["show", &r]).ok().has("Deadline: 2026-02-02").has("sent");

    // The broker announces an extension.
    h.run(&["extend", &r, "2026-03-02"]).ok().has("2026-03-02"); // 1 March is a Sunday

    // Follow-up letters are children of the case.
    let rem = h.run(&["remind", &r]);
    rem.ok().has("Reminder");
    let reminder = rem.refs().remove(0);
    assert_ne!(reminder, r);
    h.run(&["show", &r]).ok().has(&format!("→ {reminder} reminder"));

    h.run(&["set-status", &r, "query", "--note", "asked for ID"])
        .ok()
        .has(&format!("{r} → Query"));
    h.run(&["identity-reply", &r]).ok().has("Reply 404ME-");

    // Rejection: a hint instead of a legal assessment.
    h.run(&["set-status", &r, "rejected"])
        .ok()
        .has("Rejected")
        .has(&format!("complain {r} --reason rejected"));
    let c = h.run(&["complain", &r, "--reason", "rejected"]);
    c.ok().has("Complaint").has(&format!("dossier {r}"));
    let complaint = c.refs().remove(0);
    h.run(&["complaint-filed", &r]).fails_with("Not a complaint");
    h.run(&["complaint-filed", &complaint])
        .ok()
        .has(&format!("{r} → Complaint filed"));

    let out = h.run(&["dossier", &complaint]);
    out.ok();
    let zip = std::path::PathBuf::from(out.stdout.trim());
    assert!(zip.exists(), "{}", out.stdout);
    assert_eq!(zip.extension().unwrap(), "zip");

    h.run(&["escalate", &r, "--to", "Verbraucherzentrale"])
        .ok()
        .has("handed over to Verbraucherzentrale");
    h.run(&["outcome", &r, "deleted"]).fails_with("completed case");

    h.run(&["status"]).ok().has("Handed over");
    let d = h.run(&["dashboard"]);
    d.ok().has("Progress: 0 of 1").has("Needs attention: 1").has("SCHUFA");
    let json: serde_json::Value = serde_json::from_str(&h.run(&["dashboard", "--json"]).stdout).unwrap();
    assert_eq!(json["totals"]["contacted"], 1);

    let hist = h.run(&["history"]);
    hist.ok().has("2026-01-02").has("Handed over");
    let limited = h.run(&["history", "--broker", "schufa", "--limit", "2"]);
    assert_eq!(limited.stdout.lines().count(), 2, "{}", limited.stdout);
    h.run(&["history", "--broker", "acxiom-de"]).ok().has("No history yet");

    // Data found again while the case is still open: logged in the case.
    h.run(&["found", "schufa", "--url", "https://people.example/erika"])
        .ok()
        .has(&format!("in case {r}"));
}

/// Follow-up letters claim a sent request ("On … I sent you"): never for a draft.
#[test]
fn no_follow_up_letters_for_an_unsent_draft() {
    let (h, _) = Home::with_profile();
    let r = h.run(&["request", "--broker", "schufa"]).refs().remove(0);
    h.run(&["remind", &r]).fails_with("has not been sent yet");
    h.run(&["identity-reply", &r]).fails_with("has not been sent yet");
    for reason in ["no-response", "rejected", "obstruction", "refound"] {
        h.run(&["complain", &r, "--reason", reason])
            .fails_with("has not been sent yet");
    }
    // Nothing was drafted.
    let show = h.run(&["show", &r]);
    show.ok();
    assert!(!show.stdout.contains("→ 404ME-"), "{}", show.stdout);
    // A finding while only a draft exists is still accepted.
    h.run(&["found", "schufa", "--url", "https://people.example/erika"])
        .ok();

    // Sent today: the deadline runs, so no reminder and no "no response" complaint yet.
    h.run(&["mark-sent", &r, "--channel", "letter"]).ok();
    h.run(&["remind", &r]).fails_with("runs until");
    h.run(&["complain", &r, "--reason", "no-response"])
        .fails_with("runs until");
    // Not rejected: no complaint about a rejection.
    h.run(&["complain", &r, "--reason", "rejected"])
        .fails_with("was not rejected");
    // An identity reply and an obstruction complaint are possible once sent.
    h.run(&["identity-reply", &r]).ok().has("Reply 404ME-");
    h.run(&["complain", &r, "--reason", "obstruction"])
        .ok()
        .has("Complaint");
}

#[test]
fn completed_case_outcome_recheck_and_refound() {
    let (h, pid) = Home::with_profile();
    let r = h.run(&["request", "--broker", "schufa"]).refs().remove(0);
    h.run(&["mark-sent", &r, "--channel", "web-form"]).ok();
    h.run(&["set-status", &r, "completed"]).ok().has("Completed");
    h.run(&["outcome", &r, "no-data"]).ok().has(&format!("{r}: "));
    h.run(&["dashboard", "--profile", &pid]).ok().has("Progress: 1 of 1");
    h.run(&["dashboard", "--profile", "zzzzzzzz"]).fails_with("not found");
    h.run(&["history", "--profile", &pid]).ok().has("SCHUFA");

    h.run(&["recheck"]).ok().has("Search again:");
    h.run(&["recheck", "3"]).ok().has("3 mo.");
    h.run(&["recheck"]).ok().has("3 mo.");
    h.run(&["recheck", "99"]).fails_with("between 1 and 24");
    h.run(&["recheck", "0"]).fails_with("between 1 and 24");

    // Found again after completion: a new request becomes possible.
    h.run(&[
        "found",
        "schufa",
        "--url",
        "https://people.example/erika",
        "--profile",
        &pid,
    ])
    .ok()
    .has("new request is now possible");
    h.run(&["show", &r]).ok().has("Found again");
    let again = h.run(&["request", "--broker", "schufa"]);
    again.ok().has("1 drafts");
    assert_ne!(again.refs()[0], r);
}

#[test]
fn deadlines_are_processed_by_tick() {
    let (h, _) = Home::with_profile();
    h.run(&["tick"])
        .ok()
        .has("Overdue: none")
        .has("Reminders prepared: none");
    let r = h.run(&["request", "--broker", "schufa"]).refs().remove(0);
    h.run(&["mark-sent", &r, "--channel", "letter", "--date", "2025-01-02"])
        .ok();
    let out = h.run(&["tick"]);
    out.ok().has(&format!("Overdue: {r}"));
    // The reminder drafted by tick is a child of the case.
    h.run(&["status"]).ok().has(&r);
    let show = h.run(&["show", &r]);
    show.ok();
    assert!(refs_in(&show.stdout).len() >= 2 || out.stdout.contains("Reminders prepared: none"));
}

#[test]
fn evidence_replies_and_attachments() {
    let (h, _) = Home::with_profile();
    let r = h.run(&["request", "--broker", "schufa"]).refs().remove(0);
    h.run(&["mark-sent", &r, "--channel", "draft"]).ok();

    let shot = h.file("screenshot.png", b"\x89PNG fake image");
    let out = h.run(&["attach", &r, shot.to_str().unwrap()]);
    out.ok().has("Evidence saved (SHA-256 ");
    let hash = out
        .stdout
        .split("SHA-256 ")
        .nth(1)
        .unwrap()
        .trim_end_matches([')', '\n']);
    assert_eq!(hash.len(), 16);
    assert!(hash.chars().all(|c| c.is_ascii_hexdigit()));
    h.run(&["attach", "404ME-ZZZZZZ", shot.to_str().unwrap()])
        .fails_with("Not found");
    let missing = h.dir.path().join("missing.png");
    h.run(&["attach", &r, missing.to_str().unwrap()]).fails_with("Error");

    let eml = format!(
        "From: datenschutz@schufa.de\r\nTo: erika@example.org\r\nSubject: Re: {r}\r\n\
         Date: Mon, 5 Jan 2026 10:00:00 +0000\r\nMessage-ID: <reply-1@schufa.de>\r\n\r\n\
         Wir haben Ihre Daten geloescht.\r\n"
    );
    let f = h.file("reply.eml", eml.as_bytes());
    h.run(&["reply", "add", &r, f.to_str().unwrap()])
        .ok()
        .has("Reply saved. Suggestion:");
    h.run(&["reply", "add", "404ME-ZZZZZZ", f.to_str().unwrap()])
        .fails_with("Not found");
}

#[test]
fn mandate_only_for_represented_profiles() {
    let h = Home::new();
    h.init();
    let erika = h.import(ERIKA);
    let max = h.import(REPRESENTED);
    h.run(&["mandate", "schufa", "--profile", &erika, "--valid-until", "2099-01-01"])
        .fails_with("no representative");
    let out = h.run(&[
        "mandate",
        "schufa",
        "--profile",
        &max,
        "--valid-until",
        "2099-01-01",
        "--with-access",
    ]);
    out.ok().has("Max Muster").has("Verein Beispiel e.V.").has("2099");
    h.run(&[
        "mandate",
        "no-such-broker",
        "--profile",
        &max,
        "--valid-until",
        "2099-01-01",
    ])
    .fails_with("broker");
}

// ---------------------------------------------------------------- search

#[test]
fn search_sites_allow_and_revoke() {
    let (h, pid) = Home::with_profile();
    let sites = h.run(&["search", "--sites"]);
    sites
        .ok()
        .has("on (cleared)")
        .has("off (terms forbid it or are unclear)");
    // Pick one cleared and one blocked site from the catalog, whatever they are.
    let site = |state: &str| {
        sites
            .stdout
            .lines()
            .find(|l| l.ends_with(state))
            .map(|l| l.split_whitespace().next().unwrap().to_string())
            .unwrap()
    };
    let cleared = site("on (cleared)");
    let blocked = site("off (terms forbid it or are unclear)");

    h.run(&["search", "--allow", &cleared]).ok().has("already cleared");
    h.run(&["search", "--allow", "no-such-broker"])
        .fails_with("not in the catalog");
    // Switching on a blocked site needs a confirmation; without a terminal nothing changes.
    assert_eq!(h.run(&["search", "--allow", &blocked]).code, Some(1));
    let line = |out: &common::Out| {
        out.stdout
            .lines()
            .find(|l| l.starts_with(&format!("{blocked} ")))
            .unwrap()
            .to_string()
    };
    assert!(line(&h.run(&["search", "--sites"])).ends_with("off (terms forbid it or are unclear)"));

    h.run(&["search", "--revoke", &blocked]).ok().has("switched off");
    h.run(&["search", "--revoke", "acxiom-de"]).fails_with("Error");

    // A blocked site is never queried (no network); a second try is rate limited.
    h.run(&["search", "--profile", &pid, "--broker", &blocked])
        .ok()
        .has(&format!("{blocked}: NotAllowed"));
    h.run(&["search", "--broker", &blocked]).ok().has("rate limit");
    h.run(&["search", "--broker", "no-such-broker"])
        .ok()
        .has("no-such-broker: not found");
}

#[test]
fn search_needs_a_profile() {
    let h = Home::new();
    h.init();
    h.run(&["search", "--broker", "radaris"]).fails_with("No profile yet");
    h.run(&["found", "schufa", "--url", "https://x.example"])
        .fails_with("No profile yet");
}

// ---------------------------------------------------------------- data leaks

/// Id of the first leak `leaks list --json` shows.
fn leak_id(h: &Home) -> String {
    let v: serde_json::Value = serde_json::from_str(&h.run(&["leaks", "list", "--json"]).ok().stdout).unwrap();
    v["leaks"][0]["leak"]["id"].as_str().unwrap().to_string()
}

const ATTRIBUTION: &str = "Have I Been Pwned (https://haveibeenpwned.com), licensed CC BY 4.0";

#[test]
fn leaks_need_the_list_and_a_way_to_search() {
    let (h, _) = Home::with_profile();
    h.run(&["leaks", "search", "adobe"]).fails_with("leaks update");
    h.run(&["leaks", "check", "--domain", "adobe.com"])
        .fails_with("leaks update");
    h.run(&["leaks", "list"]).ok().has("No leaks recorded");
    h.with_breaches();
    h.run(&["leaks", "check"]).fails_with("--domain");
    // HIBP: nothing is sent without consent (and no keychain is read before it).
    h.run(&["leaks", "check", "--hibp"]).fails_with("agree to that first");
    // Mailbox: needs the mail account.
    h.run(&["leaks", "check", "--mailbox"]).fails_with("No mail account");
    // The key is only stored after an explicit yes on a terminal.
    let out = h.run(&["leaks", "hibp-key"]);
    assert_eq!(out.code, Some(1), "{}", out.stderr);
    out.has("Australia").has("haveibeenpwned.com/API/Key");
    // Usage errors.
    h.run(&["leaks", "state", "x", "gone"]).usage_error();
    h.run(&["leaks", "damages", "x", "--amount", "-5"]).usage_error();
    h.run(&["leaks", "step", "x"]).usage_error();
    h.run(&["leaks", "controller", "x"]).usage_error();
}

#[test]
fn free_leak_checks_from_the_command_line() {
    let (h, pid) = Home::with_profile();
    h.with_breaches();
    // Nothing is sent without the person's own steps.
    h.run(&["leaks", "check", "--xon"]).fails_with("agree to that first");
    h.run(&["leaks", "check", "--results"]).fails_with("No mail account");
    let out = h.run(&["leaks", "xon"]);
    assert_eq!(out.code, Some(1), "consent needs a terminal: {}", out.stderr);
    out.has("India").has("plain text").has("xposedornot.com/privacy");
    // The checker is opened by the person; 404ME only names the page.
    h.run(&["leaks", "service", "hpi", "--profile", &pid])
        .ok()
        .has("https://ilc.hpi.de/")
        .has("submit the form yourself")
        .has("erika@example.org")
        .has("leaks check --results");
    h.run(&["leaks", "service", "bonn"]).ok().has("leakchecker.uni-bonn.de");
    h.run(&["leaks", "results"])
        .ok()
        .has("No results of the free checks yet");
    // Leaks copied from HIBP's free search.
    let f = h.file(
        "hibp.txt",
        "Oh no — pwned!\nAdobe: In October 2013 …\nShop GmbH: In 2024 …\n".as_bytes(),
    );
    h.run(&[
        "leaks",
        "import",
        f.to_str().unwrap(),
        "--email",
        "other@example.org",
        "--yes",
    ])
    .fails_with("this person's email addresses");
    h.run(&[
        "leaks",
        "import",
        f.to_str().unwrap(),
        "--email",
        "erika@example.org",
        "--yes",
    ])
    .ok()
    .has("Adobe")
    .has("Shop GmbH")
    .has("2 leak(s) recorded, 0 already known");
    h.run(&["leaks", "list"]).ok().has("Adobe");
    let v: serde_json::Value = serde_json::from_str(&h.run(&["leaks", "list", "--json"]).ok().stdout).unwrap();
    assert!(
        v["leaks"]
            .as_array()
            .unwrap()
            .iter()
            .all(|l| l["leak"]["source"] == "hibp_web")
    );
    let none = h.file("none.txt", b"nothing to see");
    h.run(&[
        "leaks",
        "import",
        none.to_str().unwrap(),
        "--email",
        "erika@example.org",
    ])
    .ok()
    .has("No leak from the leak list");
    h.run(&["leaks", "service", "nope"]).usage_error();
}

#[test]
fn leaks_search_on_the_device() {
    let (h, _) = Home::with_profile();
    h.with_breaches();
    h.run(&["leaks", "search", "ADOBE"])
        .ok()
        .has("Adobe  (Adobe)  2013-10-04  adobe.com")
        .has("Email addresses, Password hints")
        .has(ATTRIBUTION);
    h.run(&["leaks", "search", "co.uk"]).ok().has("Shop GmbH");
    h.run(&["leaks", "search", "collection"])
        .ok()
        .has("Spam list")
        .has("Not verified");
    h.run(&["leaks", "search", "nothing-like-this"])
        .ok()
        .has("No leak matches")
        .has(ATTRIBUTION);
    let v: serde_json::Value =
        serde_json::from_str(&h.run(&["leaks", "search", "o", "--limit", "1", "--json"]).ok().stdout).unwrap();
    assert_eq!(v["breaches"].as_array().unwrap().len(), 1);
    assert_eq!(v["breaches"][0]["Name"], "Shop", "newest first");
    assert!(v["attribution"].as_str().unwrap().contains("CC BY 4.0"));
    // Labels in the chosen language.
    h.run(&["--lang", "de", "leaks", "search", "adobe"])
        .ok()
        .has("Was geleakt wurde: E-Mail-Adressen");
}

#[test]
fn leaks_check_list_show_and_steps() {
    let (h, pid) = Home::with_profile();
    h.with_breaches();
    h.run(&[
        "leaks",
        "check",
        "--profile",
        &pid,
        "--domain",
        "https://www.adobe.com/account",
        "--domain",
        "erika@mail.shop.co.uk",
        "--domain",
        "collection.example",
    ])
    .ok()
    .has("New: Adobe – You named this service")
    .has("New: Shop GmbH")
    .lacks("Collection")
    .has(ATTRIBUTION);
    h.run(&["leaks", "check", "--domain", "adobe.com"])
        .ok()
        .has("No new leaks")
        .has("1 leak(s) were already known");
    let json: serde_json::Value = serde_json::from_str(
        &h.run(&["leaks", "check", "--domain", "adobe.com", "--json"])
            .ok()
            .stdout,
    )
    .unwrap();
    assert_eq!(json["known"], 1);
    assert!(json["attribution"].is_string());

    let list = h.run(&["leaks", "list", "--profile", &pid]);
    list.ok()
        .has("Adobe")
        .has("Shop GmbH")
        .has("You named this service")
        .has("2 leak(s).")
        .has(ATTRIBUTION);
    // Newest leak first.
    assert!(list.stdout.find("Shop GmbH").unwrap() < list.stdout.find("Adobe").unwrap());

    // A leak by its name, its id or the first characters of the id.
    let v: serde_json::Value = serde_json::from_str(&h.run(&["leaks", "show", "adobe", "--json"]).ok().stdout).unwrap();
    let id = v["leak"]["id"].as_str().unwrap().to_string();
    assert_eq!(v["leak"]["confirmed"], false);
    assert!(v["attribution"].as_str().unwrap().contains("CC BY 4.0"));
    h.run(&["leaks", "show", &id[..8]])
        .ok()
        .has("153 million Adobe accounts")
        .has("What leaked: Email addresses")
        .has("[ ] Change the password for this service (change-password)")
        .has("Set a new, unique password")
        .has("Your rights")
        .has("Not entered yet")
        .has(&format!("leaks request {}", &id[..8]))
        .has("https://haveibeenpwned.com/Breach/Adobe")
        .has(ATTRIBUTION);
    h.run(&["leaks", "show", "zzzz"]).fails_with("No leak zzzz");
    h.run(&["leaks", "show", ""]).fails_with("more than one leak");

    h.run(&["leaks", "step", &id, "change-password"])
        .ok()
        .has("Done: Change the password");
    h.run(&["leaks", "show", &id])
        .ok()
        .has("[x] Change the password for this service");
    h.run(&["leaks", "step", &id, "change-password", "--undo"])
        .ok()
        .has("Open again");
    h.run(&["leaks", "step", &id, "credit-report"])
        .fails_with("not a step for this leak");

    h.run(&["leaks", "state", &id, "dismissed"])
        .ok()
        .has("Adobe: Not relevant");
    h.run(&["leaks", "list"]).ok().has("Not relevant");
    h.run(&["leaks", "state", &id, "open"]).ok().has("Adobe: Open");
}

#[test]
fn leaks_letters_damages_and_complaint() {
    let (h, _) = Home::with_profile();
    h.with_breaches();
    h.run(&["leaks", "check", "--domain", "adobe.com"]).ok();
    let id = leak_id(&h);

    // Whom to write to comes first.
    h.run(&["leaks", "request", &id]).fails_with("whom to write to");
    h.run(&["leaks", "controller", &id, "--name", "Adobe Ireland"])
        .fails_with("an email address or a postal address");
    h.run(&[
        "leaks",
        "controller",
        &id,
        "--name",
        "Adobe Ireland",
        "--email",
        "no-at-sign",
    ])
    .fails_with("not valid");
    h.run(&[
        "leaks",
        "controller",
        &id,
        "--name",
        "Adobe Systems Software Ireland Ltd",
        "--email",
        "privacy@adobe.example",
        "--country",
        "ie",
    ])
    .ok()
    .has("Adobe Systems Software Ireland Ltd (privacy@adobe.example)");

    let out = h.run(&["leaks", "request", &id, "--erase"]);
    out.ok()
        .has("Access request 404ME-")
        .has("to Adobe Systems Software Ireland Ltd")
        .has("404me send 404ME-");
    let r = out.refs().remove(0);
    // A second request while the first is open is refused.
    h.run(&["leaks", "request", &id]).fails_with("Error");
    // Cases about leaks show the company's name.
    h.run(&["show", &r])
        .ok()
        .has("Adobe Systems Software Ireland Ltd")
        .has("privacy@adobe.example");
    h.run(&["status"]).ok().has("Adobe Systems");
    h.run(&["leaks", "show", &id])
        .ok()
        .has(&format!("{r} · Draft"))
        .has("A compensation claim becomes possible");

    // Damages: not before the request was sent, not while unconfirmed.
    h.run(&["leaks", "damages", &id]).fails_with("has not been sent yet");
    h.run(&["mark-sent", &r, "--channel", "letter", "--date", "2025-01-02"])
        .ok();
    h.run(&["leaks", "damages", &id]).fails_with("confirm it first");
    h.run(&["complain", &r, "--reason", "breach"])
        .fails_with("confirm it first");
    h.run(&["leaks", "show", &id])
        .ok()
        .has("[x] Ask the company what happened to your data");

    h.run(&["leaks", "confirm", &id])
        .ok()
        .has("your data were in the leak Adobe");
    h.run(&["leaks", "show", &id])
        .ok()
        .has(&format!("leaks damages {}", &id[..8]))
        .has(&format!("complain {r} --reason breach"));
    h.run(&["leaks", "damages", &id, "--amount", "0"])
        .fails_with("more than 0");
    let d = h.run(&[
        "leaks",
        "damages",
        &id,
        "--amount",
        "500",
        "--impact",
        "Since the leak I get phishing mails every week.",
    ]);
    d.ok()
        .has("Compensation claim 404ME-")
        .has("Adobe Systems Software Ireland Ltd");
    let claim = d.refs().remove(0);
    h.run(&["show", &claim])
        .ok()
        .has("phishing mails every week")
        .has("500");

    let c = h.run(&["complain", &r, "--reason", "breach"]);
    c.ok().has("Complaint");
}

#[test]
fn leak_damages_are_refused_for_someone_else() {
    let h = Home::new();
    h.init();
    h.import(REPRESENTED);
    h.with_breaches();
    h.run(&["leaks", "check", "--domain", "adobe.com"]).ok();
    let id = leak_id(&h);
    h.run(&[
        "leaks",
        "controller",
        &id,
        "--name",
        "Adobe Ireland",
        "--postal",
        "4-6 Riverwalk, Dublin",
    ])
    .ok();
    let r = h.run(&["leaks", "request", &id]).refs().remove(0);
    h.run(&["mark-sent", &r, "--channel", "letter"]).ok();
    h.run(&["leaks", "confirm", &id]).ok();
    h.run(&["leaks", "damages", &id]).fails_with("legal service");
}

/// Findings of the internal test round B2/1 (2026-12-03).
#[test]
fn test_round_findings_stay_fixed() {
    let (h, pid) = Home::with_profile();

    // P1: a German profile without federal state is refused, so a complaint never
    // goes to another state's authority.
    let f = h.file(
        "no-region.json",
        br#"{"full_name":"Max Muster","address":"Weg 2, 10117 Berlin","country":"DE","language":"de"}"#,
    );
    h.run(&["profile", "import", f.to_str().unwrap()])
        .fails_with("federal state or region");

    // P6: a mistyped broker id fails instead of "0 drafts" with success.
    let out = h.run(&["request", "--profile", &pid, "--broker", "no-such-broker"]);
    assert_eq!(out.code, Some(1), "stdout:\n{}", out.stdout);
    assert!(out.stdout.contains("skipped no-such-broker"), "{}", out.stdout);

    let out = h.run(&["request", "--profile", &pid, "--broker", "schufa"]);
    out.ok();
    let r = out.refs().remove(0);

    // P3: a send date in the future is refused, the case stays a draft.
    h.run(&["mark-sent", &r, "--channel", "letter", "--date", "2099-01-01"])
        .fails_with("future");
    h.run(&["mark-sent", &r, "--channel", "letter", "--date", "2026-01-02"])
        .ok()
        .has("2026-02-02");

    // P8: an extension must end after the deadline.
    h.run(&["extend", &r, "2026-01-15"]).fails_with("after the deadline");
    h.run(&["extend", &r, "2026-03-02"]).ok().has("2026-03-02"); // 1 March is a Sunday
}

#[test]
fn cli_polish_findings_stay_fixed() {
    // Issue #37 (B2 round 1, low findings).
    let h = Home::new();
    h.init();

    // Core errors read in the user's language.
    h.run(&["--lang", "de", "show", "404ME-ZZZZZZ"])
        .fails_with("Nicht gefunden: Anfrage 404ME-ZZZZZZ");
    h.run(&["--lang", "fr", "show", "404ME-ZZZZZZ"])
        .fails_with("Demande 404ME-ZZZZZZ");
    // A prompt without a terminal says what to do instead of "not a terminal".
    let out = h.run(&["--lang", "de", "mail", "setup"]);
    out.fails_with("Terminal");
    assert!(!out.stderr.contains("not a terminal"), "{}", out.stderr);
    let max = h.import(REPRESENTED);

    // A mandate cannot end in the past, and the recipient is named once.
    h.run(&["mandate", "schufa", "--profile", &max, "--valid-until", "2020-01-01"])
        .fails_with("past");
    let out = h.run(&["mandate", "schufa", "--profile", &max, "--valid-until", "2099-01-01"]);
    out.ok();
    assert_eq!(out.stdout.matches("SCHUFA Holding AG").count(), 1, "{}", out.stdout);

    // An unknown status lists the valid ones.
    let out = h.run(&["set-status", "X", "foo"]);
    out.usage_error();
    assert!(out.stderr.contains("complaint_filed"), "{}", out.stderr);

    // An empty search says so instead of printing an empty table.
    h.run(&["brokers", "--search", "zzzz-no-such-name"])
        .ok()
        .has("No broker matches");

    // Escalating needs someone to hand over to.
    let out = h.run(&["request", "--profile", &max, "--broker", "schufa"]);
    out.ok();
    let r = out.refs().remove(0);
    h.run(&["escalate", &r, "--to", "  "]).fails_with("takes the case over");

    // A second profile without a terminal: name the flag instead of "not a terminal".
    h.import(ERIKA);
    h.run(&["request", "--broker", "schufa"]).fails_with("--profile");

    // The dashboard of several people says whose row it is.
    h.run(&["dashboard"]).ok().has("Person").has("Max Muster");
}

/// Letter and web-form cases are exported as text, and the hint after `request`
/// names the way each draft goes out (#36).
#[test]
fn letter_cases_export_as_text() {
    let (h, pid) = Home::with_profile();
    let out = h.run(&["request", "--profile", &pid, "--broker", "arnold-demmerer"]);
    out.ok().has("By letter or web form (1)").lacks("send --all-drafts");
    let r = out.refs().remove(0);
    let out = h.run(&["draft", &r]);
    out.ok().has(".txt").has("--channel letter");
    let path = out
        .stdout
        .lines()
        .next()
        .unwrap()
        .split(": ")
        .nth(1)
        .unwrap()
        .trim()
        .to_string();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains(&r), "{text}");
}
