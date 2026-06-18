-- Add migration script here

ALTER TABLE surveys ADD COLUMN repub INT DEFAULT 0;

CREATE TABLE user_repub (
    id BINARY(16) PRIMARY KEY,
    user_id BINARY(16) NOT NULL,
    survey_id BINARY(16) NOT NULL,
    created_at TIMESTAMP NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE KEY unique_repub (user_id, survey_id),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    FOREIGN KEY (survey_id) REFERENCES surveys(id) ON DELETE CASCADE
);
