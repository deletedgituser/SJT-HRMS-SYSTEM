use std::{fs::File, io::{Read, Seek, SeekFrom}};

use tauri::http::{header, Request, Response, StatusCode};
use uuid::Uuid;

use crate::media::validation;
use crate::app_state::AppState;
use crate::presentation_assets;

const MAX_CHUNK_SIZE: u64 = 1024 * 1024;

fn response(status: StatusCode, content_type: &'static str, body: Vec<u8>) -> Response<Vec<u8>> {
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, content_type)
        .header("Access-Control-Allow-Origin", "*")
        .body(body)
        .unwrap_or_else(|_| Response::new(Vec::new()))
}

fn error(status: StatusCode) -> Response<Vec<u8>> {
    response(status, "text/plain; charset=utf-8", Vec::new())
}

fn content_type(path: &std::path::Path) -> Option<&'static str> {
    match path.extension()?.to_string_lossy().to_ascii_lowercase().as_str() {
        "mp4" => Some("video/mp4"),
        "webm" => Some("video/webm"),
        "mp3" => Some("audio/mpeg"),
        "wav" => Some("audio/wav"),
        "ogg" => Some("audio/ogg"),
        _ => None,
    }
}

fn parse_range(value: &str, length: u64) -> Option<(u64, u64)> {
    let value = value.strip_prefix("bytes=")?;
    if value.contains(',') || length == 0 { return None; }
    let (start, end) = value.split_once('-')?;
    if start.is_empty() {
        let suffix = end.parse::<u64>().ok()?.min(length);
        return Some((length.checked_sub(suffix)?, length - 1));
    }
    let start = start.parse::<u64>().ok()?;
    if start >= length { return None; }
    let end = if end.is_empty() { length - 1 } else { end.parse::<u64>().ok()?.min(length - 1) };
    (start <= end).then_some((start, end))
}

fn media_id_from_request(request: &Request<Vec<u8>>) -> Option<Uuid> {
    if !request.uri().query().unwrap_or_default().is_empty() { return None; }
    let path = request.uri().path().trim_start_matches('/');
    if path.contains('/') { return None; }
    Uuid::parse_str(path).ok()
}

fn cue_id_from_request(request: &Request<Vec<u8>>) -> Option<Uuid> {
    if !request.uri().query().unwrap_or_default().is_empty() { return None; }
    let mut parts = request.uri().path().trim_start_matches('/').split('/');
    if parts.next()? != "cue" { return None; }
    let id = Uuid::parse_str(parts.next()?).ok()?;
    if parts.next().is_some() { return None; }
    Some(id)
}

fn serve_embedded(request: &Request<Vec<u8>>, bytes: &'static [u8], mime: &'static str) -> Response<Vec<u8>> {
    let length = bytes.len() as u64;
    if length == 0 { return error(StatusCode::UNSUPPORTED_MEDIA_TYPE); }
    let requested_range = request.headers().get(header::RANGE).and_then(|value| value.to_str().ok());
    let (start, end, partial) = match requested_range {
        Some(value) => match parse_range(value, length) {
            Some((start, end)) => (start, end, true),
            None => return Response::builder()
                .status(StatusCode::RANGE_NOT_SATISFIABLE)
                .header(header::CONTENT_RANGE, format!("bytes */{length}"))
                .header("Access-Control-Allow-Origin", "*")
                .body(Vec::new())
                .unwrap_or_else(|_| Response::new(Vec::new())),
        },
        None => (0, (length - 1).min(MAX_CHUNK_SIZE - 1), length > MAX_CHUNK_SIZE),
    };
    let body = if request.method() == tauri::http::Method::HEAD {
        Vec::new()
    } else {
        bytes[start as usize..=end as usize].to_vec()
    };
    let count = end - start + 1;
    let status = if partial { StatusCode::PARTIAL_CONTENT } else { StatusCode::OK };
    let mut builder = Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, mime)
        .header(header::CONTENT_LENGTH, count)
        .header(header::ACCEPT_RANGES, "bytes")
        .header("Access-Control-Allow-Origin", "*");
    if partial { builder = builder.header(header::CONTENT_RANGE, format!("bytes {start}-{end}/{length}")); }
    builder.body(body).unwrap_or_else(|_| Response::new(Vec::new()))
}

pub fn handle(request: Request<Vec<u8>>, state: &AppState) -> Response<Vec<u8>> {
    if request.method() != tauri::http::Method::GET && request.method() != tauri::http::Method::HEAD {
        return error(StatusCode::METHOD_NOT_ALLOWED);
    }

    let path = request.uri().path().trim_start_matches('/');
    if let Some(asset) = presentation_assets::from_path(path) {
        return serve_embedded(&request, asset.bytes, asset.mime);
    }

    let cue_id = cue_id_from_request(&request);
    let media_id = media_id_from_request(&request);
    if cue_id.is_none() && media_id.is_none() { return error(StatusCode::BAD_REQUEST); }
    let is_cue = cue_id.is_some();
    if cfg!(debug_assertions) && is_cue {
        eprintln!(
            "[cue-debug] cue request received cue_id={} method={} range_present={}",
            cue_id.as_ref().map(|id| id.to_string()).unwrap_or_default(),
            request.method(),
            request.headers().get(header::RANGE).is_some()
        );
    }
    let relative_path: String = {
        let connection = state.connection.lock().unwrap();
        let query = if cue_id.is_some() { "SELECT relative_path FROM cue_audio WHERE id=?1" } else { "SELECT relative_path FROM media WHERE id=?1" };
        let id = cue_id.or(media_id).expect("validated resource id");
        match connection.query_row(query, [id.to_string()], |row| row.get(0)) {
            Ok(value) => value,
            Err(rusqlite::Error::QueryReturnedNoRows) => return error(StatusCode::NOT_FOUND),
            Err(_) => return error(StatusCode::INTERNAL_SERVER_ERROR),
        }
    };

    let path = match validation::ensure_inside(&state.media_root, &state.media_root.join(relative_path)) {
        Ok(path) if path.is_file() => path,
        _ => return error(StatusCode::NOT_FOUND),
    };
    let Some(mime) = content_type(&path) else { return error(StatusCode::UNSUPPORTED_MEDIA_TYPE); };
    let Ok(mut file) = File::open(&path) else { return error(StatusCode::NOT_FOUND); };
    let Ok(length) = file.metadata().map(|metadata| metadata.len()) else { return error(StatusCode::INTERNAL_SERVER_ERROR); };
    if length == 0 { return error(StatusCode::UNSUPPORTED_MEDIA_TYPE); }

    let requested_range = request.headers().get(header::RANGE).and_then(|value| value.to_str().ok());
    let (start, end, partial) = match requested_range {
        Some(value) => match parse_range(value, length) {
            Some((start, end)) => (start, end, true),
            None => return Response::builder()
                .status(StatusCode::RANGE_NOT_SATISFIABLE)
                .header(header::CONTENT_RANGE, format!("bytes */{length}"))
                .header("Access-Control-Allow-Origin", "*")
                .body(Vec::new())
                .unwrap_or_else(|_| Response::new(Vec::new())),
        },
        // Cue audio is bounded at import time, so an ordinary audio request is
        // served as a complete 200 response. This avoids presenting a partial
        // MP3 as a 206 response without a browser-requested range.
        None if is_cue => (0, length - 1, false),
        // Video requests without a Range header still receive a valid initial
        // range. The matching Content-Range below lets the media element
        // request the remaining bytes normally.
        None => (0, (length - 1).min(MAX_CHUNK_SIZE - 1), length > MAX_CHUNK_SIZE),
    };
    let count = end - start + 1;
    if file.seek(SeekFrom::Start(start)).is_err() { return error(StatusCode::INTERNAL_SERVER_ERROR); }
    let mut body = vec![0u8; count as usize];
    if file.read_exact(&mut body).is_err() { return error(StatusCode::INTERNAL_SERVER_ERROR); }

    let status = if partial { StatusCode::PARTIAL_CONTENT } else { StatusCode::OK };
    let mut builder = Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, mime)
        .header(header::CONTENT_LENGTH, count)
        .header(header::ACCEPT_RANGES, "bytes")
        .header("Access-Control-Allow-Origin", "*");
    if partial { builder = builder.header(header::CONTENT_RANGE, format!("bytes {start}-{end}/{length}")); }
    let body = if request.method() == tauri::http::Method::HEAD { Vec::new() } else { body };
    if cfg!(debug_assertions) && is_cue {
        eprintln!(
            "[cue-debug] cue response status={} mime={} bytes={} partial={}",
            status.as_u16(),
            mime,
            body.len(),
            partial
        );
    }
    builder.body(body).unwrap_or_else(|_| Response::new(Vec::new()))
}
