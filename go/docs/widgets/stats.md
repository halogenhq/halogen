# Stats

Show single figures side by side, with a comparison, a small line, a goal or a link to the records.

## Introduction

A stats overview shows a few figures side by side, each on a card of its own. You may pass the cards to `widgets.NewStatsOverview`:

```go title="admin/widgets/warehouses.go" preview="Two stat cards, Warehouses showing 2 and Carrier showing Parcelway."
import "halogenhq.dev/halogen/widgets"

// Warehouses is the shop's warehouses and its carrier.
func Warehouses() *widgets.StatsOverview {
	return widgets.NewStatsOverview(widgets.NewStat("Warehouses", 2), widgets.NewStat("Carrier", "Parcelway"))
}

```

Each stat has a label and a value. They appear in the order you pass them.

You return an overview from the `Content` method of a [widget](index.md). Here is a whole widget, which compares the last 30 days with the 30 days before:

```go title="admin/widgets/shop_overview.go"
import (
	"context"
	"time"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// ShopOverview is the last 30 days' revenue and orders, against the 30 days
// before.
type ShopOverview struct{}

func (ShopOverview) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.StatsOverview, error) {
	paid := c.Scope(model.Query[models.Order]()).WhereNe("status", models.OrderStatusCancelled)
	placedAt := func(o *models.Order) *time.Time { return &o.PlacedAt }
	total := func(o *models.Order) *numeric.Decimal { return &o.Total }

	days, err := widgets.NewTrend(paid, placedAt).Per(schema.IntervalDay).Last(30).Sum(ctx, total)
	if err != nil {
		return nil, err
	}
	revenue := make([]float64, len(days))
	for i, day := range days {
		revenue[i] = day.Aggregate
	}

	revenueStat, err := widgets.NewStatAggregate(paid).ComparePrevious(placedAt, 30).Label("Revenue").Sum(ctx, total)
	if err != nil {
		return nil, err
	}
	ordersStat, err := widgets.NewStatAggregate(paid).ComparePrevious(placedAt, 30).Label("New orders").Count(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewStatsOverview(
		revenueStat.Money("USD").Icon(schema.IconDollarSign).ChartColor(schema.ColorSuccess).Chart(revenue...),
		ordersStat.Icon(schema.IconShoppingCart),
	), nil
}

```

The figure covers the last 30 days up to this minute, and the line has a point for each of the last 30 dates. The sum of the points may therefore differ a little from the figure.

## Counting records

You don't need to count the records yourself. `widgets.NewStatAggregate` takes a query, and `Count` runs it:

```go title="admin/widgets/stats.go" preview="A stat card labelled Customers showing 60."

// CustomerCount counts the customers whom the user may list, labelled
// Customers.
func CustomerCount(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Stat, error) {
	return widgets.NewStatAggregate(c.Scope(model.Query[models.Customer]())).Count(ctx)
}

```

The label comes from the model, so a count of the `Customer` model says "Customers". You may set your own using the `Label` method, which goes before the count:

```go title="admin/widgets/stats.go" preview="A stat card labelled Out of stock showing 3."

// OutOfStock counts the products that none are left of.
func OutOfStock(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Stat, error) {
	return widgets.NewStatAggregate(c.Scope(model.Query[models.Product]()).WhereEq("stock", 0)).Label("Out of stock").Count(ctx)
}

```

These examples use `c.Scope`, so each user only counts the [records they may reach](index.md#reading-the-right-records).

### Totals and averages

For a numeric column, you may use `Sum`, `Avg`, `Min` or `Max`. In this example, the team sees the size of an order:

```go title="admin/widgets/stats.go" preview="Two stat cards, Average order showing $222.00 and Largest order showing $882.00."

// OrderSizes is the average order and the largest one.
func OrderSizes(ctx context.Context, c *widgets.Context[models.User, struct{}]) ([]*widgets.Stat, error) {
	orders := c.Scope(model.Query[models.Order]())
	total := func(o *models.Order) *numeric.Decimal { return &o.Total }
	average, err := widgets.NewStatAggregate(orders).Label("Average order").Avg(ctx, total)
	if err != nil {
		return nil, err
	}
	largest, err := widgets.NewStatAggregate(orders).Label("Largest order").Max(ctx, total)
	if err != nil {
		return nil, err
	}

	return []*widgets.Stat{average.Money("USD"), largest.Money("USD")}, nil
}

```

If you don't set a label, the stat uses the label of the column. When there are no records, a sum shows 0, and the others show a dash.

For a decimal column, the average keeps the same number of decimal places as the sum. Halogen rounds ties away from zero. For example, the average of 10.00 and 10.25 is 10.13.

## Formatting a value

### Text and numbers

If you already have the value, pass it to `widgets.NewStat`. It may be text or a number:

```go title="admin/widgets/stats.go" preview="A stat card labelled Carrier showing Parcelway."

// Carrier is the carrier that ships the orders.
func Carrier() *widgets.Stat {
	return widgets.NewStat("Carrier", "Parcelway")
}

```

Numbers follow the language of the user. For example, `1250` appears as "1,250" in English.

### Money

The `Money` method shows a number as an amount. Pass the code of the currency, such as `USD`:

```go title="admin/widgets/stats.go" preview="A stat card labelled Shipping, this month showing $1,250.50."

// ShippingThisMonth is what shipping cost this month.
func ShippingThisMonth() *widgets.Stat {
	return widgets.NewStat("Shipping, this month", 1250.5).Money("USD")
}

```

If a figure should always follow the rules of one place, set it using the `Locale` method:

```go title="admin/widgets/stats.go" preview="A stat card labelled Shipping, Germany showing 1.250,50 €."

// ShippingInGermany is what shipping cost, as German readers know amounts.
func ShippingInGermany() *widgets.Stat {
	return widgets.NewStat("Shipping, Germany", 1250.5).Money("EUR").Locale("de-DE")
}

```

Both methods also accept a number written as text, such as `"1250.50"`. A currency is a code of three letters, and a locale is a language tag such as `de-DE`. If you pass something else, the widget fails when it loads.

If your column stores amounts in cents, or in the smallest unit of another currency, add `MinorUnits`. A sum of `1999` is then $19.99 in dollars and ¥1,999 in yen. The [goal](#targets) is read the same way, so write it in cents too.

### Dates

You may show a date or a time. Halogen writes it in the language and time zone of the user:

```go title="admin/widgets/stats.go" preview="Two stat cards, Last stocktake showing Dec 1, 2026 and Next pickup showing a date and a time."

// Schedule is the days that the warehouse plans around.
func Schedule(stocktake, pickup time.Time) *widgets.StatsOverview {
	return widgets.NewStatsOverview(
		widgets.NewStat("Last stocktake", widgets.Date(stocktake)),
		widgets.NewStat("Next pickup", widgets.DateTime(pickup)),
	)
}

```

There are four ways to show a moment:

- `widgets.Date` shows the day.
- `widgets.DateTime` shows the day and the time.
- `widgets.Time` shows only the time.
- `widgets.Since` shows how long ago it was, such as "2 hours ago". If the moment is more than 30 days away, it shows the day.

For example, you may show when the last order came in:

```go title="admin/widgets/stats.go" preview="A stat card labelled Last order showing when the order was placed."

// LastOrder is how long ago the last order came in.
func LastOrder(placedAt time.Time) *widgets.Stat {
	return widgets.NewStat("Last order", widgets.Since(placedAt))
}

```

### Sizes and durations

For the size of a file or the length of a task, use `widgets.Bytes` and `widgets.Duration`. The user sees units that are easy to read:

```go title="admin/widgets/stats.go" preview="Two stat cards, Product images showing 1.3 GB and Time to ship showing 1 day, 7 hr."

// Catalog is the size of the products' images and how long an order takes
// to ship.
func Catalog() *widgets.StatsOverview {
	return widgets.NewStatsOverview(
		widgets.NewStat("Product images", widgets.Bytes(1_250_000_000)),
		widgets.NewStat("Time to ship", widgets.Duration(31*time.Hour)),
	)
}

```

## Explaining a figure

### Adding an icon

You may put an icon beside the label using the `Icon` method:

```go title="admin/widgets/stats.go" preview="A stat card labelled Customers with a people icon, showing 60."

// Customers is the shop's customers.
func Customers() *widgets.Stat {
	return widgets.NewStat("Customers", 60).Icon(schema.IconUsers)
}

```

### Adding a description

You may add a line below the figure using the `Description` method, such as the days it covers:

```go title="admin/widgets/stats.go" preview="A stat card labelled Returns showing 4, with Last 30 days under the figure."

// Returns is the returns of the last 30 days.
func Returns() *widgets.Stat {
	return widgets.NewStat("Returns", 4).Description("Last 30 days")
}

```

The description may have an icon too. Set it using the `DescriptionIcon` method:

```go title="admin/widgets/stats.go" preview="A stat card labelled Orders showing 318, with 12 more than last month in green beside a rising arrow."

// MoreOrders is this month's orders, which went up.
func MoreOrders() *widgets.Stat {
	return widgets.NewStat("Orders", 318).
		Description("12 more than last month").
		DescriptionIcon(schema.IconTrendingUp).
		DescriptionColor(schema.ColorSuccess)
}

```

If the description has a time, a size or a duration in it, write a placeholder and fill it using `DescriptionValue`. It takes the values from [the sections above](#dates), and each user sees them in their own language and time zone:

```go title="admin/widgets/stats.go" preview="A stat card labelled Orders today showing 18, with the time of the last one below it."

// OrdersToday is today's orders, with the time of the last one.
func OrdersToday(placedAt time.Time) *widgets.Stat {
	return widgets.NewStat("Orders today", 18).
		Description("The last one at :placed").
		DescriptionValue("placed", widgets.Time(placedAt))
}

```

### Choosing colors

The `Color` method sets the color of the description, the line and the bar of a goal. In this example, more returns are bad news:

```go title="admin/widgets/stats.go" preview="A stat card labelled Returns showing 4, with Up from 1 in red under the figure."

// RisingReturns is the returns, which went up.
func RisingReturns() *widgets.Stat {
	return widgets.NewStat("Returns", 4).Description("Up from 1").Color(schema.ColorDanger)
}

```

To give only the description or only the line another color, use `DescriptionColor` and `ChartColor`.

## Comparing with the days before

You may show how a figure has changed using the `ComparePrevious` method. It takes a date column and a number of days. In this example, the stat counts the customers of the last 30 days, and compares them with the 30 days before:

```go title="admin/widgets/stats.go" preview="A stat card labelled New customers showing 9, with +12.5% vs the previous 30 days."

// NewCustomers counts the customers of the last 30 days, against the 30
// days before.
func NewCustomers(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Stat, error) {
	return widgets.NewStatAggregate(c.Scope(model.Query[models.Customer]())).
		ComparePrevious(func(customer *models.Customer) *time.Time { return &customer.CreatedAt }, 30).
		Label("New customers").
		Count(ctx)
}

```

Set the comparison before you count. Halogen adds the dates to your query, so don't limit it to a period yourself. The query runs twice, once for each period.

If the days before gave zero or no value, there is nothing to compare with, and the change doesn't appear. The shortest period is one day. A negative number makes the widget fail when it loads.

### Comparing the days you name

To cover two dates instead of a number of days, use the `CompareBetween` method. It takes the date column, the first day and the last day. In this example, the stat counts the customers of a sale that ran for 11 days, and compares them with the 11 days before it:

```go title="admin/widgets/stats.go"

// SaleCustomers counts the customers of the sale, against the 11 days before
// it.
func SaleCustomers(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Stat, error) {
	first := date.Date{Year: 2026, Month: time.November, Day: 20}
	last := date.Date{Year: 2026, Month: time.November, Day: 30}

	return widgets.NewStatAggregate(c.Scope(model.Query[models.Customer]())).
		CompareBetween(func(customer *models.Customer) *time.Time { return &customer.CreatedAt }, first, last).
		Label("New customers during the sale").
		Count(ctx)
}

```

Both days count in full, from midnight to midnight in the [user's time zone](../panels/languages.md#time-zones). If the last day is today or later, both figures stop at the current time of day, so a morning is compared with a morning. A [trend](charts.md#trends) between the same dates covers the same days.

The dates may come from the [filters of a dashboard](dashboards.md#period). A stat with two dates can't offer ranges, because the dates already say what it covers.

### Letting the user choose the days

You may offer several periods using the `Ranges` method. The user picks one in the corner of the card:

```go title="admin/widgets/stats.go" preview="A stat card labelled New customers showing 9, with a select set to Last 30 days."

// NewCustomersByRange counts the customers of the range that the user picks,
// the last 30 days until they pick another, against the span before it.
func NewCustomersByRange(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Stat, error) {
	return widgets.NewStatAggregate(c.Scope(model.Query[models.Customer]())).
		ComparePrevious(func(customer *models.Customer) *time.Time { return &customer.CreatedAt }, 30).
		Ranges(c,
			schema.StatRangeDays(7),
			schema.StatRangeDays(30),
			schema.StatRangeDays(90),
			schema.StatRangeMonthToDate,
			schema.StatRangeYearToDate,
		).
		Label("New customers").
		Count(ctx)
}

```

A period may be one of these:

- `schema.StatRangeDays` covers a number of days.
- `schema.StatRangeMonthToDate` covers the month so far.
- `schema.StatRangeQuarterToDate` covers the quarter so far.
- `schema.StatRangeYearToDate` covers the year so far.

The ranges need `ComparePrevious`, and its number of days must be one of them. That one is chosen at first.

The month, the quarter and the year start at midnight in the [user's time zone](../panels/languages.md#time-zones). Halogen compares each with the same part of the one before. A [trend](charts.md#trends) per month or per year starts its steps at the same moments, so its last step shows the same figure as the stat. A number of days counts back from the current time, 24 hours for each day.

The choice goes into the address, such as `shop-overview[range]=mtd`, and only this widget reloads. If several stats of an overview have ranges, they share the choice. A stat that doesn't offer the chosen range keeps its own.

## Showing a line of recent values

A small line below the figure shows where it is going. Pass at least two values to the `Chart` method, oldest first:

```go title="admin/widgets/stats.go" preview="A stat card labelled Orders, last 7 days showing 318 above a rising green line."

// WeekOfOrders is the orders of the last seven days, with a point for each.
func WeekOfOrders() *widgets.Stat {
	return widgets.NewStat("Orders, last 7 days", 318).
		Chart(38, 41, 36, 44, 52, 49, 58).
		ChartColor(schema.ColorSuccess)
}

```

If the stat has a comparison, the line takes the color of the change, unless you set `ChartColor`.

To read the values from your database, use a [trend](charts.md#trends), which gives you one value for each day:

```go title="admin/widgets/stats.go"

// DailyOrders counts the orders, with the orders of each of the last 30
// days under the count.
func DailyOrders(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Stat, error) {
	orders := c.Scope(model.Query[models.Order]())
	days, err := widgets.NewTrend(orders, func(o *models.Order) *time.Time { return &o.PlacedAt }).
		Per(schema.IntervalDay).
		Last(30).
		Count(ctx)
	if err != nil {
		return nil, err
	}
	points := make([]float64, len(days))
	for i, day := range days {
		points[i] = day.Aggregate
	}
	stat, err := widgets.NewStatAggregate(orders).Count(ctx)
	if err != nil {
		return nil, err
	}

	return stat.Chart(points...), nil
}

```

## Showing a goal

If your team works toward a number, pass it to the `Target` method. A bar then shows how far they are:

```go title="admin/widgets/stats.go" preview="A stat card labelled Revenue, last 30 days showing $21,100.00 of $25,000.00 above a bar that is mostly full."

// MonthlyRevenue is the last 30 days' revenue toward the month's target.
func MonthlyRevenue(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Stat, error) {
	revenue, err := widgets.NewStatAggregate(c.Scope(model.Query[models.Order]())).
		ComparePrevious(func(o *models.Order) *time.Time { return &o.PlacedAt }, 30).
		Label("Revenue, last 30 days").
		Sum(ctx, func(o *models.Order) *numeric.Decimal { return &o.Total })
	if err != nil {
		return nil, err
	}

	return revenue.Money("USD").Target(25_000), nil
}

```

The bar stops when the goal is reached, but the figure keeps counting. A goal of zero or less shows no bar.

### Changing the color on the way

The `Thresholds` method changes the color of the bar at each percentage you name. In this example, the bar starts red, turns orange at 50% and green at 90%:

```go title="admin/widgets/stats.go" preview="A stat card labelled Packed today showing 34 of 60 above an orange bar that is just over half full."

// PackedToday is the orders packed today, against the day's plan.
func PackedToday() *widgets.Stat {
	return widgets.NewStat("Packed today", 34).
		Target(60).
		Color(schema.ColorDanger).
		Thresholds(
			table.ProgressThreshold(50, schema.ColorWarning),
			table.ProgressThreshold(90, schema.ColorSuccess),
		)
}

```

Below the first threshold, the bar uses the color of the stat.

Sometimes the number is a limit rather than a goal, such as the space in your warehouse. The `LowerIsBetter` method warns at 75% and turns red at 100%:

```go title="admin/widgets/stats.go" preview="A stat card labelled Shelves in use showing 88 of 100 above a nearly full orange bar."

// ShelvesInUse is how many of the warehouse's 100 shelves hold a product.
func ShelvesInUse() *widgets.Stat {
	return widgets.NewStat("Shelves in use", 88).Target(100).LowerIsBetter()
}

```

## Linking to the records

You may turn a card into a link using the `URL` method, so the user can open the records behind a figure:

```go title="admin/widgets/stats.go" preview="A Pending stat card showing 12, which links to the pending orders."
import "halogenhq.dev/halogen/widgets"

// Pending leads to the pending orders.
func Pending() *widgets.Stat {
	return widgets.NewStat("Pending", 12).URL("/admin/orders?tab=pending")
}

```

You don't need to write the address by hand. `widgets.NewListURL` builds the URL of a resource's list with a tab or filter already selected:

```go title="admin/list_links.go"

// ListLinks leads the pending orders to the list's Pending tab, and the
// archived products and the low stock to the list with a filter.
func ListLinks(ctx context.Context) ([]*widgets.Stat, error) {
	pending, err := widgets.NewListURL(Orders()).Tab("pending").URL(ctx)
	if err != nil {
		return nil, err
	}
	archived, err := widgets.NewListURL(Products()).
		Filter(func(p *models.Product) *models.ProductStatus { return &p.Status }, models.ProductStatusArchived).
		URL(ctx)
	if err != nil {
		return nil, err
	}
	low, err := widgets.NewListURL(Products()).FilterNamed("low_stock", "true").URL(ctx)
	if err != nil {
		return nil, err
	}

	return []*widgets.Stat{
		widgets.NewStat("Pending", 12).URL(pending),
		widgets.NewStat("Archived", 3).URL(archived),
		widgets.NewStat("Low on stock", 4).URL(low),
	}, nil
}

```

Use `Tab` for a [tab](../tables/tabs-and-saved-views.md) and `Filter` for the filter of a column. If a filter has a name of its own, use `FilterNamed`. End with `URL(ctx)`, which returns the address. It fails if the panel doesn't have the resource, or a filter's column can't be found, so return that error from your widget.

## Showing something when there are no figures

An overview without stats shows nothing at all. You may tell your team why it is empty, and what to do next, using the `EmptyState` method:

```go title="admin/widgets/stats.go" preview="An empty card with a cart icon, the heading No orders yet, a line of text and a New order button."

// NoOrders is what a customer's page shows before their first order.
func NoOrders() *widgets.StatsOverview {
	return widgets.NewStatsOverview().EmptyState(
		widgets.NewEmptyState("No orders yet").
			Description("What the customer spends shows here.").
			Icon(schema.IconShoppingCart).
			Action("New order", "/admin/orders/create"),
	)
}

```

You pass the heading to `widgets.NewEmptyState`. The `Description`, `Icon` and `Action` methods add the rest.

A stat that shows 0 is still a figure, so it doesn't bring up the empty state. If you want it there, return an overview without stats, as this widget does for a customer who has no orders:

```go title="admin/customer_spend.go"
import (
	"context"
	"strconv"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// CustomerSpend is what the customer whose page shows it has spent.
type CustomerSpend struct{}

func (CustomerSpend) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.StatsOverview, error) {
	customerID, err := strconv.ParseInt(c.RecordKey(), 10, 64)
	if err != nil {
		return widgets.NewStatsOverview(), nil
	}
	orders := c.Scope(model.Query[models.Order]()).WhereEq("customer_id", customerID)
	count, err := orders.Count(ctx)
	if err != nil {
		return nil, err
	}
	if count == 0 {
		create, err := Orders().CreateURL(ctx)
		if err != nil {
			return nil, err
		}
		return widgets.NewStatsOverview().EmptyState(
			widgets.NewEmptyState("No orders yet").
				Description("What the customer spends shows here.").
				Icon(schema.IconShoppingCart).
				Action("New order", create),
		), nil
	}

	placed, err := widgets.NewStatAggregate(orders).Label("Orders").Count(ctx)
	if err != nil {
		return nil, err
	}
	spent, err := widgets.NewStatAggregate(orders).Label("Spent").Sum(ctx, func(o *models.Order) *numeric.Decimal { return &o.Total })
	if err != nil {
		return nil, err
	}

	return widgets.NewStatsOverview(placed, spent.Money("USD")), nil
}

```

## Available methods

In a test, `Schema(ctx)` returns the overview as the browser receives it.

### Overview

These methods build the overview.

| Option | Method | Does |
|---|---|---|
| Overview | `NewStatsOverview` | Shows the stats, in order. |
| Empty state | `EmptyState` | Takes the place of an overview without stats. |
| Schema | `Schema` | Returns the overview as the browser receives it, for a test. |
| Empty state's parts | `NewEmptyState`, `Description`, `Icon`, `Action` | Set its heading, text, icon and button. |

### Reading a figure

These methods read a figure from your records.

| Option | Method | Does |
|---|---|---|
| Query | `NewStatAggregate` | Starts from the records of a query. |
| Label | `Label` | Replaces the label of the model or column. |
| Comparison | `ComparePrevious` | Compares with the same number of days before. |
| Days you name | `CompareBetween` | Covers the days between two dates, and compares with as many days before. |
| Ranges | `Ranges` | Lets the user choose the period. |
| Range choices | `schema.StatRangeDays`, `StatRangeMonthToDate`, `StatRangeQuarterToDate`, `StatRangeYearToDate` | Name a period. |
| Count | `Count` | Counts the records. |
| Aggregates | `Sum`, `Avg`, `Min`, `Max` | Calculate over a numeric column. |

### Stat

These methods change what a card shows.

| Option | Method | Does |
|---|---|---|
| Value | `NewStat` | Shows a value you already have. |
| Money | `Money` | Shows an amount in a currency. |
| Minor units | `MinorUnits` | Reads an amount and its goal in cents. |
| Locale | `Locale` | Formats the number for one place. |
| Moments | `Date`, `DateTime`, `Time`, `Since` | Show a date, a time or how long ago. |
| Size and duration | `Bytes`, `Duration` | Show a size or a length of time. |
| Icon | `Icon` | Puts an icon beside the label. |
| Description | `Description`, `DescriptionIcon` | Add a line and its icon below the figure. |
| Description's values | `DescriptionValue` | Fills a placeholder with a formatted value. |
| Color | `Color` | Colors the description, the line and the bar. |
| Separate colors | `DescriptionColor`, `ChartColor` | Color only the description or the line. |
| Line | `Chart` | Draws recent values. |
| Goal | `Target` | Fills a bar toward a number. |
| Bar colors | `Thresholds`, `LowerIsBetter` | Change the bar's color by percentage. |
| Link | `URL` | Opens an address on a click. |
| List address | `NewListURL`, `Tab`, `Filter`, `FilterNamed`, `URL` | Builds the address of a resource's list. |
