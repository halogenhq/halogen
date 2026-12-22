// Package widgets holds the widget that keeps its name when its type is
// renamed, of the page "Dashboards and widgets" (docs/widgets/index.md).
package widgets

import (
	"context"

	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

//#region widgets/index/write-a-widget-4

// ShippingQueue keeps the name orders-to-ship, and with it the prop and the
// query string of its earlier type.
type ShippingQueue struct{}

func (ShippingQueue) Name() string { return "orders-to-ship" }

//#endregion widgets/index/write-a-widget-4

func (ShippingQueue) Content(context.Context, *widgets.Context[models.User, struct{}]) (*widgets.StatsOverview, error) {
	return widgets.NewStatsOverview(), nil
}
