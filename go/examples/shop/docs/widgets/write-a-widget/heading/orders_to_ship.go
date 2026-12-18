// Package widgets holds the widget whose heading names its reader, of the Go
// edition's page "Write a widget" (docs/go/widgets/write-a-widget.md).
package widgets

import (
	"context"

	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// OrdersToShip greets the member who reads it.
type OrdersToShip struct{}

//#region widgets/write-a-widget/3

func (OrdersToShip) Heading(_ context.Context, c *widgets.Context[models.User, struct{}]) string {
	return "To ship, " + c.User().Name
}

//#endregion widgets/write-a-widget/3

func (OrdersToShip) Content(context.Context, *widgets.Context[models.User, struct{}]) (*widgets.StatsOverview, error) {
	return widgets.NewStatsOverview(), nil
}
