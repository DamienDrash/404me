//! The app manifest makes every app command require an explicit permission, so
//! only windows with a capability (the main window) can call them. The form
//! assistant window loads remote pages and gets none.

const COMMANDS: &[&str] = &[
    "app_status",
    "discard_draft",
    "init_app",
    "retry_open",
    "list_profiles",
    "save_profile",
    "delete_profile",
    "list_brokers",
    "list_categories",
    "list_authorities",
    "catalog_info",
    "update_catalog",
    "get_mail_config",
    "set_mail_config",
    "test_smtp",
    "create_requests",
    "list_cases",
    "get_case",
    "get_request",
    "sendable_drafts",
    "send_request",
    "send_requests",
    "export_eml",
    "mark_sent_manually",
    "set_status",
    "record_extension",
    "draft_reminder",
    "draft_identity_reply",
    "draft_complaint",
    "mark_complaint_filed",
    "escalate",
    "record_finding",
    "run_search",
    "tick_now",
    "get_notices",
    "ack_notices",
    "export_dossier",
    "attach_file",
    "add_reply_manually",
    "sync_replies",
    "mandate_text",
    "save_text_file",
    "open_form_assistant",
    "close_form_assistant",
    "open_external",
    "open_data_dir",
    "reveal_evidence",
    "get_dashboard",
    "set_outcome",
    "get_recheck_months",
    "set_recheck_months",
];

fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new().app_manifest(tauri_build::AppManifest::new().commands(COMMANDS)),
    )
    .expect("failed to run tauri build script");
}
