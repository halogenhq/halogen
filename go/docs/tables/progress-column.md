# Progress Column

Compare a number with a target and change the bar's color as it fills.

## Introduction

A progress column shows a number beside a bar. For example, if a shelf holds 100 units, pass the stock to `table.NewProgressColumn` and the capacity to `MaxValue`:

```go title="admin/products.go" preview="A sortable Stock column with a quarter-full bar for 25 of 100 and a longer bar for 64 of 100."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products shows stock against a shelf of 100 units.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Required(),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewProgressColumn(&p.Stock).MaxValue(100).Sortable(),
			)
		})
}

```

The field must hold a number. If it doesn't, Halogen reports an error when the panel registers.

If you have 110 units, the bar is full and the text still reads **110 of 100**. [Sorting](columns.md#sorting-and-searching) uses the actual number, even when each row has a different maximum.

## Choosing a maximum

Every progress column needs a maximum. If you use the same number for every row, it must be greater than zero.

### Using another field

To compare a sale price with the regular price, pass the regular price to `Max`. If there's no sale price, you may show a message using `Placeholder`:

```go title="admin/products.go" preview="A Sale price column with 199 of 249 and Not on sale for the second product."
table.NewProgressColumn(&p.SalePrice).
	Max(&p.Price).
	Placeholder("Not on sale"),
```

If the maximum is missing or zero, or if the user may not see it, the cell shows the value alone.

### Calculating the maximum

If the maximum depends on the record, use `MaxFunc`. In this example, the warehouse keeps a minimum and a maximum stock level for each product. The function runs on the server and returns the second number:

```go title="admin/products.go" preview="A Stock column showing 25 of 60 for one product and 64 of 120 for another."
table.NewProgressColumn(&p.Stock).MaxFunc(func(p *models.Product) float64 {
	if p.StockLevels == nil {
		return 0
	}

	return float64(p.StockLevels.V[1])
}),
```

To show the number without a bar, return `0`.

:::warning
Everyone who sees the column can read the maximum. If you calculate it from a private value, [restrict the column](columns.md#restricting-access-to-a-column).
:::

## Changing the bar's color

By default, a bar uses the primary color and changes to the success color when it's full. You may set the starting color using `Color` and change it at certain percentages using `Thresholds`.

In this example, the bar starts red, turns amber at 20% and green at 50%:

```go title="admin/products.go" preview="A Stock column with an amber bar beside 25 of 100 and a green bar beside 64 of 100."
table.NewProgressColumn(&p.Stock).
	MaxValue(100).
	Color(schema.ColorDanger).
	Thresholds(
		table.ProgressThreshold(20, schema.ColorWarning),
		table.ProgressThreshold(50, schema.ColorSuccess),
	),
```

Halogen uses the highest threshold the value reaches. If you give the same percentage two colors, the last one wins.

Each `table.ProgressThreshold` pairs a percentage with the color to use from that point on.

### Warning when a value gets too high

Sometimes a full bar is bad news. If a product's cost reaches its selling price, you earn nothing from it. In that case, use `LowerIsBetter`. The bar shows a warning from 75% and the danger color from 100%:

```go title="admin/products.go" preview="An amber bar for a cost of 80 out of 100, a full red bar for 110 out of 100 and No cost yet for a missing cost."
table.NewProgressColumn(&p.Cost).Max(&p.Price).Placeholder("No cost yet").LowerIsBetter(),
```

If only some users may [see product costs](columns.md#restricting-access-to-a-column), apply the same policy to this column.

## Explaining a value

You may add a line below the bar using `DescriptionFunc`. Here, only products with fewer than 30 units get a reminder:

```go title="admin/products.go" preview="A Stock column with Running low under the bar of 25 of 100, and no text under the bar of 64 of 100."
table.NewProgressColumn(&p.Stock).
	MaxValue(100).
	DescriptionFunc(func(_ context.Context, p *models.Product) string {
		if p.Stock < 30 {
			return "Running low"
		}

		return ""
	}),
```

To show text on hover or focus, use `TooltipFunc`:

```go title="admin/stock.go"
table.NewProgressColumn(&p.Stock).MaxValue(100).
	TooltipFunc(func(_ context.Context, p *models.Product) string {
		return fmt.Sprintf("%d units in stock", p.Stock)
	}),
```

Both functions run on the server for each record. If a row doesn't need an explanation, return an empty string.

## Measuring related records

You may measure how many related records there are using `table.NewCountProgressColumn`. Here, the shop rewards customers on their tenth order:

```go title="admin/customers.go" preview="Ethan Carter with a bar for 7 of 10 orders and Poppy Turner with a bar for 1 of 10."
table.NewCountProgressColumn(&c.Orders).Label("Loyalty").MaxValue(10),
```

The customer model holds the count in a field named `OrdersCount` and tagged `model:"count"`.

If the reward depends on how much a customer spends, use `table.NewSumProgressColumn`. Pass the relationship and a function that returns the field to add up:

```go title="admin/customers.go" preview="Ethan Carter with a full bar for 1,149 of 1,000 and Poppy Turner with a short bar for 129 of 1,000."
table.NewSumProgressColumn(&c.Orders, func(o *models.Order) *numeric.Decimal { return &o.Total }).Label("Spent").MaxValue(1_000),
```

Here, the model needs a field tagged `model:"sum=orders.total"`.

:::warning
A count or a sum includes every related record that isn't in the trash, even those the user may not view. In a list of records that several tenants share, it includes those of the current tenant alone. If the number is private, [restrict the column](columns.md#restricting-access-to-a-column).
:::

Your team may [sort by a count or a sum](relationship-columns.md#sorting-by-a-total) once you make the column sortable.

## Available methods

A progress column also has the [methods that columns share](columns.md).

| Option | Method | Does |
|---|---|---|
| Value | `NewProgressColumn` | Show a number as a bar. |
| Maximum | `MaxValue`, `Max`, `MaxFunc` | Use a fixed target, a field or a function. |
| Colors | `Color`, `Thresholds`, `ProgressThreshold` | Choose the starting color and when it changes. |
| Warning | `LowerIsBetter` | Warn at 75% and show danger at 100%. |
| Missing value | `Placeholder` | Show text when the number is missing. |
| Context | `DescriptionFunc`, `TooltipFunc` | Explain the bar below it or on hover and focus. |
| Related records | `NewCountProgressColumn`, `NewSumProgressColumn` | Measure a count or sum against a target. |
