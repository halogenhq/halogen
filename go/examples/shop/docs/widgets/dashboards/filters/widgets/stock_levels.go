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
	products := c.Scope(model.Query[models.Product]())
	if id := c.Filters().CategoryID; id != nil {
		products = products.WhereEq("category_id", *id)
	}
	units, err := widgets.Sum(products, func(p *models.Product) *int { return &p.Stock }).Label("Units in stock").Stat(ctx)
	if err != nil {
		return nil, err
	}
	soldOut, err := widgets.Count(products.WhereEq("stock", 0)).Label("Sold out").Stat(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewStatsOverview(units, soldOut), nil
}
