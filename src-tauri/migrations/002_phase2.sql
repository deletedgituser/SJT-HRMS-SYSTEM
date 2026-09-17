CREATE TABLE IF NOT EXISTS assessments (
    id TEXT PRIMARY KEY NOT NULL,
    title TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    instructions TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL DEFAULT 'DRAFT' CHECK (status IN ('DRAFT', 'ARCHIVED')),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS media (
    id TEXT PRIMARY KEY NOT NULL,
    assessment_id TEXT NOT NULL,
    original_filename TEXT NOT NULL,
    internal_filename TEXT NOT NULL,
    relative_path TEXT NOT NULL,
    media_type TEXT NOT NULL CHECK (media_type IN ('VIDEO', 'AUDIO')),
    duration_seconds REAL NULL,
    file_size_bytes INTEGER NOT NULL,
    created_at TEXT NOT NULL,
    FOREIGN KEY (assessment_id) REFERENCES assessments(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS assessment_stages (
    id TEXT PRIMARY KEY NOT NULL,
    assessment_id TEXT NOT NULL,
    position INTEGER NOT NULL,
    stage_type TEXT NOT NULL CHECK (stage_type IN ('VIDEO', 'RESPONSE', 'INSTRUCTION')),
    title TEXT NOT NULL,
    instruction_text TEXT NOT NULL DEFAULT '',
    media_id TEXT NULL,
    response_duration_seconds INTEGER NULL,
    start_cue TEXT NOT NULL DEFAULT 'DEFAULT_BUZZ',
    end_cue TEXT NOT NULL DEFAULT 'DEFAULT_BUZZ',
    show_countdown INTEGER NOT NULL DEFAULT 1,
    auto_continue INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (assessment_id) REFERENCES assessments(id) ON DELETE CASCADE,
    FOREIGN KEY (media_id) REFERENCES media(id) ON DELETE SET NULL,
    UNIQUE (assessment_id, position)
);

CREATE TABLE IF NOT EXISTS sessions (
    id TEXT PRIMARY KEY NOT NULL,
    assessment_id TEXT NOT NULL,
    candidate_reference TEXT NULL,
    status TEXT NOT NULL CHECK (status IN ('RUNNING', 'COMPLETED', 'INTERRUPTED')),
    selected_display_id TEXT NULL,
    fullscreen INTEGER NOT NULL DEFAULT 0,
    started_at TEXT NOT NULL,
    completed_at TEXT NULL,
    FOREIGN KEY (assessment_id) REFERENCES assessments(id) ON DELETE RESTRICT
);

CREATE TABLE IF NOT EXISTS session_events (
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

CREATE INDEX IF NOT EXISTS idx_assessments_status ON assessments(status);
CREATE INDEX IF NOT EXISTS idx_media_assessment ON media(assessment_id);
CREATE INDEX IF NOT EXISTS idx_stages_assessment_position ON assessment_stages(assessment_id, position);
CREATE INDEX IF NOT EXISTS idx_sessions_started ON sessions(started_at DESC);
CREATE INDEX IF NOT EXISTS idx_session_events_session_sequence ON session_events(session_id, sequence);
