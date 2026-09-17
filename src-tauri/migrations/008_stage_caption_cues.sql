ALTER TABLE assessment_stages
ADD COLUMN caption_cues_json TEXT NOT NULL DEFAULT '[]';
