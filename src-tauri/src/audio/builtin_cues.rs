use serde::Serialize;

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuiltInCue {
    pub value: &'static str,
    pub label: &'static str,
    #[serde(skip)]
    pub bytes: &'static [u8],
}

const CUES: &[BuiltInCue] = &[
    BuiltInCue { value: "PING", label: "Ping", bytes: include_bytes!("assets/ping.wav") },
    BuiltInCue { value: "REMINDER_TWO_MINUTES", label: "2 minutes remaining", bytes: include_bytes!("assets/two-minutes-remaining.wav") },
    BuiltInCue { value: "REMINDER_THREE_MINUTES", label: "3 minutes remaining", bytes: include_bytes!("assets/three-minutes-remaining.wav") },
    BuiltInCue { value: "REMINDER_FOUR_MINUTES", label: "4 minutes remaining", bytes: include_bytes!("assets/four-minutes-remaining.wav") },
    BuiltInCue { value: "REMINDER_FIVE_MINUTES", label: "5 minutes remaining", bytes: include_bytes!("assets/five-minutes-remaining.wav") },
];

pub fn list() -> Vec<BuiltInCue> { CUES.to_vec() }
pub fn get(value: &str) -> Option<BuiltInCue> { CUES.iter().copied().find(|cue| cue.value == value) }
pub fn contains(value: &str) -> bool { get(value).is_some() }
pub fn reminder_seconds() -> &'static [i64] { &[120, 180, 240, 300] }
