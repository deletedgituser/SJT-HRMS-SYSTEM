use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CueAudio {
    pub id: String,
    pub display_name: String,
    pub original_filename: String,
    pub mime_type: String,
    pub file_size_bytes: i64,
    pub built_in: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CueAudioBytes {
    pub mime_type: String,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportCueAudioRequest {
    pub source_path: String,
    pub display_name: String,
}
