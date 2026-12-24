ALTER TABLE users ADD COLUMN daily_goal integer NOT NULL DEFAULT 30 CHECK (daily_goal IN (20,30,50));
ALTER TABLE users ADD COLUMN english_variant text NOT NULL DEFAULT 'american' CHECK (english_variant IN ('american','british'));
ALTER TABLE users ADD COLUMN study_minutes integer NOT NULL DEFAULT 10 CHECK (study_minutes IN (5,10,15,20,30,60));
