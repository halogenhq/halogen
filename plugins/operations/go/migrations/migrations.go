// Package migrations creates the Operations plugin's table, which the plugin
// adds to the application's migrations, so that migrate runs it with the
// application's own, in the order of their names.
package migrations

import "go.laravel.com/db"

// All are the plugin's migrations, in order.
var All = []db.Migration{
	{Name: "2027_01_01_000000_create_halogen_operations_runs_table", Run: createRunsTable},
}
