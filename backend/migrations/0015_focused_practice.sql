ALTER TABLE practice_sessions DROP CONSTRAINT practice_sessions_mode_check;
ALTER TABLE practice_sessions ADD CONSTRAINT practice_sessions_mode_check
CHECK (mode IN ('placement','review','vocabulary','daily','listening','dialogue'));
