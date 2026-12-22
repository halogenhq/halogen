// Package seeders is Shop's seed: fixed rows from the tables below, with no
// fake data, and times at fixed distances from the moment it runs, so that
// every run gives the same records, keys and order, the same as Rust Shop's
// team, catalog and sales.
package seeders

import (
	"context"

	laravel "go.laravel.com"
)

// All are Shop's seeders: database, which seeds the rest.
var All = []laravel.Seeder{
	{Name: "database", Run: database, WithoutEvents: true},
}

//#region getting-started/tutorial-orders/6

func database(ctx context.Context) error {
	//#region getting-started/tutorial/set-up-10
	if err := team(ctx); err != nil {
		return err
	}
	//#endregion getting-started/tutorial/set-up-10
	//#region getting-started/tutorial/products-7
	if err := catalog(ctx); err != nil {
		return err
	}

	//#endregion getting-started/tutorial/products-7
	return sales(ctx)
}

//#endregion getting-started/tutorial-orders/6
