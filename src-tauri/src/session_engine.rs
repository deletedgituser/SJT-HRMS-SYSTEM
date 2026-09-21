use std::{collections::HashSet, sync::{Arc, Mutex}, time::{Duration, Instant}};

use chrono::Utc;
use rusqlite::params;
use tauri::{AppHandle, Emitter};

use crate::{
    audio::CueAudioPlayer,
    db::{assessment_models::{IntervalReminder, Stage}, session_models::{SessionCueEvent, SessionSnapshot}},
    errors::{AppError, AppResult, ErrorCode},
    session_events,
    session_playback,
};

struct EngineState {
    snapshot: SessionSnapshot,
    deadline: Option<Instant>,
    paused_remaining: Option<Duration>,
    generation: u64,
    fired_reminders: HashSet<i64>,
    reminders: Vec<IntervalReminder>,
    end_cue: String,
    pending_transition: Option<PendingVideoTransition>,
}

enum PendingVideoTransition {
    StartInterval { duration_seconds: i64, interval_start_cue: String, interval_end_cue: String, interval_media: bool },
    ContinueAfterVideo { stage_index: i64, auto_continue: bool },
    ContinueAfterInterval { stage_index: i64, auto_continue: bool },
    ContinueAfterTimed { stage_index: i64 },
}

#[derive(Clone)]
pub struct SessionEngine {
    inner: Arc<Mutex<EngineState>>,
    app: AppHandle,
    connection: Arc<Mutex<rusqlite::Connection>>,
    cue_player: Arc<CueAudioPlayer>,
}

fn empty_snapshot() -> SessionSnapshot {
    SessionSnapshot {
        session_id: None, assessment_id: None, status: "IDLE".into(),
        state_revision: 0,
        current_stage_index: 0, current_stage_id: None, stage_type: None,
        media_position_seconds: 0.0, media_duration_seconds: None,
        response_remaining_seconds: None, paused: false, started_at: None,
        completed_at: None, candidate_window_open: false, candidate_display_ready: false,
        presentation_started: false, stage_phase: session_playback::WAITING.into(),
        interval_remaining_seconds: None, interval_duration_seconds: None,
        last_frame_visible: false, stage_count: 0, completed_stage_count: 0,
        progress_percent: 0.0, media_command: None, media_command_sequence: 0,
        active_cue: None, cue_sequence: 0, active_reminder_cue: None,
    }
}


fn stage_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Stage> {
    Ok(Stage {
        id: row.get(0)?,
        assessment_id: row.get(1)?,
        position: row.get(2)?,
        stage_type: row.get(3)?,
        title: row.get(4)?,
        instruction_text: row.get(5)?,
        media_id: row.get(6)?,
        interval_media_id: row.get(7)?, instruction_media_id: row.get(8)?,
        response_duration_seconds: row.get(9)?,
        start_cue: row.get(10)?,
        end_cue: row.get(11)?,
        show_countdown: row.get::<_, i64>(12)? != 0,
        auto_continue: row.get::<_, i64>(13)? != 0,
        caption_text: row.get(14)?,
        interval_duration_seconds: row.get(15)?,
        interval_start_cue: row.get(16)?,
        interval_end_cue: row.get(17)?,
        requires_operator_start: row.get::<_, i64>(18)? != 0,
        instruction_answer_text: row.get(19)?,
        instruction_duration_seconds: row.get(20)?,
        interval_reminders: Vec::new(),
    })
}

impl SessionEngine {
    pub fn new(app: AppHandle, connection: Arc<Mutex<rusqlite::Connection>>, cue_player: Arc<CueAudioPlayer>) -> Self {
        Self {
            inner: Arc::new(Mutex::new(EngineState {
                snapshot: empty_snapshot(), deadline: None, paused_remaining: None,
                generation: 0, fired_reminders: HashSet::new(), reminders: Vec::new(),
            end_cue: "PING".into(),
                pending_transition: None,
            })), app, connection, cue_player,
        }
    }

    pub fn snapshot(&self) -> SessionSnapshot {
        let mut state = self.inner.lock().unwrap();
        if let Some(deadline) = state.deadline {
            let remaining = deadline.saturating_duration_since(Instant::now()).as_secs_f64();
            state.snapshot.interval_remaining_seconds = Some(remaining);
            state.snapshot.response_remaining_seconds = Some(remaining);
        }
        state.snapshot.clone()
    }

    pub fn shutdown(&self) {
        let mut state = self.inner.lock().unwrap();
        state.generation = state.generation.wrapping_add(1);
        state.deadline = None;
        state.paused_remaining = None;
        state.pending_transition = None;
        state.reminders.clear();
        state.fired_reminders.clear();
        state.snapshot.paused = true;
        state.snapshot.interval_remaining_seconds = None;
        state.snapshot.response_remaining_seconds = None;
        state.snapshot.active_cue = None;
    }

    fn load_stage_at(&self, assessment_id: &str, index: i64) -> AppResult<Stage> {
        let connection = self.connection.lock().unwrap();
        let mut stage: Stage = connection.query_row(
            "SELECT id,assessment_id,position,stage_type,title,instruction_text,media_id,interval_media_id,instruction_media_id,response_duration_seconds,start_cue,end_cue,show_countdown,auto_continue,caption_text,interval_duration_seconds,interval_start_cue,interval_end_cue,requires_operator_start,instruction_answer_text,instruction_duration_seconds FROM assessment_stages WHERE assessment_id=?1 AND position=?2",
            params![assessment_id, index],
            stage_row,
        ).map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
        if stage.stage_type == "TIMED" {
            let mut statement = connection.prepare(
                "SELECT seconds_remaining,cue_name FROM stage_interval_reminders WHERE stage_id=?1 ORDER BY seconds_remaining DESC",
            ).map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
            let mapped = statement.query_map(params![stage.id.clone()], |row| {
                Ok(IntervalReminder {
                    seconds_remaining: row.get(0)?,
                    cue_name: row.get(1)?,
                })
            }).map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
            stage.interval_reminders = mapped.collect::<rusqlite::Result<Vec<_>>>()
                .map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
        }
        Ok(stage)
    }

    pub fn enter_stage(&self, stage: Stage, index: i64, automatic: bool) -> AppResult<SessionSnapshot> {
        let (session, stage_count) = {
            let state = self.inner.lock().unwrap();
            (
                state.snapshot.session_id.clone().ok_or_else(|| AppError::new(ErrorCode::SessionNotFound))?,
                state.snapshot.stage_count,
            )
        };
        if let Ok(connection) = self.connection.lock() {
            session_events::append(
                &connection,
                &session,
                "STAGE_STARTED",
                Some(&stage.id),
                serde_json::json!({ "index": index, "automatic": automatic }),
            )?;
        }

        let mut state = self.inner.lock().unwrap();
        let mut snapshot = state.snapshot.clone();
        if snapshot.status == "PAUSED" {
            snapshot.status = "RUNNING".into();
        }
        snapshot.current_stage_index = index;
        snapshot.current_stage_id = Some(stage.id.clone());
        snapshot.stage_type = Some(stage.stage_type.clone());
        snapshot.stage_phase = session_playback::phase_for_stage(&stage.stage_type).into();
        snapshot.media_position_seconds = 0.0;
        snapshot.media_duration_seconds = None;
        snapshot.interval_remaining_seconds = None;
        snapshot.response_remaining_seconds = None;
        snapshot.interval_duration_seconds = stage.response_duration_seconds.or(stage.interval_duration_seconds).map(|value| value as f64);
        snapshot.last_frame_visible = false;
        snapshot.active_cue = None;
        snapshot.active_reminder_cue = None;
        snapshot.paused = false;
        snapshot.completed_stage_count = index.max(0);
        snapshot.progress_percent = if stage_count > 0 { index.max(0) as f64 / stage_count as f64 * 100.0 } else { 0.0 };
        snapshot.media_command = if stage.stage_type == "VIDEO" || (stage.stage_type == "INSTRUCTION" && stage.instruction_media_id.is_some()) { Some("PLAY".into()) } else { None };
        snapshot.media_command_sequence = snapshot.media_command_sequence.wrapping_add(1);
        state.deadline = None;
        state.paused_remaining = None;
        state.fired_reminders.clear();
        state.pending_transition = None;
        state.generation = state.generation.wrapping_add(1);
        state.snapshot = snapshot;
        drop(state);
        self.emit();

        match stage.stage_type.as_str() {
            "TIMED" if !stage.requires_operator_start => {
                let seconds = stage.response_duration_seconds.ok_or_else(|| AppError::new(ErrorCode::StageNotReady))?;
                self.set_interval_context(stage.interval_reminders, stage.end_cue.clone());
                self.start_interval(seconds, session_playback::TIMED_INTERVAL);
                self.emit_cue(&stage.start_cue, "TIMED_STARTED");
                if cfg!(debug_assertions) { eprintln!("[session-debug] timed entry: requires_operator_start=false duration_present=true phase=TIMED_INTERVAL deadline_started=true"); }
            }
            "TIMED" => {
                self.set_interval_context(stage.interval_reminders, stage.end_cue);
                if cfg!(debug_assertions) { eprintln!("[session-debug] timed entry: requires_operator_start=true duration_present={} phase=TIMED_WAITING deadline_started=false", stage.response_duration_seconds.is_some()); }
            }
            "INSTRUCTION" => {
                if let Some(seconds) = stage.instruction_duration_seconds {
                    if seconds <= 0 { return Err(AppError::new(ErrorCode::StageNotReady)); }
                    self.set_interval_context(Vec::new(), stage.end_cue);
                    self.start_interval(seconds, session_playback::INSTRUCTION_TIMED_INTERVAL);
                    if cfg!(debug_assertions) { eprintln!("[session-debug] automatic instruction timer started duration_seconds={seconds}"); }
                } else {
                    self.set_interval_context(Vec::new(), stage.end_cue);
                }
            }
            "RESPONSE" => {
                let seconds = stage.response_duration_seconds.ok_or_else(|| AppError::new(ErrorCode::StageNotReady))?;
                self.set_interval_context(Vec::new(), stage.end_cue.clone());
                self.start_interval(seconds, session_playback::RESPONSE_INTERVAL);
                self.emit_cue(&stage.start_cue, "RESPONSE_STARTED");
            }
            _ => self.set_interval_context(Vec::new(), stage.end_cue),
        }
        Ok(self.snapshot())
    }

    pub fn emit(&self) {
        let snapshot = {
            let mut state = self.inner.lock().unwrap();
            state.snapshot.state_revision = state.snapshot.state_revision.wrapping_add(1);
            state.snapshot.clone()
        };
        let _ = self.app.emit("session-state", snapshot);
    }

    pub fn set_snapshot(&self, snapshot: SessionSnapshot) {
        let mut state = self.inner.lock().unwrap();
        if snapshot.status == "COMPLETED"
            || matches!(snapshot.stage_phase.as_str(), session_playback::WAITING | session_playback::VIDEO_PLAYBACK | session_playback::TIMED_WAITING | session_playback::QUESTION_WAITING | session_playback::INSTRUCTION)
        {
            state.deadline = None;
            state.paused_remaining = None;
            state.pending_transition = None;
            state.generation = state.generation.wrapping_add(1);
        }
        state.snapshot = snapshot;
        drop(state);
        self.emit();
    }

    pub fn close_candidate_window(&self) -> Option<SessionSnapshot> {
        let mut state = self.inner.lock().unwrap();
        if !state.snapshot.candidate_window_open {
            return None;
        }
        state.snapshot.candidate_window_open = false;
        state.snapshot.candidate_display_ready = false;
        let snapshot = state.snapshot.clone();
        drop(state);
        self.emit();
        Some(snapshot)
    }

    pub fn set_command(&self, command: Option<&str>) {
        let mut state = self.inner.lock().unwrap();
        let next = command.map(str::to_owned);
        if state.snapshot.media_command == next { return; }
        state.snapshot.media_command = next;
        state.snapshot.media_command_sequence = state.snapshot.media_command_sequence.wrapping_add(1);
        drop(state);
        self.emit();
    }

    pub fn emit_cue(&self, cue_name: &str, event_type: &str) {
        let (event, snapshot, candidate_open) = {
            let mut state = self.inner.lock().unwrap();
            state.snapshot.active_cue = Some(cue_name.to_owned());
            state.snapshot.cue_sequence = state.snapshot.cue_sequence.wrapping_add(1);
            let session_id = state.snapshot.session_id.clone().unwrap_or_default();
            let event = SessionCueEvent {
                session_id,
                stage_id: state.snapshot.current_stage_id.clone(),
                cue_name: cue_name.to_owned(),
                cue_sequence: state.snapshot.cue_sequence,
                event_type: event_type.to_owned(),
            };
            state.snapshot.state_revision = state.snapshot.state_revision.wrapping_add(1);
            (event, state.snapshot.clone(), state.snapshot.candidate_window_open)
        };
        if !event.session_id.is_empty() && candidate_open {
            if let Ok(connection) = self.connection.lock() {
                let _ = session_events::append(&connection, &event.session_id, "CUE_PLAYED", event.stage_id.as_deref(), serde_json::json!({
                    "cueName": event.cue_name.clone(), "cueSequence": event.cue_sequence, "eventType": event.event_type.clone(),
                }));
            }
        }
        let cue_emit = self.app.emit("session-cue", &event);
        if !event.session_id.is_empty() && candidate_open {
            let player = self.cue_player.clone();
            player.play_async(&event.cue_name, event.cue_sequence);
        }
        if cfg!(debug_assertions) {
            eprintln!(
                "[cue-debug] cue event emitted session={} stage={} cue={} sequence={} event_type={} emit_ok={}",
                event.session_id,
                event.stage_id.as_deref().unwrap_or("none"),
                event.cue_name,
                event.cue_sequence,
                event.event_type,
                cue_emit.is_ok()
            );
        }
        let _ = self.app.emit("session-state", snapshot);
    }



    pub fn set_interval_context(&self, reminders: Vec<IntervalReminder>, end_cue: String) {
        let mut state = self.inner.lock().unwrap();
        state.reminders = if state.snapshot.stage_type.as_deref() == Some("TIMED") { reminders } else { Vec::new() };
        state.end_cue = end_cue;
        state.fired_reminders.clear();
    }

    pub fn start_interval(&self, seconds: i64, phase: &str) {
        let mut state = self.inner.lock().unwrap();
        let duration = seconds.max(1) as f64;
        state.snapshot.stage_phase = phase.into();
        state.snapshot.interval_duration_seconds = Some(duration);
        state.snapshot.interval_remaining_seconds = Some(duration);
        state.snapshot.response_remaining_seconds = Some(duration);
        state.snapshot.last_frame_visible = phase == session_playback::VIDEO_INTERVAL;
        state.snapshot.paused = false;
        state.deadline = Some(Instant::now() + Duration::from_secs(seconds.max(1) as u64));
        state.paused_remaining = None;
        state.generation = state.generation.wrapping_add(1);
        let generation = state.generation;
        drop(state);
        self.emit();
        self.spawn_timer(generation);
    }

    pub fn pause(&self) {
        let mut state = self.inner.lock().unwrap();
        if let Some(deadline) = state.deadline.take() { state.paused_remaining = Some(deadline.saturating_duration_since(Instant::now())); }
        state.snapshot.paused = true;
        state.snapshot.status = "PAUSED".into();
        state.generation = state.generation.wrapping_add(1);
        drop(state);
        self.emit();
    }

    pub fn resume(&self) {
        let mut state = self.inner.lock().unwrap();
        if let Some(remaining) = state.paused_remaining.take() { state.deadline = Some(Instant::now() + remaining); }
        state.snapshot.paused = false;
        state.snapshot.status = "RUNNING".into();
        state.generation = state.generation.wrapping_add(1);
        let generation = state.generation;
        let has_timer = state.deadline.is_some();
        drop(state);
        self.emit();
        if has_timer { self.spawn_timer(generation); }
    }

    pub fn reset_interval(&self) {
        let mut state = self.inner.lock().unwrap();
        state.deadline = None;
        state.paused_remaining = None;
        state.fired_reminders.clear();
        state.snapshot.interval_remaining_seconds = None;
        state.snapshot.response_remaining_seconds = None;
        state.snapshot.last_frame_visible = false;
        state.snapshot.active_cue = None;
        state.pending_transition = None;
        state.generation = state.generation.wrapping_add(1);
    }

    fn spawn_timer(&self, generation: u64) {
        let engine = self.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(Duration::from_millis(100));
            let mut state = engine.inner.lock().unwrap();
            if state.generation != generation || state.snapshot.paused { break; }
            let Some(deadline) = state.deadline else { break };
            let remaining = deadline.saturating_duration_since(Instant::now()).as_secs_f64();
            state.snapshot.interval_remaining_seconds = Some(remaining);
            state.snapshot.response_remaining_seconds = Some(remaining);
            let transition = if remaining <= 0.0 && matches!(state.snapshot.stage_phase.as_str(), session_playback::VIDEO_END_PAUSE | session_playback::VIDEO_POST_INTERVAL_PAUSE | session_playback::TIMED_POST_INTERVAL_PAUSE) {
                state.deadline = None;
                state.pending_transition.take()
            } else { None };
            if transition.is_some() {
                drop(state);
                engine.complete_video_transition(transition.expect("transition was checked"));
                break;
            }
            let due = if state.snapshot.stage_type.as_deref() == Some("TIMED") { state.reminders.iter().find(|reminder| remaining <= reminder.seconds_remaining as f64 && !state.fired_reminders.contains(&reminder.seconds_remaining)).cloned() } else { None };
            if let Some(reminder) = &due { state.fired_reminders.insert(reminder.seconds_remaining); }
            let expired = remaining <= 0.0;
            if expired { state.deadline = None; }
            drop(state);
            if let Some(reminder) = due { engine.persist_reminder(reminder.clone()); engine.emit_cue(&reminder.cue_name, "INTERVAL_REMINDER"); }
            if expired { engine.expire_interval(); break; }
            engine.emit();
        });
    }

    fn persist_reminder(&self, reminder: IntervalReminder) {
        let (session, stage_id) = { let state = self.inner.lock().unwrap(); (state.snapshot.session_id.clone(), state.snapshot.current_stage_id.clone()) };
        if let Some(session) = session { if let Ok(connection) = self.connection.lock() { let _ = session_events::append(&connection, &session, "INTERVAL_REMINDER_PLAYED", stage_id.as_deref(), serde_json::json!({ "secondsRemaining": reminder.seconds_remaining, "cueName": reminder.cue_name })); } }
    }

    fn expire_interval(&self) {
        if self.snapshot().stage_phase == session_playback::VIDEO_INTERVAL {
            self.expire_video_interval_transition();
            return;
        }
        if self.snapshot().stage_phase == session_playback::INSTRUCTION_RESPONSE_INTERVAL {
            if let Err(error) = self.finish_instruction_answer(false) {
                if cfg!(debug_assertions) { eprintln!("[session-debug] instruction answer expiry failed: {}", error.message); }
            }
            return;
        }
        if self.snapshot().stage_phase == session_playback::INSTRUCTION_TIMED_INTERVAL {
            let next_index = self.snapshot().current_stage_index + 1;
            self.reset_interval();
            if cfg!(debug_assertions) { eprintln!("[session-debug] automatic instruction timer expired; advancing stage"); }
            self.advance_after_video(next_index);
            return;
        }
        let (session, assessment, index, stage_type, end_cue) = { let state = self.inner.lock().unwrap(); (state.snapshot.session_id.clone(), state.snapshot.assessment_id.clone(), state.snapshot.current_stage_index, state.snapshot.stage_type.clone(), state.end_cue.clone()) };
        let (Some(session), Some(assessment)) = (session, assessment) else { return };
        let connection = self.connection.lock().unwrap();
        let stage_id = self.snapshot().current_stage_id;
        let _ = session_events::append(&connection, &session, "INTERVAL_COMPLETED", stage_id.as_deref(), serde_json::json!({ "cueName": end_cue }));
        let should_continue: bool = connection.query_row("SELECT COALESCE(auto_continue,1) FROM assessment_stages WHERE id=?1", params![stage_id.clone()], |row| row.get::<_, i64>(0)).map(|value| value != 0).unwrap_or(true);
        let next = connection.query_row("SELECT id,stage_type,response_duration_seconds,interval_duration_seconds,interval_start_cue,interval_end_cue,requires_operator_start FROM assessment_stages WHERE assessment_id=?1 AND position=?2", params![assessment, index + 1], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, Option<i64>>(2)?, row.get::<_, Option<i64>>(3)?, row.get::<_, String>(4)?, row.get::<_, String>(5)?, row.get::<_, i64>(6)? != 0))).ok();
        let mut next_reminders = Vec::new();
        if let Some((ref next_id, ref next_type, _, _, _, _, _)) = next {
            if next_type != "TIMED" { next_reminders = Vec::new(); }
            else {
            next_reminders = if let Ok(mut statement) = connection.prepare("SELECT seconds_remaining,cue_name FROM stage_interval_reminders WHERE stage_id=?1 ORDER BY seconds_remaining DESC") {
                if let Ok(mapped) = statement.query_map(params![next_id], |row| Ok(IntervalReminder { seconds_remaining: row.get(0)?, cue_name: row.get(1)? })) {
                    mapped.collect::<rusqlite::Result<Vec<IntervalReminder>>>().unwrap_or_default()
                } else { Vec::new() }
            } else { Vec::new() };
            }
        }
        drop(connection);
        let mut state = self.inner.lock().unwrap();
        state.snapshot.interval_remaining_seconds = None;
        state.snapshot.response_remaining_seconds = None;
        state.snapshot.active_cue = None;
        state.snapshot.last_frame_visible = false;
        // Publish the end cue before the next stage can replace the cue state.
        drop(state);
        self.emit_cue(&end_cue, "INTERVAL_COMPLETED");
        if should_continue && stage_type.as_deref() == Some("TIMED") {
            self.start_transition_pause(
                session_playback::TIMED_POST_INTERVAL_PAUSE,
                PendingVideoTransition::ContinueAfterTimed { stage_index: index + 1 },
                4,
                None,
            );
            return;
        }
        if should_continue {
            let mut state = self.inner.lock().unwrap();
            if let Some((next_id, next_type, response_duration, interval_duration, interval_start, interval_end, requires_operator_start)) = next {
                state.snapshot.current_stage_index = index + 1;
                state.snapshot.current_stage_id = Some(next_id.clone());
                state.snapshot.stage_type = Some(next_type.clone());
                state.snapshot.stage_phase = session_playback::phase_for_stage(&next_type).into();
                state.snapshot.interval_duration_seconds = response_duration.or(interval_duration).map(|value| value as f64);
                state.snapshot.media_position_seconds = 0.0;
                state.snapshot.completed_stage_count = (index + 1).max(0);
                state.snapshot.progress_percent = if state.snapshot.stage_count > 0 { state.snapshot.completed_stage_count as f64 / state.snapshot.stage_count as f64 * 100.0 } else { 0.0 };
                let command = if next_type == "VIDEO" { Some("PLAY".into()) } else { None };
                let command_changed = state.snapshot.media_command != command;
                state.snapshot.media_command = command;
                if command_changed { state.snapshot.media_command_sequence = state.snapshot.media_command_sequence.wrapping_add(1); }
                state.snapshot.active_cue = None;
                drop(state);
                if let Ok(connection) = self.connection.lock() { let _ = session_events::append(&connection, &session, "STAGE_STARTED", Some(&next_id), serde_json::json!({ "index": index + 1, "automatic": true })); }
                if next_type == "RESPONSE" || (next_type == "TIMED" && !requires_operator_start) {
                    if let Some(duration) = response_duration {
                        self.set_interval_context(if next_type == "TIMED" { next_reminders } else { Vec::new() }, interval_end);
                        self.start_interval(duration, if next_type == "TIMED" { session_playback::TIMED_INTERVAL } else { session_playback::RESPONSE_INTERVAL });
                        self.emit_cue(&interval_start, "STAGE_STARTED");
                        if cfg!(debug_assertions) && next_type == "TIMED" { eprintln!("[session-debug] automatic timed entry: requires_operator_start=false duration_present=true phase=TIMED_INTERVAL deadline_started=true"); }
                    } else {
                        self.set_interval_context(if next_type == "TIMED" { next_reminders } else { Vec::new() }, interval_end);
                        if cfg!(debug_assertions) { eprintln!("[session-debug] automatic stage entry blocked: duration_present=false deadline_started=false"); }
                        self.emit();
                    }
                } else if next_type == "TIMED" {
                    self.set_interval_context(next_reminders, interval_end);
                    if cfg!(debug_assertions) { eprintln!("[session-debug] automatic timed entry: requires_operator_start=true duration_present={} phase=TIMED_WAITING deadline_started=false", response_duration.is_some()); }
                    self.emit();
                } else { self.set_interval_context(Vec::new(), interval_end); self.emit(); }
                return;
            }
            drop(state);
            if let Err(error) = self.finish_natural_session() {
                if cfg!(debug_assertions) {
                    eprintln!("[session-debug] natural completion failed: {}", error.message);
                }
            }
            return;
        }
        let mut state = self.inner.lock().unwrap();
        if state.snapshot.stage_type.as_deref() == Some("VIDEO") {
            state.snapshot.stage_phase = session_playback::VIDEO_INTERVAL.into();
            state.snapshot.last_frame_visible = true;
        } else {
            state.snapshot.stage_phase = session_playback::WAITING.into();
        }
        state.snapshot.completed_stage_count = (index + 1).max(0);
        state.snapshot.progress_percent = if state.snapshot.stage_count > 0 { state.snapshot.completed_stage_count as f64 / state.snapshot.stage_count as f64 * 100.0 } else { 0.0 };
        state.snapshot.media_command = Some("STOP".into());
        state.snapshot.media_command_sequence = state.snapshot.media_command_sequence.wrapping_add(1);
        drop(state);
        self.emit();
    }

    pub fn finish_instruction_answer(&self, manual: bool) -> AppResult<SessionSnapshot> {
        let snapshot = self.snapshot();
        if snapshot.stage_phase != session_playback::INSTRUCTION_RESPONSE_INTERVAL {
            if cfg!(debug_assertions) && manual { eprintln!("[session-debug] instruction answer stop ignored phase={}", snapshot.stage_phase); }
            return Ok(snapshot);
        }
        let session = snapshot.session_id.clone().ok_or_else(|| AppError::new(ErrorCode::SessionNotFound))?;
        let stage_id = snapshot.current_stage_id.clone().ok_or_else(|| AppError::new(ErrorCode::ValidationFailed))?;
        let end_cue = {
            let connection = self.connection.lock().unwrap();
            connection.query_row("SELECT end_cue FROM assessment_stages WHERE id=?1 AND stage_type='INSTRUCTION'", params![stage_id], |row| row.get::<_, String>(0))
                .map_err(|_| AppError::new(ErrorCode::ValidationFailed))?
        };
        {
            let connection = self.connection.lock().unwrap();
            session_events::append(&connection, &session, "INSTRUCTION_ANSWER_ENDED", snapshot.current_stage_id.as_deref(), serde_json::json!({ "manual": manual }))?;
        }
        {
            let mut state = self.inner.lock().unwrap();
            state.deadline = None;
            state.paused_remaining = None;
            state.fired_reminders.clear();
            state.pending_transition = None;
            state.generation = state.generation.wrapping_add(1);
            state.snapshot.stage_phase = session_playback::INSTRUCTION.into();
            state.snapshot.interval_remaining_seconds = None;
            state.snapshot.response_remaining_seconds = None;
            state.snapshot.interval_duration_seconds = None;
            state.snapshot.active_cue = None;
            state.snapshot.paused = false;
        }
        if cfg!(debug_assertions) { eprintln!("[session-debug] instruction answer {} phase=INSTRUCTION deadline_cleared=true", if manual { "stopped" } else { "expired" }); }
        self.emit_cue(&end_cue, "INSTRUCTION_ANSWER_ENDED");
        self.emit();
        Ok(self.snapshot())
    }

    fn start_transition_pause(&self, phase: &str, transition: PendingVideoTransition, duration_seconds: u64, media_command: Option<&str>) {
        let mut state = self.inner.lock().unwrap();
        state.deadline = Some(Instant::now() + Duration::from_secs(duration_seconds));
        state.paused_remaining = None;
        state.generation = state.generation.wrapping_add(1);
        state.pending_transition = Some(transition);
        state.snapshot.stage_phase = phase.to_owned();
        state.snapshot.interval_duration_seconds = Some(duration_seconds as f64);
        state.snapshot.interval_remaining_seconds = Some(duration_seconds as f64);
        state.snapshot.response_remaining_seconds = None;
        state.snapshot.paused = false;
        state.snapshot.last_frame_visible = true;
        if let Some(desired_command) = media_command {
            if state.snapshot.media_command.as_deref() != Some(desired_command) {
                state.snapshot.media_command = Some(desired_command.into());
                state.snapshot.media_command_sequence = state.snapshot.media_command_sequence.wrapping_add(1);
            }
        }
        let generation = state.generation;
        drop(state);
        self.emit();
        self.spawn_timer(generation);
    }

    fn complete_video_transition(&self, transition: PendingVideoTransition) {
        match transition {
            PendingVideoTransition::StartInterval { duration_seconds, interval_start_cue, interval_end_cue, interval_media } => {
                let (session, stage_id) = { let state = self.inner.lock().unwrap(); (state.snapshot.session_id.clone(), state.snapshot.current_stage_id.clone()) };
                if let (Some(session), Some(stage_id)) = (session, stage_id) {
                    if let Ok(connection) = self.connection.lock() {
                        let _ = session_events::append(&connection, &session, "INTERVAL_STARTED", Some(&stage_id), serde_json::json!({ "duration": duration_seconds }));
                    }
                }
                self.set_interval_context(Vec::new(), interval_end_cue);
                self.start_interval(duration_seconds, session_playback::VIDEO_INTERVAL);
                if interval_media {
                    let mut state = self.inner.lock().unwrap();
                    state.snapshot.last_frame_visible = false;
                    state.snapshot.media_command = Some("PLAY".into());
                    state.snapshot.media_command_sequence = state.snapshot.media_command_sequence.wrapping_add(1);
                    drop(state);
                    self.emit();
                }
                self.emit_cue(&interval_start_cue, "INTERVAL_STARTED");
            }
            PendingVideoTransition::ContinueAfterVideo { stage_index, auto_continue } => {
                if auto_continue {
                    self.advance_after_video(stage_index);
                } else {
                    let mut state = self.inner.lock().unwrap();
                    state.snapshot.stage_phase = session_playback::VIDEO_PLAYBACK.into();
                    state.snapshot.last_frame_visible = true;
                    state.snapshot.media_command = Some("PAUSE".into());
                    state.snapshot.media_command_sequence = state.snapshot.media_command_sequence.wrapping_add(1);
                    drop(state);
                    self.emit();
                }
            }
            PendingVideoTransition::ContinueAfterInterval { stage_index, auto_continue } => {
                if auto_continue { self.advance_after_video(stage_index); }
                else {
                    let mut state = self.inner.lock().unwrap();
                    state.snapshot.stage_phase = session_playback::VIDEO_INTERVAL.into();
                    state.snapshot.last_frame_visible = true;
                    state.snapshot.media_command = Some("STOP".into());
                    state.snapshot.media_command_sequence = state.snapshot.media_command_sequence.wrapping_add(1);
                    drop(state);
                    self.emit();
                }
            }
            PendingVideoTransition::ContinueAfterTimed { stage_index } => {
                self.advance_after_video(stage_index);
            }
        }
    }

    fn expire_video_interval_transition(&self) {
        let (session, stage_id, assessment, index, end_cue) = {
            let state = self.inner.lock().unwrap();
            (state.snapshot.session_id.clone(), state.snapshot.current_stage_id.clone(), state.snapshot.assessment_id.clone(), state.snapshot.current_stage_index, state.end_cue.clone())
        };
        let (Some(session), Some(stage_id), Some(_assessment)) = (session, stage_id, assessment) else { return; };
        let auto_continue = self.connection.lock().ok().and_then(|connection| {
            connection.query_row("SELECT COALESCE(auto_continue,1) FROM assessment_stages WHERE id=?1", params![stage_id], |row| row.get::<_, i64>(0)).ok()
        }).map(|value| value != 0).unwrap_or(true);
        if let Ok(connection) = self.connection.lock() {
            let _ = session_events::append(&connection, &session, "INTERVAL_COMPLETED", Some(&stage_id), serde_json::json!({ "cueName": end_cue }));
        }
        self.emit_cue(&end_cue, "INTERVAL_COMPLETED");
        let keep_waiting_video_playing = self.snapshot().media_command.as_deref() == Some("PLAY");
        self.start_transition_pause(session_playback::VIDEO_POST_INTERVAL_PAUSE, PendingVideoTransition::ContinueAfterInterval { stage_index: index + 1, auto_continue }, 3, Some(if keep_waiting_video_playing { "PLAY" } else { "PAUSE" }));
    }

    fn advance_after_video(&self, stage_index: i64) {
        let (assessment, stage_count) = {
            let state = self.inner.lock().unwrap();
            (state.snapshot.assessment_id.clone(), state.snapshot.stage_count)
        };
        let Some(assessment) = assessment else { return; };
        if stage_index >= stage_count {
            if let Err(error) = self.finish_natural_session() {
                if cfg!(debug_assertions) {
                    eprintln!("[session-debug] natural completion failed: {}", error.message);
                }
            }
            return;
        }
        let stage = match self.load_stage_at(&assessment, stage_index) {
            Ok(stage) => stage,
            Err(_) => return,
        };
        if let Err(error) = self.enter_stage(stage, stage_index, true) {
            if cfg!(debug_assertions) {
                eprintln!("[session-debug] automatic stage transition failed: {}", error.message);
            }
        }
    }

    fn finish_natural_session(&self) -> AppResult<SessionSnapshot> {
        let current = self.snapshot();
        if current.status == "COMPLETED" {
            return Ok(current);
        }
        let session = current.session_id.clone().ok_or_else(|| AppError::new(ErrorCode::SessionNotFound))?;
        let stage_id = current.current_stage_id.clone();
        let completed_at = Utc::now().to_rfc3339();
        {
            let mut connection = self.connection.lock().unwrap();
            let transaction = connection.transaction().map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
            let changed = transaction.execute(
                "UPDATE sessions SET status='COMPLETED',completed_at=?1 WHERE id=?2 AND status IN ('PREPARED','RUNNING','PAUSED')",
                params![completed_at, session],
            ).map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
            if changed == 0 {
                transaction.rollback().map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
                return Ok(self.snapshot());
            }
            session_events::append(&transaction, &session, "SESSION_COMPLETED", stage_id.as_deref(), serde_json::json!({ "automatic": true }))?;
            transaction.commit().map_err(|_| AppError::new(ErrorCode::DatabaseError))?;
        }
        let mut snapshot = self.snapshot();
        snapshot.status = "COMPLETED".into();
        snapshot.completed_at = Some(completed_at);
        snapshot.stage_phase = session_playback::WAITING.into();
        snapshot.presentation_started = false;
        snapshot.interval_remaining_seconds = None;
        snapshot.response_remaining_seconds = None;
        snapshot.active_cue = None;
        snapshot.completed_stage_count = snapshot.stage_count;
        snapshot.progress_percent = 100.0;
        snapshot.media_command = Some("STOP".into());
        snapshot.media_command_sequence = snapshot.media_command_sequence.wrapping_add(1);
        self.set_snapshot(snapshot);
        Ok(self.snapshot())
    }

    pub fn handle_media_ended(&self) -> crate::errors::AppResult<SessionSnapshot> {
        let snapshot = self.snapshot();
        if snapshot.status != "RUNNING" || snapshot.stage_phase != session_playback::VIDEO_PLAYBACK { return Ok(snapshot); }
        let (assessment, index) = { let state = self.inner.lock().unwrap(); (state.snapshot.assessment_id.clone(), state.snapshot.current_stage_index) };
        let Some(assessment) = assessment else { return Ok(snapshot); };
        let connection = self.connection.lock().unwrap();
        let stage = connection.query_row("SELECT stage_type,interval_duration_seconds,interval_start_cue,interval_media_id,auto_continue FROM assessment_stages WHERE assessment_id=?1 AND position=?2", params![assessment, index], |row| Ok((row.get::<_, String>(0)?, row.get::<_, Option<i64>>(1)?, row.get::<_, String>(2)?, row.get::<_, Option<String>>(3)?, row.get::<_, i64>(4)? != 0))).ok();
        drop(connection);
        let Some((stage_type, duration, start_cue, interval_media_id, auto_continue)) = stage else { return Ok(snapshot); };
        if stage_type != "VIDEO" { return Ok(snapshot); }
        if let Some(duration_seconds) = duration {
            let end_cue = {
                let connection = self.connection.lock().unwrap();
                let end_cue = connection.query_row("SELECT interval_end_cue FROM assessment_stages WHERE assessment_id=?1 AND position=?2", params![assessment, index], |row| row.get::<_, String>(0)).unwrap_or_else(|_| "PING".into());
                end_cue
            };
            self.start_transition_pause(session_playback::VIDEO_END_PAUSE, PendingVideoTransition::StartInterval { duration_seconds, interval_start_cue: start_cue, interval_end_cue: end_cue, interval_media: interval_media_id.is_some() }, 1, Some("PAUSE"));
        } else {
            self.start_transition_pause(session_playback::VIDEO_END_PAUSE, PendingVideoTransition::ContinueAfterVideo { stage_index: index + 1, auto_continue }, 1, Some("PAUSE"));
        }
        Ok(self.snapshot())
    }

    #[allow(dead_code)]
    pub fn clear(&self) { let mut state = self.inner.lock().unwrap(); state.snapshot = empty_snapshot(); state.deadline = None; state.paused_remaining = None; state.pending_transition = None; state.generation = state.generation.wrapping_add(1); state.fired_reminders.clear(); drop(state); self.emit(); }
}
