// Package admin holds the late orders' tab of the page "Tabs & Saved Views"
// (docs/tables/tabs-and-saved-views.md).
package admin

//#region tables/saved-views/tabs-3
import (
	"context"
	"time"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/table"

	"shop/models"
)

// LateTab keeps the orders that wait for more than three days.
func LateTab(o *models.Order) *table.Tab {
	return table.NewTab("late").
		Constraint(&o.ShippedAt, table.IsNull()).
		QueryFunc(late)
}

func late(_ context.Context, query *model.Builder[models.Order], _ *models.User) *model.Builder[models.Order] {
	return query.WhereLt("placed_at", time.Now().Add(-72*time.Hour))
}

//#endregion tables/saved-views/tabs-3
