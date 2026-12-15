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

// Content reads each stat's figure and its sparkline apart: the sparkline is
// the trend's days, the figure the whole 30 days.
func (ShopOverview) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.StatsOverview, error) {
	paid := c.Scope(model.Query[models.Order]()).WhereNe("status", models.OrderStatusCancelled)
	customers := c.Scope(model.Query[models.Customer]())

	revenue, err := lastMonth(paid, placedAt).Sum(ctx, total)
	if err != nil {
		return nil, err
	}
	orders, err := lastMonth(paid, placedAt).Count(ctx)
	if err != nil {
		return nil, err
	}
	signups, err := lastMonth(customers, joinedAt).Count(ctx)
	if err != nil {
		return nil, err
	}
	average, err := lastMonth(paid, placedAt).Avg(ctx, total)
	if err != nil {
		return nil, err
	}

	revenueStat, err := widgets.NewStatAggregate(paid).ComparePrevious(placedAt, 30).Label("Revenue").Sum(ctx, total)
	if err != nil {
		return nil, err
	}
	ordersStat, err := widgets.NewStatAggregate(paid).ComparePrevious(placedAt, 30).Label("New orders").Count(ctx)
	if err != nil {
		return nil, err
	}
	customersStat, err := widgets.NewStatAggregate(customers).ComparePrevious(joinedAt, 30).Label("New customers").Count(ctx)
	if err != nil {
		return nil, err
	}
	averageStat, err := widgets.NewStatAggregate(paid).ComparePrevious(placedAt, 30).Label("Average order").Avg(ctx, total)
	if err != nil {
		return nil, err
	}

	return widgets.NewStatsOverview(
		revenueStat.Money("USD").Icon(schema.IconDollarSign).ChartColor(schema.ColorSuccess).Chart(points(revenue)...),
		ordersStat.Icon(schema.IconShoppingCart).ChartColor(schema.ColorPrimary).Chart(points(orders)...),
		customersStat.Icon(schema.IconUserPlus).ChartColor(schema.ColorInfo).Chart(points(signups)...),
		averageStat.Money("USD").Icon(schema.IconReceipt).ChartColor(schema.ColorWarning).Chart(points(average)...),
	), nil
}

// lastMonth returns the trend of query's rows by date on each of the last 30
// days, the sparkline of a stat.
func lastMonth[M any](query *model.Builder[M], date func(m *M) *time.Time) *widgets.Trend[M] {
	return widgets.NewTrend(query, date).Per(schema.IntervalDay).Last(30)
}

// points returns the trend's values, in order.
func points(days []widgets.TrendValue) []float64 {
	values := make([]float64, len(days))
	for i, day := range days {
		values[i] = day.Aggregate
	}

	return values
}

// placedAt is when an order was placed, which the overview's windows and
// trends read.
func placedAt(o *models.Order) *time.Time { return &o.PlacedAt }

// total is what the customer paid for an order.
func total(o *models.Order) *numeric.Decimal { return &o.Total }

// joinedAt is when a customer first ordered from the shop.
func joinedAt(c *models.Customer) *time.Time { return &c.CreatedAt }

//#endregion tutorial/dashboard/1
