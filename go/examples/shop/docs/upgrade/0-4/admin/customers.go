// Package admin holds the panel, the filters, the endpoint and the tenant page of "Upgrade to 0.4"
// (docs/prologue/upgrade/0-4.md).
package admin

//#region upgrade/0-4/relationship-filter
import (
	"go.laravel.com/model"

	"halogenhq.dev/halogen/table"

	"shop/models"
)

// WaitingTab holds the customers with a paid order that hasn't shipped.
func WaitingTab() *table.Tab {
	return table.NewTab("waiting").Scope(func(query *model.Builder[models.Customer]) *model.Builder[models.Customer] {
		return query.HasWhere("orders", func(orders *model.Builder[models.Order]) *model.Builder[models.Order] {
			return orders.WhereEq("status", models.OrderStatusProcessing)
		})
	})
}

//#endregion upgrade/0-4/relationship-filter
