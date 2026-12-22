-- Development fixtures only. Run migrations first, then:
--     docker compose run --rm seed
-- The Compose service always connects to its local postgres service and never
-- uses DATABASE_URL. This file is not embedded in the application or migrations.
-- Rerunning adds missing fixtures without resetting data or overwriting edits.
BEGIN;

DO $$
BEGIN
    IF current_database() <> 'ninedev_dev' OR current_user <> 'ninedev' THEN
        RAISE EXCEPTION 'Development fixtures require the ninedev_dev database and ninedev role';
    END IF;
END
$$;

INSERT INTO authors (name, slug, about, picture)
VALUES
    ('Ryan Porterfield', 'ixirsii', E'> I have yet to see any problem, however complicated, which, when you looked at it in the right way, did not become still more complicated.\n>\n> — Anderson''s Law', 'ryan-porterfield.webp'),
    ('Fixture Author', 'dev-author', 'A second author for **co-written** posts.', NULL)
ON CONFLICT (slug) DO NOTHING;

INSERT INTO author_links (author_id, position, icon, url, label)
SELECT authors.id, link.position, link.icon, link.url, link.label
FROM authors
JOIN (
    VALUES
        ('ixirsii', 0, 'website', 'https://www.ixirsii.tech', NULL),
        ('ixirsii', 1, 'email', 'mailto:ixirsii@9dev.tech', 'ixirsii@9dev.tech'),
        ('ixirsii', 2, 'github', 'https://github.com/ixirsii', NULL),
        ('ixirsii', 3, 'discord', 'https://discord.gg/KTgshSbEUU', NULL),
        ('ixirsii', 4, 'signal', NULL, 'Ixirsii.09'),
        ('ixirsii', 5, 'bluesky', 'https://bsky.app/profile/ixirsii.tech', NULL),
        ('ixirsii', 6, 'mastodon', 'https://mastodon.social/@ixirsii', NULL),
        ('ixirsii', 7, 'threads', 'https://www.threads.net/@ixirsii', NULL),
        ('ixirsii', 8, 'x', 'https://x.com/Ixirsii', NULL),
        ('ixirsii', 9, 'instagram', 'https://www.instagram.com/ixirsii/', NULL),
        ('ixirsii', 10, 'twitch', 'https://www.twitch.tv/ixirsii', NULL),
        ('ixirsii', 11, 'youtube', 'https://www.youtube.com/@ixirsii', NULL),
        ('ixirsii', 12, 'spotify', 'https://open.spotify.com/user/shadowhawk54', NULL),
        ('ixirsii', 13, 'anilist', 'https://anilist.co/user/Ixirsii/', NULL),
        ('ixirsii', 14, 'gitlab', 'https://gitlab.com/Ixirsii', NULL)
) AS link(author_slug, position, icon, url, label) ON link.author_slug = authors.slug
ON CONFLICT DO NOTHING;

INSERT INTO tags (name, slug)
VALUES
    ('even', 'even'),
    ('letter case', 'letter-case'),
    ('odd', 'odd'),
    ('title case', 'title-case'),
    ('unpublished', 'unpublished'),
    ('test', 'test')
ON CONFLICT DO NOTHING;

-- Eighteen test posts and one real one span three pages. Consecutive pairs
-- share a publication time to exercise the ID tie-breaker.
INSERT INTO posts (title, slug, body, preview, published_at)
SELECT
    'Test post ' || n,
    'test-post-' || n,
    format(E'## Test post %s\n\nThis fixture exercises **Markdown**, [links](https://www.rust-lang.org/) and pagination.\n\n- First item\n- Second item\n\n```rust\nlet post_number = %s;\n```', n, n),
    'Test post ' || n || ' with a `preview`.',
    CURRENT_TIMESTAMP - ((20 - n) / 2) * INTERVAL '1 day'
FROM generate_series(1, 18) AS fixture(n)
ON CONFLICT (slug) DO NOTHING;

INSERT INTO posts (title, slug, body, preview, published_at, updated_at)
VALUES
    ('I hate title case', 'i-hate-title-case', 'Title Case Is Bad And You Should Feel Bad', 'Title Case Is Bad And You Should Feel Bad', CURRENT_TIMESTAMP - INTERVAL '1 hour', CURRENT_TIMESTAMP),
    ('Unpublished', 'unpublished', 'This draft must stay hidden.', 'This draft must stay hidden.', NULL, NULL),
    ('Scheduled', 'scheduled', 'This post must stay hidden until 2099.', 'Hidden until 2099.', TIMESTAMPTZ '2099-01-01 12:00:00+00', NULL)
ON CONFLICT (slug) DO NOTHING;

INSERT INTO post_authors (post_id, author_id, position)
SELECT posts.id, authors.id, 0
FROM posts JOIN authors ON authors.slug = 'ixirsii'
ON CONFLICT DO NOTHING;

INSERT INTO post_authors (post_id, author_id, position)
SELECT posts.id, authors.id, 1
FROM posts JOIN authors ON authors.slug = 'dev-author'
WHERE posts.slug IN ('i-hate-title-case', 'test-post-18')
ON CONFLICT DO NOTHING;

INSERT INTO post_tags (post_id, tag_id)
SELECT posts.id, tags.id
FROM posts
JOIN tags ON
    (posts.slug LIKE 'test-post-%' AND tags.slug = 'test')
    OR (posts.slug ~ '^test-post-\d*[02468]$' AND tags.slug = 'even')
    OR (posts.slug ~ '^test-post-\d*[13579]$' AND tags.slug = 'odd')
    OR (posts.slug = 'i-hate-title-case' AND tags.slug IN ('letter-case', 'title-case'))
    OR (posts.slug = 'unpublished' AND tags.slug = 'unpublished')
ON CONFLICT DO NOTHING;

COMMIT;
