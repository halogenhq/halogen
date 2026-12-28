# Sparkline Column

Draw how a record's numbers change over time as a small line in its row.

## Introduction

A count tells you how many orders a customer has placed, but not whether they still buy from you. A sparkline column draws their orders over time as a small line. Pass the relationship and a function that returns its date to `table.NewSparklineColumn`:

```go title="admin/customers.go" preview="Customers beside a line of their orders per month: several peaks for Ethan Carter, and one at the end for Poppy Turner."
import (
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers draws the orders of each customer.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		Form(func(c *models.Customer) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required(),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(
				table.NewTextColumn(&c.Name),
				table.NewSparklineColumn(&c.Orders, func(o *models.Order) *time.Time { return &o.PlacedAt }).
					Per(schema.IntervalMonth).
					Last(12).
					Label("Orders per month"),
			)
		})
}

```

The line has no axes or numbers. If your team needs to read the values, use a [chart](../widgets/charts.md). A screen reader announces the lowest, the highest and the last value.

One query reads the orders of every customer on the page, so a long page doesn't mean a query for each row.

Your team can't sort or search by this column, and an [export](../resources/exporting.md) leaves it out.

The relationship must lead to several records. It may be a `has_many`, a `morph_many` or a relationship through a join table.

The line includes every related record that isn't in the trash, even those the user may not view. In a panel with tenants, it also includes related records of other tenants. If that is private, [restrict the column](columns.md#restricting-access-to-a-column).

## Choosing the period

By default, the line has a point for each of the last 30 days. You may choose a longer step using `Per` and the number of points using `Last`. This line shows the last eight weeks:

```go title="admin/customers.go" preview="An Orders per week column with three peaks for Ethan Carter and one at the end for Poppy Turner."
table.NewSparklineColumn(&c.Orders, func(o *models.Order) *time.Time { return &o.PlacedAt }).
	Per(schema.IntervalWeek).
	Last(8).
	Label("Orders per week"),
```

The last point is the current week, so it may still grow. A week without orders is 0. Weeks start on Monday, and every day, week, month or year starts at midnight in the [user's time zone](../panels/languages.md#time-zones).

## Adding up a value

By default, the line counts the related records. To draw what the customers spent instead, pass the order's total to `Sum`:

```go title="admin/customers.go" preview="A Spent per month column whose highest peak for Ethan Carter is the last month."
table.NewSparklineColumn(&c.Orders, func(o *models.Order) *time.Time { return &o.PlacedAt }).
	Sum(func(o *models.Order) *numeric.Decimal { return &o.Total }).
	Per(schema.IntervalMonth).
	Last(12).
	Label("Spent per month"),
```

You may use `Avg`, `Min` and `Max` in the same way for the average, the smallest or the largest value.

A table may only hold one trend for the same relationship and date. For example, you can't show the orders per month and the amount per month side by side.

## Changing the color

The line has the primary color. You may choose another using the `Color` method:

```go title="admin/customers.go" preview="An Orders per month column with green lines."
table.NewSparklineColumn(&c.Orders, func(o *models.Order) *time.Time { return &o.PlacedAt }).
	Color(schema.ColorSuccess).
	Per(schema.IntervalMonth).
	Last(12).
	Label("Orders per month"),
```

## Loading the numbers from elsewhere

The numbers may live in another service, such as the visits that your analytics count. You may ask once for the whole page using `table.NewLoadedSparklineColumn`:

```go title="admin/products.go" preview="A Views column with a rising line for Aria Wireless Headphones and No visits yet for Pulse Sport Earbuds."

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

```

This works like a [text column that loads its values](relationship-columns.md#textcolumnloaded). The first function returns the key of a record. The second receives every key on the page and returns a map from each key to its numbers, with the oldest first.

The rows appear before the numbers arrive. If a record is missing from the map, its cell shows the text you pass to `Placeholder`.

Your function decides on the numbers, so methods such as `Per` and `Sum` don't apply here.

## Available methods

A sparkline column also has the [methods that columns share](columns.md), except for sorting and searching.

| Option | Method | Does |
|---|---|---|
| Related records | `NewSparklineColumn` | Draw related records over time. |
| Period | `Per`, `Last` | Choose the step between two points and how many to draw. |
| Value | `Count`, `Sum`, `Avg`, `Min`, `Max` | Count the records or work out a value from them. |
| Your own numbers | `NewLoadedSparklineColumn` | Load the numbers of a page in one call. |
| Color | `Color` | Choose the color of the line. |
| Missing value | `Placeholder` | Show text for a record without numbers. |
