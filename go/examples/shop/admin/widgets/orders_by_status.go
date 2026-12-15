package widgets

//#region widgets/charts/3
//#region tutorial/dashboard/5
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
func (OrdersByStatus) Heading(*widgets.Context[models.User, struct{}]) string {
	return "Orders by status"
}

// Description says which orders count.
func (OrdersByStatus) Description() string {
	return "Placed in the last 30 days."
}

// Content counts the orders of each status, so that one without orders still
// has its label.
func (OrdersByStatus) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Chart, error) {
	since := date.Now(ctx).Add(-30 * 24 * time.Hour)
	labels := make([]string, len(models.OrderStatuses))
	counts := make([]float64, len(models.OrderStatuses))
	for i, status := range models.OrderStatuses {
		count, err := c.Scope(model.Query[models.Order]()).
			WhereGe("placed_at", since).
			WhereEq("status", status).
			Count(ctx)
		if err != nil {
			return nil, err
		}
		labels[i], counts[i] = status.Label(), float64(count)
	}

	return widgets.NewDoughnutChart().Labels(labels...).Dataset(widgets.NewDataset("Orders", counts...)), nil
}

//#endregion tutorial/dashboard/5

//#endregion widgets/charts/3
