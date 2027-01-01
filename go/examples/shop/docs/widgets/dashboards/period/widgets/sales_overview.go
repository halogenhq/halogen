package widgets

import (
	"context"
	"time"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

//#region widgets/dashboards/period-stat

// SalesOverview counts the orders of the period that the filters choose.
type SalesOverview struct{}

func (SalesOverview) Content(ctx context.Context, c *widgets.Context[models.User, SalesFilters]) (*widgets.StatsOverview, error) {
	from, to := c.Filters().Days(ctx)
	placed := func(o *models.Order) *time.Time { return &o.PlacedAt }
	orders := c.Scope(model.Query[models.Order]())
	days, err := widgets.NewTrend(orders, placed).
		Per(schema.IntervalDay).
		Between(from, to).
		Count(ctx)
	if err != nil {
		return nil, err
	}
	points := make([]float64, len(days))
	for i, day := range days {
		points[i] = day.Aggregate
	}
	stat, err := widgets.NewStatAggregate(orders).
		CompareBetween(placed, from, to).
		Label("Orders").
		Count(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewStatsOverview(stat.Chart(points...)), nil
}

//#endregion widgets/dashboards/period-stat
