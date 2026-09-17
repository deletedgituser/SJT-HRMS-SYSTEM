CREATE TABLE IF NOT EXISTS cue_audio (
    id TEXT PRIMARY KEY NOT NULL,
    display_name TEXT NOT NULL,
    original_filename TEXT NOT NULL,
    relative_path TEXT NOT NULL,
    mime_type TEXT NOT NULL,
    file_size_bytes INTEGER NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_cue_audio_display_name
    ON cue_audio(display_name COLLATE NOCASE);

CREATE INDEX IF NOT EXISTS idx_cue_audio_updated
    ON cue_audio(updated_at DESC);
