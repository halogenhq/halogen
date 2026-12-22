package widgets

import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// StockLevels is how many units of the filters' category the warehouse
// holds, and how many of its products are sold out.
type StockLevels struct{}

func (StockLevels) Content(ctx context.Context, c *widgets.Context[models.User, ReportFilters]) (*widgets.StatsOverview, error) {
	//#region widgets/dashboards/filtered-stock
	products := c.Scope(model.Query[models.Product]())
	if id := c.Filters().CategoryID; id != nil {
		products = products.WhereEq("category_id", *id)
	}
	//#endregion widgets/dashboards/filtered-stock
	units, err := widgets.NewStatAggregate(products).Label("Units in stock").Sum(ctx, func(p *models.Product) *int { return &p.Stock })
	if err != nil {
		return nil, err
	}
	soldOut, err := widgets.NewStatAggregate(products.WhereEq("stock", 0)).Label("Sold out").Count(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewStatsOverview(units, soldOut), nil
}
