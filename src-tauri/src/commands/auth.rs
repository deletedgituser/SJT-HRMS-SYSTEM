use chrono::Utc;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use tauri::State;
use uuid::Uuid;
use crate::{app_state::AppState, db::models::{AuthenticatedUser, UserRecord}, errors::{AppError, AppResult, ErrorCode}, security::{passwords, validation}};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStatus { pub setup_required: bool, pub password_min_length: usize }

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InitialAccountRequest { pub full_name: String, pub username: String, pub password: String, pub confirm_password: String, pub position: Option<String>, pub organization: Option<String> }

#[derive(Debug, Deserialize)]
pub struct LoginRequest { pub username: String, pub password: String }

fn get_user(connection: &rusqlite::Connection, id_or_username: (&str, &str)) -> AppResult<UserRecord> {
    connection.query_row(
        "SELECT id, full_name, username, password_hash, position, organization FROM users WHERE id = ?1 OR username = ?2 COLLATE NOCASE",
        params![id_or_username.0, id_or_username.1],
        |row| Ok(UserRecord { id: row.get(0)?, full_name: row.get(1)?, username: row.get(2)?, password_hash: row.get(3)?, position: row.get(4)?, organization: row.get(5)? }),
    ).map_err(|_| AppError::new(ErrorCode::AuthenticationFailed))
}

fn account_count(connection: &rusqlite::Connection) -> AppResult<i64> {
    connection.query_row("SELECT COUNT(*) FROM users", [], |row| row.get(0)).map_err(|_| AppError::new(ErrorCode::DatabaseError))
}

#[tauri::command]
pub fn get_app_status(state: State<'_, AppState>) -> AppResult<AppStatus> {
    Ok(AppStatus { setup_required: account_count(&state.connection.lock().unwrap())? == 0, password_min_length: state.password_min_length })
}

#[tauri::command]
pub fn create_initial_account(state: State<'_, AppState>, request: InitialAccountRequest) -> AppResult<AuthenticatedUser> {
    let connection = state.connection.lock().unwrap();
    if account_count(&connection)? > 0 { return Err(AppError::new(ErrorCode::SetupAlreadyComplete)); }
    let full_name = validation::required_text(&request.full_name, validation::MAX_NAME_LENGTH)?;
    let username = validation::username(&request.username)?;
    let position = validation::optional_text(&request.position, validation::MAX_OPTIONAL_LENGTH)?;
    let organization = validation::optional_text(&request.organization, validation::MAX_OPTIONAL_LENGTH)?;
    validation::password(&request.password, state.password_min_length)?;
    if request.password != request.confirm_password { return Err(AppError::new(ErrorCode::ValidationFailed)); }
    let hash = passwords::hash(&request.password).map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
    let now = Utc::now().to_rfc3339();
    let id = Uuid::new_v4().to_string();
    connection.execute("INSERT INTO users (id, full_name, username, password_hash, position, organization, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)", params![id, full_name, username, hash, position, organization, now]).map_err(|e| if e.to_string().contains("UNIQUE") { AppError::new(ErrorCode::UsernameTaken) } else { AppError::new(ErrorCode::DatabaseError) })?;
    let user = UserRecord { id: id.clone(), full_name, username, password_hash: hash, position, organization };
    *state.authenticated_user_id.lock().unwrap() = Some(id);
    Ok(user.into())
}

#[tauri::command]
pub fn login(state: State<'_, AppState>, request: LoginRequest) -> AppResult<AuthenticatedUser> {
    let username = validation::username(&request.username).map_err(|_| AppError::new(ErrorCode::AuthenticationFailed))?;
    let connection = state.connection.lock().unwrap();
    let user = connection.query_row("SELECT id, full_name, username, password_hash, position, organization FROM users WHERE username = ?1 COLLATE NOCASE", params![username], |row| Ok(UserRecord { id: row.get(0)?, full_name: row.get(1)?, username: row.get(2)?, password_hash: row.get(3)?, position: row.get(4)?, organization: row.get(5)? })).map_err(|_| AppError::new(ErrorCode::AuthenticationFailed))?;
    if !passwords::verify(&request.password, &user.password_hash) { return Err(AppError::new(ErrorCode::AuthenticationFailed)); }
    *state.authenticated_user_id.lock().unwrap() = Some(user.id.clone());
    Ok(user.into())
}

#[tauri::command]
pub fn logout(state: State<'_, AppState>) -> AppResult<()> {
    *state.authenticated_user_id.lock().unwrap() = None;
    Ok(())
}

pub fn current_user_from_state(state: &AppState) -> AppResult<AuthenticatedUser> {
    let id = state.authenticated_user_id.lock().unwrap().clone().ok_or_else(|| AppError::new(ErrorCode::Unauthenticated))?;
    let connection = state.connection.lock().unwrap();
    get_user(&connection, (&id, "")).map(Into::into).map_err(|_| AppError::new(ErrorCode::Unauthenticated))
}

#[tauri::command]
pub fn get_current_user(state: State<'_, AppState>) -> AppResult<AuthenticatedUser> {
    current_user_from_state(&state)
}
