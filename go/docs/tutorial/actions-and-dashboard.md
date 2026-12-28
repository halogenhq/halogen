# Actions and the Dashboard

Add a button that ships orders and a dashboard with the sales.

## Introduction

In the [last chapter](customers-and-orders.md) you gave each order a page. To ship one, Sam still has to open the form, choose a status and fill in the date. In this chapter you give him a button that does it in one click, and you build a dashboard with Olivia's sales.

## Shipping one order

An [action](../actions/index.md) is a button that runs your code. This one ships an order from its row in the list.

### Deciding who may ship

Anyone on the team may ship an order, as long as it is still open. Add this rule to your policies:

```go title="policies/policies.go"

// ShipOrder lets the whole team hand an order to the carrier, once it has
// been paid for or packed.
func ShipOrder(order *models.Order) auth.Ability[models.User] {
	return func(context.Context, *models.User) error {
		if order.Status.IsOpen() {
			return nil
		}

		return auth.Deny("Only a pending or processing order ships.")
	}
}

```

Halogen asks the rule when it draws the list, and again when someone clicks. If Olivia has just shipped the same order, Sam's click is refused, even though his list still says **Pending**.

### Writing the action

The action sets the status and the shipping date together, and then shows a message:

```go title="admin/mark_as_shipped.go"
import (
	"context"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// MarkAsShipped hands a pending or processing order to the carrier, from its row.
type MarkAsShipped struct{}

// Definition shows the action with a truck.
func (MarkAsShipped) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Icon(schema.IconTruck).Optimistic(shipped)
}

// Authorize lets the team ship an open order.
func (MarkAsShipped) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.ShipOrder(order)(ctx, user)
}

// Handle ships order, with a toast that names it.
func (MarkAsShipped) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := ship(ctx, order); err != nil {
		return nil, err
	}

	return action.Success("Order #" + order.Number + " shipped."), nil
}

func ship(ctx context.Context, order *models.Order) error {
	return model.Update(ctx, order, db.Values{"status": models.OrderStatusShipped, "shipped_at": date.Now(ctx).UTC()})
}

func shipped(o *models.Order) *action.RowPatch {
	return action.NewRowPatch().Set(&o.Status, models.OrderStatusShipped)
}

```

The `Optimistic` method changes the status on the screen at once, before the server answers. If the action is refused, the row goes back to what it was. You may read more in [Results and Undo](../actions/results-and-undo.md).

### Adding it to the list

Replace the `RecordActions` call in `Orders`. The action goes beside the menu, so it takes one click:

```go title="admin/order_pages.go" preview="An orders list where each row has a truck button that ships it, beside its menu."
orders.RecordActions(
	action.NewRecordAction(MarkAsShipped{}),
	action.NewActionGroup(action.NewViewAction(), action.NewEditAction(), action.NewDeleteAction()),
)

```

Open **Orders** and ship a pending one. The message names the order, and you find it under **Shipped** with its shipping date filled in. Orders that have left the warehouse don't have the button.

## Shipping several orders

On a busy morning Sam wants to select twenty orders and ship them together. A [bulk action](../actions/bulk-actions.md) works on a selection. It checks the same rule for each order, ships those that pass and skips the rest:

```go title="admin/mark_as_shipped.go"

// MarkSelectedAsShipped hands every selected order that is still open to the carrier, and skips the others.
type MarkSelectedAsShipped struct{}

// Definition clears the selection after shipping.
func (MarkSelectedAsShipped) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Label("Mark as shipped").
		Icon(schema.IconTruck).
		DeselectRecordsAfterCompletion().
		Optimistic(shipped)
}

// Authorize lets the team ship an open order.
func (MarkSelectedAsShipped) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.ShipOrder(order)(ctx, user)
}

// Handle ships order, one of the selected orders.
func (MarkSelectedAsShipped) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) error {
	return ship(ctx, order)
}

```

Add it to the file above. Then register it in `Orders`, before `return orders`:

```go title="admin/order_pages.go" preview="An orders list with one row selected, and a toolbar offering Mark as shipped and Delete."
orders.ToolbarActions(action.NewBulkAction(MarkSelectedAsShipped{}), action.NewDeleteBulkAction())

```

Go to **All** and select one pending order and one that is already delivered. Choose **Mark as shipped**. The message says that one order was shipped and one was skipped, and the delivered order hasn't changed.

The `DeselectRecordsAfterCompletion` method clears the selection when the action is done.

## The dashboard

Olivia wants to see how the store is doing without opening each order. At the end of this section, her home page looks like this:

![Shop's dashboard, with four figures, the revenue of each week and the orders by status.](../../art/dashboard-light.webp)

Each block on the dashboard is a [widget](../widgets/index.md). You will write three.

### Showing the key figures

The first one is a row of [stats](../widgets/stats.md): revenue, orders, new customers and the average order. Each compares the last 30 days with the 30 days before them:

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

// The sparkline of a stat.
func lastMonth[M any](query *model.Builder[M], date func(m *M) *time.Time) *widgets.Trend[M] {
	return widgets.NewTrend(query, date).Per(schema.IntervalDay).Last(30)
}

func points(days []widgets.TrendValue) []float64 {
	values := make([]float64, len(days))
	for i, day := range days {
		values[i] = day.Aggregate
	}

	return values
}

func placedAt(o *models.Order) *time.Time { return &o.PlacedAt }

func total(o *models.Order) *numeric.Decimal { return &o.Total }

func joinedAt(c *models.Customer) *time.Time { return &c.CreatedAt }

```

A cancelled order brings in no money, so the widget leaves those out. New customers count from the day they signed up, even if they haven't ordered yet. Every query starts from what the signed-in user may see.

Then put the widget on the dashboard:

```go title="admin/dashboard.go"
import (
	"halogenhq.dev/halogen"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	"shop/models"
)

// ShopDashboard is the panel's home page: how the shop did over the last month.
func ShopDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("").
		Widgets(
			halogenwidgets.New(widgets.ShopOverview{}).Eager(),
		)
}

```

By default, a widget loads after the page. The `Eager` method sends these figures with the page, because they are the first thing Olivia looks at.

### Drawing the revenue

The second widget is a [chart](../widgets/charts.md) of the revenue in dollars, over 16 weeks. It counts each order in the week it was placed, and leaves out the cancelled ones:

```go title="admin/widgets/revenue_per_week.go"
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

Add it after the stats:

```go title="admin/dashboard.go"
import (
	"halogenhq.dev/halogen"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	"shop/models"
)

// ShopDashboard is the panel's home page: how the shop did over the last month.
func ShopDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("").
		Widgets(
			halogenwidgets.New(widgets.ShopOverview{}).Eager(),
			halogenwidgets.New(widgets.RevenuePerWeek{}),
		)
}

```

A chart loads its data when it scrolls into view, so it doesn't slow down the rest of the page.

### Counting the orders by status

The last widget shows how many orders of the last 30 days are in each status. This one counts the cancelled orders too, and a status without any orders shows a zero:

```go title="admin/widgets/orders_by_status.go"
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

This is the finished dashboard:

```go title="admin/dashboard.go"
import (
	"halogenhq.dev/halogen"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	"shop/models"
)

// ShopDashboard is the panel's home page: how the shop did over the last
// month.
func ShopDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("").
		Widgets(
			halogenwidgets.New(widgets.ShopOverview{}).Eager(),
			halogenwidgets.New(widgets.RevenuePerWeek{}),
			halogenwidgets.New(widgets.OrdersByStatus{}),
		)
}

```

Open `/admin`. Ship a pending order that was placed in the last 30 days and come back: **Pending** has one order less, and **Shipped** has one more. The revenue is the same, because a pending order already counted.

## Next steps

Shop does everything that Olivia and Sam asked for. In the last chapter, you [test it and ship it](testing-and-shipping.md).
