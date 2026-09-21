use chrono::Utc;
use rusqlite::{params, OptionalExtension};
use serde::Deserialize;
use std::{fs, path::PathBuf};
use tauri::State;
use uuid::Uuid;

use crate::{
    app_state::AppState,
    db::media_models::{MediaCandidate, MediaRecord},
    errors::{AppError, AppResult, ErrorCode},
    media::{import, validation},
    presentation_assets,
};

fn require_user(state: &State<'_, AppState>) -> AppResult<()> {
    if state.is_shutting_down() { return Err(AppError::new(ErrorCode::ApplicationClosing)); }
    if state.authenticated_user_id.lock().unwrap().is_some() {
        Ok(())
    } else {
        Err(AppError::new(ErrorCode::Unauthenticated))
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportMediaRequest {
    pub assessment_id: String,
    pub source_paths: Vec<String>,
}

fn media_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<MediaRecord> {
    Ok(MediaRecord {
        id: row.get(0)?,
        assessment_id: row.get(1)?,
        original_filename: row.get(2)?,
        internal_filename: row.get(3)?,
        relative_path: row.get(4)?,
        media_type: row.get(5)?,
        duration_seconds: row.get(6)?,
        file_size_bytes: row.get(7)?,
        thumbnail_relative_path: row.get(8)?,
    })
}

fn media_url(media_id: &str) -> String {
    #[cfg(target_os = "windows")]
    { format!("http://sjt-media.localhost/{}", media_id) }
    #[cfg(not(target_os = "windows"))]
    { format!("sjt-media://localhost/{}", media_id) }
}

#[tauri::command]
pub fn get_media_root(state: State<'_, AppState>) -> AppResult<String> {
    require_user(&state)?;
    Ok("Application media storage".to_string())
}

#[tauri::command]
pub fn scan_media_folder(
    state: State<'_, AppState>,
    folder_path: String,
) -> AppResult<Vec<MediaCandidate>> {
    require_user(&state)?;
    import::scan_folder(&PathBuf::from(folder_path))
}

#[tauri::command]
pub fn import_media(
    state: State<'_, AppState>,
    request: ImportMediaRequest,
) -> AppResult<Vec<MediaRecord>> {
    require_user(&state)?;
    if request.source_paths.is_empty() || request.source_paths.len() > 500 {
        return Err(AppError::new(ErrorCode::ValidationFailed));
    }

    let source_count = request.source_paths.len();
    let mut sources = request.source_paths.into_iter().map(PathBuf::from).collect::<Vec<_>>();
    import::sort_source_paths(&mut sources);
    let connection = state.connection.lock().unwrap();
    let mut records = Vec::with_capacity(source_count);

    for source_path in sources {
        let source = source_path
            .canonicalize()
            .map_err(|_| AppError::new(ErrorCode::ValidationFailed))?;
        let kind = validation::media_type(&source)
            .ok_or_else(|| AppError::new(ErrorCode::ValidationFailed))?;
        let metadata = fs::metadata(&source)
            .map_err(|_| AppError::new(ErrorCode::ValidationFailed))?;
        if metadata.len() > 2_000_000_000 {
            return Err(AppError::new(ErrorCode::ValidationFailed));
        }

        let original = source
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let media_id = Uuid::new_v4().to_string();
        let (relative_path, _) = import::copy_file(&source, &state.media_root, &media_id, &original)?;
        let now = Utc::now().to_rfc3339();

        let insert = connection.execute(
            "INSERT INTO media(id,assessment_id,original_filename,internal_filename,relative_path,media_type,duration_seconds,file_size_bytes,created_at,thumbnail_relative_path) VALUES(?1,?2,?3,?4,?5,?6,NULL,?7,?8,NULL)",
            params![
                media_id,
                request.assessment_id,
                original,
                relative_path.rsplit('/').next().unwrap_or_default(),
                relative_path,
                kind,
                metadata.len() as i64,
                now
            ],
        );

        if insert.is_err() {
            let _ = fs::remove_dir_all(state.media_root.join(&media_id));
            return Err(AppError::new(ErrorCode::DatabaseError));
        }

        records.push(MediaRecord {
            id: media_id,
            assessment_id: request.assessment_id.clone(),
            original_filename: original,
            internal_filename: relative_path
                .rsplit('/')
                .next()
                .unwrap_or_default()
                .to_string(),
            relative_path,
            media_type: kind.to_string(),
            duration_seconds: None,
            file_size_bytes: metadata.len() as i64,
            thumbnail_relative_path: None,
        });
    }

    Ok(records)
}

#[tauri::command]
pub fn list_media(
    state: State<'_, AppState>,
    assessment_id: String,
) -> AppResult<Vec<MediaRecord>> {
    require_user(&state)?;
    let connection = state.connection.lock().unwrap();
    let rows = {
        let mut statement = connection
            .prepare("SELECT id,assessment_id,original_filename,internal_filename,relative_path,media_type,duration_seconds,file_size_bytes,thumbnail_relative_path FROM media WHERE assessment_id=?1 ORDER BY original_filename")
            .map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
        let mapped = statement
            .query_map(params![assessment_id], media_row)
            .map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
        mapped
            .collect::<rusqlite::Result<Vec<MediaRecord>>>()
            .map_err(|_| AppError::new(ErrorCode::DatabaseError))?
    };
    Ok(rows)
}

#[tauri::command]
pub fn get_media(
    state: State<'_, AppState>,
    media_id: String,
) -> AppResult<MediaRecord> {
    require_user(&state)?;
    let connection = state.connection.lock().unwrap();
    connection
        .query_row(
            "SELECT id,assessment_id,original_filename,internal_filename,relative_path,media_type,duration_seconds,file_size_bytes,thumbnail_relative_path FROM media WHERE id=?1",
            params![media_id],
            media_row,
        )
        .optional()
        .map_err(|_| AppError::new(ErrorCode::DatabaseError))?
        .ok_or_else(|| AppError::new(ErrorCode::ValidationFailed))
}

#[tauri::command]
pub fn get_media_asset_url(
    state: State<'_, AppState>,
    media_id: String,
) -> AppResult<String> {
    require_user(&state)?;
    let connection = state.connection.lock().unwrap();
    let record = connection.query_row(
        "SELECT id,assessment_id,original_filename,internal_filename,relative_path,media_type,duration_seconds,file_size_bytes,thumbnail_relative_path FROM media WHERE id=?1",
        params![media_id], media_row,
    ).optional().map_err(|_| AppError::new(ErrorCode::DatabaseError))?
        .ok_or_else(|| AppError::new(ErrorCode::MediaNotFound))?;
    drop(connection);
    let path = validation::ensure_inside(&state.media_root, &state.media_root.join(record.relative_path))
        .map_err(|_| AppError::new(ErrorCode::MediaNotFound))?;
    if !path.is_file() { return Err(AppError::new(ErrorCode::MediaNotFound)); }
    let _ = path;
    Ok(media_url(&media_id))
}

#[tauri::command]
pub fn get_builtin_presentation_video_url(
    state: State<'_, AppState>,
    kind: String,
) -> AppResult<String> {
    require_user(&state)?;
    presentation_assets::url(&kind).ok_or_else(|| AppError::new(ErrorCode::ValidationFailed))
}

#[tauri::command]
pub fn save_media_thumbnail(
    state: State<'_, AppState>,
    media_id: String,
    image_bytes: Vec<u8>,
) -> AppResult<()> {
    require_user(&state)?;
    if image_bytes.is_empty() || image_bytes.len() > 2_000_000 {
        return Err(AppError::new(ErrorCode::ValidationFailed));
    }

    let connection = state.connection.lock().unwrap();
    let media_directory: String = connection
        .query_row(
            "SELECT id FROM media WHERE id=?1",
            params![media_id],
            |row| row.get(0),
        )
        .map_err(|_| AppError::new(ErrorCode::ValidationFailed))?;
    let directory = state.media_root.join(&media_directory);
    fs::create_dir_all(&directory).map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
    let filename = format!("thumbnail-{}.jpg", Uuid::new_v4());
    let target = directory.join(&filename);
    let temporary = directory.join(format!("{}.tmp", filename));
    fs::write(&temporary, image_bytes).map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
    fs::rename(&temporary, &target).map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
    let relative = format!("{}/{}", media_directory, filename);
    connection
        .execute(
            "UPDATE media SET thumbnail_relative_path=?1 WHERE id=?2",
            params![relative, media_directory],
        )
        .map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
    Ok(())
}

#[tauri::command]
pub fn remove_media(state: State<'_, AppState>, media_id: String) -> AppResult<()> {
    require_user(&state)?;
    let connection = state.connection.lock().unwrap();
    let relative: String = connection
        .query_row(
            "SELECT relative_path FROM media WHERE id=?1",
            params![media_id],
            |row| row.get(0),
        )
        .map_err(|_| AppError::new(ErrorCode::ValidationFailed))?;
    let active: bool = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM assessment_stages s JOIN sessions x ON x.assessment_id=s.assessment_id WHERE s.media_id=?1 AND x.status IN ('PREPARED','RUNNING','PAUSED'))",
            params![media_id],
            |row| row.get(0),
        )
        .map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
    if active {
        return Err(AppError::new(ErrorCode::ValidationFailed));
    }

    let path = validation::ensure_inside(&state.media_root, &state.media_root.join(&relative))?;
    if path.exists() {
        fs::remove_dir_all(path.parent().unwrap_or(&path))
            .map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
    }
    connection
        .execute("DELETE FROM media WHERE id=?1", params![media_id])
        .map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
    Ok(())
}
