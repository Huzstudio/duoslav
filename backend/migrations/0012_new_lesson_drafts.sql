CREATE SEQUENCE original_catalog_id START WITH 200000;
CREATE TABLE new_lesson_drafts (
 id uuid PRIMARY KEY, author_id uuid REFERENCES users(id) ON DELETE SET NULL,
 operation_id uuid NOT NULL, fingerprint text NOT NULL, lesson_id text NOT NULL,
 payload jsonb NOT NULL, reason text NOT NULL, create_response jsonb NOT NULL DEFAULT '{}'::jsonb,
 published_by uuid REFERENCES users(id) ON DELETE SET NULL,
 review_note text, published_at timestamptz, created_at timestamptz NOT NULL DEFAULT now(),
 UNIQUE(author_id,operation_id)
);
CREATE INDEX new_lesson_drafts_pending ON new_lesson_drafts(created_at) WHERE published_at IS NULL;
