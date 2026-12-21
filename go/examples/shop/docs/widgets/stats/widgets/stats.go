package widgets

import (
	"context"
	"time"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"shop/admin"
	"shop/models"
)

//#region widgets/stats/2

// Warehouses is the shop's warehouses and its carrier.
func Warehouses() *widgets.StatsOverview {
	return widgets.NewStatsOverview(widgets.NewStat("Warehouses", 2), widgets.NewStat("Carrier", "Parcelway"))
}

//#endregion widgets/stats/2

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

//#region widgets/stats/9

// ShippingThisMonth is what shipping cost this month.
func ShippingThisMonth() *widgets.Stat {
	return widgets.NewStat("Shipping, this month", 1250.5).Money("USD")
}

//#endregion widgets/stats/9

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

	return revenue.Money("USD").Target(20_000), nil
}

//#endregion widgets/stats/targets

//#region widgets/stats/target-colors

// ShelvesInUse is how many of the warehouse's 100 shelves hold a product.
func ShelvesInUse() *widgets.Stat {
	return widgets.NewStat("Shelves in use", 88).Target(100).LowerIsBetter()
}

//#endregion widgets/stats/target-colors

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

//#region widgets/stats/description-values

// OrdersToday is today's orders, with how long ago the last one came in.
func OrdersToday(placedAt time.Time) *widgets.Stat {
	return widgets.NewStat("Orders today", 18).
		Description("The last one :placed").
		DescriptionValue("placed", widgets.Since(placedAt))
}

//#endregion widgets/stats/description-values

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

//#region widgets/stats/15

// ListLinks leads the pending orders to the list's Pending tab, and the
// archived products to the list filtered by their status.
func ListLinks(ctx context.Context) ([]*widgets.Stat, error) {
	pending, err := widgets.NewListURL(admin.Orders()).Tab("pending").URL(ctx)
	if err != nil {
		return nil, err
	}
	archived, err := widgets.NewListURL(admin.Products()).
		Filter(func(p *models.Product) *models.ProductStatus { return &p.Status }, models.ProductStatusArchived).
		URL(ctx)
	if err != nil {
		return nil, err
	}

	return []*widgets.Stat{
		widgets.NewStat("Pending", 12).URL(pending),
		widgets.NewStat("Archived", 3).URL(archived),
	}, nil
}

//#endregion widgets/stats/15
