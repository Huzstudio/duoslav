CREATE TABLE writing_submissions (
 id uuid PRIMARY KEY, user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
 lesson_id text NOT NULL, content_version text NOT NULL, question_id text NOT NULL,
 locale text NOT NULL CHECK(locale IN ('tr','ru')), body text NOT NULL CHECK(char_length(body) BETWEEN 20 AND 6000),
 operation_id uuid NOT NULL, fingerprint text NOT NULL, submit_response jsonb NOT NULL DEFAULT '{}'::jsonb,
 feedback jsonb, reviewer_id uuid REFERENCES users(id) ON DELETE SET NULL, reviewed_at timestamptz,
 created_at timestamptz NOT NULL DEFAULT now(), UNIQUE(user_id,operation_id),
 FOREIGN KEY(lesson_id,content_version) REFERENCES lesson_versions(lesson_id,content_version)
);
CREATE INDEX writing_owner ON writing_submissions(user_id,created_at DESC);
CREATE INDEX writing_pending ON writing_submissions(created_at) WHERE reviewed_at IS NULL;
