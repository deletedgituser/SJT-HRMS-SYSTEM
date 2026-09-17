pub const VIDEO_PLAYBACK: &str = "VIDEO_PLAYBACK";
pub const VIDEO_INTERVAL: &str = "VIDEO_INTERVAL";
pub const VIDEO_END_PAUSE: &str = "VIDEO_END_PAUSE";
pub const VIDEO_POST_INTERVAL_PAUSE: &str = "VIDEO_POST_INTERVAL_PAUSE";
pub const RESPONSE_INTERVAL: &str = "RESPONSE_INTERVAL";
pub const TIMED_INTERVAL: &str = "TIMED_INTERVAL";
pub const TIMED_WAITING: &str = "TIMED_WAITING";
pub const QUESTION_WAITING: &str = "QUESTION_WAITING";
pub const INSTRUCTION: &str = "INSTRUCTION";
pub const WAITING: &str = "WAITING";

pub fn phase_for_stage(stage_type: &str) -> &'static str {
    match stage_type {
        "VIDEO" => VIDEO_PLAYBACK,
        "RESPONSE" => RESPONSE_INTERVAL,
        "TIMED" => TIMED_WAITING,
        "QUESTION" => QUESTION_WAITING,
        "INSTRUCTION" => INSTRUCTION,
        _ => WAITING,
    }
}
