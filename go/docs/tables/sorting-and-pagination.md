# Sorting & Pagination

Choose the order of your records and how many appear on each page.

## Introduction

To let your team sort a table by a column, use `Sortable`. Clicking the heading sorts the records, and clicking it again reverses the order:

```go title="admin/orders.go" preview="Orders 10263, 10264 and 10265 with an arrow beside Total, running from $378.00 down to $64.50."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders sorts the list by customer or total.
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
			return form.New(form.NewTextInput(&o.Number).Required())
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&o.Number),
				table.NewTextColumn(&o.Customer.Name).Label("Customer").Sortable(),
				table.NewTextColumn(&o.Total).Money("USD").Sortable(),
			)
		})
}

```

If several records share a value, your team may hold `Shift` and click another heading to break the tie. They may sort by up to five columns at once.

Below the table, your team can move between pages and choose how many records each one shows.

## Setting the default order

You may choose the order your team sees first using `DefaultSort`. In this example, the latest orders come first:

```go title="admin/orders.go" preview="Orders with an arrow beside Placed at, from November 21 for order 10265 down to November 14 for order 10263."

// NewestFirst opens on the orders placed last.
func NewestFirst(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.PlacedAt).DateTime().Sortable(),
	).DefaultSort(&o.PlacedAt, table.SortDirectionDesc)
}

```

You may use any of the model's columns, even one that the table doesn't show.

To sort by more than one column, pass a list to `DefaultSortBy`. Here, customers are sorted by country, then by name:

```go title="admin/customers.go" preview="Customers sorted by country, with Poppy Turner in the United Kingdom above Ethan Carter in the United States."

// CustomersTable lists the customers by country, then by name.
func CustomersTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewTextColumn(&c.Country),
		table.NewTextColumn(&c.Name),
	).DefaultSortBy(
		table.NewSort(&c.Country, table.SortDirectionAsc),
		table.NewSort(&c.Name, table.SortDirectionAsc),
	)
}

```

Pass `table.SortDirectionAsc` to `table.NewSort` for A to Z or oldest first, and `table.SortDirectionDesc` for the reverse.

### Indexing the default order

Most visits to the table use its default order, so give it an index in your database. List the columns in the order that they sort, then add the primary key. Halogen always sorts by the key last, so records with equal values stay in the same place on every page.

A column that may be empty needs an index of its own shape, which depends on your database. [This table](../reference/databases.md#adding-an-index-for-a-column-that-may-be-empty) shows each one.

## Sorting by something that isn't a column

You may also write the order yourself. Give it a name using `table.NewNamedSort`, then sort the query in the `OrderFunc` method. In this example, orders that haven't shipped come first:

```go title="admin/orders.go" preview="Orders 10265 and 10264 with no shipping date above order 10263, which shipped on November 15."

// WaitingFirst lists the orders still to ship before the shipped ones,
// newest first when descending.
func WaitingFirst(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.ShippedAt).DateTime(),
	).DefaultSortBy(
		table.NewNamedSort("waiting_first", table.SortDirectionDesc).OrderFunc(waitingFirst),
	)
}

func waitingFirst(query *model.Builder[models.Order], direction table.SortDirection) *model.Builder[models.Order] {
	if direction == table.SortDirectionDesc {
		return query.OrderByRaw("shipped_at is null desc").OrderByDesc("placed_at")
	}

	return query.OrderByRaw("shipped_at is null").OrderBy("placed_at")
}

```

The function receives the direction, so it can reverse the order when asked. The panel won't start if you leave the function out. A link to the table may use the name too, as in `?sort=waiting_first` or `?sort=-waiting_first`.

## Placing empty values

By default, records without a value come last in both directions. To put them first, use `SortNulls` on the column:

```go title="admin/orders.go" preview="Shipped at sorted upwards, with two empty dates above November 15, 2026."

// ShippedFirst lists the orders not yet shipped before the others.
func ShippedFirst(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.ShippedAt).
			DateTime().
			Sortable().
			SortNulls(table.NullsFirst),
	)
}

```

## Sorting codes

By default, text sorts alphabetically, and most databases keep capital and small letters together. If a column holds codes, you may tell the two apart using `SortCollation`:

```go title="admin/products.go"

// SortCodes orders the SKUs by their characters.
func SortCodes(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.SKU).
			Sortable().
			SortCollation(table.CollationBinary),
	)
}

```

## Choosing the page sizes

By default, a table shows 10 records per page, and your team may switch to 25, 50 or 100. To offer other sizes, use `Paginated`:

```go title="admin/orders.go" preview="The last three of 103 orders above a page size select set to 50."

// OrdersTable opens on fifty orders.
func OrdersTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Total).Money("USD"),
	).Paginated(25, 50, 100).DefaultPaginationPageOption(50)
}

```

The table starts with the first size. You may start with another using `DefaultPaginationPageOption`, as above. A size that isn't in your list joins it. If a link asks for a size that you don't offer, the table uses the default.

Each size must be at least 1 and no more than the [selection limit](#limiting-bulk-selection).

If every size would show the whole list, there's no page size select. A narrow table hides it too, to make room for the buttons.

### Offering all records

If your team sometimes needs the whole list, you may add **All** to the page sizes using `AllPaginationPageOption`:

```go title="admin/orders.go" preview="The last three of 1,003 orders above a page size select set to All."

// AllOrders offers every order on one page.
func AllOrders(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Total).Money("USD"),
	).Paginated(25, 50).AllPaginationPageOption()
}

```

**All** shows as many records as the selection limit allows, which is 1,000 by default.

### Showing everything on one page

For a short list, such as your categories, you may remove the page sizes using `WithoutPagination`:

```go title="admin/categories.go" preview="A list holding the Headphones category, with no page size select below it."

// CategoriesTable shows the store menu on one page.
func CategoriesTable(c *models.Category) *table.Table {
	return table.New(table.NewTextColumn(&c.Name)).WithoutPagination()
}

```

If the list ever grows past the selection limit, the previous and next buttons come back.

## Adding first and last buttons

You may let your team jump to either end of the list using `ExtremePaginationLinks`:

```go title="admin/orders.go" preview="Page 1 of 14 between the Previous and Next buttons, with arrow buttons for the first and last page on either side."

// BothEnds links to the first page and the last.
func BothEnds(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Total).Money("USD"),
	).ExtremePaginationLinks()
}

```

If the table doesn't count its records, only the first button appears.

## Paginating large tables

To show the total and the last page, the database counts every matching record. This can be slow on a large table, so you may limit or skip the count.

### Limiting the count

You may stop the count at a number you choose using `CountLimit`. A longer list shows that number with a plus sign, and a shorter one shows its exact total:

```go title="admin/customers.go" preview="Two customers above the text 1 to 2 of 10000+ and the Previous and Next buttons."

// CustomersTable counts small results exactly.
func CustomersTable(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Name)).CountLimit(10_000)
}

```

The badges on your [tabs](tabs-and-saved-views.md) stop at the same limit. The options below show no total, and the limit still counts for the badges.

### Skipping the count

If your team doesn't need the total, use `SimplePaginate`. The table keeps its previous and next buttons but has no total or last page:

```go title="admin/orders.go"

// SimpleOrders omits the total from the order queue.
func SimpleOrders(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Total).Money("USD"),
	).SimplePaginate()
}

```

To reach a page, the database still reads every record before it. If people go hundreds of pages deep, use `CursorPaginate`, which continues from the last record shown:

```go title="admin/orders.go"

// OrderHistory pages in both directions by placement time.
func OrderHistory(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.PlacedAt).DateTime(),
	).CursorPaginate().DefaultSort(&o.PlacedAt, table.SortDirectionDesc)
}

```

### Loading more records while scrolling

You may replace the page buttons with a list that grows using `InfiniteScroll`. When the user reaches the end, the table loads the next records:

```go title="admin/orders.go"

// OrderFeed loads older orders as the team scrolls.
func OrderFeed(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.PlacedAt).DateTime(),
	).InfiniteScroll().DefaultSort(&o.PlacedAt, table.SortDirectionDesc)
}

```

A table inside another page, such as one that [manages a relationship](../resources/managing-relationships.md), shows previous and next buttons instead.

### Keeping a cursor stable

Cursor pagination and infinite scroll both continue from the values of the last record. For this to work:

- Only sort and group by columns that can't be `null`.
- Don't use an order you wrote yourself, since it has no column to continue from.
- Don't use [custom group titles](grouping.md#naming-each-group), which sort by their position in your list.
- Don't sort by a [total of related records](relationship-columns.md#sorting-by-a-total), such as a count or a sum.
- Don't group by a related record.

Text sorts in the column's own order here, so `SortCollation` has no effect.

Neither works with full-text search or with `WithoutPagination`. If your table combines options that can't work together, Halogen tells you when the panel starts.

## Limiting bulk selection

By default, a bulk action runs on up to 1,000 records. You may change this limit using `MaxSelectableRecords`:

```go title="admin/orders.go"

// SmallBatches lets the team select 200 orders at most.
func SmallBatches(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).MaxSelectableRecords(200)
}

```

No page size can be larger than the limit. If you go below 100, set your own page sizes too.

When your team selects a whole page, the table offers to select every record that matches the search and filters. The offer needs a total, and one within the limit. With a [queued action](../actions/queued-actions.md#queuing-a-selection), it goes up to 100,000 records. To remove it, use `SelectCurrentPageOnly`:

```go title="admin/orders.go"

// PageByPage selects the orders of one page at a time.
func PageByPage(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).SelectCurrentPageOnly()
}

```

Your team may still select records on several pages by hand. You may read more about selection under [bulk actions](../actions/bulk-actions.md).

## Loading a slow table

If the query takes a while, you may show the page before its records using `LazyLoaded`. The table's outline appears first, and the records follow:

```go title="admin/orders.go"

// LateOrders shows the table before its orders arrive.
func LateOrders(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).LazyLoaded()
}

```

A list with infinite scroll still loads its first records with the page. You can't use this on a table that manages a relationship.

## Available methods

These methods go on the table:

| Option | Method | Does |
|---|---|---|
| Default order | `DefaultSort`, `DefaultSortBy` | Sort by one column, or by several in turn. |
| Direction | `NewSort` | Choose a direction for each column. |
| Your own order | `NewNamedSort`, `OrderFunc` | Name an order and sort the query yourself. |
| Page sizes | `Paginated`, `DefaultPaginationPageOption` | Offer page sizes and choose the first one. |
| All records | `AllPaginationPageOption`, `WithoutPagination` | Add **All** to the sizes, or show one page without sizes. |
| Ends | `ExtremePaginationLinks` | Add buttons for the first and last page. |
| Count | `CountLimit`, `SimplePaginate` | Stop counting at a limit, or don't count. |
| Deep pages | `CursorPaginate` | Continue from the last record shown. |
| Scrolling | `InfiniteScroll` | Load more records at the end of the list. |
| Selection | `MaxSelectableRecords`, `SelectCurrentPageOnly` | Limit bulk selection, or remove the offer to select every match. |
| Loading | `LazyLoaded` | Show the page before its records. |

These methods go on a column:

| Option | Method | Does |
|---|---|---|
| Sorting | `Sortable` | Let your team sort by the column. |
| Empty values | `SortNulls` | Place empty values first or last. |
| Letters | `SortCollation` | Choose how the database compares text. |
