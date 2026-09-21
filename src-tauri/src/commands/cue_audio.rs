use std::{fs, path::PathBuf};

use chrono::Utc;
use rusqlite::params;
use tauri::State;
use uuid::Uuid;

use crate::{
    app_state::AppState,
    db::cue_audio_models::{CueAudio, CueAudioBytes, ImportCueAudioRequest},
    errors::{AppError, AppResult, ErrorCode},
    media::validation,
};

const MAX_AUDIO_BYTES: u64 = 50 * 1024 * 1024;

fn require_user(state: &State<'_, AppState>) -> AppResult<()> {
    if state.is_shutting_down() { return Err(AppError::new(ErrorCode::ApplicationClosing)); }
    if state.authenticated_user_id.lock().unwrap().is_some() { Ok(()) } else { Err(AppError::new(ErrorCode::Unauthenticated)) }
}

fn mime_for(extension: &str) -> Option<&'static str> {
    match extension.to_ascii_lowercase().as_str() {
        "wav" => Some("audio/wav"),
        "mp3" => Some("audio/mpeg"),
        "ogg" => Some("audio/ogg"),
        "webm" => Some("audio/webm"),
        _ => None,
    }
}

fn row(row: &rusqlite::Row<'_>) -> rusqlite::Result<CueAudio> {
    Ok(CueAudio { id: row.get(0)?, display_name: row.get(1)?, original_filename: row.get(2)?, mime_type: row.get(3)?, file_size_bytes: row.get(4)?, built_in: false })
}

#[tauri::command]
pub fn list_cue_audio(state: State<'_, AppState>) -> AppResult<Vec<CueAudio>> {
    require_user(&state)?;
    let connection = state.connection.lock().unwrap();
    let rows = {
        let mut statement = connection
            .prepare("SELECT id,display_name,original_filename,mime_type,file_size_bytes FROM cue_audio ORDER BY display_name COLLATE NOCASE")
            .map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
        let mapped = statement
            .query_map([], row)
            .map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
        mapped
            .collect::<rusqlite::Result<Vec<CueAudio>>>()
            .map_err(|_| AppError::new(ErrorCode::DatabaseError))?
    };
    Ok(rows)
}

#[tauri::command]
pub fn import_cue_audio(state: State<'_, AppState>, request: ImportCueAudioRequest) -> AppResult<CueAudio> {
    require_user(&state)?;
    let display_name = request.display_name.trim();
    if display_name.is_empty() || display_name.chars().count() > 100 || display_name.chars().any(char::is_control) { return Err(AppError::new(ErrorCode::ValidationFailed)); }
    let source = fs::canonicalize(PathBuf::from(&request.source_path)).map_err(|_| AppError::new(ErrorCode::ValidationFailed))?;
    let metadata = fs::metadata(&source).map_err(|_| AppError::new(ErrorCode::ValidationFailed))?;
    if !metadata.is_file() || metadata.len() == 0 || metadata.len() > MAX_AUDIO_BYTES { return Err(AppError::new(ErrorCode::ValidationFailed)); }
    let extension = source.extension().and_then(|value| value.to_str()).unwrap_or_default().to_ascii_lowercase();
    let mime = mime_for(&extension).ok_or_else(|| AppError::new(ErrorCode::ValidationFailed))?;
    let original = source.file_name().and_then(|value| value.to_str()).unwrap_or("cue").to_string();
    let id = Uuid::new_v4().to_string();
    let directory = state.media_root.join("audio").join(&id);
    fs::create_dir_all(&directory).map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
    let filename = format!("{}.{}", Uuid::new_v4(), extension);
    let destination = directory.join(&filename);
    let temporary = directory.join(format!(".{}.tmp", Uuid::new_v4()));
    fs::copy(&source, &temporary).map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
    fs::rename(&temporary, &destination).map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
    let relative = format!("audio/{id}/{filename}");
    let now = Utc::now().to_rfc3339();
    let connection = state.connection.lock().unwrap();
    let result = connection.execute("INSERT INTO cue_audio(id,display_name,original_filename,relative_path,mime_type,file_size_bytes,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?6,?7,?7)", params![id, display_name, original, relative, mime, metadata.len() as i64, now]);
    if result.is_err() {
        let _ = fs::remove_dir_all(&directory);
        return Err(AppError::new(ErrorCode::DatabaseError));
    }
    Ok(CueAudio { id, display_name: display_name.to_string(), original_filename: original, mime_type: mime.to_string(), file_size_bytes: metadata.len() as i64, built_in: false })
}

#[tauri::command]
pub fn remove_cue_audio(state: State<'_, AppState>, cue_id: String) -> AppResult<()> {
    require_user(&state)?;
    let connection = state.connection.lock().unwrap();
    let referenced: bool = connection.query_row("SELECT EXISTS(SELECT 1 FROM assessment_stages WHERE interval_start_cue=?1 OR interval_end_cue=?1 OR start_cue=?1 OR end_cue=?1 OR EXISTS(SELECT 1 FROM stage_interval_reminders WHERE stage_id=assessment_stages.id AND cue_name=?1))", params![format!("CUSTOM:{cue_id}")], |row| row.get(0)).map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
    if referenced { return Err(AppError::new(ErrorCode::ValidationFailed)); }
    let relative: String = connection.query_row("SELECT relative_path FROM cue_audio WHERE id=?1", params![cue_id.clone()], |row| row.get(0)).map_err(|_| AppError::new(ErrorCode::ValidationFailed))?;
    connection.execute("DELETE FROM cue_audio WHERE id=?1", params![cue_id]).map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
    let path = state.media_root.join(relative);
    if let Some(parent) = path.parent() { let _ = fs::remove_dir_all(parent); }
    Ok(())
}

#[tauri::command]
pub fn get_cue_audio_url(state: State<'_, AppState>, cue_id: String) -> AppResult<String> {
    require_user(&state)?;
    if cfg!(debug_assertions) { eprintln!("[cue-debug] cue lookup started cue_id={}", cue_id); }
    let exists: bool = state.connection.lock().unwrap().query_row("SELECT EXISTS(SELECT 1 FROM cue_audio WHERE id=?1)", params![cue_id], |row| row.get(0)).map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
    if !exists {
        if cfg!(debug_assertions) { eprintln!("[cue-debug] cue lookup failed cue_id={} reason=not_found", cue_id); }
        return Err(AppError::new(ErrorCode::ValidationFailed));
    }
    if cfg!(debug_assertions) { eprintln!("[cue-debug] cue lookup succeeded cue_id={} mime=managed", cue_id); }
    Ok(format!("sjt-media://localhost/cue/{cue_id}"))
}

#[tauri::command]
pub fn get_cue_audio_bytes(state: State<'_, AppState>, cue_id: String) -> AppResult<CueAudioBytes> {
    require_user(&state)?;
    if cfg!(debug_assertions) { eprintln!("[cue-debug] cue bytes lookup started cue_id={}", cue_id); }
    let uuid = Uuid::parse_str(&cue_id).map_err(|_| AppError::new(ErrorCode::ValidationFailed))?;
    let relative: String = state.connection.lock().unwrap()
        .query_row("SELECT relative_path FROM cue_audio WHERE id=?1", params![uuid.to_string()], |row| row.get(0))
        .map_err(|_| AppError::new(ErrorCode::ValidationFailed))?;
    let path = validation::ensure_inside(&state.media_root, &state.media_root.join(relative))
        .map_err(|_| AppError::new(ErrorCode::ValidationFailed))?;
    let metadata = fs::metadata(&path).map_err(|_| AppError::new(ErrorCode::ValidationFailed))?;
    if !metadata.is_file() || metadata.len() == 0 || metadata.len() > MAX_AUDIO_BYTES {
        return Err(AppError::new(ErrorCode::ValidationFailed));
    }
    let mime_type = path.extension().and_then(|value| value.to_str()).and_then(mime_for)
        .ok_or_else(|| AppError::new(ErrorCode::ValidationFailed))?;
    let bytes = fs::read(&path).map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
    if cfg!(debug_assertions) { eprintln!("[cue-debug] cue bytes lookup succeeded cue_id={} mime={} bytes={}", cue_id, mime_type, bytes.len()); }
    Ok(CueAudioBytes { mime_type: mime_type.to_string(), bytes })
}
