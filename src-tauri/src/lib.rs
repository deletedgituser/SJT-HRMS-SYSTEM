mod app_state;
mod audio;
mod commands;
mod db;
mod errors;
mod security;
mod media;
mod presentation_assets;
mod session_engine;
mod session_events;
mod session_playback;

use std::fs;
use tauri::{Manager, RunEvent, WindowEvent};
use app_state::AppState;
use db::{connection, migrations};
use errors::{AppError, ErrorCode};

pub(crate) fn dev_log(message: &str) {
    if cfg!(debug_assertions) {
        println!("[cas-dev] {message}");
    }
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            dev_log("CAS starting");
            dev_log("Resolving application data directory");
            let data_dir = app.path().app_data_dir().map_err(|_| AppError::new(ErrorCode::InitializationError))?;
            fs::create_dir_all(&data_dir).map_err(|_| AppError::new(ErrorCode::InitializationError))?;
            dev_log("Opening local database");
            let database = data_dir.join("sjt.sqlite3");
            let connection = connection::open(&database).map_err(|_| AppError::new(ErrorCode::InitializationError))?;
            dev_log("Applying database schema");
            migrations::apply(&connection).map_err(|_| AppError::new(ErrorCode::InitializationError))?;
            session_events::mark_running_interrupted(&connection).map_err(|_| AppError::new(ErrorCode::InitializationError))?;
            let media_root = data_dir.join("media");
            fs::create_dir_all(&media_root).map_err(|_| AppError::new(ErrorCode::InitializationError))?;
            dev_log("Preparing managed media directory");
            let connection = std::sync::Arc::new(std::sync::Mutex::new(connection));
            dev_log("Starting native cue player");
            let cue_player = audio::CueAudioPlayer::new(connection.clone(), media_root.clone());
            app.manage(AppState { connection: connection.clone(), authenticated_user_id: std::sync::Mutex::new(None), password_min_length: 12, media_root, cue_player: cue_player.clone(), session_engine: session_engine::SessionEngine::new(app.handle().clone(), connection, cue_player), shutdown_started: std::sync::atomic::AtomicBool::new(false) });
            dev_log("CAS ready");
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "main" && matches!(event, WindowEvent::CloseRequested { .. }) {
                if let Some(state) = window.app_handle().try_state::<AppState>() {
                    if !state.is_shutting_down() { dev_log("shutdown requested"); }
                    state.shutdown(&window.app_handle());
                    dev_log("CAS stopped");
                }
            } else if window.label() == "candidate" {
                match event {
                    WindowEvent::CloseRequested { api, .. } => {
                        if let Some(state) = window.app_handle().try_state::<AppState>() {
                            if state.is_shutting_down() { return; }
                        }
                        api.prevent_close();
                        let _ = window.hide();
                        if let Some(state) = window.app_handle().try_state::<AppState>() {
                            if let Some(snapshot) = state.session_engine.close_candidate_window() {
                                if let Some(session_id) = snapshot.session_id {
                                    if let Ok(connection) = state.connection.lock() {
                                        let _ = session_events::append(&connection, &session_id, "CANDIDATE_WINDOW_CLOSED", None, serde_json::json!({"status": snapshot.status}));
                                    }
                                }
                            }
                        }
                    }
                    WindowEvent::Destroyed => {
                        if let Some(state) = window.app_handle().try_state::<AppState>() {
                            if state.is_shutting_down() { return; }
                            if let Some(snapshot) = state.session_engine.close_candidate_window() {
                                if let Some(session_id) = snapshot.session_id {
                                    if let Ok(connection) = state.connection.lock() {
                                        let _ = session_events::append(&connection, &session_id, "CANDIDATE_WINDOW_CLOSED", None, serde_json::json!({"status": snapshot.status}));
                                    }
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
        })
        .register_uri_scheme_protocol("sjt-media", move |context, request| {
            let state = context.app_handle().state::<AppState>();
            media::protocol::handle(request, &state)
        })
        .invoke_handler(tauri::generate_handler![
            commands::auth::get_app_status,
            commands::auth::create_initial_account,
            commands::auth::login,
            commands::auth::logout,
            commands::auth::get_current_user,
            commands::account::update_account,
            commands::account::change_password
            ,commands::assessments::list_assessments,
            commands::assessments::get_assessment,
            commands::assessments::create_assessment,
            commands::assessments::update_assessment,
            commands::assessments::duplicate_assessment,
            commands::assessments::delete_assessment,
            commands::assessments::archive_assessment,
            commands::assessments::list_stages,
            commands::assessments::create_stage,
            commands::assessments::create_video_stages,
            commands::assessments::update_stage,
            commands::assessments::delete_stage,
            commands::assessments::reorder_stages,
            commands::media::get_media_root,
            commands::media::scan_media_folder,
            commands::media::import_media,
            commands::media::list_media,
            commands::media::get_media,
            commands::media::get_media_asset_url,
            commands::media::get_builtin_presentation_video_url,
            commands::cue_audio::list_cue_audio,
            commands::cue_audio::import_cue_audio,
            commands::cue_audio::remove_cue_audio,
            commands::cue_audio::get_cue_audio_url,
            commands::cue_audio::get_cue_audio_bytes,
            commands::media::save_media_thumbnail,
            commands::media::remove_media,
            commands::sessions::list_sessions,
            commands::sessions::delete_session,
            commands::sessions::delete_all_session_history,
            commands::sessions::get_session_events,
            commands::sessions::start_session,
            commands::sessions::discard_prepared_session,
            commands::sessions::start_presentation,
            commands::sessions::start_current_stage,
            commands::sessions::get_session_snapshot,
            commands::sessions::next_stage,
            commands::sessions::previous_stage,
            commands::sessions::go_to_stage,
            commands::sessions::replay_stage,
            commands::sessions::pause,
            commands::sessions::resume,
            commands::sessions::start_response,
            commands::sessions::end_response,
            commands::sessions::report_media_position,
            commands::sessions::report_media_ended,
            commands::sessions::complete_session,
            commands::sessions::end_session,
            commands::sessions::restart_session,
            commands::sessions::list_displays,
            commands::sessions::open_candidate_window
            ,commands::sessions::candidate_display_ready
            ,commands::sessions::focus_candidate_window
            ,commands::sessions::minimize_candidate_window
            ,commands::sessions::toggle_candidate_maximize
            ,commands::sessions::close_candidate_window
             ,commands::settings::get_settings,
            commands::settings::update_settings,
            commands::settings::get_audio_output_status,
            commands::settings::test_cue_audio
            ,commands::settings::list_builtin_cues
        ])
        .build(tauri::generate_context!())
        .expect("error while building CAS")
        .run(|app_handle, event| {
            if matches!(event, RunEvent::ExitRequested { .. } | RunEvent::Exit) {
                if let Some(state) = app_handle.try_state::<AppState>() {
                    if !state.is_shutting_down() { dev_log("shutdown requested"); }
                    state.shutdown(app_handle);
                    dev_log("CAS stopped");
                }
            }
        });
}
