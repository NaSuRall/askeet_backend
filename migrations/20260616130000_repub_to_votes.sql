ALTER TABLE votes MODIFY COLUMN `type` ENUM('up', 'down', 'repub') NOT NULL;

ALTER TABLE votes ADD INDEX idx_votes_poll_id (poll_id);

ALTER TABLE votes DROP INDEX unique_vote;
ALTER TABLE votes ADD UNIQUE KEY unique_vote (user_id, poll_id, `type`);

DROP TABLE IF EXISTS user_repub;
