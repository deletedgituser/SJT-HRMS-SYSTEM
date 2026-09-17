ALTER TABLE media ADD COLUMN thumbnail_relative_path TEXT NULL;

CREATE INDEX IF NOT EXISTS idx_media_thumbnail
    ON media(thumbnail_relative_path);
