-- Add migration script here
ALTER TABLE `user_answer` ADD `survey_id` binary(16) NOT NULL;
