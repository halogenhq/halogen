// Package widgets holds the samples of the page "Charts"
// (docs/widgets/charts.md) that a panel's widgets package holds.
package widgets

import (
	"context"
	"time"

	"go.laravel.com/date"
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

//#region widgets/charts/chart-type

// OrdersAs is the orders of each month of the last quarter, as chartType draws
// them.
func OrdersAs(chartType schema.ChartType) *widgets.Chart {
	return widgets.NewChart(chartType).
		Labels("Oct", "Nov", "Dec").
		Dataset(widgets.NewDataset("Orders", 210, 244, 301))
}

//#endregion widgets/charts/chart-type

//#region widgets/charts/area

// OrdersPerMonth is the orders of each month of the last quarter.
func OrdersPerMonth() *widgets.Chart {
	return widgets.NewAreaChart().
		Labels("Oct", "Nov", "Dec").
		Dataset(widgets.NewDataset("Orders", 210, 244, 301))
}

//#endregion widgets/charts/area

//#region widgets/charts/slices

// OrdersByMethod is how many orders each shipping method takes.
func OrdersByMethod() *widgets.Chart {
	return widgets.NewPieChart().
		Labels("Standard", "Express", "Pickup").
		Dataset(widgets.NewDataset("Orders", 182, 74, 45))
}

//#endregion widgets/charts/slices

//#region widgets/charts/polar-area

// MethodsCompared is the orders of each shipping method, as slices of one
// angle.
func MethodsCompared() *widgets.Chart {
	return widgets.NewPolarAreaChart().
		Labels("Standard", "Express", "Pickup").
		Dataset(widgets.NewDataset("Orders", 182, 74, 45))
}

//#endregion widgets/charts/polar-area

//#region widgets/charts/radar

// Ratings is how customers rate the shop, this year and the last.
func Ratings() *widgets.Chart {
	return widgets.NewRadarChart().
		Labels("Price", "Quality", "Delivery", "Packaging", "Support").
		Dataset(widgets.NewDataset("This year", 4.1, 4.6, 3.8, 4.4, 4.7)).
		Dataset(widgets.NewDataset("Last year", 4.3, 4.2, 3.1, 4.0, 4.5))
}

//#endregion widgets/charts/radar

//#region widgets/charts/bubbles

// Categories places each category by its average price and the units sold,
// sized by the products in it.
func Categories() *widgets.Chart {
	return widgets.NewBubbleChart().
		Dataset(widgets.NewBubblesDataset("Categories",
			[3]float64{49, 120, 6},
			[3]float64{89, 74, 3},
			[3]float64{199, 31, 9},
		))
}

//#endregion widgets/charts/bubbles

//#region widgets/charts/stacked

// ShippingMethods is each month's orders, the express ones on the standard.
func ShippingMethods() *widgets.Chart {
	return widgets.NewBarChart().
		Labels("Oct", "Nov", "Dec").
		Dataset(widgets.NewDataset("Standard", 141, 158, 182)).
		Dataset(widgets.NewDataset("Express", 69, 86, 119)).
		Stacked()
}

//#endregion widgets/charts/stacked

//#region widgets/charts/horizontal

// BestSellers is the units of the products that sell best.
func BestSellers() *widgets.Chart {
	return widgets.NewBarChart().
		Labels("Aria Wireless Headphones", "Ceramic Travel Mug", "Felt Desk Mat").
		Dataset(widgets.NewDataset("Units", 120, 96, 71)).
		Horizontal()
}

//#endregion widgets/charts/horizontal

//#region widgets/charts/curve

// Visitors is the visitors of each weekday, joined by a smooth line.
func Visitors() *widgets.Chart {
	return widgets.NewLineChart().
		Labels("Mon", "Tue", "Wed", "Thu", "Fri").
		Dataset(widgets.NewDataset("Visitors", 320, 410, 380, 520, 470)).
		Curve(schema.CurveSmooth)
}

//#endregion widgets/charts/curve

//#region widgets/charts/locale

// GermanRevenue writes the revenue as German readers know numbers.
func GermanRevenue() *widgets.Chart {
	return widgets.NewBarChart().
		Labels("Oct", "Nov", "Dec").
		Dataset(widgets.NewDataset("Umsatz", 12500, 9800, 14300)).
		Locale("de-DE")
}

//#endregion widgets/charts/locale

//#region widgets/charts/collapsible

// FoldedOrders is the orders of three days, which the user may hide.
func FoldedOrders() *widgets.Chart {
	return widgets.NewBarChart().
		Labels("Mon", "Tue", "Wed").
		Dataset(widgets.NewDataset("Orders", 12, 9, 15)).
		Collapsible()
}

//#endregion widgets/charts/collapsible

//#region widgets/charts/between

// WinterSale is the orders of each week of the winter sale, from Sunday to
// Saturday.
func WinterSale(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Chart, error) {
	orders := c.Scope(model.Query[models.Order]())
	weeks, err := widgets.NewTrend(orders, func(o *models.Order) *time.Time { return &o.PlacedAt }).
		Per(schema.IntervalWeek).
		FirstDayOfWeek(time.Sunday).
		Between(
			date.Date{Year: 2026, Month: time.November, Day: 29},
			date.Date{Year: 2026, Month: time.December, Day: 26},
		).
		Count(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewBarChart().Trend("Orders", weeks), nil
}

//#endregion widgets/charts/between

//#region widgets/charts/options

// ShippingMethodShares is how many orders ship by each method.
func ShippingMethodShares(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Chart, error) {
	orders := c.Scope(model.Query[models.Order]())
	methods, err := widgets.NewValuesPartition(orders, func(o *models.Order) *models.ShippingMethod { return &o.ShippingMethod }).
		Options(
			schema.SelectOption{Value: "standard", Label: "Standard"},
			schema.SelectOption{Value: "express", Label: "Express"},
			schema.SelectOption{Value: "pickup", Label: "Pickup"},
		).
		Count(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewPieChart().Partition("Orders", methods), nil
}

//#endregion widgets/charts/options

//#region widgets/charts/booleans

// GiftWrap is how many orders are gifts, and how many are not.
func GiftWrap(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Chart, error) {
	orders := c.Scope(model.Query[models.Order]())
	wrapped, err := widgets.NewValuesPartition(orders, func(o *models.Order) *bool { return &o.GiftWrap }).Count(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewPieChart().Partition("Gift wrap", wrapped), nil
}

//#endregion widgets/charts/booleans

//#region widgets/charts/6

// NewCustomersPerMonth is the customers who joined in each of the last 12
// months.
func NewCustomersPerMonth(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Chart, error) {
	customers := c.Scope(model.Query[models.Customer]())
	months, err := widgets.NewTrend(customers, func(customer *models.Customer) *time.Time { return &customer.CreatedAt }).
		Per(schema.IntervalMonth).
		Last(12).
		Count(ctx)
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
		weeks, err := widgets.NewTrend(customers, func(customer *models.Customer) *time.Time { return &customer.CreatedAt }).
			Per(schema.IntervalWeek).
			Last(8).
			Count(ctx)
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
	return widgets.NewBarChart().
		Labels("Oct", "Nov", "Dec").
		Dataset(widgets.NewDataset("Revenue", 12500, 9800, 14300)).
		YAxis(schema.NumberFormat{Currency: new("USD"), Compact: new(true)})
}

//#endregion widgets/charts/9

//#region widgets/charts/10

// Short draws a line no taller than 140 pixels.
func Short() *widgets.Chart {
	return widgets.NewLineChart().
		Labels("Oct", "Nov", "Dec").
		Dataset(widgets.NewDataset("Orders", 210, 244, 301)).
		MaxHeight(140)
}

//#endregion widgets/charts/10

//#region widgets/charts/11

// NothingSold is what the units sold show before any order holds the
// product.
func NothingSold() *widgets.Chart {
	return widgets.NewBarChart().EmptyState(
		widgets.NewEmptyState("Nothing sold yet").
			Description("Units show here once an order holds the product.").
			Icon(schema.IconPackage),
	)
}

//#endregion widgets/charts/11
