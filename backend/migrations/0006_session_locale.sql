ALTER TABLE lesson_sessions ADD COLUMN locale text NOT NULL DEFAULT 'tr' CHECK(locale IN ('tr','ru'));
