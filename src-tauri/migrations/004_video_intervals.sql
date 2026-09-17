PRAGMA foreign_keys = OFF;
CREATE TABLE sessions_new (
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
INSERT INTO sessions_new SELECT id,assessment_id,candidate_reference,status,selected_display_id,fullscreen,started_at,completed_at FROM sessions;
DROP TABLE sessions;
ALTER TABLE sessions_new RENAME TO sessions;
CREATE INDEX IF NOT EXISTS idx_sessions_started ON sessions(started_at DESC);
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS stage_interval_reminders (
    id TEXT PRIMARY KEY NOT NULL,
    stage_id TEXT NOT NULL,
    seconds_remaining INTEGER NOT NULL,
    cue_name TEXT NOT NULL,
    UNIQUE(stage_id, seconds_remaining),
    FOREIGN KEY(stage_id) REFERENCES assessment_stages(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_stage_interval_reminders_stage
    ON stage_interval_reminders(stage_id);
