package admin

import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// UnitsSold counts the units sold of the product whose page shows it.
type UnitsSold struct{}

// Content finds the product by its slug, the key in its URL.
func (UnitsSold) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.StatsOverview, error) {
	product, err := model.Query[models.Product]().WhereEq("slug", c.RecordKey()).First(ctx)
	if err != nil {
		return nil, err
	}
	sold := model.Query[models.OrderItem]().WhereEq("product_id", product.ID)
	stat, err := widgets.NewStatAggregate(sold).Label("Units sold").
		Sum(ctx, func(item *models.OrderItem) *int32 { return &item.Quantity })
	if err != nil {
		return nil, err
	}

	return widgets.NewStatsOverview(stat), nil
}
