use std::sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex};
use std::path::PathBuf;
use rusqlite::Connection;
use tauri::{AppHandle, Manager};
use crate::session_engine::SessionEngine;
use crate::audio::CueAudioPlayer;
use crate::session_events;

pub struct AppState {
    pub connection: Arc<Mutex<Connection>>,
    pub authenticated_user_id: Mutex<Option<String>>,
    pub password_min_length: usize,
    pub media_root: PathBuf,
    pub session_engine: SessionEngine,
    pub cue_player: Arc<CueAudioPlayer>,
    pub shutdown_started: AtomicBool,
}

impl AppState {
    pub fn is_shutting_down(&self) -> bool {
        self.shutdown_started.load(Ordering::Acquire)
    }

    pub fn shutdown(&self, app: &AppHandle) {
        if self.shutdown_started.swap(true, Ordering::AcqRel) {
            return;
        }
        self.session_engine.shutdown();
        crate::dev_log("session cleanup complete");
        if let Ok(connection) = self.connection.lock() {
            let _ = session_events::mark_running_interrupted(&connection);
        }
        self.cue_player.shutdown();
        crate::dev_log("candidate window cleanup complete");
        if let Some(window) = app.get_webview_window("candidate") {
            let _ = window.destroy();
        }
    }
}
