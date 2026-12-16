-- Your SQL goes here
CREATE TYPE especialization AS ENUM (
    'nature_sciences',
    'language_sciences',
    'humans_sciences',
    'maths_sciences'
);

ALTER TABLE teacher
    ALTER COLUMN area TYPE especialization
    USING lower(area)::especialization;