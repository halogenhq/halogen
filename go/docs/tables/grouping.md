# Grouping

Put records with the same value, day or related record together under a heading.

## Introduction

Grouping puts records with the same value together under a heading. You may offer your team one or more ways to group a [table](index.md) using `Groups`. Pass the column to `table.NewGroup`:

```go title="admin/orders.go" preview="Orders under the headings France, United Kingdom and United States, one order in each."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders puts the orders under their status.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewTextInput(&o.Number).Required(),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&o.Number),
				table.NewTextColumn(&o.Total).Money("USD"),
			).Groups(table.NewGroup(&o.Status), table.NewGroup(&o.ShippingCountry))
		})
}

```

Your team chooses a group under **Display**, in the **Group by** select. The table isn't grouped until they do.

The groups come in order, and your [sorting](sorting-and-pagination.md) then applies inside each one. If a group doesn't fit on one page, it continues on the next.

## Grouping by default

To open the table with a group already chosen, use `DefaultGroup`:

```go title="admin/orders.go" preview="Orders grouped by country, with the Display panel open and Group by set to Shipping country, ascending."

// OpenByCountry opens the list in its groups.
func OpenByCountry(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Total).Money("USD"),
	).DefaultGroup(table.NewGroup(&o.ShippingCountry))
}

```

You don't need to list this group again. It comes first in the select, before the others.

Your team may still choose **Not grouped**. A link does the same with an empty group, as in `/admin/orders?group=`.

## Naming a group

By default, Halogen names a group after its column or its relationship. You may choose another name for the select using `Label`:

```go title="admin/orders.go" preview="Orders grouped by country, with the Display panel open and Group by set to Destination."

// ByDestination names the group in the team's words.
func ByDestination(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Total).Money("USD"),
	).Groups(table.NewGroup(&o.ShippingCountry).Label("Destination"))
}

```

### Naming each group

By default, each heading shows the value from the database. You may write your own headings using `Labels`:

```go title="admin/orders.go" preview="Orders under the headings Being packed, Waiting for payment and With the carrier."

// ByStage titles each status and puts the packing first.
func ByStage(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Total).Money("USD"),
	).Groups(table.NewGroup(&o.Status).Labels(
		table.ValueLabel(models.OrderStatusProcessing, "Being packed"),
		table.ValueLabel(models.OrderStatusPending, "Waiting for payment"),
		table.ValueLabel(models.OrderStatusShipped, "With the carrier"),
	))
}

```

If the column holds an [enum](../resources/enums.md), `EnumLabels` reads the headings from it, as in `EnumLabels(models.OrderStatuses...)`.

The groups follow the order of your list. Any value that isn't on the list comes last, under its own name.

## Grouping by day

If you group by a date and time, almost every record gets its own group. To put a whole day together, use `table.NewDateGroup`:

```go title="admin/orders.go" preview="Orders under the headings Saturday, November 21, Friday, November 20 and Saturday, November 14, 2026."

// ByDay puts the most recent day first.
func ByDay(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Total).Money("USD"),
	).Groups(table.NewDateGroup(&o.PlacedAt).Label("Day placed").Descending())
}

```

Days start and end in the user's time zone. In this example, `Descending` puts the latest day first. Your team may reverse the order under **Display**.

## Grouping by a related record

You may group products by their category. Pass the field to use as the heading, through the belongs-to relationship, to `table.NewGroup`:

```go title="admin/products.go" preview="Products under the headings Headphones, Kitchen and Lighting."

// ProductsTable groups the products by category.
func ProductsTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewTextColumn(&p.Price).Money("USD"),
	).Groups(table.NewGroup(&p.Category.Name))
}

```

Two categories with the same name stay apart, because Halogen groups by the record and not by its name. Products without a category come last.

## Folding a group

To let your team close the groups they don't need, use `Collapsible`. Clicking a heading then hides its records:

```go title="admin/orders.go" preview="Orders grouped by country, with the United Kingdom group closed."

// Folding lets the team close a country.
func Folding(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Total).Money("USD"),
	).Groups(table.NewGroup(&o.ShippingCountry).Collapsible())
}

```

A long list may be easier to read with every group closed. To open the list on its headings alone, use `Collapsed`. Your team then opens the groups they need:

```go title="admin/orders.go" preview="Orders grouped by country, with every group closed but the United Kingdom."

// Folded opens the list on its countries alone.
func Folded(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Total).Money("USD"),
	).DefaultGroup(table.NewGroup(&o.ShippingCountry).Collapsed())
}

```

You don't need `Collapsible` beside it.

## Adding totals to a group

If your columns have [summaries](summaries.md), each group shows its own. For example, you may see the units in stock for each category.

If only one column has a summary, it's in the group's heading. With more, an open group ends with a row of its own, and a closed one shows them all in its heading.

## Available methods

| Option | Method | Does |
|---|---|---|
| Choices | `Groups` | Offer one or more groups. |
| Default | `DefaultGroup` | Open the table with a group chosen. |
| Value | `NewGroup` | Group by the value of a column. |
| Day | `NewDateGroup` | Group a date and time by its day. |
| Related record | `NewGroup` | Group by a related record. |
| Name | `Label` | Change the group's name in the select. |
| Headings | `Labels`, `EnumLabels` | Write the headings and set their order. |
| Order | `Descending` | Start from the highest value. |
| Folding | `Collapsible`, `Collapsed` | Let your team close a group, or start with every group closed. |
