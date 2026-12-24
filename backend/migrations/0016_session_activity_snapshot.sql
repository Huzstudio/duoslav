-- Preserve the exact assessable set for sessions opened before new media is available.
ALTER TABLE lesson_sessions ADD COLUMN question_ids jsonb;
