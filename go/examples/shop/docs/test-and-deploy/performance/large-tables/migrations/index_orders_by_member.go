package migrations

//#region test-and-deploy/performance/online-index
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

var indexOrdersByMember = db.Migration{
	Name:          "2026_12_10_020000_index_orders_by_member",
	NoTransaction: true,
	Run: func(ctx context.Context) error {
		return schema.Alter(ctx, "orders", func(table *schema.Blueprint) {
			table.Index("user_id", "placed_at").Online()
		})
	},
}

//#endregion test-and-deploy/performance/online-index
