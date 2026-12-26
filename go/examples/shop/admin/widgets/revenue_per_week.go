package widgets

//#region widgets/charts/1
//#region getting-started/tutorial-actions/dashboard-3
import (
	"context"
	"time"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// RevenuePerWeek is the revenue of each of the last 16 weeks.
type RevenuePerWeek struct{}

// Heading titles the chart on the dashboard.
func (RevenuePerWeek) Heading(context.Context, *widgets.Context[models.User, struct{}]) string {
	return "Revenue per week"
}

// Description says which weeks and orders count.
func (RevenuePerWeek) Description(context.Context, *widgets.Context[models.User, struct{}]) string {
	return "The last 16 weeks, cancelled orders excluded."
}

// Content sums the orders' totals by the week they were placed in.
func (RevenuePerWeek) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Chart, error) {
	paid := c.Scope(model.Query[models.Order]()).WhereNe("status", models.OrderStatusCancelled)
	weeks, err := widgets.NewTrend(paid, func(o *models.Order) *time.Time { return &o.PlacedAt }).
		Per(schema.IntervalWeek).
		Last(16).
		Sum(ctx, func(o *models.Order) *numeric.Decimal { return &o.Total })
	if err != nil {
		return nil, err
	}

	return widgets.NewAreaChart().
		Trend("Revenue", weeks).
		Curve(schema.CurveSmooth).
		YAxis(schema.NumberFormat{Currency: new("USD"), DecimalPlaces: new(0)}), nil
}

//#endregion getting-started/tutorial-actions/dashboard-3

//#endregion widgets/charts/1
