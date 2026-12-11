package migrations

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

// createUnaccentExtension lets the panel's search ignore accents on
// PostgreSQL through unaccent. MySQL, MariaDB and SQLite need no extension
// for it.
func createUnaccentExtension(ctx context.Context) error {
	if db.From(ctx).Dialect() != db.Postgres {
		return nil
	}
	_, err := db.Exec(ctx, "CREATE EXTENSION IF NOT EXISTS unaccent")

	return err
}

// createSearchIndexes creates the indexes that the lists' searches read,
// which find a word among a million rows without reading each one.
//
// The posts search their title, slug, excerpt and content in full: on
// PostgreSQL through a full-text index in english_unaccent, the english
// configuration that folds accents through unaccent, so that "pho" finds
// "Phở"; on MySQL and MariaDB through a FULLTEXT index, whose collation folds
// them; and on SQLite through posts_fts, an FTS5 table of the posts whose
// unicode61 tokenizer removes them, which triggers keep in step with the
// posts.
//
// The subscribers' searches look inside an address or a name, which a
// trigram index holds on PostgreSQL. It indexes immutable_unaccent(column),
// unaccent marked immutable, which an index may call where unaccent itself
// can't be, naming unaccent's schema since PostgreSQL builds an index with no
// schema on its search path. Elsewhere, the subscribers search without an
// index.
//
// Dropping the tables leaves the configuration and the function behind, so
// the migration replaces them when it runs again on a fresh database.
func createSearchIndexes(ctx context.Context) error {
	switch db.From(ctx).Dialect() {
	case db.Postgres:
		if err := exec(ctx,
			"CREATE EXTENSION IF NOT EXISTS pg_trgm",
			"DROP TEXT SEARCH CONFIGURATION IF EXISTS english_unaccent",
			"CREATE TEXT SEARCH CONFIGURATION english_unaccent (COPY = english)",
			"ALTER TEXT SEARCH CONFIGURATION english_unaccent "+
				"ALTER MAPPING FOR hword, hword_part, word WITH unaccent, english_stem",
			"CREATE OR REPLACE FUNCTION immutable_unaccent(text) RETURNS text "+
				"LANGUAGE sql IMMUTABLE PARALLEL SAFE STRICT "+
				"AS $$ SELECT public.unaccent('public.unaccent'::regdictionary, $1) $$",
			"CREATE INDEX subscribers_email_trigram ON subscribers "+
				"USING gin (immutable_unaccent(email) gin_trgm_ops)",
			"CREATE INDEX subscribers_first_name_trigram ON subscribers "+
				"USING gin (immutable_unaccent(first_name) gin_trgm_ops)",
			"CREATE INDEX subscribers_last_name_trigram ON subscribers "+
				"USING gin (immutable_unaccent(last_name) gin_trgm_ops)",
		); err != nil {
			return err
		}

		return schema.Alter(ctx, "posts", func(table *schema.Blueprint) {
			table.FullText("title", "slug", "excerpt", "content").Language("english_unaccent")
		})
	case db.MySQL, db.MariaDB:
		return schema.Alter(ctx, "posts", func(table *schema.Blueprint) {
			table.FullText("title", "slug", "excerpt", "content")
		})
	default:
		return exec(ctx,
			"CREATE VIRTUAL TABLE posts_fts USING fts5(title, slug, excerpt, content, content = 'posts', "+
				"content_rowid = 'id', tokenize = 'unicode61 remove_diacritics 2')",
			"CREATE TRIGGER posts_fts_insert AFTER INSERT ON posts BEGIN "+
				"INSERT INTO posts_fts (rowid, title, slug, excerpt, content) "+
				"VALUES (new.id, new.title, new.slug, new.excerpt, new.content); END",
			"CREATE TRIGGER posts_fts_delete AFTER DELETE ON posts BEGIN "+
				"INSERT INTO posts_fts (posts_fts, rowid, title, slug, excerpt, content) "+
				"VALUES ('delete', old.id, old.title, old.slug, old.excerpt, old.content); END",
			"CREATE TRIGGER posts_fts_update AFTER UPDATE ON posts BEGIN "+
				"INSERT INTO posts_fts (posts_fts, rowid, title, slug, excerpt, content) "+
				"VALUES ('delete', old.id, old.title, old.slug, old.excerpt, old.content); "+
				"INSERT INTO posts_fts (rowid, title, slug, excerpt, content) "+
				"VALUES (new.id, new.title, new.slug, new.excerpt, new.content); END",
			"INSERT INTO posts_fts (posts_fts) VALUES ('rebuild')",
		)
	}
}

// exec runs statements in order, stopping at the first that fails.
func exec(ctx context.Context, statements ...string) error {
	for _, statement := range statements {
		if _, err := db.Exec(ctx, statement); err != nil {
			return err
		}
	}

	return nil
}
