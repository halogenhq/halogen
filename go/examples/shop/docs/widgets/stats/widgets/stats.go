package widgets

import (
	"context"
	"net/url"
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

//#region widgets/stats/5

// CustomerCount counts the customers whom the user may list.
func CustomerCount(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Stat, error) {
	return widgets.Count(c.Scope(model.Query[models.Customer]())).Stat(ctx, "Customers")
}

//#endregion widgets/stats/5

//#region widgets/stats/6

// OrderSizes is the average order and the largest one.
func OrderSizes(ctx context.Context, c *widgets.Context[models.User, struct{}]) ([]*widgets.Stat, error) {
	orders := c.Scope(model.Query[models.Order]())
	total := func(o *models.Order) *numeric.Decimal { return &o.Total }
	average, err := widgets.Avg(orders, total).Stat(ctx, "Average order")
	if err != nil {
		return nil, err
	}
	largest, err := widgets.Max(orders, total).Stat(ctx, "Largest order")
	if err != nil {
		return nil, err
	}

	return []*widgets.Stat{average.Money("USD"), largest.Money("USD")}, nil
}

//#endregion widgets/stats/6

//#region widgets/stats/7

// OutOfStock counts the products that none are left of.
func OutOfStock(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Stat, error) {
	return widgets.Count(c.Scope(model.Query[models.Product]()).WhereEq("stock", 0)).Stat(ctx, "Out of stock")
}

//#endregion widgets/stats/7

//#region widgets/stats/8

// NewCustomers counts the customers of the last 30 days, against the 30
// days before.
func NewCustomers(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Stat, error) {
	return widgets.Count(c.Scope(model.Query[models.Customer]())).
		ComparePrevious(func(customer *models.Customer) *time.Time { return &customer.CreatedAt }, 30).
		Stat(ctx, "New customers")
}

//#endregion widgets/stats/8

//#region widgets/stats/9

// ShippingThisMonth is what shipping cost this month.
func ShippingThisMonth() *widgets.Stat {
	return widgets.NewStat("Shipping, this month", 1250.5).Money("USD")
}

//#endregion widgets/stats/9

//#region widgets/stats/10

// Customers is the shop's customers.
func Customers() *widgets.Stat {
	return widgets.NewStat("Customers", 60).Icon("users")
}

//#endregion widgets/stats/10

//#region widgets/stats/11

// Returns is the returns of the last 30 days.
func Returns() *widgets.Stat {
	return widgets.NewStat("Returns", 4).Description("Last 30 days")
}

//#endregion widgets/stats/11

//#region widgets/stats/12

// DailyOrders counts the orders, with the orders of each of the last 30
// days under the count.
func DailyOrders(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Stat, error) {
	orders := c.Scope(model.Query[models.Order]())
	days, err := widgets.Count(orders).
		Trend(func(o *models.Order) *time.Time { return &o.PlacedAt }).
		Per(schema.IntervalDay).
		Last(30).
		Get(ctx)
	if err != nil {
		return nil, err
	}
	points := make([]float64, len(days))
	for i, day := range days {
		points[i] = day.Aggregate
	}
	stat, err := widgets.Count(orders).Stat(ctx, "Orders")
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
	orders, err := admin.Orders().IndexURL(ctx)
	if err != nil {
		return nil, err
	}
	products, err := admin.Products().IndexURL(ctx)
	if err != nil {
		return nil, err
	}

	return []*widgets.Stat{
		widgets.NewStat("Pending", 12).URL(orders + "?" + url.Values{"tab": {"pending"}}.Encode()),
		widgets.NewStat("Archived", 3).URL(products + "?" + url.Values{"filter[status]": {"archived"}}.Encode()),
	}, nil
}

//#endregion widgets/stats/15
