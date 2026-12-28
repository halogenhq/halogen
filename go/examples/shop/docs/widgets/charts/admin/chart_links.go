package admin

import (
	"context"
	"time"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

//#region widgets/charts/trend-links

// OrdersPlaced is the orders of each of the last 14 days, each a link to
// them.
func OrdersPlaced(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Chart, error) {
	placed := func(o *models.Order) *time.Time { return &o.PlacedAt }
	days, err := widgets.NewTrend(c.Scope(model.Query[models.Order]()), placed).
		Last(14).
		URLFunc(func(_ context.Context, days string) (*widgets.ListURL[models.Order], error) {
			return widgets.NewListURL(Orders()).Filter(placed, days), nil
		}).
		Count(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewBarChart().Trend("Orders", days), nil
}

//#endregion widgets/charts/trend-links

//#region widgets/charts/partition-links

// ProductsByStatus is the products of each status, each a link to them.
func ProductsByStatus(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Chart, error) {
	status := func(p *models.Product) *models.ProductStatus { return &p.Status }
	statuses, err := widgets.NewValuesPartition(c.Scope(model.Query[models.Product]()), status).
		EnumOptions(models.ProductStatuses...).
		URLFunc(func(_ context.Context, value string) (*widgets.ListURL[models.Product], error) {
			return widgets.NewListURL(Products()).Filter(status, value), nil
		}).
		Count(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewPieChart().Partition("Products", statuses), nil
}

//#endregion widgets/charts/partition-links

//#region widgets/charts/dataset-links

// WaitingOrders leads the pending orders to their tab. The lost ones have no
// list.
func WaitingOrders() *widgets.Chart {
	return widgets.NewBarChart().
		Labels("Pending", "Lost").
		Dataset(widgets.NewDataset("Orders", 12, 3).URLs(widgets.NewListURL(Orders()).Tab("pending"), nil))
}

//#endregion widgets/charts/dataset-links
