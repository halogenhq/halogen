// Package migrations creates the table that keeps the checks' runs, the
// port's health_check_result_history_items, which the plugin adds to the
// application's migrations, so that migrate creates it with the application's
// own.
package migrations

import (
	health "github.com/spatie/laravel-health-go"
	"go.laravel.com/db"
)

// All are the plugin's migrations, in order.
var All = []db.Migration{
	{Name: "2026_12_17_000000_create_health_check_result_history_items_table", Run: health.CreateHistoryTable},
}
