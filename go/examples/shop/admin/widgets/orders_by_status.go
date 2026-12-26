package widgets

//#region widgets/charts/3
//#region getting-started/tutorial-actions/dashboard-5
import (
	"context"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// OrdersByStatus is how the orders of the last 30 days stand, one slice per
// status.
type OrdersByStatus struct{}

// Heading titles the chart on the dashboard.
func (OrdersByStatus) Heading(context.Context, *widgets.Context[models.User, struct{}]) string {
	return "Orders by status"
}

// Description says which orders count.
func (OrdersByStatus) Description(context.Context, *widgets.Context[models.User, struct{}]) string {
	return "Placed in the last 30 days."
}

// Content counts the orders of each status in one query, with 0 for a
// status that no order holds, so that it still has its label.
func (OrdersByStatus) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Chart, error) {
	since := date.Now(ctx).Add(-30 * 24 * time.Hour)
	recent := c.Scope(model.Query[models.Order]()).WhereGe("placed_at", since)
	groups, err := widgets.NewValuesPartition(recent, func(o *models.Order) *models.OrderStatus { return &o.Status }).
		EnumOptions(models.OrderStatuses...).
		Count(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewDoughnutChart().Partition("Orders", groups), nil
}

//#endregion getting-started/tutorial-actions/dashboard-5

//#endregion widgets/charts/3
