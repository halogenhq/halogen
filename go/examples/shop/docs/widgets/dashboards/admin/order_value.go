package admin

//#region widgets/dashboards/table-query
import (
	"context"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// OrderValue is the value of the orders in the open tab.
type OrderValue struct{}

func (OrderValue) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.StatsOverview, error) {
	orders := c.Scope(model.Query[models.Order]())
	if query, ok := c.TableQuery(); ok && query.Tab != nil && *query.Tab == "pending" {
		orders = orders.WhereEq("status", models.OrderStatusPending)
	}
	value, err := widgets.NewStatAggregate(orders).Label("Order value").Sum(ctx, func(o *models.Order) *numeric.Decimal { return &o.Total })
	if err != nil {
		return nil, err
	}

	return widgets.NewStatsOverview(value.Money("USD")), nil
}

//#endregion widgets/dashboards/table-query
