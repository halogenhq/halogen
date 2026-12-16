// Package widgets holds the widget of "Upgrade to 0.4 from 0.3" (docs/go/upgrade/0-4.md).
package widgets

//#region upgrade/0-4/widget-aggregates
import (
	"context"
	"time"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// Revenue is the last 30 days' revenue, and its line by day.
func Revenue(ctx context.Context, orders *model.Builder[models.Order]) (*widgets.Stat, error) {
	days, err := widgets.NewTrend(orders, placedAt).Per(schema.IntervalDay).Last(30).Sum(ctx, total)
	if err != nil {
		return nil, err
	}
	line := make([]float64, len(days))
	for i, day := range days {
		line[i] = day.Aggregate
	}
	revenue, err := widgets.NewStatAggregate(orders).ComparePrevious(placedAt, 30).Label("Revenue").Sum(ctx, total)
	if err != nil {
		return nil, err
	}

	return revenue.Money("USD").Chart(line...), nil
}

func placedAt(o *models.Order) *time.Time { return &o.PlacedAt }

func total(o *models.Order) *numeric.Decimal { return &o.Total }

//#endregion upgrade/0-4/widget-aggregates
