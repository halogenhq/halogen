package migrations

import (
	"context"

	"go.laravel.com/schema"
)

func createStoresTable(ctx context.Context) error {
	return schema.Create(ctx, "stores", func(table *schema.Blueprint) {
		table.ID()
		table.String("name")
		table.String("slug").Unique()
		table.String("logo").Nullable()
		table.Timestamps()
	})
}

func createStoreUserTable(ctx context.Context) error {
	return schema.Create(ctx, "store_user", func(table *schema.Blueprint) {
		table.ForeignID("store_id").Constrained().CascadeOnDelete()
		table.ForeignID("user_id").Constrained().CascadeOnDelete()
		table.Unique("store_id", "user_id")
	})
}
