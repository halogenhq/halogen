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

//#region tutorial/orders/6

func database(ctx context.Context) error {
	//#region tutorial/set-up/10
	if err := team(ctx); err != nil {
		return err
	}
	//#endregion tutorial/set-up/10
	//#region tutorial/products/7
	if err := catalog(ctx); err != nil {
		return err
	}

	//#endregion tutorial/products/7
	return sales(ctx)
}

//#endregion tutorial/orders/6
