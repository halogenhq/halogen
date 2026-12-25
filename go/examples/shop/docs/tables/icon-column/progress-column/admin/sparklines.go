package admin

import (
	"context"
	"time"

	"go.laravel.com/httpclient"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/sparkline-column/1

// OrdersPerMonthTable draws how each customer's orders come in.
func OrdersPerMonthTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewTextColumn(&c.Name),
		table.NewSparklineColumn(&c.Orders, func(o *models.Order) *time.Time { return &o.PlacedAt }).
			Per(schema.IntervalMonth).
			Last(12).
			Label("Orders per month"),
	)
}

//#endregion tables/sparkline-column/1

// OrdersPerWeekTable draws each customer's last eight weeks.
func OrdersPerWeekTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewTextColumn(&c.Name),
		//#region tables/sparkline-column/weeks
		table.NewSparklineColumn(&c.Orders, func(o *models.Order) *time.Time { return &o.PlacedAt }).
			Per(schema.IntervalWeek).
			Last(8).
			Label("Orders per week"),
		//#endregion tables/sparkline-column/weeks
	)
}

// SpentPerMonthTable draws what each customer spends.
func SpentPerMonthTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewTextColumn(&c.Name),
		//#region tables/sparkline-column/sum
		table.NewSparklineColumn(&c.Orders, func(o *models.Order) *time.Time { return &o.PlacedAt }).
			Sum(func(o *models.Order) *numeric.Decimal { return &o.Total }).
			Per(schema.IntervalMonth).
			Last(12).
			Label("Spent per month"),
		//#endregion tables/sparkline-column/sum
	)
}

// GreenOrdersTable draws each customer's orders in green.
func GreenOrdersTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewTextColumn(&c.Name),
		//#region tables/sparkline-column/color
		table.NewSparklineColumn(&c.Orders, func(o *models.Order) *time.Time { return &o.PlacedAt }).
			Color(schema.ColorSuccess).
			Per(schema.IntervalMonth).
			Last(12).
			Label("Orders per month"),
		//#endregion tables/sparkline-column/color
	)
}

//#region tables/sparkline-column/loaded

// ViewsTable draws the visits that the analytics service counts.
func ViewsTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewLoadedSparklineColumn("views", func(p *models.Product) int64 { return p.ID }, dailyViews).
			Placeholder("No visits yet"),
	)
}

// dailyViews asks the analytics service for the daily visits of products, in
// one request, and returns its answers by key.
func dailyViews(ctx context.Context, products []int64) (map[int64][]float64, error) {
	return httpclient.JSON(products).PostJSON[map[int64][]float64](ctx, "https://api.analytics.example/daily-views")
}

//#endregion tables/sparkline-column/loaded
