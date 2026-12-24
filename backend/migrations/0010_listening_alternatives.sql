CREATE TABLE lesson_skips (
 session_id uuid NOT NULL REFERENCES lesson_sessions(id) ON DELETE CASCADE,
 question_id text NOT NULL,reason text NOT NULL CHECK(reason='cannot_listen'),
 created_at timestamptz NOT NULL DEFAULT now(),PRIMARY KEY(session_id,question_id)
);
