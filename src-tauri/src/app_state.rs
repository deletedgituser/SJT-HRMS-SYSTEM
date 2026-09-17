use std::sync::{Arc, Mutex};
use std::path::PathBuf;
use rusqlite::Connection;
use crate::session_engine::SessionEngine;
use crate::audio::CueAudioPlayer;

pub struct AppState {
    pub connection: Arc<Mutex<Connection>>,
    pub authenticated_user_id: Mutex<Option<String>>,
    pub password_min_length: usize,
    pub media_root: PathBuf,
    pub session_engine: SessionEngine,
    pub cue_player: Arc<CueAudioPlayer>,
}
