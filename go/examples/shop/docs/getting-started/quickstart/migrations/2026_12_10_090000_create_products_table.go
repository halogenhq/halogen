// Package migrations holds the products table of the Go edition's page
// "Build your first resource" (docs/go/getting-started/quickstart.md).
package migrations

//#region getting-started/quickstart/2
import (
	"context"

	"go.laravel.com/schema"
)

func createProductsTable(ctx context.Context) error {
	return schema.Create(ctx, "products", func(table *schema.Blueprint) {
		table.ID()
		table.String("name")
		table.String("sku").Length(32).Unique()
		table.Decimal("price", 10, 2)
		table.Integer("stock").Default(0)
		table.Timestamps()
	})
}

//#endregion getting-started/quickstart/2
