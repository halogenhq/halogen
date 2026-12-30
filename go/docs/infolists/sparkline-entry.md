# Sparkline Entry

Draw how a record's numbers change over time as a small line on its page.

## Introduction

A sparkline entry draws a small line of how something changes over time. For example, a customer's page may show whether they order more or less often than before. Pass the relationship and a function that returns its date to `entries.NewSparklineEntry`:

```go title="admin/customers.go" preview="Orders per month above a line with several peaks."
import (
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers draws a customer's orders.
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
		Infolist(func(c *models.Customer) *entries.Infolist {
			return entries.New(
				entries.NewSparklineEntry(&c.Orders, func(o *models.Order) *time.Time { return &o.PlacedAt }).
					Per(schema.IntervalMonth).
					Last(12).
					Label("Orders per month"),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(
				table.NewTextColumn(&c.Name),
			)
		})
}

```

The line has no axes or numbers. If your team needs to read the values, use a [chart](../widgets/charts.md). A screen reader announces the lowest, the highest and the last value.

Halogen makes the default label from the names of the relationship and the date, so you'll usually want to write your own using `Label`.

Pass a pointer to the relationship and the name of the date column. The relationship may be a `has_many`, a `morph_many` or one through a join table. Halogen checks both when the panel registers.

If the panel has a resource for the related records, the line only counts those the user may see. Someone who can't list them sees the entry's [placeholder](entries.md#explaining-a-value).

This entry only works in an infolist, because a form doesn't load related records. To draw a line in each row of a list, use a [sparkline column](../tables/sparkline-column.md).

## Choosing the period

By default, the line has a point for each of the last 30 days:

```go title="admin/customers.go" preview="Orders in the last 30 days above a flat line with one peak in the middle."
entries.NewSparklineEntry(&c.Orders, func(o *models.Order) *time.Time { return &o.PlacedAt }).
	Label("Orders in the last 30 days"),
```

If your customers order less often, a day is too short to show a pattern. You may choose a longer step using `Per` and the number of points using `Last`. The first example on this page draws 12 months, so it covers a year. A point may also stand for a minute, an hour, a week or a year.

The last point is the current day or month, so it may still grow. A period without orders is 0. Weeks start on Monday, and every day, week, month or year starts at midnight in the [user's time zone](../panels/languages.md#time-zones).

## Adding up a value

By default, the line counts the related records. To draw what the customer spent instead, pass the order's total to `Sum`:

```go title="admin/customers.go" preview="Spent per month above a line that ends at its highest peak."
entries.NewSparklineEntry(&c.Orders, func(o *models.Order) *time.Time { return &o.PlacedAt }).
	Sum(func(o *models.Order) *numeric.Decimal { return &o.Total }).
	Per(schema.IntervalMonth).
	Last(12).
	Label("Spent per month"),
```

You may use `Avg`, `Min` and `Max` in the same way for the average, the smallest or the largest value. The column must hold numbers.

An infolist may only hold one trend for the same relationship and date. For example, you can't show the orders per month and the amount per month side by side.

## Changing the color

The line has the primary color. You may choose another using the `Color` method:

```go title="admin/customers.go" preview="Orders per month above a green line."
entries.NewSparklineEntry(&c.Orders, func(o *models.Order) *time.Time { return &o.PlacedAt }).
	Per(schema.IntervalMonth).
	Last(12).
	Color(schema.ColorSuccess).
	Label("Orders per month"),
```

## Loading the numbers from another service

If the numbers live somewhere else, use `entries.NewLoadedSparklineEntry`. Give the entry a name, a function that returns the key to look up and a function that loads the numbers. Here, an analytics service counts the visits to each product:

```go title="admin/products.go" preview="Visits a day above a line that rises and falls every week."
import (
	"context"

	"go.laravel.com/httpclient"

	"halogenhq.dev/halogen/entries"

	"shop/models"
)

// VisitsInfolist draws how many people look at a product each day.
func VisitsInfolist(*models.Product) *entries.Infolist {
	return entries.New(
		entries.NewLoadedSparklineEntry("views", func(p *models.Product) int64 { return p.ID }, dailyViews).
			Label("Visits a day").
			Placeholder("No visits yet"),
	)
}

// dailyViews asks the analytics service for the visits of the products, by
// their IDs.
func dailyViews(ctx context.Context, products []int64) (map[int64][]float64, error) {
	return httpclient.JSON(products).PostJSON[map[int64][]float64](ctx, "https://analytics.example/daily-views")
}

```

The second function, `dailyViews`, receives a list of keys and returns the numbers for each, with the oldest first. You may share it with a [sparkline column](../tables/sparkline-column.md#loading-the-numbers-from-elsewhere), which asks for a whole page at once. On the View page, the list holds one key.

If the answer leaves the key out, the entry shows its `Placeholder`.

Your function decides on the numbers, so `Per`, `Last` and `Sum` don't apply here. The panel fails to start if you call one of them.

## Available methods

A sparkline entry also has the [methods that entries share](entries.md).

| Option | Method | Does |
|---|---|---|
| Related records | `NewSparklineEntry` | Draw related records over time. |
| Period | `Per`, `Last` | Choose the step between two points and how many to draw. |
| Value | `Count`, `Sum`, `Avg`, `Min`, `Max` | Count the records or work out a value from them. |
| Your own numbers | `NewLoadedSparklineEntry` | Load the numbers by key. |
| Color | `Color` | Choose the color of the line. |
