package widgets

//#region widgets/charts/1
//#region tutorial/dashboard/3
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

func (RevenuePerWeek) Heading(*widgets.Context[models.User, struct{}]) string {
	return "Revenue per week"
}

func (RevenuePerWeek) Description() string {
	return "The last 16 weeks, cancelled orders excluded."
}

func (RevenuePerWeek) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Chart, error) {
	paid := c.Scope(model.Query[models.Order]()).WhereNe("status", models.OrderStatusCancelled)
	weeks, err := widgets.Sum(paid, func(o *models.Order) *numeric.Decimal { return &o.Total }).
		Trend(func(o *models.Order) *time.Time { return &o.PlacedAt }).
		Per(schema.IntervalWeek).
		Last(16).
		Get(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewAreaChart().
		Trend("Revenue", weeks).
		Curve(schema.CurveSmooth).
		YAxis(schema.NumberFormat{Currency: new("USD"), DecimalPlaces: new(0)}), nil
}

//#endregion tutorial/dashboard/3

//#endregion widgets/charts/1
