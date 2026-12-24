CREATE TABLE speech_jobs (
 id uuid PRIMARY KEY,user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
 operation_id uuid NOT NULL,fingerprint text NOT NULL,target text NOT NULL CHECK(char_length(target) BETWEEN 1 AND 600),
 content_type text NOT NULL,recording bytea CHECK(octet_length(recording)<=3145728),
 status text NOT NULL DEFAULT 'queued' CHECK(status IN ('queued','processing','completed','failed')),
 result jsonb,error text,created_at timestamptz NOT NULL DEFAULT now(),locked_at timestamptz,
 UNIQUE(user_id,operation_id)
);
CREATE INDEX speech_jobs_pending ON speech_jobs(created_at) WHERE status='queued';
