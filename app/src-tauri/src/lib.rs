//! 404ME desktop app: thin Tauri layer over `four04me-core`.
//!
//! Every legal rule lives in the core `Engine`; the commands here only translate
//! between JSON and the engine API and never bypass it.

mod commands;
mod state;

use std::time::Duration;

use tauri::Manager;

use crate::state::{Boot, Db, NoticeState};

/// How often deadlines are processed while the app is running.
const TICK_INTERVAL: Duration = Duration::from_secs(60 * 60);

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(Db::default())
        .manage(NoticeState::default())
        .manage(Boot::default())
        .setup(|app| {
            state::open_existing(app.handle());
            // Deadline processing: once at start, then every hour.
            let handle = app.handle().clone();
            std::thread::Builder::new().name("404me-tick".into()).spawn(move || {
                loop {
                    state::run_tick(&handle);
                    std::thread::sleep(TICK_INTERVAL);
                }
            })?;
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.set_title("404ME");
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_status,
            commands::init_app,
            commands::retry_open,
            commands::list_profiles,
            commands::save_profile,
            commands::delete_profile,
            commands::list_brokers,
            commands::list_categories,
            commands::list_authorities,
            commands::catalog_info,
            commands::update_catalog,
            commands::get_mail_config,
            commands::set_mail_config,
            commands::test_smtp,
            commands::create_requests,
            commands::list_cases,
            commands::get_case,
            commands::get_request,
            commands::sendable_drafts,
            commands::send_request,
            commands::send_requests,
            commands::export_eml,
            commands::mark_sent_manually,
            commands::set_status,
            commands::record_extension,
            commands::draft_reminder,
            commands::draft_identity_reply,
            commands::draft_complaint,
            commands::mark_complaint_filed,
            commands::escalate,
            commands::record_finding,
            commands::run_search,
            commands::tick_now,
            commands::get_notices,
            commands::ack_notices,
            commands::export_dossier,
            commands::attach_file,
            commands::add_reply_manually,
            commands::sync_replies,
            commands::mandate_text,
            commands::save_text_file,
            commands::open_form_assistant,
            commands::close_form_assistant,
            commands::open_external,
            commands::open_data_dir,
            commands::reveal_evidence,
            commands::discard_draft,
            commands::get_dashboard,
            commands::set_outcome,
            commands::get_recheck_months,
            commands::set_recheck_months,
            commands::search_sites,
            commands::set_search_opt_in,
            commands::breach_list_info,
            commands::update_breach_list,
            commands::list_leaks,
            commands::get_leak,
            commands::check_leaks_by_domain,
            commands::scan_mailbox_leaks,
            commands::check_leaks_hibp,
            commands::set_hibp_key,
            commands::leak_search_status,
            commands::open_leak_service,
            commands::pick_up_leak_results,
            commands::leak_import_preview,
            commands::import_leaks,
            commands::set_xon_consent,
            commands::check_leaks_xon,
            commands::check_password,
            commands::remove_hibp_key,
            commands::set_leak_step,
            commands::set_leak_state,
            commands::confirm_leak,
            commands::set_leak_controller,
            commands::draft_leak_request,
            commands::draft_leak_damages,
        ])
        .run(tauri::generate_context!())
        .expect("error while running 404ME");
}

#[cfg(test)]
mod tests {
    /// Every registered command must be in the app manifest (build.rs) and
    /// allowed for the main window – otherwise the UI gets "not allowed" at
    /// runtime, which no compile step catches.
    #[test]
    fn every_command_is_permitted() {
        let lib = include_str!("lib.rs");
        let start = lib.find("generate_handler![").expect("handler list");
        let end = start + lib[start..].find(']').expect("end of handler list");
        let handlers: Vec<&str> = lib[start..end]
            .split("commands::")
            .skip(1)
            .map(|s| s.trim_end_matches(|c: char| c == ',' || c.is_whitespace()))
            .collect();
        assert!(handlers.len() > 40, "{handlers:?}");
        let build = include_str!("../build.rs");
        let caps = include_str!("../capabilities/main.json");
        for h in handlers {
            assert!(build.contains(&format!("\"{h}\"")), "{h} missing in build.rs COMMANDS");
            let perm = format!("\"allow-{}\"", h.replace('_', "-"));
            assert!(caps.contains(&perm), "{perm} missing in capabilities/main.json");
        }
    }
}
