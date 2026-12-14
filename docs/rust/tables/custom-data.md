---
title: Build a table over another data source
description: Present typed rows from another service through a TableSource on a schema page.
type: how-to
related:
  - pages/schema-pages
  - resources/record-stores
  - tables/pagination
  - testing/tables
prerequisites:
  - tables
filament: Custom data
---

Show a carrier's shipping rates on a [schema page](../pages/schema-pages.md). The carrier supplies the rows. Your source sorts them and returns the requested page.

## Describe each row

Give each service a unique key. On `ShippingRate`, `#[row(key)]` marks the service name. Deriving `halogen::Row` supplies typed fields for the table. `Serialize` lets Halogen send the service, decimal price and delivery time to the browser.

::include[../../../rust/examples/shop/src/docs/tables/custom_data.rs#tables/custom-data/1]{meta='title="src/admin/pages/shipping_rates.rs"'}

## Implement the source and page

The following page module includes `ShippingRate`. Supply `carrier::rates()` in your application to fetch the carrier's full list. `CarrierRates` implements `TableSource<User>` for that row type. Its async `records` method takes `&SourceQuery` and `&User` and returns `laravel::Result<SourcePage<ShippingRate>>`.

::include[../../../rust/examples/shop/src/docs/tables/custom_data.rs#tables/custom-data/2]{meta='title="src/admin/pages/shipping_rates.rs"'}

`AdminPolicy::view_panel` controls access to `ShippingRatesPage`. If rates vary by user, use the user argument in `records` to restrict them before counting. Propagate a failed carrier request with `?` so users can distinguish an error from an empty list.

`ShippingRatesPage::table` returns a `PageTable<User>`. `PageTable::source` pairs the source with a table that shows prices in dollars and offers 10 or 25 rows per page. Register the page in your panel. A change such as `table[page]=2` reloads the page's table.

## Declare supported operations

| Capability | Declaration | Guarantee |
|---|---|---|
| Sorting | `SORTABLE` | Names every sortable field, including the unique row key for sorted or paginated sources. |
| Search | `SEARCHABLE` | Allows the table’s search input to reach the source. |
| Filters | `FILTERABLE` | Names each filter the source applies. |

Boot checks the table against these declarations. You can run the same checks with `source_problems::<User, CarrierRates>(owner, &table)`.

The user can sort by price. The source also accepts `service` because Halogen adds the unique key to break ties. A paginated query with no other sort uses the key alone. The loop applies stable sorts in reverse priority so the first requested field decides the final order.

`SourceQuery` carries accepted searches, filters, sort levels, a one-based page and its size. For a carrier that pages its own results, forward those choices, including every sort level.

## Choose count behavior

Count matches before skipping `query.offset()` rows and taking `query.per_page`. Returning `Some(total)` enables numbered pages. If the carrier can't count, return `None`. A full page then enables **Next**.

Source rows have no record pages or row actions. Use a [record store](../resources/record-stores.md) when users need to edit external records.

## See also

- How-to: [Build a resource over other data](../resources/record-stores.md)
- How-to: [Search and sort loaded records in the browser](client-side.md)
- Reference: [TextColumn](text-column.md)
- Testing: [Test tables](../testing/tables.md)
