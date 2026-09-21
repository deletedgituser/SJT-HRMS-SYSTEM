use rusqlite::Connection;

use crate::errors::{AppError, AppResult, ErrorCode};

const REQUIRED_TABLES: &[&str] = &[
    "users",
    "app_settings",
    "assessments",
    "media",
    "assessment_stages",
    "stage_interval_reminders",
    "sessions",
    "session_events",
    "cue_audio",
];

const REQUIRED_STAGE_COLUMNS: &[&str] = &[
    "id",
    "assessment_id",
    "position",
    "stage_type",
    "title",
    "instruction_text",
    "media_id",
    "interval_media_id",
    "instruction_media_id",
    "response_duration_seconds",
    "start_cue",
    "end_cue",
    "show_countdown",
    "auto_continue",
    "caption_text",
    "interval_duration_seconds",
    "interval_start_cue",
    "interval_end_cue",
    "requires_operator_start",
    "instruction_answer_text",
    "instruction_duration_seconds",
    "created_at",
    "updated_at",
];

fn initialization_error() -> AppError {
    AppError::new(ErrorCode::InitializationError)
}

fn object_exists(connection: &Connection, object_type: &str, name: &str) -> AppResult<bool> {
    connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type=?1 AND name=?2)",
            [object_type, name],
            |row| row.get(0),
        )
        .map_err(|_| initialization_error())
}

fn database_has_objects(connection: &Connection) -> AppResult<bool> {
    connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type IN ('table','index','trigger','view') AND name NOT LIKE 'sqlite_%')",
            [],
            |row| row.get(0),
        )
        .map_err(|_| initialization_error())
}

fn validate_baseline(connection: &Connection) -> AppResult<()> {
    for table in REQUIRED_TABLES {
        if !object_exists(connection, "table", table)? {
            return Err(initialization_error());
        }
    }

    for column in REQUIRED_STAGE_COLUMNS {
        let exists: bool = connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM pragma_table_info('assessment_stages') WHERE name=?1)",
                [*column],
                |row| row.get(0),
            )
            .map_err(|_| initialization_error())?;
        if !exists {
            return Err(initialization_error());
        }
    }

    Ok(())
}

pub fn apply(connection: &Connection) -> AppResult<()> {
    let version: i64 = connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(|_| initialization_error())?;

    match version {
        0 => {
            if database_has_objects(connection)? {
                return Err(initialization_error());
            }

            let transaction = connection
                .unchecked_transaction()
                .map_err(|_| initialization_error())?;
            transaction
                .execute_batch(include_str!("../../migrations/001_initial.sql"))
                .and_then(|_| transaction.execute_batch(include_str!("../../migrations/002_instruction_answer_text.sql")))
                .and_then(|_| transaction.execute_batch(include_str!("../../migrations/003_instruction_timed_duration.sql")))
                .and_then(|_| transaction.execute_batch("PRAGMA user_version = 3"))
                .map_err(|_| initialization_error())?;
            transaction.commit().map_err(|_| initialization_error())?;
            validate_baseline(connection)
        }
        1 => {
            let transaction = connection.unchecked_transaction().map_err(|_| initialization_error())?;
            transaction.execute_batch(include_str!("../../migrations/002_instruction_answer_text.sql")).map_err(|_| initialization_error())?;
            transaction.execute_batch("PRAGMA user_version = 2").map_err(|_| initialization_error())?;
            transaction.commit().map_err(|_| initialization_error())?;
            validate_baseline(connection)
        }
        2 => {
            let transaction = connection.unchecked_transaction().map_err(|_| initialization_error())?;
            transaction.execute_batch(include_str!("../../migrations/003_instruction_timed_duration.sql")).map_err(|_| initialization_error())?;
            transaction.execute_batch("PRAGMA user_version = 3").map_err(|_| initialization_error())?;
            transaction.commit().map_err(|_| initialization_error())?;
            validate_baseline(connection)
        }
        3 => validate_baseline(connection),
        _ => Err(initialization_error()),
    }
}
