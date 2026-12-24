CREATE TABLE practice_sessions (
 id uuid PRIMARY KEY,user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
 mode text NOT NULL CHECK(mode IN ('placement','review','vocabulary')),locale text NOT NULL CHECK(locale IN ('tr','ru')),
 status text NOT NULL DEFAULT 'active' CHECK(status IN ('active','completed','abandoned')),
 questions jsonb NOT NULL,result jsonb,created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX practice_sessions_user ON practice_sessions(user_id);
CREATE TABLE practice_answers (
 session_id uuid NOT NULL REFERENCES practice_sessions(id) ON DELETE CASCADE,question_id text NOT NULL,
 feedback jsonb NOT NULL,correct boolean NOT NULL,PRIMARY KEY(session_id,question_id)
);
CREATE TABLE vocabulary_reviews (
 user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,item_id text NOT NULL,
 interval_days integer NOT NULL CHECK(interval_days BETWEEN 0 AND 60),due_at timestamptz NOT NULL,
 PRIMARY KEY(user_id,item_id)
);
ALTER TABLE users ADD COLUMN placement_result jsonb;
