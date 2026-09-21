use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IntervalReminder {
    pub seconds_remaining: i64,
    pub cue_name: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Assessment {
    pub id: String, pub title: String, pub description: String, pub instructions: String,
    pub status: String, pub created_at: String, pub updated_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stage {
    pub id: String, pub assessment_id: String, pub position: i64, pub stage_type: String,
    pub title: String, pub instruction_text: String, pub instruction_answer_text: String, pub media_id: Option<String>,
    pub interval_media_id: Option<String>, pub instruction_media_id: Option<String>,
    pub response_duration_seconds: Option<i64>, pub start_cue: String, pub end_cue: String,
    pub show_countdown: bool, pub auto_continue: bool,
    pub caption_text: String, pub interval_duration_seconds: Option<i64>,
    pub interval_start_cue: String, pub interval_end_cue: String,
    pub requires_operator_start: bool, pub instruction_duration_seconds: Option<i64>,
    pub interval_reminders: Vec<IntervalReminder>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssessmentRequest { pub title: String, pub description: String, pub instructions: String }

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StageRequest {
    pub stage_type: String, pub title: String, pub position: Option<i64>, pub instruction_text: Option<String>, pub instruction_answer_text: Option<String>,
    pub media_id: Option<String>, pub response_duration_seconds: Option<i64>,
    pub interval_media_id: Option<String>, pub instruction_media_id: Option<String>,
    pub start_cue: Option<String>, pub end_cue: Option<String>,
    pub show_countdown: Option<bool>, pub auto_continue: Option<bool>,
    pub caption_text: Option<String>, pub interval_duration_seconds: Option<i64>,
    pub interval_start_cue: Option<String>, pub interval_end_cue: Option<String>,
    pub interval_reminders: Option<Vec<IntervalReminder>>,
    pub requires_operator_start: Option<bool>, pub instruction_duration_seconds: Option<i64>,
}
