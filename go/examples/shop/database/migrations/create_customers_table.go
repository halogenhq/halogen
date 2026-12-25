package migrations

//#region getting-started/tutorial-orders/customers-1
import (
	"context"

	"go.laravel.com/schema"
)

func createCustomersTable(ctx context.Context) error {
	return schema.Create(ctx, "customers", func(table *schema.Blueprint) {
		table.ID()
		table.String("name")
		table.String("email").Unique()
		table.String("phone").Length(32).Nullable()
		table.String("country").Length(100)
		table.Timestamps()

		// The list's sort by name, and the dashboard's new customers.
		table.Index("name")
		table.Index("created_at")
	})
}

//#endregion getting-started/tutorial-orders/customers-1
