use std::path::{Path, PathBuf};
use crate::errors::{AppError, AppResult, ErrorCode};

pub fn media_type(path: &Path) -> Option<&'static str> {
    match path.extension()?.to_string_lossy().to_ascii_lowercase().as_str() {
        "mp4" | "webm" => Some("VIDEO"),
        "mp3" | "wav" => Some("AUDIO"),
        _ => None,
    }
}

pub fn ensure_inside(root: &Path, candidate: &Path) -> AppResult<PathBuf> {
    let root = root.canonicalize().map_err(|_| AppError::new(ErrorCode::ValidationFailed))?;
    let candidate = candidate.canonicalize().map_err(|_| AppError::new(ErrorCode::ValidationFailed))?;
    if candidate.starts_with(&root) { Ok(candidate) } else { Err(AppError::new(ErrorCode::ValidationFailed)) }
}
