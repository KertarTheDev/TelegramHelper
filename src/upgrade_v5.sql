-- Only used for pre-v5 databases. Keep usage, request IDs and the cursor.
DELETE FROM research_events WHERE job IN (SELECT id FROM jobs WHERE lane=1);
UPDATE jobs SET status='cancelled',event='null' WHERE lane=1;
UPDATE outbound SET status='cancelled',body='null'
WHERE status='queued' AND (json_extract(body,'$.chat_id')<0
    OR key GLOB 'draft*:*' OR key GLOB 'flag:*');
DELETE FROM settings WHERE key='paused';
DROP TABLE IF EXISTS drafts;
DROP TABLE IF EXISTS cases;
DROP TABLE IF EXISTS comments;
DROP TABLE IF EXISTS threads;
