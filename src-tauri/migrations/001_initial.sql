PRAGMA foreign_keys = ON;

CREATE TABLE users (
    id TEXT PRIMARY KEY NOT NULL,
    full_name TEXT NOT NULL,
    username TEXT NOT NULL COLLATE NOCASE UNIQUE,
    password_hash TEXT NOT NULL,
    position TEXT NULL,
    organization TEXT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE app_settings (
    id TEXT PRIMARY KEY NOT NULL,
    setting_key TEXT NOT NULL UNIQUE,
    setting_value TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE assessments (
    id TEXT PRIMARY KEY NOT NULL,
    title TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    instructions TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL DEFAULT 'DRAFT' CHECK (status IN ('DRAFT', 'ARCHIVED')),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE media (
    id TEXT PRIMARY KEY NOT NULL,
    assessment_id TEXT NOT NULL,
    original_filename TEXT NOT NULL,
    internal_filename TEXT NOT NULL,
    relative_path TEXT NOT NULL,
    media_type TEXT NOT NULL CHECK (media_type IN ('VIDEO', 'AUDIO')),
    duration_seconds REAL NULL,
    file_size_bytes INTEGER NOT NULL,
    thumbnail_relative_path TEXT NULL,
    created_at TEXT NOT NULL,
    FOREIGN KEY (assessment_id) REFERENCES assessments(id) ON DELETE CASCADE
);

CREATE TABLE assessment_stages (
    id TEXT PRIMARY KEY NOT NULL,
    assessment_id TEXT NOT NULL,
    position INTEGER NOT NULL,
    stage_type TEXT NOT NULL CHECK (stage_type IN ('VIDEO', 'TIMED', 'QUESTION', 'RESPONSE', 'INSTRUCTION')),
    title TEXT NOT NULL,
    instruction_text TEXT NOT NULL DEFAULT '',
    media_id TEXT NULL,
    interval_media_id TEXT NULL,
    instruction_media_id TEXT NULL,
    response_duration_seconds INTEGER NULL,
    start_cue TEXT NOT NULL DEFAULT 'PING',
    end_cue TEXT NOT NULL DEFAULT 'PING',
    show_countdown INTEGER NOT NULL DEFAULT 1,
    auto_continue INTEGER NOT NULL DEFAULT 1,
    caption_text TEXT NOT NULL DEFAULT '',
    interval_duration_seconds INTEGER NULL,
    interval_start_cue TEXT NOT NULL DEFAULT 'PING',
    interval_end_cue TEXT NOT NULL DEFAULT 'PING',
    requires_operator_start INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (assessment_id) REFERENCES assessments(id) ON DELETE CASCADE,
    FOREIGN KEY (media_id) REFERENCES media(id) ON DELETE SET NULL,
    FOREIGN KEY (interval_media_id) REFERENCES media(id) ON DELETE SET NULL,
    FOREIGN KEY (instruction_media_id) REFERENCES media(id) ON DELETE SET NULL,
    UNIQUE (assessment_id, position)
);

CREATE TABLE stage_interval_reminders (
    id TEXT PRIMARY KEY NOT NULL,
    stage_id TEXT NOT NULL,
    seconds_remaining INTEGER NOT NULL,
    cue_name TEXT NOT NULL,
    UNIQUE(stage_id, seconds_remaining),
    FOREIGN KEY(stage_id) REFERENCES assessment_stages(id) ON DELETE CASCADE
);

CREATE TABLE sessions (
    id TEXT PRIMARY KEY NOT NULL,
    assessment_id TEXT NOT NULL,
    candidate_reference TEXT NULL,
    status TEXT NOT NULL CHECK (status IN ('PREPARED', 'RUNNING', 'PAUSED', 'COMPLETED', 'INTERRUPTED')),
    selected_display_id TEXT NULL,
    fullscreen INTEGER NOT NULL DEFAULT 1,
    started_at TEXT NOT NULL,
    completed_at TEXT NULL,
    FOREIGN KEY (assessment_id) REFERENCES assessments(id) ON DELETE RESTRICT
);

CREATE TABLE session_events (
    id TEXT PRIMARY KEY NOT NULL,
    session_id TEXT NOT NULL,
    event_type TEXT NOT NULL,
    stage_id TEXT NULL,
    event_data TEXT NOT NULL DEFAULT '{}',
    sequence INTEGER NOT NULL,
    occurred_at TEXT NOT NULL,
    FOREIGN KEY (session_id) REFERENCES sessions(id) ON DELETE CASCADE,
    FOREIGN KEY (stage_id) REFERENCES assessment_stages(id) ON DELETE SET NULL
);

CREATE TABLE cue_audio (
    id TEXT PRIMARY KEY NOT NULL,
    display_name TEXT NOT NULL,
    original_filename TEXT NOT NULL,
    relative_path TEXT NOT NULL,
    mime_type TEXT NOT NULL,
    file_size_bytes INTEGER NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX idx_users_username ON users(username COLLATE NOCASE);
CREATE INDEX idx_assessments_status ON assessments(status);
CREATE INDEX idx_media_assessment ON media(assessment_id);
CREATE INDEX idx_media_thumbnail ON media(thumbnail_relative_path);
CREATE INDEX idx_stages_assessment_position ON assessment_stages(assessment_id, position);
CREATE INDEX idx_stage_interval_reminders_stage ON stage_interval_reminders(stage_id);
CREATE INDEX idx_sessions_started ON sessions(started_at DESC);
CREATE INDEX idx_session_events_session_sequence ON session_events(session_id, sequence);
CREATE UNIQUE INDEX idx_cue_audio_display_name ON cue_audio(display_name COLLATE NOCASE);
CREATE INDEX idx_cue_audio_updated ON cue_audio(updated_at DESC);
