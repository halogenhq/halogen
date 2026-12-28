# Color & Progress Entries

Show a swatch beside each color, or a bar that fills as a number nears its target.

## Introduction

A color entry shows a swatch beside a CSS color. A progress entry shows a number beside a bar. For example, a product's page may show the colors it comes in and how full its shelf is.

## Showing colors

Pass a field that holds one color or a list to `entries.NewColorEntry`:

```go title="admin/products.go" preview="Three swatches, each beside its hex code."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products shows the colors a product comes in.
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
		Infolist(func(p *models.Product) *entries.Infolist {
			return entries.New(
				entries.NewColorEntry(&p.Colors),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name),
			)
		})
}

```

Each color is text such as `#1d4ed8`. The entry shows this code beside the swatch, so your team can tell similar shades apart.

### Copying the colors

You may add a copy button using `Copyable`. It copies every color, separated by a comma and a space.

By default, the swatches stay on one line. You may let them continue on another using `Wrap`:

```go title="admin/products.go" preview="Three swatches and their codes beside a copy button."
entries.NewColorEntry(&p.Colors).Copyable().Wrap(),
```

Only a list can wrap. The panel fails to start if you use `Wrap` on a single color.

## Showing progress

Suppose a shelf holds 100 units. Pass the stock to `entries.NewProgressEntry` and the capacity to `MaxValue`:

```go title="admin/products.go" preview="A quarter-full bar beside 25 of 100."
entries.NewProgressEntry(&p.Stock).MaxValue(100),
```

Every progress entry needs a maximum, and a fixed one must be greater than zero. If the value goes past either end, the bar stops there and the text keeps the actual number.

### Using another field as the maximum

To compare two numbers of the same record, pass the second one to `Max`. Here, the bar shows how much of the price goes to the supplier:

```go title="admin/products.go" preview="A bar just under half full beside 118.5 of 249."
entries.NewProgressEntry(&p.Cost).Max(&p.Price).VisibleFor(policies.ViewProductCost),
```

If the maximum is empty, zero or negative, the entry shows the number without a bar. The same happens if the user may not see the field that holds it.

### Calculating the maximum

If the maximum depends on the record in another way, use `MaxFunc`. Here, the warehouse keeps a low and a high level for each product, and the function returns the high one:

```go title="admin/products.go" preview="A bar a little under half full beside 25 of 60."
entries.NewProgressEntry(&p.Stock).MaxFunc(func(p *models.Product) float64 {
	if p.StockLevels == nil {
		return 0
	}

	return float64(p.StockLevels.V[1])
}),
```

To show the number without a bar, return `0`.

:::warning
Everyone who sees the bar can read its maximum. If you calculate it from a private value, restrict the entry using `VisibleFor`.
:::

### Changing the bar's color

By default, the bar uses the primary color and turns to the success color when it's full. You may set the starting color using `Color` and change it at certain percentages using `Thresholds`.

In this example, the bar starts red, turns amber at 20% and green at 50%:

```go title="admin/products.go" preview="An amber bar, a quarter full, beside 25 of 100."
entries.NewProgressEntry(&p.Stock).
	MaxValue(100).
	Color(schema.ColorDanger).
	Thresholds(
		table.ProgressThreshold(20, schema.ColorWarning),
		table.ProgressThreshold(50, schema.ColorSuccess),
	),
```

Halogen uses the highest threshold that the number reaches. Each `table.ProgressThreshold` pairs a percentage with a color.

Sometimes a full bar is bad news, such as a cost that reaches the price. In that case, use `LowerIsBetter`. The bar shows a warning from 75% and the danger color from 100%:

```go title="admin/products.go" preview="An amber bar, four fifths full, beside 199 of 249."
entries.NewProgressEntry(&p.Cost).
	Max(&p.Price).
	LowerIsBetter().
	VisibleFor(policies.ViewProductCost),
```

### Measuring related records

You may measure how many related records there are using `entries.NewCountProgressEntry`. Here, the shop thanks a customer for their tenth order:

```go title="admin/customers.go" preview="A Loyalty bar beside 7 of 10."
entries.NewCountProgressEntry(&c.Orders).Label("Loyalty").MaxValue(10),
```

If the reward depends on what they spend, use `entries.NewSumProgressEntry`. Pass the relationship and a function that returns the field to add up:

```go title="admin/customers.go" preview="A Spent bar beside 649 of 1,000."
entries.NewSumProgressEntry(&c.Orders, func(o *models.Order) *numeric.Decimal { return &o.Total }).Label("Spent").MaxValue(1_000),
```

The model needs a field for each result. Tag them `model:"count"` and `model:"sum=orders.total"`.

Both only work in an infolist, because a form doesn't load related records. If the panel has a resource for the related records, Halogen only counts those the user may list.

## Available methods

Both entries also have the [methods that entries share](entries.md).

| Option | Method | Does |
|---|---|---|
| Colors | `NewColorEntry` | Show a swatch and the text of each color. |
| Copy | `Copyable` | Copy all the colors. |
| Wrapping | `Wrap` | Let the swatches take more than one line. |
| Progress | `NewProgressEntry` | Show a number beside a bar. |
| Maximum | `MaxValue`, `Max`, `MaxFunc` | Use a fixed number, a field or a function. |
| Bar color | `Color`, `Thresholds`, `ProgressThreshold` | Choose the starting color and when it changes. |
| Warning | `LowerIsBetter` | Warn at 75% and show danger at 100%. |
| Related records | `NewCountProgressEntry`, `NewSumProgressEntry` | Measure a count or a sum. |
