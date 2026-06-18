ALTER TABLE votes ADD INDEX idx_votes_user_id (user_id);

ALTER TABLE votes DROP INDEX unique_vote;
ALTER TABLE votes ADD UNIQUE KEY unique_vote (user_id, poll_id, `type`);

ALTER TABLE votes DROP INDEX idx_votes_user_id;

DROP TABLE IF EXISTS user_repub;
