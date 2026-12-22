package migrations

import (
	"context"

	"go.laravel.com/schema"
)

func addKeyFobSerialToUsersTable(ctx context.Context) error {
	return schema.Alter(ctx, "users", func(table *schema.Blueprint) {
		table.String("key_fob_serial").Nullable()
	})
}
