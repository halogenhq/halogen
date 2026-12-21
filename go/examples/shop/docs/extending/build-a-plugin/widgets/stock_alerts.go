// Package plugins contains the examples for docs/extending/build-a-plugin.md.
package plugins

//#region extending/build-a-plugin/reference-9
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// OutOfStock counts the active products that sold out.
type OutOfStock struct{}

func (OutOfStock) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.StatsOverview, error) {
	soldOut := c.Scope(model.Query[models.Product]()).
		WhereEq("status", models.ProductStatusActive).
		WhereEq("stock", 0)
	stat, err := widgets.NewStatAggregate(soldOut).Label("Out of stock").Count(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewStatsOverview(stat), nil
}

// StockAlerts brings the widget to the panel's home dashboard.
type StockAlerts struct{}

func (StockAlerts) ID() string { return "stock-alerts" }

func (StockAlerts) Schema() int { return 1 }

func (StockAlerts) Register(panel *halogen.Panel[models.User]) {
	panel.Widgets(widgets.New(OutOfStock{}))
}

//#endregion extending/build-a-plugin/reference-9
