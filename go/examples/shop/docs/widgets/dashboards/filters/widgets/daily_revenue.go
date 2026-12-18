package widgets

//#region widgets/dashboards/6
import (
	"context"
	"time"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// DailyRevenue is the revenue of each day that the reports' filters name.
type DailyRevenue struct{}

func (DailyRevenue) Heading(context.Context, *widgets.Context[models.User, ReportFilters]) string {
	return "Revenue per day"
}

func (DailyRevenue) Content(ctx context.Context, c *widgets.Context[models.User, ReportFilters]) (*widgets.Chart, error) {
	from, to := c.Filters().Days(ctx)
	paid := c.Scope(model.Query[models.Order]()).WhereNe("status", models.OrderStatusCancelled)
	days, err := widgets.NewTrend(paid, func(o *models.Order) *time.Time { return &o.PlacedAt }).
		Per(schema.IntervalDay).
		Between(from, to).
		Sum(ctx, func(o *models.Order) *numeric.Decimal { return &o.Total })
	if err != nil {
		return nil, err
	}

	return widgets.NewBarChart().Trend("Revenue", days), nil
}

//#endregion widgets/dashboards/6
