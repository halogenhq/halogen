package migrations

//#region tables/search/9
import (
	"context"

	"go.laravel.com/db"
)

func indexCustomersEmailTrigram(ctx context.Context) error {
	if db.From(ctx).Dialect() != db.Postgres {
		return nil
	}
	for _, statement := range []string{
		"CREATE EXTENSION IF NOT EXISTS pg_trgm",
		`CREATE OR REPLACE FUNCTION immutable_unaccent(text) RETURNS text
			LANGUAGE sql IMMUTABLE PARALLEL SAFE STRICT
			AS $$ SELECT public.unaccent('public.unaccent'::regdictionary, $1) $$`,
		`CREATE INDEX customers_email_trigram ON customers
			USING gin (immutable_unaccent(email) gin_trgm_ops)`,
		"ANALYZE customers",
	} {
		if _, err := db.Exec(ctx, statement); err != nil {
			return err
		}
	}

	return nil
}

//#endregion tables/search/9
