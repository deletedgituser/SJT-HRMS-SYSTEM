use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaRecord {
    pub id: String, pub assessment_id: String, pub original_filename: String,
    pub internal_filename: String, pub relative_path: String, pub media_type: String,
    pub duration_seconds: Option<f64>, pub file_size_bytes: i64,
    pub thumbnail_relative_path: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaCandidate {
    pub source_path: String, pub original_filename: String, pub media_type: String,
    pub file_size_bytes: i64,
}
