package admin

import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/filters/ternary-filter-4

// HasOrdered keeps the customers with an order, or for no, those without any.
func HasOrdered() *table.TernaryFilter {
	return table.NewQueryTernaryFilter("has_orders").Label("Has ordered").QueryFunc(hasOrders)
}

func hasOrders(_ context.Context, query *model.Builder[models.Customer], _ *models.User, value bool) (*model.Builder[models.Customer], error) {
	if value {
		return query.Has("orders"), nil
	}

	return query.DoesntHave("orders"), nil
}

//#endregion tables/filters/ternary-filter-4
