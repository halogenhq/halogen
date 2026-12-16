package migrations

//#region tables/search/stored-vector-migration
import (
	"context"

	"go.laravel.com/db"
)

func storeProductsSearchVector(ctx context.Context) error {
	if db.From(ctx).Dialect() != db.Postgres {
		return nil
	}
	for _, statement := range []string{
		`ALTER TABLE products ADD COLUMN search_vector tsvector GENERATED ALWAYS AS (
			to_tsvector('english', coalesce(name, ''))
			|| to_tsvector('english', coalesce(description, ''))) STORED`,
		"CREATE INDEX products_search_vector ON products USING gin (search_vector)",
	} {
		if _, err := db.Exec(ctx, statement); err != nil {
			return err
		}
	}

	return nil
}

//#endregion tables/search/stored-vector-migration
