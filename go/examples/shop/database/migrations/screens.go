package migrations

import (
	"context"

	"go.laravel.com/schema"
)

func createScreensTable(ctx context.Context) error {
	return schema.Create(ctx, "halogen_screens", func(table *schema.Blueprint) {
		table.ULID("id").Primary()
		// MySQL and MariaDB index a key of 3072 bytes at most.
		table.String("panel").Length(64)
		table.ForeignID("user_id").Constrained().CascadeOnDelete()
		table.String("title").Length(120)
		table.LongText("screen")
		table.Boolean("shared").Default(false)
		table.Boolean("pinned").Default(false)
		table.Timestamps()

		table.Index("panel", "user_id")
		table.Index("panel", "shared")
	})
}
