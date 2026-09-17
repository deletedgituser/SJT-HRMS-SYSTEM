use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub default_response_duration: i64,
    pub default_start_cue: String,
    pub default_end_cue: String,
    pub auto_continue: bool,
    pub preferred_display_id: Option<String>,
    pub fullscreen: bool,
    pub show_countdown: bool,
    pub media_root: String,
    pub developer_mode: bool,
}
