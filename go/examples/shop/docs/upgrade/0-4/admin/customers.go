// Package admin holds the panel, the filters, the endpoint and the tenant page of "Upgrade to 0.4 from 0.3"
// (docs/go/upgrade/0-4.md).
package admin

//#region upgrade/0-4/relationship-filter
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/table"

	"shop/models"
)

// WaitingTab holds the customers with a paid order that hasn't shipped.
func WaitingTab() *table.Tab {
	return table.NewTab("waiting").QueryFunc(func(_ context.Context, query *model.Builder[models.Customer], _ *models.User) *model.Builder[models.Customer] {
		return query.HasWhere("orders", func(orders *model.Builder[models.Order]) *model.Builder[models.Order] {
			return orders.WhereEq("status", models.OrderStatusProcessing)
		})
	})
}

//#endregion upgrade/0-4/relationship-filter
