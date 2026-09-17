use std::{fs, path::{Path, PathBuf}};
use crate::{db::media_models::MediaCandidate, errors::{AppError, AppResult, ErrorCode}};
use super::validation;

pub fn scan_folder(folder: &Path) -> AppResult<Vec<MediaCandidate>> {
    let folder = folder.canonicalize().map_err(|_| AppError::new(ErrorCode::ValidationFailed))?;
    if !folder.is_dir() { return Err(AppError::new(ErrorCode::ValidationFailed)); }
    let mut files = Vec::new();
    for entry in fs::read_dir(folder).map_err(|_| AppError::new(ErrorCode::ValidationFailed))? {
        let path = entry.map_err(|_| AppError::new(ErrorCode::ValidationFailed))?.path();
        if !path.is_file() { continue; }
        if let Some(kind) = validation::media_type(&path) {
            let metadata = fs::metadata(&path).map_err(|_| AppError::new(ErrorCode::ValidationFailed))?;
            files.push(MediaCandidate { source_path: path.to_string_lossy().into_owned(), original_filename: path.file_name().unwrap_or_default().to_string_lossy().into_owned(), media_type: kind.to_string(), file_size_bytes: metadata.len() as i64 });
        }
    }
    files.sort_by(|a, b| natural_filename_cmp(&a.original_filename, &b.original_filename));
    Ok(files)
}

pub fn natural_filename_cmp(left: &str, right: &str) -> std::cmp::Ordering {
    let left_parts = filename_parts(left);
    let right_parts = filename_parts(right);
    for (left_part, right_part) in left_parts.iter().zip(right_parts.iter()) {
        let ordering = match (left_part.parse::<u64>(), right_part.parse::<u64>()) {
            (Ok(left_number), Ok(right_number)) => left_number.cmp(&right_number),
            _ => left_part.to_ascii_lowercase().cmp(&right_part.to_ascii_lowercase()),
        };
        if ordering != std::cmp::Ordering::Equal { return ordering; }
    }
    left_parts.len().cmp(&right_parts.len()).then_with(|| left.cmp(right))
}

pub fn sort_source_paths(paths: &mut [PathBuf]) {
    paths.sort_by(|left, right| {
        let left_name = left.file_name().and_then(|value| value.to_str()).unwrap_or_default();
        let right_name = right.file_name().and_then(|value| value.to_str()).unwrap_or_default();
        natural_filename_cmp(left_name, right_name)
    });
}

fn filename_parts(value: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut numeric = None;
    for character in value.chars() {
        let is_numeric = character.is_ascii_digit();
        if numeric.is_some() && numeric != Some(is_numeric) { parts.push(std::mem::take(&mut current)); }
        numeric = Some(is_numeric);
        current.push(character);
    }
    if !current.is_empty() { parts.push(current); }
    parts
}

pub fn copy_file(source: &Path, media_root: &Path, media_id: &str, original: &str) -> AppResult<(String, String)> {
    let source = source.canonicalize().map_err(|_| AppError::new(ErrorCode::ValidationFailed))?;
    let extension = source.extension().and_then(|e| e.to_str()).ok_or_else(|| AppError::new(ErrorCode::ValidationFailed))?;
    let directory = media_root.join(media_id);
    fs::create_dir_all(&directory).map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
    let internal = format!("{}.{}", uuid::Uuid::new_v4(), extension.to_ascii_lowercase());
    let target = directory.join(&internal);
    let temporary = PathBuf::from(format!("{}.tmp", target.to_string_lossy()));
    fs::copy(&source, &temporary).map_err(|_| AppError::new(ErrorCode::ValidationFailed))?;
    fs::rename(&temporary, &target).map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
    let relative = Path::new(media_id).join(&internal).to_string_lossy().replace('\\', "/");
    Ok((relative, original.to_string()))
}
