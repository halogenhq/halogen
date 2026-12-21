---
title: Build a table over another data source
description: Present typed rows from another service through a TableSource on a schema page.
type: how-to
related:
  - panels/pages
  - resources/record-stores
  - tables/pagination
  - testing/tables
prerequisites:
  - tables
filament: Custom data
---

Show a carrier's shipping rates on a [schema page](../../panels/pages.md#schema-pages), cheapest first. The carrier supplies the rows, and a `TableSource` sorts them and returns the page that the [table](index.md) asks for each time the team changes the sort or the page.

## Describe each row

`#[derive(halogen::Row)]` gives the table a typed field for each of `ShippingRate`'s, and `#[row(key)]` marks the one that tells the rows apart. The carrier quotes each service once per parcel, so `service` identifies a row even when several services cost the same. `Serialize` sends the service, the decimal price and the delivery time to the browser.

::include[../../../rust/examples/shop/docs/tables/src/custom_data.rs#tables/custom-data/1]{meta='title="src/admin/pages/shipping_rates.rs"'}

## Implement the source and page

The carrier returns the whole quote in one request, which your application's `carrier::rates()` fetches. `CarrierRates` implements `TableSource<User>` for `ShippingRate`. Its async `records` method takes the `&SourceQuery` and the `&User`, sorts the quote and takes the requested slice. A failed request returns its error with `?`, so staff tell an error from an empty list. When the rates depend on the user, narrow them by the user argument before counting.

::include[../../../rust/examples/shop/docs/tables/src/custom_data.rs#tables/custom-data/2]{meta='title="src/admin/pages/shipping_rates.rs"'}

`AdminPolicy::view_panel` decides who opens `ShippingRatesPage`. Its `table` returns a `PageTable<User>`, and `PageTable::source` pairs the source with a table that shows the prices in dollars and offers 10 or 25 rows a page. Register the page on the panel, and open `/admin/shipping-rates`. `?table[sort]=-price&table[page]=2` shows the second page by descending price, and each change reloads the page's table alone. The `table` prefix keeps these choices apart from the rest of the page's query.

For a carrier that pages its own results, pass the accepted `SourceQuery` to its API. It carries the search, the filters, every sort level, the page from 1 and its size, `per_page`. `offset()` counts the rows to skip. Apply the search and the filters before the sort and the page.

## Declare supported operations

The source's constants say what it accepts, and the panel checks the table against them at boot:

| Constant | What the source accepts |
|---|---|
| `SORTABLE` | The fields of user sorts, default sorts and the row's key |
| `SEARCHABLE` | `true` to receive the table's search in `query.search` |
| `FILTERABLE` | The filter names that the source applies from `query.filters` |

On a paginated table, list the key in `SORTABLE` even when no header sorts by it. The panel adds it, ascending, to the end of every sort, and a page with no other sort orders by the key alone. The sample applies stable sorts from the last level to the first, so the first level decides the order and tied prices keep the same services on either side of a page break.

The boot refuses a sort, a search or a filter that the source doesn't accept. A source table has no endpoint that reads a row's expansion, so `expand` fails the boot:

```text
ShippingRatesPage's table expands its rows, which a page's source table has no endpoint to read, so remove `expand`
```

`source_problems::<User, CarrierRates>(owner, &table)` runs the source's checks in a test.

## Choose count behavior

Count every match before you skip `query.offset()` rows and take `query.per_page`, and return the count as `Some(total)`. The panel builds a [numbered page](pagination.md) with Laravel Rust's `Paginator`.

Return `None` when the carrier can't count. The panel builds a simple page, whose **Next** shows while the page is full, so rows that end on a full page lead to an empty one.

A column's [summaries](summaries.md) add up the rows that the source returns, since a source computes no aggregate. While the page holds every match, the footer sums them all. When the source pages its rows, the footer sums the page's alone, as **This page**.

A source's rows have no record pages or row actions. Build a [resource over a record store](../../resources/record-stores.md) when staff edit the records.

## See also

- How-to: [Build a resource over other data](../../resources/record-stores.md)
- How-to: [Search and sort loaded records in the browser](client-side.md)
- Reference: [TextColumn](text-column.md)
- Testing: [Test a table from another source](../testing/tables.md#test-a-table-from-another-source)
