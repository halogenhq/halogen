// Package widgets holds the orders that wait to leave the warehouse, of the
// Go edition's page "Write a widget" (docs/go/widgets/write-a-widget.md).
package widgets

//#region widgets/write-a-widget/2
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"shop/admin"
	"shop/models"
)

// OrdersToShip is the orders that wait to leave the warehouse, each figure a
// link to its tab of the list.
type OrdersToShip struct{}

func (OrdersToShip) Heading(context.Context, *widgets.Context[models.User, struct{}]) string {
	return "To ship"
}

func (OrdersToShip) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.StatsOverview, error) {
	orders := admin.Orders()
	figure := func(status models.OrderStatus, label string, icon schema.Icon, tab string) (*widgets.Stat, error) {
		stat, err := widgets.NewStatAggregate(c.Scope(model.Query[models.Order]()).WhereEq("status", status)).
			Label(label).
			Count(ctx)
		if err != nil {
			return nil, err
		}
		url, err := widgets.NewListURL(orders).Tab(tab).URL(ctx)
		if err != nil {
			return nil, err
		}

		return stat.Icon(icon).URL(url), nil
	}
	pending, err := figure(models.OrderStatusPending, "Pending", schema.IconClock, "pending")
	if err != nil {
		return nil, err
	}
	processing, err := figure(models.OrderStatusProcessing, "Processing", schema.IconPackage, "processing")
	if err != nil {
		return nil, err
	}

	return widgets.NewStatsOverview(pending, processing), nil
}

//#endregion widgets/write-a-widget/2
