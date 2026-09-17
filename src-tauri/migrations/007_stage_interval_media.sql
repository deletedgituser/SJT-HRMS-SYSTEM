ALTER TABLE assessment_stages
ADD COLUMN interval_media_id TEXT NULL
REFERENCES media(id)
ON DELETE SET NULL;
