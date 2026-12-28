# Tables

Build a table your team can search, sort and filter on a resource's list page.

## Introduction

A table shows the records on a resource's list page, one in each row. You choose which values your team can compare and which actions they can take.

Which headphones are available, and what do they cost? To answer both questions, the shop lists each product's name, category, price and status:

```go title="admin/products.go" preview="Products under a search box and Filters and Display buttons, each with its SKU under the name, Headphones, a dollar price and a green Active badge."
import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// ProductsTable shows the category and price beside each product.
func ProductsTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name).Description(&p.SKU).Sortable().Searchable(),
		table.NewTextColumn(&p.Category.Name).Label("Category"),
		table.NewTextColumn(&p.Price).Money("USD").Sortable(),
		table.NewTextColumn(&p.Status).Badge().EnumLabels(models.ProductStatuses...).EnumColors(models.ProductStatuses...),
	).Filters(
		table.NewSelectFilter(&p.Status).EnumOptions(models.ProductStatuses...),
	)
}

```

The SKU appears under the name, so your team can tell similar products apart. They can choose **Active** in the status filter and click **Price** to see the cheapest products first.

## Choosing the columns

Pass `ProductsTable` to the resource's `Table` method. Halogen calls it with a pointer to an empty product, called a probe. Pass your columns to `table.New` in the order you want them to appear.

Each column takes a pointer to the field it reads, such as `&p.Price`. Halogen checks each field when the panel registers, so a mistake such as a date format on a name stops the panel from starting.

Choose a column by what your team needs to see:

- A [text column](text-column.md) shows text, a price in dollars or a status as a badge.
- A [relationship column](relationship-columns.md) shows the category's name or counts a customer's orders. It can also open a [card with more of the related record](relationship-columns.md#peeking-at-the-related-record), called a peek.
- There are also columns for [photos](image-column.md), [icons](icon-column.md), [color swatches](color-column.md), [progress bars](progress-column.md) and [lines of change over time](sparkline-column.md).
- An [editable column](editable-columns.md) lets your team change a value in place, for example while they count stock in the warehouse.

### Adding columns to an existing table

You may use `table.New` to build a table that several pages share. The `Columns` method adds columns after the ones the table already has. For example, the warehouse team needs the catalog with one more column for stock:

```go title="admin/products.go" preview="A catalog with Name and Price followed by Stock, showing 25 headphones and 64 earbuds."

func catalog(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewTextColumn(&p.Price).Money("USD"),
	)
}

// StockTable adds the available quantity to the catalog.
func StockTable(p *models.Product) *table.Table {
	return catalog(p).Columns(table.NewTextColumn(&p.Stock).Numeric(0))
}

```

## Finding records

Your team can only search, filter and sort in the ways you allow. You may add a [search box](searching.md) for a name, or a [filter](filters.md) for a condition your team uses often. The `Filters` method in the first example adds a choice of product statuses.

A user only sees the records that the [resource's scope](../resources/index.md) gives them. To keep a value from some users, use a [policy](columns.md#restricting-access-to-a-column). Hiding a column in the browser only saves space.

## Where to go next

- If your team checks the same queue every day, give it a [tab](tabs-and-saved-views.md). Each person can also save a view.
- [Group orders by customer](grouping.md) and total their values.
- Show orders on a [board](board.md) by their status, or sales on a [calendar](calendar.md).
- [Arrange products as cards](layout.md) or let your team [reorder records](reordering.md) by hand.
- [Show categories under their parents](tree.md), and move them from one to another.
- [Build a table from an API](custom-data.md). If the whole collection is small, the browser can search and sort it by itself.

## Available methods

These methods define the table in the examples above. See [columns](columns.md) for the options on each column.

| Option | Method | Does |
|---|---|---|
| Table | `table.New` | Start a table for a model. |
| Columns | `Columns` | Add columns in the order they should appear. |
| Filters | `Filters` | Offer ways to narrow the list. |
