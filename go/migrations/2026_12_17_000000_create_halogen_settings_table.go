package migrations

import (
	"context"

	"go.laravel.com/schema"
)

func createSettingsTable(ctx context.Context) error {
	return schema.Create(ctx, "halogen_settings", func(table *schema.Blueprint) {
		table.ID()
		table.String("name")
		// The key of the group's tenant, or "" for the application's group,
		// since a unique index takes no NULL as equal to another.
		table.String("tenant").Default("")
		table.Text("payload")
		table.BigInteger("revision").Default(0)
		table.Timestamps()
		table.Unique("name", "tenant")
	})
}
