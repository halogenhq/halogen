-- The Forge's posts and comments grown to 10,000 each. Each row follows from its number, so the three databases hold the same.
insert into posts (publication_id, user_id, category_id, title, slug, excerpt, content, stage, published, reading_time, visibility, published_at, created_at, updated_at)
select f.id, w.ids[1 + n % cardinality(w.ids)], case when n % 9 = 0 then null else s.ids[1 + n % cardinality(s.ids)] end,
       'Notes on release ' || n, 'bench-' || n, 'What the team behind The Forge learned from release ' || n || '.',
       '<p>Begin with the smallest change that teaches you something, measure it, and keep the notes.</p><h2>Where to start</h2><p>Most of what we learned came from reading the source.</p>',
       case when n % 2 = 0 then 'ready' else (array['pitch', 'draft', 'in_review'])[1 + n % 3] end, n % 2 = 0, 4 + n % 15, 'public',
       case when n % 2 = 0 then date_trunc('second', now()) - (n || ' hours')::interval end,
       date_trunc('second', now()) - (n + 24 || ' hours')::interval, date_trunc('second', now()) - (n + 24 || ' hours')::interval
from generate_series(1, 10000 - (select count(*)::int from posts p join publications q on q.id = p.publication_id where q.slug = 'forge')) n,
     (select id from publications where slug = 'forge') f,
     (select array_agg(id order by id) ids from users) w,
     (select array_agg(c.id order by c.id) ids from categories c join publications q on q.id = c.publication_id where q.slug = 'forge') s
order by n;

insert into comments (post_id, author_name, author_email, body, status, ip_address, created_at, updated_at)
select p.ids[1 + (n * 7919) % cardinality(p.ids)], 'Reader ' || n, 'reader.' || n || '@bench.example.org', 'Thanks, this saved me an afternoon.',
       case when n % 10 < 3 then 'pending' when n % 10 = 9 then 'spam' else 'approved' end, '203.0.113.' || 1 + n % 250,
       date_trunc('second', now()) - (n || ' hours')::interval, date_trunc('second', now()) - (n || ' hours')::interval
from generate_series(1, 10000 - (select count(*)::int from comments)) n,
     (select array_agg(p.id order by p.id) ids from posts p join publications q on q.id = p.publication_id where q.slug = 'forge') p
order by n;
