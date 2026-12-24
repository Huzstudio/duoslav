-- Every assessed answer, including practice; the adaptive engine's evidence base.
CREATE TABLE exercise_attempts (
 id bigserial PRIMARY KEY, user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
 source text NOT NULL CHECK(source IN ('lesson','practice')), session_id uuid NOT NULL,
 lesson_id text NOT NULL, question_id text NOT NULL, question_type text NOT NULL,
 correct boolean NOT NULL, response_ms integer CHECK(response_ms BETWEEN 0 AND 3600000),
 error_type text, attempt_number integer NOT NULL CHECK(attempt_number>=1), study_day date NOT NULL,
 created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX exercise_attempts_user_topic ON exercise_attempts(user_id,lesson_id,created_at DESC);
CREATE INDEX exercise_attempts_user_recent ON exercise_attempts(user_id,created_at DESC);
-- Per-type response-time baseline (median of recent correct, timed answers).
CREATE INDEX exercise_attempts_timing ON exercise_attempts(user_id,question_type,id DESC) WHERE correct AND response_ms IS NOT NULL;
-- Aggregated per-topic (lesson) state so planning never rescans the attempt history.
CREATE TABLE topic_progress (
 user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE, lesson_id text NOT NULL,
 mastery real NOT NULL DEFAULT 0, attempts integer NOT NULL DEFAULT 0, correct integer NOT NULL DEFAULT 0,
 recent_accuracy real NOT NULL DEFAULT 0, fluency real, avg_response_ms integer, timed_attempts integer NOT NULL DEFAULT 0,
 consecutive_correct integer NOT NULL DEFAULT 0, consecutive_wrong integer NOT NULL DEFAULT 0,
 stage smallint NOT NULL DEFAULT 0, next_review_at timestamptz NOT NULL DEFAULT now(),
 last_practiced_at timestamptz NOT NULL DEFAULT now(), success_days integer NOT NULL DEFAULT 0,
 last_success_day date, last_lapse_day date, correct_types text[] NOT NULL DEFAULT '{}',
 error_counts jsonb NOT NULL DEFAULT '{}'::jsonb, last_error_type text,
 PRIMARY KEY(user_id,lesson_id)
);
CREATE INDEX topic_progress_due ON topic_progress(user_id,next_review_at);
ALTER TABLE practice_sessions DROP CONSTRAINT practice_sessions_mode_check;
ALTER TABLE practice_sessions ADD CONSTRAINT practice_sessions_mode_check CHECK(mode IN ('placement','review','vocabulary','daily'));
-- Backfill existing lesson answers (no timing or error data existed). Topic state is rebuilt from
-- these rows by the `rebuild-learning-state` command, which replays them through the Rust engine.
INSERT INTO exercise_attempts(user_id,source,session_id,lesson_id,question_id,question_type,correct,attempt_number,study_day,created_at)
SELECT ls.user_id,'lesson',a.session_id,ls.lesson_id,a.question_id,
 COALESCE((SELECT q->>'type' FROM lesson_versions lv,jsonb_array_elements(lv.payload->'questions') q WHERE lv.lesson_id=ls.lesson_id AND lv.content_version=ls.content_version AND q->>'id'=a.question_id LIMIT 1),'unknown'),
 a.correct,row_number() OVER (PARTITION BY ls.user_id,a.question_id ORDER BY a.created_at,a.session_id),
 (a.created_at AT TIME ZONE u.timezone)::date,a.created_at
FROM answers a JOIN lesson_sessions ls ON ls.id=a.session_id JOIN users u ON u.id=ls.user_id
WHERE u.deleting_at IS NULL;
