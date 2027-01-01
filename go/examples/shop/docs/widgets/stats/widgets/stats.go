package widgets

import (
	"context"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

//#region widgets/stats/4

// Carrier is the carrier that ships the orders.
func Carrier() *widgets.Stat {
	return widgets.NewStat("Carrier", "Parcelway")
}

//#endregion widgets/stats/4

//#region widgets/stats/formatted-values

// Catalog is the size of the products' images and how long an order takes
// to ship.
func Catalog() *widgets.StatsOverview {
	return widgets.NewStatsOverview(
		widgets.NewStat("Product images", widgets.Bytes(1_250_000_000)),
		widgets.NewStat("Time to ship", widgets.Duration(31*time.Hour)),
	)
}

//#endregion widgets/stats/formatted-values

//#region widgets/stats/dates

// Schedule is the days that the warehouse plans around.
func Schedule(stocktake, pickup time.Time) *widgets.StatsOverview {
	return widgets.NewStatsOverview(
		widgets.NewStat("Last stocktake", widgets.Date(stocktake)),
		widgets.NewStat("Next pickup", widgets.DateTime(pickup)),
	)
}

//#endregion widgets/stats/dates

//#region widgets/stats/since

// LastOrder is how long ago the last order came in.
func LastOrder(placedAt time.Time) *widgets.Stat {
	return widgets.NewStat("Last order", widgets.Since(placedAt))
}

//#endregion widgets/stats/since

//#region widgets/stats/5

// CustomerCount counts the customers whom the user may list, labelled
// Customers.
func CustomerCount(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Stat, error) {
	return widgets.NewStatAggregate(c.Scope(model.Query[models.Customer]())).Count(ctx)
}

//#endregion widgets/stats/5

//#region widgets/stats/6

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

//#endregion widgets/stats/6

//#region widgets/stats/7

// OutOfStock counts the products that none are left of.
func OutOfStock(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Stat, error) {
	return widgets.NewStatAggregate(c.Scope(model.Query[models.Product]()).WhereEq("stock", 0)).Label("Out of stock").Count(ctx)
}

//#endregion widgets/stats/7

//#region widgets/stats/8

// NewCustomers counts the customers of the last 30 days, against the 30
// days before.
func NewCustomers(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Stat, error) {
	return widgets.NewStatAggregate(c.Scope(model.Query[models.Customer]())).
		ComparePrevious(func(customer *models.Customer) *time.Time { return &customer.CreatedAt }, 30).
		Label("New customers").
		Count(ctx)
}

//#endregion widgets/stats/8

//#region widgets/stats/ranges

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

//#endregion widgets/stats/ranges

//#region widgets/stats/given-days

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

//#endregion widgets/stats/given-days

//#region widgets/stats/9

// ShippingThisMonth is what shipping cost this month.
func ShippingThisMonth() *widgets.Stat {
	return widgets.NewStat("Shipping, this month", 1250.5).Money("USD")
}

//#endregion widgets/stats/9

//#region widgets/stats/locale

// ShippingInGermany is what shipping cost, as German readers know amounts.
func ShippingInGermany() *widgets.Stat {
	return widgets.NewStat("Shipping, Germany", 1250.5).Money("EUR").Locale("de-DE")
}

//#endregion widgets/stats/locale

//#region widgets/stats/targets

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

//#endregion widgets/stats/targets

//#region widgets/stats/target-colors

// ShelvesInUse is how many of the warehouse's 100 shelves hold a product.
func ShelvesInUse() *widgets.Stat {
	return widgets.NewStat("Shelves in use", 88).Target(100).LowerIsBetter()
}

//#endregion widgets/stats/target-colors

//#region widgets/stats/thresholds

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

//#endregion widgets/stats/thresholds

//#region widgets/stats/10

// Customers is the shop's customers.
func Customers() *widgets.Stat {
	return widgets.NewStat("Customers", 60).Icon(schema.IconUsers)
}

//#endregion widgets/stats/10

//#region widgets/stats/11

// Returns is the returns of the last 30 days.
func Returns() *widgets.Stat {
	return widgets.NewStat("Returns", 4).Description("Last 30 days")
}

//#endregion widgets/stats/11

//#region widgets/stats/description-icon

// MoreOrders is this month's orders, which went up.
func MoreOrders() *widgets.Stat {
	return widgets.NewStat("Orders", 318).
		Description("12 more than last month").
		DescriptionIcon(schema.IconTrendingUp).
		DescriptionColor(schema.ColorSuccess)
}

//#endregion widgets/stats/description-icon

//#region widgets/stats/description-values

// OrdersToday is today's orders, with the time of the last one.
func OrdersToday(placedAt time.Time) *widgets.Stat {
	return widgets.NewStat("Orders today", 18).
		Description("The last one at :placed").
		DescriptionValue("placed", widgets.Time(placedAt))
}

//#endregion widgets/stats/description-values

//#region widgets/stats/sparkline

// WeekOfOrders is the orders of the last seven days, with a point for each.
func WeekOfOrders() *widgets.Stat {
	return widgets.NewStat("Orders, last 7 days", 318).
		Chart(38, 41, 36, 44, 52, 49, 58).
		ChartColor(schema.ColorSuccess)
}

//#endregion widgets/stats/sparkline

//#region widgets/stats/empty-state

// NoOrders is what a customer's page shows before their first order.
func NoOrders() *widgets.StatsOverview {
	return widgets.NewStatsOverview().EmptyState(
		widgets.NewEmptyState("No orders yet").
			Description("What the customer spends shows here.").
			Icon(schema.IconShoppingCart).
			Action("New order", "/admin/orders/create"),
	)
}

//#endregion widgets/stats/empty-state

//#region widgets/stats/12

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

//#endregion widgets/stats/12

//#region widgets/stats/13

// RisingReturns is the returns, which went up.
func RisingReturns() *widgets.Stat {
	return widgets.NewStat("Returns", 4).Description("Up from 1").Color(schema.ColorDanger)
}

//#endregion widgets/stats/13
