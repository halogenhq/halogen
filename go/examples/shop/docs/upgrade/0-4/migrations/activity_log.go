// Package migrations holds the migrations that the 0.4 upgrade guide asks for.
package migrations

//#region upgrade/0-4/activity-origin
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

// AddOriginToActivityLogTable gives the log of 0.3 the column that names where a write comes from.
var AddOriginToActivityLogTable = db.Migration{
	Name: "2026_12_17_090000_add_origin_to_activity_log_table",
	Run: func(ctx context.Context) error {
		return schema.Alter(ctx, "activity_log", func(table *schema.Blueprint) {
			table.JSON("origin").Nullable()
		})
	},
}

//#endregion upgrade/0-4/activity-origin
