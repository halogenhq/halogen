package migrations

import "go.laravel.com/db"

// All lists the page's migration, as make:migration adds it to the
// application's list.
var All = []db.Migration{
	{Name: "2026_12_10_090000_create_products_table", Run: createProductsTable},
}
