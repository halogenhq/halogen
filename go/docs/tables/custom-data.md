# Custom Data

Show rows from another service in a table, or let the browser search and sort a short list.

## Introduction

A table usually reads its rows from one of your models. If they come from another service, such as the shipping rates of a carrier, you may show them on a [page](../panels/custom-pages.md) without storing them first.

You write three things: a type for one row, a source that reads the rows and a page with the table.

If you also want to view, edit or delete such records, use a [resource with its own data source](../resources/custom-data-sources.md) instead.

## Describing a row

Start with a type that holds one row. Each field may become a column:

```go title="admin/shipping_rates.go"
import "go.laravel.com/numeric"

// ShippingRate quotes one carrier service for a parcel.
type ShippingRate struct {
	Service string          `json:"service"`
	Price   numeric.Decimal `json:"price"`
	Days    int             `json:"days"`
}

```

Give every field a JSON name. One field must have a different value in each row, because Halogen uses it to tell the rows apart. You choose that field when you build the table.

## Reading the rows

The source returns one page of rows. Halogen passes it the state of the table and the signed-in user:

```go title="admin/carrier.go"
import (
	"cmp"
	"context"
	"slices"

	"halogenhq.dev/halogen"

	"shop/models"
)

// CarrierRates fetches the services available to this user in one request.
type CarrierRates func(context.Context, *models.User) ([]ShippingRate, error)

// Capabilities lists the fields the carrier's rates can be ordered by.
func (CarrierRates) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"price", "service"}}
}

// Records orders the full quote before selecting the requested page.
func (fetch CarrierRates) Records(ctx context.Context, query halogen.SourceQuery, user *models.User) (halogen.SourcePage[ShippingRate], error) {
	rates, err := fetch(ctx, user)
	if err != nil {
		return halogen.SourcePage[ShippingRate]{}, err
	}
	rows := slices.Clone(rates)
	slices.SortFunc(rows, func(a, b ShippingRate) int {
		for _, level := range query.Sort {
			order := cmp.Compare(a.Service, b.Service)
			if level.Name == "price" {
				order = a.Price.Cmp(b.Price)
			}
			if order != 0 {
				if level.Descending {
					return -order
				}
				return order
			}
		}
		return 0
	})
	start := min(query.Offset(), len(rows))
	end := start + min(query.PerPage, len(rows)-start)
	return halogen.SourcePage[ShippingRate]{Rows: rows[start:end], Total: new(len(rows))}, nil
}

```

This carrier returns all of its rates at once, so the source sorts them, counts them and keeps the page that the user asked for. If your service can sort and page for you, pass the values on to it.

The order of these steps matters:

1. Remove the rows that the user may not see.
2. Search and filter the rest.
3. Count the rows that are left.
4. Sort them by every field in the query.
5. Skip `Offset` rows and return one page.

### Reading the query

The query has these values:

| Value | In code | Holds |
|---|---|---|
| Search | `Search` | The text in the search box. |
| Sort | `Sort` | The fields to sort by, in order. |
| Filters | `Filters` | The chosen filters by name. |
| Page | `Page`, `PerPage` | The page number and its size. |
| Offset | `Offset` | How many rows to skip. |

If the table has pages, Halogen adds the key to the end of the sort unless it's there already. Two rows with the same price then keep their order, so no row appears on two pages.

### Saying what the source can do

A service may not be able to sort by every field. List the fields it can sort by in `Sortable`, including the key. The table may only make those columns sortable.

By default, a source doesn't search or filter. Set `Searchable` to `true` once yours looks at the search text. List the names of the filters it applies in `Filterable`.

When the panel starts, Halogen compares the table with what the source can do. If the table offers something else, the panel doesn't start.

### Leaving out the total

If your service doesn't say how many rows it has, leave out the total. The table then shows **Previous** and **Next** without page numbers.

Return up to `query.Limit()` rows, which is one more than the page holds. If the extra row is there, Halogen offers **Next** without showing the row.

## Adding the table to a page

You build the table with the same columns as any other. Pass it to your page together with the source:

```go title="admin/page.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// ShippingRatesPage lists the cheapest service first.
func ShippingRatesPage(fetch CarrierRates) *halogen.Page[struct{}, models.User] {
	source := halogen.NewSourceTable(fetch,
		func(r *ShippingRate) *string { return &r.Service },
		func(r *ShippingRate) *table.Table {
			return table.New(
				table.NewTextColumn(&r.Service),
				table.NewTextColumn(&r.Price).Money("USD").Sortable(),
				table.NewTextColumn(&r.Days).Numeric(0).Suffix(" days"),
			).DefaultSort(&r.Price, table.SortDirectionAsc).Paginated(2, 10, 25)
		},
	)
	return halogen.NewPage[struct{}]("Shipping rates", policies.ViewPanel).Table(source)
}

```

The second argument of `NewSourceTable` chooses the key.

Anyone who may open the page sees the table. Its rows have no pages or actions of their own. A source table can't use tabs, groups, reordering, cursor pagination, expanded rows or a summary you wrote yourself.

A [built-in summary](summaries.md) covers only the rows on the page. If one page holds every row, that is the whole list.

## Searching and sorting in the browser

For a short list, such as a store's categories, you may send every record to the browser at once. Searching and sorting then don't need the server. Use `ClientSide` on the table of a resource:

```go title="admin/categories.go" preview="Three categories and their product counts under a search box."
import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// CategoriesTable lets the team search the loaded shelves and sort by size.
func CategoriesTable(c *models.Category) *table.Table {
	return table.New(
		table.NewTextColumn(&c.Name).Sortable().Searchable(),
		table.NewCountTextColumn(&c.Products).Label("Products").Sortable(),
	).ClientSide()
}

```

The table shows its records on one page. [Filters](filters.md) and [tabs](tabs-and-saved-views.md) still ask the server for their records.

Use this for a list of up to 1,000 records. If you raise the table's [selection limit](../actions/bulk-actions.md#limiting-the-selection) above that, the panel doesn't start.

The browser only knows the text it has, so you can't combine this with:

- groups and summaries you wrote yourself
- a search through your own query, in a related record's column or in a field that the table doesn't show
- a [search mode](searching.md) other than the default
- a sort by another column or through your own query

## Available methods

| Option | Method | Does |
|---|---|---|
| Row | An exported struct | Describe one row and its key. |
| Source | `TableSource`, `Records` | Read a page of rows. |
| Abilities | `Capabilities`, `SourceCapabilities` | Say what the source can sort, search and filter. |
| Result | `SourcePage` | Return the rows and their total. |
| Page | `Offset`, `Limit` | Work out which rows to return. |
| Table | `NewSourceTable`, `Page.Table` | Show the source on a page. |
| Browser | `ClientSide` | Search and sort in the browser. |
