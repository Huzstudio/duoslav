CREATE TABLE users (
 id uuid PRIMARY KEY, email text NOT NULL UNIQUE, password_hash text NOT NULL,
 locale text NOT NULL CHECK (locale IN ('tr','ru')), email_verified boolean NOT NULL DEFAULT false,
 timezone text NOT NULL DEFAULT 'Europe/Istanbul', role text NOT NULL DEFAULT 'learner' CHECK (role IN ('learner','editor','admin')),
 created_at timestamptz NOT NULL DEFAULT now()
);
CREATE TABLE auth_sessions (
 token_hash text PRIMARY KEY, user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
 csrf_token text NOT NULL, expires_at timestamptz NOT NULL
);
CREATE INDEX auth_sessions_user ON auth_sessions(user_id);
CREATE TABLE lesson_versions (
 lesson_id text NOT NULL, content_version text NOT NULL, payload jsonb NOT NULL,
 imported_at timestamptz NOT NULL DEFAULT now(), PRIMARY KEY (lesson_id, content_version)
);
CREATE TABLE current_lessons (
 lesson_id text PRIMARY KEY, content_version text NOT NULL,
 FOREIGN KEY (lesson_id,content_version) REFERENCES lesson_versions(lesson_id,content_version)
);
CREATE TABLE lesson_sessions (
 id uuid PRIMARY KEY, user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
 lesson_id text NOT NULL, content_version text NOT NULL,
 status text NOT NULL DEFAULT 'active' CHECK (status IN ('active','completed')),
 created_at timestamptz NOT NULL DEFAULT now(), completed_at timestamptz,
 FOREIGN KEY (lesson_id,content_version) REFERENCES lesson_versions(lesson_id,content_version)
);
CREATE INDEX lesson_sessions_user ON lesson_sessions(user_id);
CREATE TABLE operations (
 user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE, operation_id uuid NOT NULL,
 fingerprint text NOT NULL, response jsonb NOT NULL, PRIMARY KEY(user_id,operation_id)
);
CREATE TABLE answers (
 session_id uuid NOT NULL REFERENCES lesson_sessions(id) ON DELETE CASCADE,
 question_id text NOT NULL, submitted text NOT NULL, correct boolean NOT NULL,
 feedback jsonb NOT NULL, created_at timestamptz NOT NULL DEFAULT now(), PRIMARY KEY(session_id,question_id)
);
CREATE TABLE completions (
 user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE, lesson_id text NOT NULL,
 session_id uuid NOT NULL REFERENCES lesson_sessions(id), completed_at timestamptz NOT NULL DEFAULT now(),
 PRIMARY KEY(user_id,lesson_id)
);
CREATE TABLE xp_ledger (
 user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE, session_id uuid NOT NULL REFERENCES lesson_sessions(id),
 question_id text NOT NULL, amount integer NOT NULL CHECK(amount>=0), study_day date NOT NULL,
 PRIMARY KEY(user_id,session_id,question_id)
);
CREATE TABLE reviews (
 user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE, question_id text NOT NULL,
 lesson_id text NOT NULL, content_version text NOT NULL, interval_days integer NOT NULL CHECK(interval_days BETWEEN 0 AND 60),
 due_at timestamptz NOT NULL, PRIMARY KEY(user_id,question_id)
);
CREATE INDEX reviews_due ON reviews(user_id,due_at);
CREATE TABLE account_tokens (
 token_hash text PRIMARY KEY, user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
 purpose text NOT NULL CHECK(purpose IN ('verify','reset')), expires_at timestamptz NOT NULL, consumed_at timestamptz
);
CREATE TABLE email_jobs (
 id uuid PRIMARY KEY, user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
 dedupe_key text NOT NULL UNIQUE, payload jsonb NOT NULL, attempts integer NOT NULL DEFAULT 0,
 status text NOT NULL DEFAULT 'pending' CHECK(status IN ('pending','processing','accepted','failed')),
 available_at timestamptz NOT NULL DEFAULT now(), provider_id text, locked_at timestamptz,
 created_at timestamptz NOT NULL DEFAULT now()
);
CREATE TABLE rate_limits (
 bucket text NOT NULL, window_start timestamptz NOT NULL, hits integer NOT NULL DEFAULT 1,
 PRIMARY KEY(bucket,window_start)
);
