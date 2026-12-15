use laravel::db::{Driver, Transaction};

/// The indexes that the lists' searches read, which find a word among a million rows without
/// reading each one.
///
/// The posts search their title, slug, excerpt and content in full: on Postgres through
/// `search_vector`, which holds their words parsed in `english_unaccent`, the `english`
/// configuration that folds accents through `unaccent`, so that "pho" finds "Phở"; on MySQL and
/// MariaDB through a `FULLTEXT` index, whose collation folds them; and on SQLite through
/// `posts_fts`, an FTS5 table of the posts whose `unicode61` tokenizer removes them, which triggers
/// keep in step with the posts. Each index lists the columns in the order in which the list searches
/// them.
///
/// The subscribers' searches look inside an address or a name, which a trigram index holds on
/// Postgres. It indexes `immutable_unaccent(column)`, `unaccent` marked immutable, which an index
/// may call where `unaccent` itself can't be. Postgres builds an index with no schema on its search
/// path, so the function names `unaccent`'s schema. Elsewhere, the subscribers search without an
/// index.
///
/// Dropping the tables leaves the configuration and the function behind, so the migration replaces
/// them when it runs again on a fresh database.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    match tx.driver() {
        Driver::Postgres => {
            for statement in [
                "CREATE EXTENSION IF NOT EXISTS pg_trgm",
                "DROP TEXT SEARCH CONFIGURATION IF EXISTS english_unaccent",
                "CREATE TEXT SEARCH CONFIGURATION english_unaccent (COPY = english)",
                "ALTER TEXT SEARCH CONFIGURATION english_unaccent \
                 ALTER MAPPING FOR hword, hword_part, word WITH unaccent, english_stem",
                "CREATE OR REPLACE FUNCTION immutable_unaccent(text) RETURNS text \
                 LANGUAGE sql IMMUTABLE PARALLEL SAFE STRICT \
                 AS $$ SELECT public.unaccent('public.unaccent'::regdictionary, $1) $$",
                "ALTER TABLE posts ADD COLUMN search_vector tsvector GENERATED ALWAYS AS (\
                 to_tsvector('english_unaccent', coalesce(title, '')) \
                 || to_tsvector('english_unaccent', coalesce(slug, '')) \
                 || to_tsvector('english_unaccent', coalesce(excerpt, '')) \
                 || to_tsvector('english_unaccent', coalesce(content, ''))) STORED",
                "CREATE INDEX posts_search_vector ON posts USING gin (search_vector)",
                "CREATE INDEX subscribers_email_trigram ON subscribers \
                 USING gin (immutable_unaccent(email) gin_trgm_ops)",
                "CREATE INDEX subscribers_first_name_trigram ON subscribers \
                 USING gin (immutable_unaccent(first_name) gin_trgm_ops)",
                "CREATE INDEX subscribers_last_name_trigram ON subscribers \
                 USING gin (immutable_unaccent(last_name) gin_trgm_ops)",
            ] {
                tx.query(statement).statement().await?;
            }
            Ok(())
        }
        Driver::MySql | Driver::MariaDb => {
            tx.schema()
                .alter("posts", |table| {
                    table.full_text(["title", "slug", "excerpt", "content"]);
                })
                .await
        }
        Driver::Sqlite => {
            for statement in [
                "CREATE VIRTUAL TABLE posts_fts USING fts5(title, slug, excerpt, content, content = 'posts', \
                 content_rowid = 'id', tokenize = 'unicode61 remove_diacritics 2')",
                "CREATE TRIGGER posts_fts_insert AFTER INSERT ON posts BEGIN \
                 INSERT INTO posts_fts (rowid, title, slug, excerpt, content) \
                 VALUES (new.id, new.title, new.slug, new.excerpt, new.content); END",
                "CREATE TRIGGER posts_fts_delete AFTER DELETE ON posts BEGIN \
                 INSERT INTO posts_fts (posts_fts, rowid, title, slug, excerpt, content) \
                 VALUES ('delete', old.id, old.title, old.slug, old.excerpt, old.content); END",
                "CREATE TRIGGER posts_fts_update AFTER UPDATE ON posts BEGIN \
                 INSERT INTO posts_fts (posts_fts, rowid, title, slug, excerpt, content) \
                 VALUES ('delete', old.id, old.title, old.slug, old.excerpt, old.content); \
                 INSERT INTO posts_fts (rowid, title, slug, excerpt, content) \
                 VALUES (new.id, new.title, new.slug, new.excerpt, new.content); END",
                "INSERT INTO posts_fts (posts_fts) VALUES ('rebuild')",
            ] {
                tx.query(statement).statement().await?;
            }
            Ok(())
        }
    }
}
