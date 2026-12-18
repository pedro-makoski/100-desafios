-- This file should undo anything in `up.sql`
ALTER TABLE teacher
    ALTER COLUMN area TYPE VARCHAR
    USING area::text;

DROP TYPE especialization;