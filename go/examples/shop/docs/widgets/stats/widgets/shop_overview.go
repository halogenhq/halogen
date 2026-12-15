// Package widgets holds the samples of the Go edition's page "Stats widgets"
// (docs/go/widgets/stats.md) that a panel's widgets package holds.
package widgets

//#region widgets/stats/1
import (
	"context"
	"time"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// ShopOverview is the last 30 days' revenue and orders, against the 30 days
// before.
type ShopOverview struct{}

func (ShopOverview) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.StatsOverview, error) {
	paid := c.Scope(model.Query[models.Order]()).WhereNe("status", models.OrderStatusCancelled)
	placedAt := func(o *models.Order) *time.Time { return &o.PlacedAt }
	total := func(o *models.Order) *numeric.Decimal { return &o.Total }

	days, err := widgets.NewTrend(paid, placedAt).Per(schema.IntervalDay).Last(30).Sum(ctx, total)
	if err != nil {
		return nil, err
	}
	revenue := make([]float64, len(days))
	for i, day := range days {
		revenue[i] = day.Aggregate
	}

	revenueStat, err := widgets.NewStatAggregate(paid).ComparePrevious(placedAt, 30).Label("Revenue").Sum(ctx, total)
	if err != nil {
		return nil, err
	}
	ordersStat, err := widgets.NewStatAggregate(paid).ComparePrevious(placedAt, 30).Label("New orders").Count(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewStatsOverview(
		revenueStat.Money("USD").Icon(schema.IconDollarSign).ChartColor(schema.ColorSuccess).Chart(revenue...),
		ordersStat.Icon(schema.IconShoppingCart),
	), nil
}

//#endregion widgets/stats/1
