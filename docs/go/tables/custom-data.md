---
title: Build a table over another data source
description: Show shipping rates on a schema page and keep equally priced services in a stable order across pages.
type: how-to
related:
  - tables/pagination
  - testing/tables
  - tables/client-side
  - panels/pages
prerequisites:
  - tables
filament: Custom data
---

Show a carrier's shipping rates on a [schema page](../../panels/pages.md#schema-pages), cheapest first. The carrier supplies the rows, and a `halogen.TableSource` sorts them and returns the page that the [table](index.md) asks for each time the team changes the sort or the page.

## Describe each row

A struct with JSON names holds the values that the table shows. The carrier quotes each service once per parcel, so `Service` identifies a row even when several services cost the same.

::include[../../../go/examples/shop/docs/tables/custom-data/admin/shipping_rates.go#tables/custom-data/1]{meta='title="admin/shipping_rates.go"'}

## Implement the source and page

The carrier returns the whole quote in one request. `ShippingRatesPage` takes a function that fetches it for the signed-in user, and the user's account can limit which rates the carrier returns.

`CarrierRates` implements `halogen.TableSource[ShippingRate, models.User]`. Its `Records` method sorts a copy of the quote and takes the requested slice. A page past the last gets an empty slice, and a failed request returns the carrier's error, so staff tell an error from an empty list.

::include[../../../go/examples/shop/docs/tables/custom-data/admin/carrier.go#tables/custom-data/2]{meta='title="admin/carrier.go"'}

Register the page with `panel.Pages(ShippingRatesPage(fetch))`, and open `/admin/shipping-rates`. The first page shows two services, and `?table[sort]=-price&table[page]=2` shows the second pair by descending price. The `table` prefix keeps these choices apart from the rest of the page's query.

For a carrier that pages its own results, pass the accepted `SourceQuery` to its API. `Page` starts at 1, `PerPage` is the chosen size, `Offset()` counts the rows to skip and `Limit()` is `PerPage` plus one. Apply the search and the filters before the sort and the page.

## Declare supported operations

`halogen.NewSourceTable` takes the source, a function that points to the row's unique key and a function that builds the table. The panel checks the table against the source's `SourceCapabilities` at boot:

| Field | What the source accepts |
|---|---|
| `Sortable` | The column names of user sorts, default sorts and the row's key |
| `Searchable` | `true` to receive the table's search in `query.Search` |
| `Filterable` | The filter names that the source applies from `query.Filters` |

On a paginated table, list the key in `Sortable` even when no header sorts by it. The panel adds it, ascending, when a sort leaves it out, and a page with no other sort orders by the key alone. Apply each level in turn, so tied prices keep the same services on either side of a page break.

The boot refuses a sort, a search or a filter that the source doesn't accept. It refuses what only a model's query can do too: cursor pages, [tabs](tabs.md), [groups](grouping.md) and [reordering](reordering.md). A source table has no endpoint that reads a row's expansion, so `Expand` fails the boot:

```text
a page's source table has no endpoint that reads a row's expansion, so remove Expand
```

`halogentest.AssertPanelBoots(t, panel)` checks the declaration in a test.

## Choose count behavior

Set `SourcePage.Total` to a pointer to the count of every match before the slice, and return the page's rows. The panel builds a [numbered page](pagination.md) with Laravel Go's `pagination.New`, and a pointer to zero reports an empty result.

Leave `Total` nil when the carrier can't count, and return up to `query.Limit()` rows: the page's and the first of the next. The panel shows the page's rows and builds a simple page with `pagination.NewSimple`, whose **Next** shows when the extra row came back. A count that is a multiple of the page size ends on a full page without **Next**, and no request returns an empty page.

Either way, the links to the next and previous pages keep the page's query string, with the table's sort, search and filters, and change only `table[page]`.

A column's [summaries](summaries.md) add up the rows that the source returns, since a source computes no aggregate. While the page holds every match, the footer sums them all. When the source pages its rows, the footer sums the page's alone, as **This page**.

A source's rows have no record pages or row actions. Build a [resource over a record store](../../resources/record-stores.md) when staff edit the records.

## See also

- How-to: [Build a resource over other data](../../resources/record-stores.md)
- How-to: [Search and sort loaded records in the browser](client-side.md)
- Reference: [TextColumn](text-column.md)
- Testing: [Test a table from another source](../testing/tables.md#test-a-table-from-another-source)
