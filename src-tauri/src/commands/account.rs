use chrono::Utc;
use rusqlite::params;
use serde::Deserialize;
use tauri::State;
use crate::{app_state::AppState, commands::auth::current_user_from_state, db::models::AuthenticatedUser, errors::{AppError, AppResult, ErrorCode}, security::{passwords, validation}};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAccountRequest { pub full_name: String, pub username: String, pub position: Option<String>, pub organization: Option<String> }

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangePasswordRequest { pub current_password: String, pub new_password: String, pub confirm_password: String }

#[tauri::command]
pub fn update_account(state: State<'_, AppState>, request: UpdateAccountRequest) -> AppResult<AuthenticatedUser> {
    let current = current_user_from_state(&state)?;
    let full_name = validation::required_text(&request.full_name, validation::MAX_NAME_LENGTH)?;
    let username = validation::username(&request.username)?;
    let position = validation::optional_text(&request.position, validation::MAX_OPTIONAL_LENGTH)?;
    let organization = validation::optional_text(&request.organization, validation::MAX_OPTIONAL_LENGTH)?;
    let connection = state.connection.lock().unwrap();
    let duplicate: bool = connection.query_row("SELECT EXISTS(SELECT 1 FROM users WHERE username = ?1 COLLATE NOCASE AND id <> ?2)", params![username, current.id], |row| row.get(0)).map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
    if duplicate { return Err(AppError::new(ErrorCode::UsernameTaken)); }
    connection.execute("UPDATE users SET full_name = ?1, username = ?2, position = ?3, organization = ?4, updated_at = ?5 WHERE id = ?6", params![full_name, username, position, organization, Utc::now().to_rfc3339(), current.id]).map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
    drop(connection);
    current_user_from_state(&state)
}

#[tauri::command]
pub fn change_password(state: State<'_, AppState>, request: ChangePasswordRequest) -> AppResult<()> {
    let current = current_user_from_state(&state)?;
    let connection = state.connection.lock().unwrap();
    let hash: String = connection.query_row("SELECT password_hash FROM users WHERE id = ?1", params![current.id], |row| row.get(0)).map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
    if !passwords::verify(&request.current_password, &hash) { return Err(AppError::new(ErrorCode::CurrentPasswordInvalid)); }
    validation::password(&request.new_password, state.password_min_length)?;
    if request.new_password != request.confirm_password { return Err(AppError::new(ErrorCode::ValidationFailed)); }
    if passwords::verify(&request.new_password, &hash) { return Err(AppError::new(ErrorCode::PasswordReuse)); }
    let new_hash = passwords::hash(&request.new_password).map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
    connection.execute("UPDATE users SET password_hash = ?1, updated_at = ?2 WHERE id = ?3", params![new_hash, Utc::now().to_rfc3339(), current.id]).map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
    Ok(())
}
