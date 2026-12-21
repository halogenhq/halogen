package migrations

//#region test-and-deploy/doctor/4
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

// An order's team looks up its member, and the categories' list sorts by their position.
var indexTheOrderLookups = db.Migration{
	Name: "2026_12_10_019000_index_the_order_lookups",
	Run: func(ctx context.Context) error {
		if err := schema.Alter(ctx, "orders", func(table *schema.Blueprint) {
			table.Index("user_id")
		}); err != nil {
			return err
		}

		return schema.Alter(ctx, "categories", func(table *schema.Blueprint) {
			table.Index("position")
		})
	},
}

//#endregion test-and-deploy/doctor/4
