ALTER TABLE current_lessons ADD COLUMN source_version text;
UPDATE current_lessons SET source_version=content_version;
ALTER TABLE current_lessons ADD COLUMN position integer NOT NULL DEFAULT 0;
CREATE TABLE content_drafts (
 id uuid PRIMARY KEY, lesson_id text NOT NULL REFERENCES current_lessons(lesson_id),
 base_version text NOT NULL, author_id uuid NOT NULL REFERENCES users(id),
 payload jsonb NOT NULL, reason text NOT NULL,
 published_by uuid REFERENCES users(id), review_note text, published_at timestamptz,
 created_at timestamptz NOT NULL DEFAULT now()
);
