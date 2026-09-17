PRAGMA foreign_keys = OFF;

CREATE TABLE assessment_stages_new (
    id TEXT PRIMARY KEY NOT NULL,
    assessment_id TEXT NOT NULL,
    position INTEGER NOT NULL,
    stage_type TEXT NOT NULL CHECK (stage_type IN ('VIDEO', 'TIMED', 'QUESTION', 'RESPONSE', 'INSTRUCTION')),
    title TEXT NOT NULL,
    instruction_text TEXT NOT NULL DEFAULT '',
    media_id TEXT NULL,
    response_duration_seconds INTEGER NULL,
    start_cue TEXT NOT NULL DEFAULT 'DEFAULT_BUZZ',
    end_cue TEXT NOT NULL DEFAULT 'DEFAULT_BUZZ',
    show_countdown INTEGER NOT NULL DEFAULT 1,
    auto_continue INTEGER NOT NULL DEFAULT 1,
    caption_text TEXT NOT NULL DEFAULT '',
    interval_duration_seconds INTEGER NULL,
    interval_start_cue TEXT NOT NULL DEFAULT 'PING',
    interval_end_cue TEXT NOT NULL DEFAULT 'INTERVAL_COMPLETE',
    requires_operator_start INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (assessment_id) REFERENCES assessments(id) ON DELETE CASCADE,
    FOREIGN KEY (media_id) REFERENCES media(id) ON DELETE SET NULL,
    UNIQUE (assessment_id, position)
);

INSERT INTO assessment_stages_new (
    id, assessment_id, position, stage_type, title, instruction_text, media_id,
    response_duration_seconds, start_cue, end_cue, show_countdown, auto_continue,
    caption_text, interval_duration_seconds, interval_start_cue, interval_end_cue,
    requires_operator_start, created_at, updated_at
)
SELECT
    id, assessment_id, position, stage_type, title, instruction_text, media_id,
    response_duration_seconds, start_cue, end_cue, show_countdown, auto_continue,
    caption_text, interval_duration_seconds, interval_start_cue, interval_end_cue,
    CASE WHEN stage_type IN ('TIMED', 'QUESTION') THEN 1 ELSE 0 END,
    created_at, updated_at
FROM assessment_stages;

DROP TABLE assessment_stages;
ALTER TABLE assessment_stages_new RENAME TO assessment_stages;

CREATE INDEX IF NOT EXISTS idx_stages_assessment_position
    ON assessment_stages(assessment_id, position);

PRAGMA foreign_keys = ON;
