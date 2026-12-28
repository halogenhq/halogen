# Summaries

Show totals, averages, counts and ranges below the columns of a table.

## Introduction

A summary shows a result below a column, such as a total. You may add one using the column's `Summarize` method:

```go title="admin/products.go" preview="Two products with 1240 and 6 in stock, above a Sum of 1,246 for This page and 1,366 for All products."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products lists the products and the units on the shelf.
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
		Table(StockTable)
}

// StockTable adds up the units on the shelf.
func StockTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewTextColumn(&p.Stock).Summarize(table.NewSum()),
	)
}

```

The first row covers the page your team is looking at. The second covers every record that matches the search, the filters and the current tab. If all the records fit on one page, only the second row appears.

When the table is [grouped](grouping.md), each group gets its own summary too. If a policy hides a column from a user, its summary is hidden as well.

## Showing a sum or an average

To add up the values, use `NewSum`. To find their average, use `NewAverage`. You may pass both together:

```go title="admin/products.go" preview="Two products above a Sum of 1,246 and an Average of 623 for This page, then 1,366 and 455.33 for All products."

// AverageTable shows the average stock beside the total.
func AverageTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewTextColumn(&p.Stock).Summarize(table.NewSum(), table.NewAverage()),
	)
}

```

The average leaves out records without a value.

Both need a number. If the column holds text, the panel won't start.

Amounts in several currencies don't add up either. If a column shows [each record's own currency](text-column.md#text-formatting), the panel won't start with a sum, an average or a range on it. Summarize a column that holds the amounts in one currency instead, or [write your own summary](#writing-your-own-summary).

On a decimal column, such as a price, both are exact. The average has as many decimals as the prices, so 10.10 and 10.15 average 10.13.

## Showing a range or a count

To show the lowest and the highest value, use `NewRange`. To show how many records have a value, use `NewCount`. Here, the count tells your team how many orders have shipped:

```go title="admin/orders.go" preview="Two orders above their range, Nov 14, 2026 to Nov 20, 2026, and a Count of 1 shipped order."

// OrdersTable shows the ordering period and how many orders have shipped.
func OrdersTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.PlacedAt).Date().Summarize(table.NewRange()),
		table.NewTextColumn(&o.ShippedAt).Date().Summarize(table.NewCount()),
	)
}

```

A range works on numbers, dates and text.

## Counting each icon

On an [icon column](icon-column.md), a count may show how many records have each icon. Add the `Icons` method:

```go title="admin/orders.go" preview="A Gift wrap column with a count beside each icon: one gift wrapped and one plain on this page, one and two in all."

// PackingTable counts the orders to gift wrap and the plain ones.
func PackingTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewIconColumn(&o.GiftWrap).TrueIcon(schema.IconGift).
			Labels(table.ValueLabel(true, "Gift wrapped"), table.ValueLabel(false, "Plain")).
			Summarize(table.NewCount().Icons()),
	)
}

```

The column must list its icons by value, as this one does. If a function picks the icon for each record, the database can't count them.

An icon column takes one count and no other summary.

## Writing your own summary

You may show another result from the database, such as the number of different countries you ship to. Give `table.NewCustomSummary` a name and the calculation:

```go title="admin/orders.go" preview="Orders to the United States and the United Kingdom above Countries, with 2 for This page and 3 for All orders."

// CountriesTable counts the countries that the orders ship to.
func CountriesTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.ShippingCountry).Summarize(
			table.NewCustomSummary[int64]("countries", db.Raw("count(distinct shipping_country)")).Label("Countries"),
		),
	)
}

```

The type in brackets is the type of the result. A count is a whole number, so this one uses `int64`.

Your calculation runs in the same query as the other summaries.

The name starts with a lowercase letter and may also hold digits and underscores. If you don't set a label, Halogen makes one from the name.

This needs a table that reads from a model. A table with [custom data](custom-data.md) can't use it.

## Changing the label and number format

You may rename a summary using `Label`. Numbers follow the panel's language, unless you pass a language tag such as `de-DE` to `Locale`:

```go title="admin/products.go" preview="A Stock column with its sum labelled Units, written as 1.246 and 1.366."

// GermanTable labels the sum and writes it as Germans do.
func GermanTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewTextColumn(&p.Stock).Summarize(table.NewSum().Label("Units").Locale("de-DE")),
	)
}

```

## Available methods

| Option | Method | Does |
|---|---|---|
| Summaries | `Summarize` | Add one or more summaries to a column. |
| Total | `NewSum` | Add up the values. |
| Average | `NewAverage` | Find the mean of the values. |
| Range | `NewRange` | Show the lowest and highest value. |
| Count | `NewCount` | Count the records with a value. |
| Icons | `Icons` | Split a count by the column's icons. |
| Your own | `NewCustomSummary` | Show the result of your own calculation. |

| Label | `Label` | Change the text above the result. |
| Format | `Locale` | Choose the language for numbers and dates. |
