// Package widgets holds the samples of the Go edition's page "Chart
// widgets" (docs/go/widgets/charts.md) that a panel's widgets package holds.
package widgets

import (
	"context"
	"time"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

//#region widgets/charts/2

// OrdersPerDay is the orders of three days.
func OrdersPerDay() *widgets.Chart {
	return widgets.NewBarChart().
		Labels("Mon", "Tue", "Wed").
		Dataset(widgets.NewDataset("Orders", 12, 9, 15))
}

//#endregion widgets/charts/2

//#region widgets/charts/4

// PricesAndSales places each product by its price and the units sold last
// month.
func PricesAndSales() *widgets.Chart {
	return widgets.NewScatterChart().
		Dataset(widgets.NewPointsDataset("Products", [2]float64{49, 120}, [2]float64{199, 31}))
}

//#endregion widgets/charts/4

//#region widgets/charts/5

// OrdersAndReturns is the orders and the returns of each month of the last
// quarter.
func OrdersAndReturns() *widgets.Chart {
	return widgets.NewLineChart().
		Labels("Oct", "Nov", "Dec").
		Dataset(widgets.NewDataset("Orders", 210, 244, 301).Color(schema.ColorPrimary)).
		Dataset(widgets.NewDataset("Returns", 9, 12, 11).Color(schema.ColorDanger))
}

//#endregion widgets/charts/5

//#region widgets/charts/6

// NewCustomersPerMonth is the customers who joined in each of the last 12
// months.
func NewCustomersPerMonth(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Chart, error) {
	customers := c.Scope(model.Query[models.Customer]())
	months, err := widgets.Count(customers).
		Trend(func(customer *models.Customer) *time.Time { return &customer.CreatedAt }).
		Per(schema.IntervalMonth).
		Last(12).
		Get(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewBarChart().Trend("New customers", months), nil
}

//#endregion widgets/charts/6

//#region widgets/charts/7

// CustomersByCountry is the new customers from Germany and from France in
// each of the last 8 weeks, stacked.
func CustomersByCountry(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Chart, error) {
	chart := widgets.NewBarChart().Stacked()
	for _, country := range []string{"Germany", "France"} {
		customers := c.Scope(model.Query[models.Customer]()).WhereEq("country", country)
		weeks, err := widgets.Count(customers).
			Trend(func(customer *models.Customer) *time.Time { return &customer.CreatedAt }).
			Per(schema.IntervalWeek).
			Last(8).
			Get(ctx)
		if err != nil {
			return nil, err
		}
		chart.Trend(country, weeks)
	}

	return chart, nil
}

//#endregion widgets/charts/7

//#region widgets/charts/9

// Dollars writes the chart's values as short amounts of dollars, as $1.2K.
func Dollars() *widgets.Chart {
	return widgets.NewBarChart().YAxis(schema.NumberFormat{Currency: new("USD"), Compact: new(true)})
}

//#endregion widgets/charts/9

//#region widgets/charts/10

// Short draws a line no taller than 240 pixels.
func Short() *widgets.Chart {
	return widgets.NewLineChart().MaxHeight(240)
}

//#endregion widgets/charts/10

//#region widgets/charts/11

// NothingSold is what the units sold show before any order holds the
// product.
func NothingSold() *widgets.Chart {
	return widgets.NewBarChart().EmptyState(
		widgets.NewEmptyState("Nothing sold yet").
			Description("Units show here once an order holds the product.").
			Icon("package"),
	)
}

//#endregion widgets/charts/11
