use chrono::Utc;
use rusqlite::{params, Connection};
use uuid::Uuid;

use crate::errors::{AppError, AppResult, ErrorCode};

pub fn append(
    connection: &Connection,
    session_id: &str,
    event_type: &str,
    stage_id: Option<&str>,
    data: serde_json::Value,
) -> AppResult<()> {
    let sequence: i64 = connection
        .query_row(
            "SELECT COALESCE(MAX(sequence) + 1, 0) FROM session_events WHERE session_id=?1",
            params![session_id],
            |row| row.get(0),
        )
        .map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
    connection
        .execute(
            "INSERT INTO session_events(id,session_id,event_type,stage_id,event_data,sequence,occurred_at) VALUES(?1,?2,?3,?4,?5,?6,?7)",
            params![Uuid::new_v4().to_string(), session_id, event_type, stage_id, data.to_string(), sequence, Utc::now().to_rfc3339()],
        )
        .map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
    Ok(())
}

pub fn mark_running_interrupted(connection: &Connection) -> AppResult<()> {
    let ids = {
        let mut statement = connection
            .prepare("SELECT id FROM sessions WHERE status IN ('PREPARED','RUNNING','PAUSED')")
            .map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
        let mapped = statement
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
        mapped
            .collect::<rusqlite::Result<Vec<String>>>()
            .map_err(|_| AppError::new(ErrorCode::DatabaseError))?
    };
    for id in ids {
        append(connection, &id, "SESSION_INTERRUPTED", None, serde_json::json!({}))?;
        connection
            .execute(
                "UPDATE sessions SET status='INTERRUPTED', completed_at=?1 WHERE id=?2",
                params![Utc::now().to_rfc3339(), id],
            )
            .map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
    }
    Ok(())
}
