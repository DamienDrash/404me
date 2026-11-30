//! Shared app state: the engine, the startup result and deadline notices.

use std::sync::{Mutex, MutexGuard};

use chrono::{DateTime, Utc};
use four04me_core::Engine;
use four04me_core::engine::TickReport;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

/// The engine is opened lazily (onboarding) and guarded by a mutex because the
/// SQLite connection must not be used from two threads at once.
#[derive(Default)]
pub struct Db(pub Mutex<Option<Engine>>);

/// Error from opening existing data at startup (e.g. keychain access denied).
#[derive(Default)]
pub struct Boot(pub Mutex<Option<String>>);

/// What the deadline automaton did since the user last looked.
#[derive(Debug, Default, Clone, Serialize)]
pub struct Notices {
    pub overdue: Vec<String>,
    pub reminders: Vec<String>,
    pub complaints: Vec<String>,
    pub authority_silent: Vec<String>,
    /// Removed / not listed brokers to search again.
    pub recheck: Vec<String>,
    pub last_tick: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
}

impl Notices {
    pub fn count(&self) -> usize {
        self.reminders.len() + self.complaints.len() + self.authority_silent.len() + self.recheck.len()
    }
    fn merge(&mut self, r: TickReport) {
        fn add(into: &mut Vec<String>, from: Vec<String>) {
            for x in from {
                if !into.contains(&x) {
                    into.push(x);
                }
            }
        }
        add(&mut self.overdue, r.overdue);
        add(&mut self.reminders, r.reminders_drafted);
        add(&mut self.complaints, r.complaints_drafted);
        add(&mut self.authority_silent, r.authority_silent);
        add(&mut self.recheck, r.recheck_due);
    }
}

#[derive(Default)]
pub struct NoticeState(pub Mutex<Notices>);

/// Lock ignoring poisoning: a panic in one command must not brick the app.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

/// Try to open existing data at startup. Missing data means onboarding.
pub fn open_existing(app: &AppHandle) {
    let exists = four04me_core::paths::Paths::resolve()
        .map(|p| p.db().exists())
        .unwrap_or(false);
    if !exists {
        return;
    }
    match Engine::open_default(false) {
        Ok(e) => {
            *lock(&app.state::<Db>().0) = Some(e);
            *lock(&app.state::<Boot>().0) = None;
        }
        Err(e) => *lock(&app.state::<Boot>().0) = Some(e.to_string()),
    }
}

/// Process deadlines once and notify the UI.
pub fn run_tick(app: &AppHandle) -> Option<TickReport> {
    let result = {
        let db = app.state::<Db>();
        let guard = lock(&db.0);
        guard.as_ref().map(|e| e.tick(Utc::now()))
    };
    let result = result?;
    let notices = {
        let ns = app.state::<NoticeState>();
        let mut n = lock(&ns.0);
        n.last_tick = Some(Utc::now());
        let report = match result {
            Ok(r) => {
                n.last_error = None;
                n.merge(r.clone());
                Some(r)
            }
            Err(e) => {
                n.last_error = Some(e.to_string());
                None
            }
        };
        (n.clone(), report)
    };
    publish(app, &notices.0);
    notices.1
}

/// Send notices to the UI and mirror the count on the dock/taskbar badge.
pub fn publish(app: &AppHandle, n: &Notices) {
    let _ = app.emit("notices", n);
    if let Some(w) = app.get_webview_window("main") {
        let count = n.count();
        let _ = w.set_badge_count(if count == 0 { None } else { Some(count as i64) });
    }
}
