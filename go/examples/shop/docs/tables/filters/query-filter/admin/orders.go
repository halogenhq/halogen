package admin

import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/filters/query-filter-4

// OrdersTable lists the orders, opening on those still to ship.
func OrdersTable(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number).Searchable()).
		Filters(
			table.NewQueryFilter("open").
				Label("To ship").
				Toggle().
				Default().
				QueryFunc(func(_ context.Context, query *model.Builder[models.Order], _ *models.User) *model.Builder[models.Order] {
					return query.WhereIn("status", []models.OrderStatus{models.OrderStatusPending, models.OrderStatusProcessing})
				}),
		)
}

//#endregion tables/filters/query-filter-4
