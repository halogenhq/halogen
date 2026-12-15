package migrations

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

// MySQL, MariaDB and SQLite need no extension to ignore accents.
func createUnaccentExtension(ctx context.Context) error {
	if db.From(ctx).Dialect() != db.Postgres {
		return nil
	}
	_, err := db.Exec(ctx, "CREATE EXTENSION IF NOT EXISTS unaccent")

	return err
}

// The posts search in full: PostgreSQL in english_unaccent, which folds accents so that "pho" finds "Phở", MySQL and
// MariaDB through a FULLTEXT index's collation, and SQLite through posts_fts, which triggers keep in step.
//
// The subscribers' searches look inside an address or a name, which a trigram index holds on PostgreSQL alone. An index
// may call only an immutable function, so immutable_unaccent wraps unaccent, and names its schema since PostgreSQL
// builds an index with no schema on its search path.
//
// Dropping the tables leaves the configuration and the function behind, so the migration replaces them when it runs
// again on a fresh database.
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

func exec(ctx context.Context, statements ...string) error {
	for _, statement := range statements {
		if _, err := db.Exec(ctx, statement); err != nil {
			return err
		}
	}

	return nil
}
