// Package migrations creates the announcements' table, of the Go edition's
// page "Package and publish a plugin" (docs/go/plugins/publish.md).
package migrations

//#region plugins/publish/8
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

// All are the plugin's migrations, in order.
var All = []db.Migration{
	{Name: "2026_12_01_090000_create_announcements_table", Run: createAnnouncementsTable},
}

func createAnnouncementsTable(ctx context.Context) error {
	return schema.Create(ctx, "announcements", func(table *schema.Blueprint) {
		table.ID()
		table.String("title")
		table.Timestamps()
	})
}

//#endregion plugins/publish/8
