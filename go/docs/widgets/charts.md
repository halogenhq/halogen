# Charts

Draw lines, bars, shares and points, from your own numbers or straight from your records.

## Introduction

A chart draws your figures, so your team can see a change or a difference at a glance. You may pass the names below the bars to `Labels`, and the values to `Dataset`:

```go title="admin/widgets/orders_per_day.go" preview="A bar chart of orders on Mon, Tue and Wed, at 12, 9 and 15."
import "halogenhq.dev/halogen/widgets"

// OrdersPerDay is the orders of three days.
func OrdersPerDay() *widgets.Chart {
	return widgets.NewBarChart().
		Labels("Mon", "Tue", "Wed").
		Dataset(widgets.NewDataset("Orders", 12, 9, 15))
}

```

A dataset has a name and one value for each label. You create it with `widgets.NewDataset`.

You return a chart from the `Content` method of a [widget](index.md). Most charts don't need their numbers written out like this. Halogen can count your records [over time](#trends) or [by group](#partitions).

Below each chart, the user may open **Show the data** to read the same figures in a table, where a figure may [link to its records](#links). This also makes the chart usable with a screen reader.

## Choosing the kind of chart

Each kind has a constructor of its own, such as `widgets.NewBarChart` in the last example. If the kind comes from a variable, pass it to `widgets.NewChart` instead:

```go title="admin/widgets/charts.go"

// OrdersAs is the orders of each month of the last quarter, as chartType draws
// them.
func OrdersAs(chartType schema.ChartType) *widgets.Chart {
	return widgets.NewChart(chartType).
		Labels("Oct", "Nov", "Dec").
		Dataset(widgets.NewDataset("Orders", 210, 244, 301))
}

```

### Lines and areas

A `NewLineChart` chart shows how values change. In this example, two datasets share the same labels, and the chart adds a legend:

```go title="admin/widgets/charts.go" preview="A line chart with a legend. From October to December, orders rise from 210 to 244 to 301. Returns are 9, 12 and 11."

// OrdersAndReturns is the orders and the returns of each month of the last
// quarter.
func OrdersAndReturns() *widgets.Chart {
	return widgets.NewLineChart().
		Labels("Oct", "Nov", "Dec").
		Dataset(widgets.NewDataset("Orders", 210, 244, 301).Color(schema.ColorPrimary)).
		Dataset(widgets.NewDataset("Returns", 9, 12, 11).Color(schema.ColorDanger))
}

```

Halogen gives each dataset its own color. You may set another one using the `Color` method, as the example does for the returns.

To fill the area below the line, use `NewAreaChart`:

```go title="admin/widgets/charts.go" preview="An area chart of orders rising from 210 in October to 301 in December."

// OrdersPerMonth is the orders of each month of the last quarter.
func OrdersPerMonth() *widgets.Chart {
	return widgets.NewAreaChart().
		Labels("Oct", "Nov", "Dec").
		Dataset(widgets.NewDataset("Orders", 210, 244, 301))
}

```

### Shares of a whole

When the values add up to a whole, you may draw them as slices using `NewPieChart`. A `NewDoughnutChart` is the same with a hole in the middle:

```go title="admin/widgets/charts.go" preview="A pie chart of orders by shipping method, with Standard the largest slice, then Express and Pickup."

// OrdersByMethod is how many orders each shipping method takes.
func OrdersByMethod() *widgets.Chart {
	return widgets.NewPieChart().
		Labels("Standard", "Express", "Pickup").
		Dataset(widgets.NewDataset("Orders", 182, 74, 45))
}

```

A `NewPolarAreaChart` chart gives every slice the same angle, and a larger value reaches further out:

```go title="admin/widgets/charts.go" preview="A polar area chart of the same three shipping methods, with Standard reaching furthest."

// MethodsCompared is the orders of each shipping method, as slices of one
// angle.
func MethodsCompared() *widgets.Chart {
	return widgets.NewPolarAreaChart().
		Labels("Standard", "Express", "Pickup").
		Dataset(widgets.NewDataset("Orders", 182, 74, 45))
}

```

These three kinds draw one dataset. If you pass more, only the first appears.

### Several scores at once

A `NewRadarChart` chart has one axis for each label. It works well when you compare two things on the same scores:

```go title="admin/widgets/charts.go" preview="A radar chart of five customer ratings, this year against last year."

// Ratings is how customers rate the shop, this year and the last.
func Ratings() *widgets.Chart {
	return widgets.NewRadarChart().
		Labels("Price", "Quality", "Delivery", "Packaging", "Support").
		Dataset(widgets.NewDataset("This year", 4.1, 4.6, 3.8, 4.4, 4.7)).
		Dataset(widgets.NewDataset("Last year", 4.3, 4.2, 3.1, 4.0, 4.5))
}

```

### Points and bubbles

To see how two values vary together, use a `NewScatterChart` chart. It has no labels. Its dataset comes from `widgets.NewPointsDataset`, and each point has two numbers, here a price and the units sold:

```go title="admin/widgets/charts.go" preview="A scatter chart of two products, one priced at 49 with 120 units sold and one at 199 with 31."

// PricesAndSales places each product by its price and the units sold last
// month.
func PricesAndSales() *widgets.Chart {
	return widgets.NewScatterChart().
		Dataset(widgets.NewPointsDataset("Products", [2]float64{49, 120}, [2]float64{199, 31}))
}

```

A `NewBubbleChart` chart adds a third number, which sets the size of the bubble. Its dataset comes from `widgets.NewBubblesDataset`:

```go title="admin/widgets/charts.go" preview="A bubble chart of three categories by price, units sold and size."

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

```

### Stacking the bars

If the datasets are parts of one total, you may stack them using the `Stacked` method. The height of each bar is then the total:

```go title="admin/widgets/charts.go" preview="A stacked bar chart of Standard and Express orders from October to December."

// ShippingMethods is each month's orders, the express ones on the standard.
func ShippingMethods() *widgets.Chart {
	return widgets.NewBarChart().
		Labels("Oct", "Nov", "Dec").
		Dataset(widgets.NewDataset("Standard", 141, 158, 182)).
		Dataset(widgets.NewDataset("Express", 69, 86, 119)).
		Stacked()
}

```

### Turning the bars

If the labels are long, you may turn the bars on their side using the `Horizontal` method. Each label then has a line of its own:

```go title="admin/widgets/charts.go" preview="A horizontal bar chart of units sold for three products with long names."

// BestSellers is the units of the products that sell best.
func BestSellers() *widgets.Chart {
	return widgets.NewBarChart().
		Labels("Aria Wireless Headphones", "Ceramic Travel Mug", "Felt Desk Mat").
		Dataset(widgets.NewDataset("Units", 120, 96, 71)).
		Horizontal()
}

```

This method only works on a bar chart.

## Showing change over time

You don't need to group your records by date. A trend does it for you. In this example, the chart shows the new customers of the last 12 months:

```go title="admin/widgets/charts.go" preview="A bar chart of new customers for each month from January to December."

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

```

You pass a query and a date column to `widgets.NewTrend`. Then, choose the steps:

- `Per` sets the length of a step. It may be a minute, an hour, a day, a week, a month or a year. By default, it is a day.
- `Last` sets how many steps to show, with the current one included. By default, there are 30.

Pass your query through `c.Scope` first, so each user only sees [their own records](index.md#reading-the-right-records). A trend runs one query, however many steps it has.

Finally, choose what to calculate. Use `Count` for the number of records, or `Sum`, `Avg`, `Min` or `Max` for a numeric column. Here is a whole widget, which adds up the revenue of each week:

```go title="admin/widgets/revenue_per_week.go" preview="An area chart of revenue per week over 16 weeks, with a smooth line and dollar amounts on the axis."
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


```

The `Trend` method takes a name and the result, and sets both the labels and the values of the chart. A step without records shows 0.

The current step isn't over yet, so the chart draws a lighter bar, or a dashed line to an open dot. The table and the tooltip add "(so far)" to its label.

You may also use the result without a chart. Each item has its value in `Aggregate`, and its `Label()` method returns the date, such as `2026-12-03`. For an hour or a minute, it returns the time in UTC, such as `2026-12-03T10:00:00Z`.

A day, a week, a month and a year start at midnight in the [user's time zone](../panels/languages.md#time-zones), as the ranges of a stat do. A chart per month and a stat beside it therefore count the same records for this month. Two users in different zones may see different figures for the same day.

When the clocks change, a day has 23 or 25 hours, and each record still counts once. A column that holds a date without a time isn't converted.

### Choosing the dates

To show a fixed period, use the `Between` method in place of `Last`. Both days are included, and you may pass them in either order:

```go title="admin/widgets/charts.go"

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

```

If the first day falls inside a step, the chart starts at the beginning of that step. A week starts on Monday, unless you choose another day using `FirstDayOfWeek`.

### Drawing several trends

You may add more than one trend to a chart. Give them the same steps and the same period, because each one replaces the labels of the last:

```go title="admin/widgets/charts.go" preview="A stacked bar chart of new customers per week, in Germany and in France."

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

```

## Comparing groups

A partition counts your records by the value of a column. In this example, the chart shows how many orders are in each status:

```go title="admin/widgets/orders_by_status.go" preview="A doughnut of orders by status with a legend, with Delivered the largest slice."
import (
	"context"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// OrdersByStatus is how the orders of the last 30 days stand, one slice per
// status.
type OrdersByStatus struct{}

// Heading titles the chart on the dashboard.
func (OrdersByStatus) Heading(context.Context, *widgets.Context[models.User, struct{}]) string {
	return "Orders by status"
}

// Description says which orders count.
func (OrdersByStatus) Description(context.Context, *widgets.Context[models.User, struct{}]) string {
	return "Placed in the last 30 days."
}

// Content counts the orders of each status in one query, with 0 for a
// status that no order holds, so that it still has its label.
func (OrdersByStatus) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Chart, error) {
	since := date.Now(ctx).Add(-30 * 24 * time.Hour)
	recent := c.Scope(model.Query[models.Order]()).WhereGe("placed_at", since)
	groups, err := widgets.NewValuesPartition(recent, func(o *models.Order) *models.OrderStatus { return &o.Status }).
		EnumOptions(models.OrderStatuses...).
		Count(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewDoughnutChart().Partition("Orders", groups), nil
}


```

Pass the query and the column to `widgets.NewValuesPartition`. Then, name the groups using `EnumOptions` for an [enum](../resources/enums.md), or `Options` for other values.

Like a trend, a partition ends with `Count`, `Sum`, `Avg`, `Min` or `Max`. The `Partition` method takes a name and the result, and it replaces the labels of the chart.

The groups follow the order of your options, and a value that no record has shows 0. Records with another value, or with none, are counted together under **Other**, which only appears when it isn't 0. A chart shows up to 49 groups besides **Other**, and further options go there too.

You may also write the names yourself with `Options`, as here for the shipping method of the orders:

```go title="admin/widgets/charts.go"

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

```

A boolean column has two groups, "Yes" and "No", so you don't need to name them:

```go title="admin/widgets/charts.go"

// GiftWrap is how many orders are gifts, and how many are not.
func GiftWrap(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Chart, error) {
	orders := c.Scope(model.Query[models.Order]())
	wrapped, err := widgets.NewValuesPartition(orders, func(o *models.Order) *bool { return &o.GiftWrap }).Count(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewPieChart().Partition("Gift wrap", wrapped), nil
}

```

### Grouping by a related record

You may also group by a relationship, such as the product of each order line. Pass the relationship to `widgets.NewPartition`, and the column to show to `Labels`. In this example, the bars carry the names of the products:

```go title="admin/widgets/units_by_product.go" preview="A horizontal bar chart of the units sold of 16 products, sorted by name."
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// UnitsByProduct is the units of each product that the shop has sold.
type UnitsByProduct struct{}

func (UnitsByProduct) Heading(context.Context, *widgets.Context[models.User, struct{}]) string {
	return "Units sold"
}

func (UnitsByProduct) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Chart, error) {
	items := c.Scope(model.Query[models.OrderItem]())
	products, err := widgets.NewPartition(items, func(i *models.OrderItem) **models.Product { return &i.Product }).
		Labels(func(p *models.Product) *string { return &p.Name }).
		Sum(ctx, func(i *models.OrderItem) *int32 { return &i.Quantity })
	if err != nil {
		return nil, err
	}

	return widgets.NewBarChart().Horizontal().Partition("Units", products), nil
}

```

The column to show must hold text. The relationship must be a belongs-to. Records without a related record are left out.

These groups are sorted by name, and there is no limit to their number, so narrow the query if there are many.

## Opening the records behind a value

A figure often raises the next question: which records are these? You may answer it with a link to the list of the records. The user opens it with a click on the bar or the slice. On a touch screen, the first tap shows the value and the second one opens the list. Every kind of chart also has the links in **Show the data**, where the keyboard reaches them. For a line or a point, that is the only place.

For a trend, use the `URLFunc` method. It gives you the days of each step, ready for a [date filter](../tables/filters.md) of the list:

```go title="admin/chart_links.go"

// OrdersPlaced is the orders of each of the last 14 days, each a link to
// them.
func OrdersPlaced(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Chart, error) {
	placed := func(o *models.Order) *time.Time { return &o.PlacedAt }
	days, err := widgets.NewTrend(c.Scope(model.Query[models.Order]()), placed).
		Last(14).
		URLFunc(func(_ context.Context, days string) (*widgets.ListURL[models.Order], error) {
			return widgets.NewListURL(Orders()).Filter(placed, days), nil
		}).
		Count(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewBarChart().Trend("Orders", days), nil
}

```

You build the link with the same `widgets.NewListURL` as [the link of a stat](stats.md#linking-to-the-records), and you don't need to turn it into text. The days read as `2026-12-01..2026-12-07`, with both days included. For an hour or a minute, they are times in the user's time zone, such as `2026-12-01T09:00..2026-12-01T09:59`, so the filter must keep the time too.

A partition has the same method. It gives you the value of each group, which is what a select filter on the column takes:

```go title="admin/chart_links.go"

// ProductsByStatus is the products of each status, each a link to them.
func ProductsByStatus(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Chart, error) {
	status := func(p *models.Product) *models.ProductStatus { return &p.Status }
	statuses, err := widgets.NewValuesPartition(c.Scope(model.Query[models.Product]()), status).
		EnumOptions(models.ProductStatuses...).
		URLFunc(func(_ context.Context, value string) (*widgets.ListURL[models.Product], error) {
			return widgets.NewListURL(Products()).Filter(status, value), nil
		}).
		Count(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewPieChart().Partition("Products", statuses), nil
}

```

If you group by a relationship, you receive the key of the related record. For a boolean column, you receive `true` or `false`. **Other** holds several values, so it has no link.

If you write the numbers yourself, pass a link for each value to the `URLs` method of the dataset, in the order of the values. Leave out a value that has no list with `nil`:

```go title="admin/chart_links.go"

// WaitingOrders leads the pending orders to their tab. The lost ones have no
// list.
func WaitingOrders() *widgets.Chart {
	return widgets.NewBarChart().
		Labels("Pending", "Lost").
		Dataset(widgets.NewDataset("Orders", 12, 3).URLs(widgets.NewListURL(Orders()).Tab("pending"), nil))
}

```

The user only sees a link to a list that they may open. For everyone else, the value is plain text. If the chart counts fewer records than the list shows, add the same limits as filters, or leave out the link.

## Filtering one chart

You may let the user choose what a single chart shows, such as the period:

```go title="admin/widgets/revenue.go" preview="A line chart of revenue with a select set to Last 13 weeks above it."
import (
	"context"
	"time"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// Revenue is the revenue of each week of the last quarter, or of each month
// of the last year.
type Revenue struct{}

// Period is how far back the revenue goes.
type Period string

// The periods of the revenue.
const (
	PeriodQuarter Period = "quarter"
	PeriodYear    Period = "year"
)

// periods are the periods in the filter's order, the default first.
var periods = []Period{PeriodQuarter, PeriodYear}

// Label returns the period as the filter offers it.
func (p Period) Label() string {
	if p == PeriodYear {
		return "Last 12 months"
	}

	return "Last 13 weeks"
}

func (Revenue) Heading(context.Context, *widgets.Context[models.User, struct{}]) string {
	return "Revenue"
}

func (Revenue) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Chart, error) {
	period := c.ChartFilter(periods...)
	revenue := widgets.NewTrend(c.Scope(model.Query[models.Order]()), func(o *models.Order) *time.Time { return &o.PlacedAt })
	if period == PeriodYear {
		revenue = revenue.Per(schema.IntervalMonth).Last(12)
	} else {
		revenue = revenue.Per(schema.IntervalWeek).Last(13)
	}
	buckets, err := revenue.Sum(ctx, func(o *models.Order) *numeric.Decimal { return &o.Total })
	if err != nil {
		return nil, err
	}

	return widgets.NewLineChart().Trend("Revenue", buckets).Filter(period, periods...), nil
}

```

Pass the choices to `c.ChartFilter`, which returns the current one. Then, pass it to the `Filter` method with the same choices. If the user hasn't chosen yet, or the address holds an unknown choice, you receive the first one.

Only this chart reloads when the choice changes. The choice goes into the address, such as `revenue[filter]=year`, so your team may share it. To filter several widgets at once, use the [filters of the dashboard](dashboards.md#sharing-filters-between-widgets).

## Customizing the chart

### Formatting the values

You may format the values on the axis using the `YAxis` method. The same format applies when the user points at a value, and in the table:

```go title="admin/widgets/charts.go" preview="A bar chart of revenue whose axis reads in short dollar amounts, such as $10K."

// Dollars writes the chart's values as short amounts of dollars, as $1.2K.
func Dollars() *widgets.Chart {
	return widgets.NewBarChart().
		Labels("Oct", "Nov", "Dec").
		Dataset(widgets.NewDataset("Revenue", 12500, 9800, 14300)).
		YAxis(schema.NumberFormat{Currency: new("USD"), Compact: new(true)})
}

```

The format has these settings, and you may leave any of them out:

- `Currency` shows amounts in a currency, such as `USD`.
- `DecimalPlaces` sets the number of decimals.
- `DivideBy` divides each value first, for example by 1000 to count in thousands.
- `MinorUnits` reads amounts that you store in cents, or in the smallest unit of their currency. It replaces the divisor.
- `Compact` shortens large numbers, such as "10K".
- `Locale` writes the numbers by the rules of one place, such as `de-DE`.

### Choosing the language

A chart writes dates and numbers in the language of the user. To keep one language for everyone, pass a language tag to the `Locale` method:

```go title="admin/widgets/charts.go" preview="A bar chart of Umsatz whose axis and values use German number formatting."

// GermanRevenue writes the revenue as German readers know numbers.
func GermanRevenue() *widgets.Chart {
	return widgets.NewBarChart().
		Labels("Oct", "Nov", "Dec").
		Dataset(widgets.NewDataset("Umsatz", 12500, 9800, 14300)).
		Locale("de-DE")
}

```

If the format of the values has a locale of its own, the numbers follow that one.

### Changing the line

By default, straight lines join the points of a line or an area. You may draw a smooth curve using the `Curve` method:

```go title="admin/widgets/charts.go" preview="A smooth line of visitors from Monday to Friday."

// Visitors is the visitors of each weekday, joined by a smooth line.
func Visitors() *widgets.Chart {
	return widgets.NewLineChart().
		Labels("Mon", "Tue", "Wed", "Thu", "Fri").
		Dataset(widgets.NewDataset("Visitors", 320, 410, 380, 520, 470)).
		Curve(schema.CurveSmooth)
}

```

If a value stays the same until it changes, such as a price, use `schema.CurveStep`.

### Limiting the height

If a chart takes too much of the page, set the most pixels it may use with the `MaxHeight` method:

```go title="admin/widgets/charts.go" preview="A low line chart of orders from October to December."

// Short draws a line no taller than 140 pixels.
func Short() *widgets.Chart {
	return widgets.NewLineChart().
		Labels("Oct", "Nov", "Dec").
		Dataset(widgets.NewDataset("Orders", 210, 244, 301)).
		MaxHeight(140)
}

```

This only makes a chart smaller. A chart is 256 pixels high, and 160 above a [list](dashboards.md#resource-widgets). A higher limit has no effect, except on horizontal bars, which take more room when they have many labels.

### Letting the user hide the chart

The `Collapsible` method adds a button that hides the chart and its table:

```go title="admin/widgets/charts.go" preview="A bar chart headed Orders with a button in its header that hides it."

// FoldedOrders is the orders of three days, which the user may hide.
func FoldedOrders() *widgets.Chart {
	return widgets.NewBarChart().
		Labels("Mon", "Tue", "Wed").
		Dataset(widgets.NewDataset("Orders", 12, 9, 15)).
		Collapsible()
}

```

### Changing the empty message

A chart without values says "No data to show". You may say more using the `EmptyState` method:

```go title="admin/widgets/charts.go" preview="An empty chart card with a box icon, the heading Nothing sold yet and the line Units show here once an order holds the product."

// NothingSold is what the units sold show before any order holds the
// product.
func NothingSold() *widgets.Chart {
	return widgets.NewBarChart().EmptyState(
		widgets.NewEmptyState("Nothing sold yet").
			Description("Units show here once an order holds the product.").
			Icon(schema.IconPackage),
	)
}

```

It has the same parts as the [empty state of stats](stats.md#empty-state), so you may add a button too. A chart whose values are all 0 still counts as a chart with data.

## Available methods

In a test, `Schema(ctx)` returns the chart as the browser receives it.

### Chart

These methods choose the kind of chart and how it looks.

| Option | Method | Does |
|---|---|---|
| Kind | `NewChart` | Takes the kind of chart from a value. |
| Lines and bars | `NewLineChart`, `NewAreaChart`, `NewBarChart` | Draw one value for each label. |
| Slices | `NewPieChart`, `NewDoughnutChart`, `NewPolarAreaChart` | Draw the shares of one dataset. |
| Radar | `NewRadarChart` | Draws one axis for each label. |
| Points | `NewScatterChart`, `NewBubbleChart` | Place points by their own numbers. |
| Labels | `Labels` | Name the values of the datasets. |
| Data | `Dataset` | Adds a dataset. |
| Trend | `Trend` | Adds a dataset over time, with its labels. |
| Partition | `Partition` | Adds a dataset by group, with its labels. |
| Stacked | `Stacked` | Puts the datasets on top of each other. |
| Horizontal | `Horizontal` | Turns the bars on their side. |
| Filter | `Filter` | Adds a choice above the chart. |
| Values | `YAxis` | Formats the values. |
| Locale | `Locale` | Writes dates and numbers in one language. |
| Line | `Curve` | Draws straight, smooth or stepped lines. |
| Height | `MaxHeight` | Limits the height, in pixels. |
| Hiding | `Collapsible` | Lets the user hide the chart. |
| Empty state | `EmptyState` | Replaces the message of a chart without values. |
| Schema | `Schema` | Returns the chart as the browser receives it, for a test. |

### Data

These methods give the chart its values.

| Option | Method | Does |
|---|---|---|
| Dataset | `NewDataset` | Holds a name and one value for each label. |
| Points | `NewPointsDataset`, `NewBubblesDataset` | Hold two or three numbers for each point. |
| Color | `Color` | Sets the color of a dataset. |
| Links | `URLs`, `URLFunc` | Link the values of a dataset, a trend or a partition to their records. |
| Trend's query | `NewTrend` | Groups records by a date column. |
| Step | `Per` | Sets the length of each step. |
| Period | `Last`, `Between` | Show the last steps or a fixed period. |
| Week | `FirstDayOfWeek` | Sets the day a week starts on. |
| Partition's query | `NewValuesPartition`, `NewPartition` | Groups records by a column or a relationship. |
| Group names | `Labels`, `Options`, `EnumOptions` | Name the groups. |
| Result | `Count`, `Sum`, `Avg`, `Min`, `Max` | Calculates a value for each step or group. |
| Step's label | `TrendValue.Label` | Returns the date or time that a step starts. |
