---
title: Build a table over another data source
description: Show shipping rates on a schema page and keep equally priced services in a stable order across pages.
type: how-to
related:
  - tables/pagination
  - testing/tables
  - tables/client-side
  - pages/schema-pages
prerequisites:
  - tables
filament: Custom data
---

Give the packing team a list of delivery services, cheapest first. A `halogen.TableSource` supplies one page of quotes to the [table](index.md) each time the team changes the sort or page.

## Describe each row

Use a struct with JSON names for the values you display. The carrier quotes each service once per parcel, so `Service` identifies a row even when several services cost the same.

::include[../../../go/examples/shop/docs/tables/custom-data/admin/shipping_rates.go#tables/custom-data/1]{meta='title="admin/shipping_rates.go"'}

## Implement the source and page

The carrier returns the entire quote in one request. Give `ShippingRatesPage` a function that fetches it for the signed-in user. Use the user's account to limit which rates the carrier returns.

`CarrierRates` implements `halogen.TableSource[ShippingRate, models.User]`. Its `Records` method sorts a copy of the quote, then takes the requested slice. A request beyond the last page gets an empty slice. A failed request returns the carrier's error.

::include[../../../go/examples/shop/docs/tables/custom-data/admin/carrier.go#tables/custom-data/2]{meta='title="admin/carrier.go"'}

Register the page with `panel.Pages(ShippingRatesPage(fetch))`. On the admin panel, open `/admin/shipping-rates`. The first page shows two services. Visit `?table[sort]=-price&table[page]=2` to see the second pair in descending price order. The `table` prefix keeps these choices separate from the rest of the page.

If the carrier handles pagination, pass the accepted `SourceQuery` to its API. `Page` starts at 1, `PerPage` is the selected size, `Offset()` counts the rows to skip and `Limit()` is `PerPage` plus one. Apply any search and filters before sorting and paging.

## Declare supported operations

`halogen.NewSourceTable` takes the source, a function that points to the unique key and a function that builds the table. The panel checks the declaration against `SourceCapabilities` at boot.

| Field | What the source accepts |
|---|---|
| `Sortable` | Column names for user sorts, default sorts and the row key |
| `Searchable` | Set to `true` to accept the table's search text in `query.Search` |
| `Filterable` | Filter names the source handles in `query.Filters` |

For a paginated table, include the key in `Sortable` even if its header offers no sort. Halogen adds it in ascending order when the requested sort omits it. With no other sort, the key orders the page on its own. Honor each level in order so tied prices keep the same services on either side of a page break.

Registration rejects a sort, search or filter the source doesn't support, and what only a model's query can do: cursor pagination, column summaries, [tabs](tabs.md), [groups](grouping.md) and [reordering](reordering.md). Use `halogentest.AssertPanelBoots(t, panel)` to check the declaration in a test.

## Choose count behavior

Set `SourcePage.Total` to a pointer to the count of all matches before slicing, and return the page's rows. Halogen builds a [numbered page](pagination.md) with Laravel for Go's `pagination.New`. A pointer to zero reports an empty result.

Leave `Total` nil when the carrier can't count the matches, and return up to `query.Limit()` rows: the page's and the first of the next. Halogen shows the page's rows and builds a simple page with `pagination.NewSimple`, which enables **Next** when the extra row came back. A count that is a multiple of the page size ends on a full page with no **Next**, and no request returns an empty page.

Either way, the links to the next and previous pages keep the page's query string, the table's sort, search and filters with it, and change only `table[page]`.

The table shows quotes without record pages or row actions. For records the team edits, define a [resource](../resources/index.md).

## See also

- Testing · [Test a table from another source](../testing/tables.md#test-a-table-from-another-source)
- Reference · [TextColumn](text-column.md)
- How-to · [Search and sort loaded records in the browser](client-side.md)
