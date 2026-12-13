// Package migrations indexes what halogen:doctor finds unindexed, of the Go
// edition's page "Check a release with halogen:doctor"
// (docs/go/deployment/doctor.md).
package migrations

//#region deployment/doctor/4
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

// indexTheOrderLookups indexes the orders' member, whom an order's team
// looks up, and the categories' position, which sorts their list.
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

//#endregion deployment/doctor/4

// All indexes the lookups.
var All = []db.Migration{indexTheOrderLookups}
