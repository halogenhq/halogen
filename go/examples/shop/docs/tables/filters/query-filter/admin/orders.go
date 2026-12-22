package admin

import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/filters/query-filter-4

// ToShip opens the list on the orders still to ship.
func ToShip() *table.QueryFilter {
	return table.NewQueryFilter("open").
		Label("To ship").
		Default().
		QueryFunc(func(_ context.Context, query *model.Builder[models.Order], _ *models.User) *model.Builder[models.Order] {
			return query.WhereIn("status", []models.OrderStatus{models.OrderStatusPending, models.OrderStatusProcessing})
		})
}

//#endregion tables/filters/query-filter-4
