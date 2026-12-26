package migrations

//#region upgrade/0-8/record-title
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

// AddRecordTitleToActivityLogTable gives the log the column that holds the
// title of the record that an entry is about.
var AddRecordTitleToActivityLogTable = db.Migration{
	Name: "2026_12_26_100000_add_record_title_to_activity_log_table",
	Run: func(ctx context.Context) error {
		return schema.Alter(ctx, "activity_log", func(table *schema.Blueprint) {
			table.Text("record_title").Nullable()
		})
	},
}

//#endregion upgrade/0-8/record-title
