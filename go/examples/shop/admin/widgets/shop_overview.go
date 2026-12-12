// Package widgets holds the widgets of Shop's dashboard: how the shop did
// over the last 30 days, its revenue per week and its orders by status.
package widgets

//#region tutorial/dashboard/1
import (
	"context"
	"time"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// ShopOverview is the last 30 days' revenue, orders, new customers and
// average order, each against the 30 days before, with its day-by-day trend.
// Cancelled orders count for none of them.
type ShopOverview struct{}

func (ShopOverview) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.StatsOverview, error) {
	paid := c.Scope(model.Query[models.Order]()).WhereNe("status", models.OrderStatusCancelled)
	customers := c.Scope(model.Query[models.Customer]())

	revenue, err := daily(ctx, widgets.Sum(paid, total).Trend(placedAt))
	if err != nil {
		return nil, err
	}
	orders, err := daily(ctx, widgets.Count(paid).Trend(placedAt))
	if err != nil {
		return nil, err
	}
	signups, err := daily(ctx, widgets.Count(customers).Trend(joinedAt))
	if err != nil {
		return nil, err
	}
	average, err := daily(ctx, widgets.Avg(paid, total).Trend(placedAt))
	if err != nil {
		return nil, err
	}

	revenueStat, err := widgets.Sum(paid, total).ComparePrevious(placedAt, 30).Label("Revenue").Stat(ctx)
	if err != nil {
		return nil, err
	}
	ordersStat, err := widgets.Count(paid).ComparePrevious(placedAt, 30).Label("New orders").Stat(ctx)
	if err != nil {
		return nil, err
	}
	customersStat, err := widgets.Count(customers).ComparePrevious(joinedAt, 30).Label("New customers").Stat(ctx)
	if err != nil {
		return nil, err
	}
	averageStat, err := widgets.Avg(paid, total).ComparePrevious(placedAt, 30).Label("Average order").Stat(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewStatsOverview(
		revenueStat.Money("USD").Icon("dollar-sign").ChartColor(schema.ColorSuccess).Chart(revenue...),
		ordersStat.Icon("shopping-cart").ChartColor(schema.ColorPrimary).Chart(orders...),
		customersStat.Icon("user-plus").ChartColor(schema.ColorInfo).Chart(signups...),
		averageStat.Money("USD").Icon("receipt").ChartColor(schema.ColorWarning).Chart(average...),
	), nil
}

// daily returns the trend's value on each of the last 30 days, the
// sparkline of a stat.
func daily[M any](ctx context.Context, trend *widgets.Trend[M]) ([]float64, error) {
	days, err := trend.Per(schema.IntervalDay).Last(30).Get(ctx)
	if err != nil {
		return nil, err
	}
	points := make([]float64, len(days))
	for i, day := range days {
		points[i] = day.Aggregate
	}

	return points, nil
}

// placedAt is when an order was placed, which the overview's windows and
// trends read.
func placedAt(o *models.Order) *time.Time { return &o.PlacedAt }

// total is what the customer paid for an order.
func total(o *models.Order) *numeric.Decimal { return &o.Total }

// joinedAt is when a customer first ordered from the shop.
func joinedAt(c *models.Customer) *time.Time { return &c.CreatedAt }

//#endregion tutorial/dashboard/1
