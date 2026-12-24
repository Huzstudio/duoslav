CREATE TABLE content_reports (
 id uuid PRIMARY KEY,user_id uuid REFERENCES users(id) ON DELETE SET NULL,operation_id uuid NOT NULL,
 fingerprint text NOT NULL,lesson_id text NOT NULL,content_version text NOT NULL,question_id text,
 kind text NOT NULL CHECK(kind IN ('answer_rejected','content_error','audio_problem','other')),
 message text NOT NULL,submitted text,status text NOT NULL DEFAULT 'open' CHECK(status IN ('open','resolved','dismissed')),
 resolution text,resolved_by uuid REFERENCES users(id) ON DELETE SET NULL,created_at timestamptz NOT NULL DEFAULT now(),
 UNIQUE(user_id,operation_id),FOREIGN KEY(lesson_id,content_version) REFERENCES lesson_versions(lesson_id,content_version)
);
CREATE INDEX content_reports_status ON content_reports(status,created_at);
CREATE INDEX content_reports_user ON content_reports(user_id);
ALTER TABLE users ADD COLUMN deleting_at timestamptz;
ALTER TABLE content_drafts ALTER COLUMN author_id DROP NOT NULL;
ALTER TABLE content_drafts DROP CONSTRAINT content_drafts_author_id_fkey;
ALTER TABLE content_drafts ADD FOREIGN KEY(author_id) REFERENCES users(id) ON DELETE SET NULL;
ALTER TABLE content_drafts DROP CONSTRAINT content_drafts_published_by_fkey;
ALTER TABLE content_drafts ADD FOREIGN KEY(published_by) REFERENCES users(id) ON DELETE SET NULL;
CREATE TABLE account_cleanup (
 user_id uuid PRIMARY KEY,objects jsonb NOT NULL,attempts integer NOT NULL DEFAULT 0,
 available_at timestamptz NOT NULL DEFAULT now(),created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX account_tokens_user ON account_tokens(user_id);
CREATE INDEX email_jobs_user ON email_jobs(user_id);
CREATE INDEX media_uploads_user ON media_uploads(user_id);
CREATE INDEX content_drafts_author ON content_drafts(author_id);
CREATE INDEX content_drafts_reviewer ON content_drafts(published_by);
