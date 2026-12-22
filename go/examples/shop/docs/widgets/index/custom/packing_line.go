// Package widgets holds the widget that a component of the application draws,
// of docs/widgets/index.md.
package widgets

//#region widgets/index/custom-widget
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// PackingLineData is what the PackingLine component receives.
type PackingLineData struct {
	Pending    int `json:"pending"`
	Processing int `json:"processing"`
}

func (PackingLineData) Component() string { return "PackingLine" }
func (PackingLineData) WhenVisible() bool { return true }

// PackingLine is the orders on their way through the warehouse.
type PackingLine struct{}

func (PackingLine) Heading(context.Context, *widgets.Context[models.User, struct{}]) string {
	return "Packing line"
}

func (PackingLine) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Custom[PackingLineData], error) {
	orders := c.Scope(model.Query[models.Order]())
	pending, err := orders.WhereEq("status", models.OrderStatusPending).Count(ctx)
	if err != nil {
		return nil, err
	}
	processing, err := orders.WhereEq("status", models.OrderStatusProcessing).Count(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewCustom(PackingLineData{Pending: pending, Processing: processing}), nil
}

//#endregion widgets/index/custom-widget
