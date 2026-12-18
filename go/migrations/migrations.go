// Package migrations creates the Media library plugin's tables, which the
// plugin adds to the application's migrations, so that migrate runs them
// with the application's own, in the order of their names.
package migrations

import "go.laravel.com/db"

// All are the plugin's migrations, in order.
var All = []db.Migration{
	{Name: "2026_12_17_000000_create_example_table", Run: createExampleTable},
}
