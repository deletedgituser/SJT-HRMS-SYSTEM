use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionSnapshot {
    pub session_id: Option<String>, pub assessment_id: Option<String>, pub status: String,
    pub state_revision: u64,
    pub current_stage_index: i64, pub current_stage_id: Option<String>, pub stage_type: Option<String>,
    pub media_position_seconds: f64, pub media_duration_seconds: Option<f64>,
    pub response_remaining_seconds: Option<f64>, pub paused: bool, pub started_at: Option<String>,
    pub completed_at: Option<String>, pub candidate_window_open: bool,
    pub candidate_display_ready: bool,
    pub presentation_started: bool, pub stage_phase: String,
    pub interval_remaining_seconds: Option<f64>, pub interval_duration_seconds: Option<f64>,
    pub last_frame_visible: bool, pub stage_count: i64, pub completed_stage_count: i64,
    pub progress_percent: f64, pub media_command: Option<String>,
    pub media_command_sequence: u64, pub active_cue: Option<String>, pub cue_sequence: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_reminder_cue: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionCueEvent {
    pub session_id: String,
    pub stage_id: Option<String>,
    pub cue_name: String,
    pub cue_sequence: u64,
    pub event_type: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionSummary {
    pub id: String, pub assessment_id: String, pub assessment_title: String,
    pub candidate_reference: Option<String>, pub status: String, pub started_at: String,
    pub completed_at: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartSessionRequest {
    pub assessment_id: String, pub candidate_reference: Option<String>,
    pub display_id: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionEventRecord {
    pub event_type: String, pub stage_id: Option<String>, pub event_data: serde_json::Value,
    pub sequence: i64, pub occurred_at: String,
}
