// Package migrations creates the Documents plugin's tables, which the plugin
// adds to the application's migrations, so that migrate runs them with the
// application's own, in the order of their names.
package migrations

import "go.laravel.com/db"

// All are the plugin's migrations, in order.
var All = []db.Migration{
	{Name: "2027_01_01_000000_create_halogen_documents_tables", Run: createDocumentsTables},
}
