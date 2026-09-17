use rusqlite::Connection;
use crate::errors::{AppError, AppResult, ErrorCode};

pub fn apply(connection: &Connection) -> AppResult<()> {
    let version: i64 = connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(|_| AppError::new(ErrorCode::InitializationError))?;

    if version < 1 {
        connection
            .execute_batch(include_str!("../../migrations/001_phase1.sql"))
            .and_then(|_| connection.execute_batch("PRAGMA user_version = 1"))
            .map_err(|_| AppError::new(ErrorCode::InitializationError))?;
    }

    let version: i64 = connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(|_| AppError::new(ErrorCode::InitializationError))?;
    if version < 2 {
        connection
            .execute_batch(include_str!("../../migrations/002_phase2.sql"))
            .and_then(|_| connection.execute_batch("PRAGMA user_version = 2"))
            .map_err(|_| AppError::new(ErrorCode::InitializationError))?;
    }

    let version: i64 = connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(|_| AppError::new(ErrorCode::InitializationError))?;
    if version < 3 {
        let thumbnail_exists: i64 = connection
            .query_row("SELECT COUNT(*) FROM pragma_table_info('media') WHERE name='thumbnail_relative_path'", [], |row| row.get(0))
            .map_err(|_| AppError::new(ErrorCode::InitializationError))?;
        if thumbnail_exists == 0 {
            connection
                .execute_batch(include_str!("../../migrations/003_phase3_media.sql"))
                .map_err(|_| AppError::new(ErrorCode::InitializationError))?;
        }
        connection
            .execute_batch("PRAGMA user_version = 3")
            .map_err(|_| AppError::new(ErrorCode::InitializationError))?;
    }

    let version: i64 = connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(|_| AppError::new(ErrorCode::InitializationError))?;
    if version < 4 {
        let has_column = |name: &str| -> AppResult<bool> {
            connection.query_row("SELECT COUNT(*) FROM pragma_table_info('assessment_stages') WHERE name=?1", [name], |row| row.get::<_, i64>(0))
                .map(|count| count > 0)
                .map_err(|_| AppError::new(ErrorCode::InitializationError))
        };
        if !has_column("caption_text")? { connection.execute_batch("ALTER TABLE assessment_stages ADD COLUMN caption_text TEXT NOT NULL DEFAULT ''").map_err(|_| AppError::new(ErrorCode::InitializationError))?; }
        if !has_column("interval_duration_seconds")? { connection.execute_batch("ALTER TABLE assessment_stages ADD COLUMN interval_duration_seconds INTEGER NULL").map_err(|_| AppError::new(ErrorCode::InitializationError))?; }
        if !has_column("interval_start_cue")? { connection.execute_batch("ALTER TABLE assessment_stages ADD COLUMN interval_start_cue TEXT NOT NULL DEFAULT 'PING'").map_err(|_| AppError::new(ErrorCode::InitializationError))?; }
        if !has_column("interval_end_cue")? { connection.execute_batch("ALTER TABLE assessment_stages ADD COLUMN interval_end_cue TEXT NOT NULL DEFAULT 'INTERVAL_COMPLETE'").map_err(|_| AppError::new(ErrorCode::InitializationError))?; }
        connection
            .execute_batch(include_str!("../../migrations/004_video_intervals.sql"))
            .map_err(|_| AppError::new(ErrorCode::InitializationError))?;
        connection
            .execute_batch("PRAGMA user_version = 4")
            .map_err(|_| AppError::new(ErrorCode::InitializationError))?;
    }

    let version: i64 = connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(|_| AppError::new(ErrorCode::InitializationError))?;
    if version < 5 {
        connection
            .execute_batch(include_str!("../../migrations/005_custom_cue_audio.sql"))
            .and_then(|_| connection.execute_batch("PRAGMA user_version = 5"))
            .map_err(|_| AppError::new(ErrorCode::InitializationError))?;
    }

    let version: i64 = connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(|_| AppError::new(ErrorCode::InitializationError))?;
    if version < 6 {
        connection
            .execute_batch(include_str!("../../migrations/006_stage_types_and_manual_start.sql"))
            .and_then(|_| connection.execute_batch("PRAGMA user_version = 6"))
            .map_err(|_| AppError::new(ErrorCode::InitializationError))?;
    }

    let version: i64 = connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(|_| AppError::new(ErrorCode::InitializationError))?;
    if version < 7 {
        let has_column: i64 = connection
            .query_row("SELECT COUNT(*) FROM pragma_table_info('assessment_stages') WHERE name='interval_media_id'", [], |row| row.get(0))
            .map_err(|_| AppError::new(ErrorCode::InitializationError))?;
        if has_column == 0 {
            connection.execute_batch(include_str!("../../migrations/007_stage_interval_media.sql"))
                .map_err(|_| AppError::new(ErrorCode::InitializationError))?;
        }
        connection.execute_batch("PRAGMA user_version = 7")
            .map_err(|_| AppError::new(ErrorCode::InitializationError))?;
    }

    let version: i64 = connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(|_| AppError::new(ErrorCode::InitializationError))?;
    if version < 8 {
        let has_column: i64 = connection
            .query_row("SELECT COUNT(*) FROM pragma_table_info('assessment_stages') WHERE name='caption_cues_json'", [], |row| row.get(0))
            .map_err(|_| AppError::new(ErrorCode::InitializationError))?;
        if has_column == 0 {
            connection
                .execute_batch(include_str!("../../migrations/008_stage_caption_cues.sql"))
                .map_err(|_| AppError::new(ErrorCode::InitializationError))?;
        }
        connection
            .execute_batch("PRAGMA user_version = 8")
            .map_err(|_| AppError::new(ErrorCode::InitializationError))?;
    }

    let version: i64 = connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(|_| AppError::new(ErrorCode::InitializationError))?;
    if version < 9 {
        let has_column: i64 = connection
            .query_row("SELECT COUNT(*) FROM pragma_table_info('assessment_stages') WHERE name='caption_interval_seconds'", [], |row| row.get(0))
            .map_err(|_| AppError::new(ErrorCode::InitializationError))?;
        if has_column == 0 {
            connection
                .execute_batch(include_str!("../../migrations/009_caption_interval_seconds.sql"))
                .map_err(|_| AppError::new(ErrorCode::InitializationError))?;
        }
        connection
            .execute_batch("PRAGMA user_version = 9")
            .map_err(|_| AppError::new(ErrorCode::InitializationError))?;
    }

    Ok(())
}
