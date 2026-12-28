package migrations

//#region upgrade/0-8/record-title
import (
	"context"

	"go.laravel.com/schema"
)

func addRecordTitleToActivityLogTable(ctx context.Context) error {
	return schema.Alter(ctx, "activity_log", func(table *schema.Blueprint) {
		table.Text("record_title").Nullable()
	})
}

//#endregion upgrade/0-8/record-title
