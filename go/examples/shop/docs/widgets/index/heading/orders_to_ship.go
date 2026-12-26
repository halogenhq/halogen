// Package widgets holds the widget whose heading names its reader, of the
// page "Dashboards and widgets" (docs/widgets/index.md).
package widgets

import (
	"context"

	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// OrdersToShip greets the member who reads it.
type OrdersToShip struct{}

//#region widgets/index/write-a-widget-3

func (OrdersToShip) Heading(_ context.Context, c *widgets.Context[models.User, struct{}]) string {
	return "To ship, " + c.User().Name
}

func (OrdersToShip) Description(context.Context, *widgets.Context[models.User, struct{}]) string {
	return "Orders that haven't left the warehouse."
}

//#endregion widgets/index/write-a-widget-3

func (OrdersToShip) Content(context.Context, *widgets.Context[models.User, struct{}]) (*widgets.StatsOverview, error) {
	return widgets.NewStatsOverview(widgets.NewStat("Pending", 7), widgets.NewStat("Processing", 6)), nil
}
