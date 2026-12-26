// Package migrations creates the activity log's table as halogen:install
// --activity-log writes it, of the page "Activity Log"
// (docs/resources/activity-log.md).
package migrations

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

// All creates the activity_log table.
var All = []db.Migration{{Name: "2026_12_16_120000_create_activity_log_table", Run: createActivityLogTable}}

func createActivityLogTable(ctx context.Context) error {
	return schema.Create(ctx, "activity_log", func(table *schema.Blueprint) {
		table.ULID("id").Primary()
		table.ForeignID("user_id").Nullable().Constrained().NullOnDelete()
		table.String("panel")
		table.String("resource").Nullable()
		table.String("record_key").Nullable()
		table.Text("record_title").Nullable()
		table.String("event")
		table.String("batch").Nullable()
		table.String("tenant").Nullable()
		table.JSON("origin").Nullable()
		table.JSON("changes")
		table.ULID("restored_from").Nullable()
		table.Timestamp("created_at")

		table.Index("panel", "resource", "record_key", "created_at")
		table.Index("user_id", "created_at")
		table.Index("batch")
	})
}
