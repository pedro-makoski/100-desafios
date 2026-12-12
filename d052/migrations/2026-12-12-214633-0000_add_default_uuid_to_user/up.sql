-- Your SQL goes here
ALTER TABLE users ALTER COLUMN id SET DEFAULT gen_random_uuid();