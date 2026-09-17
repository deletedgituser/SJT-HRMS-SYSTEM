use crate::errors::{AppError, AppResult, ErrorCode};

pub const MAX_NAME_LENGTH: usize = 120;
pub const MAX_USERNAME_LENGTH: usize = 64;
pub const MAX_OPTIONAL_LENGTH: usize = 160;

pub fn required_text(value: &str, max: usize) -> AppResult<String> {
    let value = value.trim();
    if value.is_empty() || value.chars().count() > max || value.chars().any(|c| c.is_control()) {
        return Err(AppError::new(ErrorCode::ValidationFailed));
    }
    Ok(value.to_string())
}

pub fn username(value: &str) -> AppResult<String> {
    let normalized = required_text(value, MAX_USERNAME_LENGTH)?.to_lowercase();
    if normalized.chars().any(|c| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '@'))) {
        return Err(AppError::new(ErrorCode::ValidationFailed));
    }
    Ok(normalized)
}

pub fn optional_text(value: &Option<String>, max: usize) -> AppResult<Option<String>> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(|v| required_text(v, max))
        .transpose()
}

pub fn password(value: &str, minimum: usize) -> AppResult<()> {
    if value.chars().count() < minimum || value.chars().any(|c| c.is_control()) {
        return Err(AppError::new(ErrorCode::ValidationFailed));
    }
    Ok(())
}
