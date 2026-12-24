ALTER TABLE email_jobs ADD COLUMN delivery_status text NOT NULL DEFAULT 'unknown';
ALTER TABLE email_jobs ADD COLUMN delivery_event_at timestamptz;
CREATE TABLE email_events (
 event_id text PRIMARY KEY, fingerprint text NOT NULL, provider_id text NOT NULL,
 event_type text NOT NULL, event_at timestamptz NOT NULL, received_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX email_jobs_pending ON email_jobs(available_at) WHERE status IN ('pending','processing');
