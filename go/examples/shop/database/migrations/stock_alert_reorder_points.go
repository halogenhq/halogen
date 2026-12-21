package migrations

//#region extending/build-a-plugin/reorder-points-table
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

// The Stock alerts plugin's own table: the reorder point of each product that has one.
var stockAlertReorderPoints = db.Migration{
	Name: "2026_12_17_100000_create_stock_alert_reorder_points_table",
	Run: func(ctx context.Context) error {
		return schema.Create(ctx, "stock_alert_reorder_points", func(table *schema.Blueprint) {
			table.ForeignID("product_id").Constrained().CascadeOnDelete()
			table.Integer("reorder_below")

			table.Primary("product_id")
		})
	},
}

//#endregion extending/build-a-plugin/reorder-points-table
