package migrations

//#region upgrade/0-5/activity-restored-from
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

// AddRestoredFromToActivityLogTable gives the log of 0.4 the column that
// names the entry whose earlier values a restore put back.
var AddRestoredFromToActivityLogTable = db.Migration{
	Name: "2026_12_21_090000_add_restored_from_to_activity_log_table",
	Run: func(ctx context.Context) error {
		return schema.Alter(ctx, "activity_log", func(table *schema.Blueprint) {
			table.ULID("restored_from").Nullable()
		})
	},
}

//#endregion upgrade/0-5/activity-restored-from
