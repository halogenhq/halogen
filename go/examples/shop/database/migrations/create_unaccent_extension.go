package migrations

//#region reference/databases/1
//#region getting-started/tutorial/products-4
//#region tables/search/4
import (
	"context"

	"go.laravel.com/db"
)

// PostgreSQL uses unaccent to fold accents in substring searches.
func createUnaccentExtension(ctx context.Context) error {
	if db.From(ctx).Dialect() != db.Postgres {
		return nil
	}
	_, err := db.Exec(ctx, "CREATE EXTENSION IF NOT EXISTS unaccent")

	return err
}

//#endregion tables/search/4
//#endregion getting-started/tutorial/products-4
//#endregion reference/databases/1
