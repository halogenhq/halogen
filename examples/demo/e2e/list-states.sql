-- The records list-states.mjs expects, on top of `migrate:fresh --seed` (Test User, id 1, with
-- three posts): 30 announcements, of which 25 are pinned, and a comment on each seeded post.
INSERT INTO announcements (title, audience, pinned, pinned_until, created_at, updated_at)
SELECT 'Notice ' || lpad(n::text, 2, '0'), 'everyone', n <= 25, CASE WHEN n <= 25 THEN now() + interval '1 day' END,
    now() - n * interval '1 minute', now()
FROM generate_series(1, 30) AS n;

INSERT INTO comments (post_id, body, created_at, updated_at)
SELECT id, 'On ' || title, now(), now() FROM posts;
