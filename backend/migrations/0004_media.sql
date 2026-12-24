CREATE TABLE media_uploads (
 id uuid PRIMARY KEY, user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
 operation_id uuid NOT NULL, fingerprint text NOT NULL, bucket text NOT NULL,
 purpose text NOT NULL CHECK(purpose IN ('lesson','recording')),
 content_type text NOT NULL, size_bytes bigint NOT NULL CHECK(size_bytes BETWEEN 1 AND 10485760),
 sha256 text NOT NULL, status text NOT NULL DEFAULT 'pending' CHECK(status IN ('pending','ready','deleted')),
 created_at timestamptz NOT NULL DEFAULT now(), UNIQUE(user_id,operation_id)
);
