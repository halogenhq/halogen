-- The records posts-table.mjs expects, on top of `migrate:fresh --seed` (Test User, id 1, with
-- three posts): Bob Builder (id 2) with three drafts, 25 more drafts and a published post for
-- Test User.
INSERT INTO users (name, email, email_verified_at, password, created_at, updated_at)
SELECT 'Bob Builder', 'bob@example.com', now(), password, now(), now() FROM users WHERE email = 'test@example.com';

INSERT INTO posts (user_id, title, slug, body, published, published_at, created_at, updated_at)
SELECT 1, 'Draft ' || lpad(n::text, 2, '0'), 'draft-' || n, 'Body', false, NULL, now(), now()
FROM generate_series(1, 25) AS n;

INSERT INTO posts (user_id, title, slug, body, published, published_at, created_at, updated_at)
SELECT users.id, 'Bob post ' || n, 'bob-post-' || n, 'Body', false, NULL, now(), now()
FROM generate_series(1, 3) AS n, users
WHERE users.email = 'bob@example.com';

INSERT INTO posts (user_id, title, slug, body, published, published_at, created_at, updated_at)
VALUES (1, 'Published post', 'published-post', 'Body', true, now(), now(), now());
