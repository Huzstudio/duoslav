-- Skill and grammar concept of each attempt (see content/concepts.json). Existing rows stay NULL
-- until `rebuild-learning-state` tags them from current content.
ALTER TABLE exercise_attempts ADD COLUMN skill text CHECK(skill IN ('grammar','vocabulary','reading','listening','writing'));
ALTER TABLE exercise_attempts ADD COLUMN concept text;
CREATE INDEX exercise_attempts_user_concept ON exercise_attempts(user_id,concept) WHERE concept IS NOT NULL;
