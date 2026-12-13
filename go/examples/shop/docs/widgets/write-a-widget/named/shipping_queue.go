// Package widgets holds the widget that keeps its name when its type is
// renamed, of the Go edition's page "Write a widget"
// (docs/go/widgets/write-a-widget.md).
package widgets

//#region widgets/write-a-widget/4
import (
	"context"

	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// ShippingQueue keeps the name orders-to-ship, and with it the prop and the
// query string of its earlier type.
type ShippingQueue struct{}

func (ShippingQueue) Name() string { return "orders-to-ship" }

//#endregion widgets/write-a-widget/4

func (ShippingQueue) Content(context.Context, *widgets.Context[models.User, struct{}]) (*widgets.StatsOverview, error) {
	return widgets.NewStatsOverview(), nil
}
