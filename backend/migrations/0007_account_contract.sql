ALTER TABLE users ADD COLUMN display_name text CHECK (char_length(display_name) BETWEEN 1 AND 80);
ALTER TABLE users ADD COLUMN onboarded boolean NOT NULL DEFAULT false;
ALTER TABLE users ADD COLUMN theme text NOT NULL DEFAULT 'system' CHECK(theme IN ('system','light','dark'));
ALTER TABLE users ADD COLUMN sound boolean NOT NULL DEFAULT true;
ALTER TABLE users ADD COLUMN reduced_motion boolean NOT NULL DEFAULT false;
ALTER TABLE users ADD COLUMN slow_audio boolean NOT NULL DEFAULT false;
ALTER TABLE users ADD COLUMN reminders boolean NOT NULL DEFAULT false;
ALTER TABLE users ADD COLUMN learning_goal text CHECK(learning_goal IN ('daily','travel','work','study','exam','culture'));
ALTER TABLE users ADD COLUMN start_point text NOT NULL DEFAULT 'beginning' CHECK(start_point IN ('beginning','placement'));
