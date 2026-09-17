use std::path::Path;
use rusqlite::Connection;
use crate::errors::{AppError, AppResult, ErrorCode};

pub fn open(path: &Path) -> AppResult<Connection> {
    let connection = Connection::open(path).map_err(|_| AppError::new(ErrorCode::InitializationError))?;
    connection.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;")
        .map_err(|_| AppError::new(ErrorCode::InitializationError))?;
    Ok(connection)
}
