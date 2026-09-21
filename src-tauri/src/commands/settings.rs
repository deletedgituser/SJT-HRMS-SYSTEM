use rusqlite::params;
use tauri::State;
use cpal::traits::{DeviceTrait, HostTrait};
use serde::Serialize;
use std::sync::atomic::{AtomicU64, Ordering};
use crate::{app_state::AppState, audio, db::settings_models::AppSettings, errors::{AppError, AppResult, ErrorCode}};
const DEFAULT_DURATION_SECONDS: i64 = 90;
fn require_user(state:&State<'_,AppState>)->AppResult<()> {if state.is_shutting_down(){return Err(AppError::new(ErrorCode::ApplicationClosing));}if state.authenticated_user_id.lock().unwrap().is_some(){Ok(())}else{Err(AppError::new(ErrorCode::Unauthenticated))}}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioOutputStatus { pub available: bool, pub device_name: Option<String> }
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuiltInCueInfo { pub value: String, pub label: String }
static TEST_CUE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[tauri::command]
pub fn list_builtin_cues(state:State<'_,AppState>)->AppResult<Vec<BuiltInCueInfo>> { require_user(&state)?; Ok(audio::list_builtin_cues().into_iter().map(|cue| BuiltInCueInfo { value: cue.value.to_string(), label: cue.label.to_string() }).collect()) }

#[tauri::command]
pub fn get_audio_output_status(state:State<'_,AppState>)->AppResult<AudioOutputStatus>{require_user(&state)?;let device=cpal::default_host().default_output_device();Ok(AudioOutputStatus{available:device.is_some(),device_name:device.and_then(|value|value.name().ok())})}

#[tauri::command]
pub fn test_cue_audio(state:State<'_,AppState>)->AppResult<()> {require_user(&state)?;let sequence=TEST_CUE_SEQUENCE.fetch_add(1,Ordering::Relaxed).wrapping_add(1);state.cue_player.play_async("PING",sequence);Ok(())}
#[tauri::command]
pub fn get_settings(state:State<'_,AppState>)->AppResult<AppSettings>{require_user(&state)?;let connection=state.connection.lock().unwrap();let value=|key:&str,default:&str|->String{connection.query_row("SELECT setting_value FROM app_settings WHERE setting_key=?1",params![key],|r|r.get(0)).unwrap_or_else(|_|default.to_string())};Ok(AppSettings{default_response_duration:value("playback.defaultResponseDuration",&DEFAULT_DURATION_SECONDS.to_string()).parse().unwrap_or(DEFAULT_DURATION_SECONDS),default_start_cue:value("playback.defaultStartCue","PING"),default_end_cue:value("playback.defaultEndCue","PING"),auto_continue:value("playback.autoContinue","true")=="true",preferred_display_id:match value("display.preferredDisplayId","").as_str(){""=>None,v=>Some(v.to_string())},fullscreen:value("display.fullscreen","false")=="true",show_countdown:value("display.showCountdown","true")=="true",media_root:"Application media storage".into(),developer_mode:value("application.developerMode","false")=="true"})}
#[tauri::command]
pub fn update_settings(state:State<'_,AppState>,settings:AppSettings)->AppResult<()> {require_user(&state)?;if settings.default_response_duration<=0{return Err(AppError::new(ErrorCode::ValidationFailed));}let connection=state.connection.lock().unwrap();let values=[("playback.defaultResponseDuration",settings.default_response_duration.to_string()),("playback.defaultStartCue",settings.default_start_cue),("playback.defaultEndCue",settings.default_end_cue),("playback.autoContinue",settings.auto_continue.to_string()),("display.preferredDisplayId",settings.preferred_display_id.unwrap_or_default()),("display.fullscreen",settings.fullscreen.to_string()),("display.showCountdown",settings.show_countdown.to_string()),("application.developerMode",settings.developer_mode.to_string())];for(key,value)in values{connection.execute("INSERT INTO app_settings(id,setting_key,setting_value,updated_at) VALUES(lower(hex(randomblob(16))),?1,?2,datetime('now')) ON CONFLICT(setting_key) DO UPDATE SET setting_value=excluded.setting_value,updated_at=excluded.updated_at",params![key,value]).map_err(|_|AppError::new(ErrorCode::DatabaseError))?;}Ok(())}
