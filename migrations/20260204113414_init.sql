-- Add migration script here
PRAGMA foreign_keys = ON;
CREATE TABLE IF NOT EXISTS random_maths (
            user TEXT NOT NULL,
            duration DECIMAL NOT NULL,
            correct BOOLEAN NOT NULL
        );