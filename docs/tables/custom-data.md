---
title: Custom Data
description: Read rows from a service on a page, or let the browser search and sort a bounded collection.
type: how-to
related:
  - tables/search
  - tables/filters
  - tables/column-basics
---

Use a table source when the carrier supplies shipping rates and your application has no model for them.

::include[../../rust/examples/shop/docs/tables/src/custom_data.rs#tables/custom-data/1]{meta='title="src/admin/pages/shipping_rates.rs"'}

::include[../../go/examples/shop/docs/tables/custom-data/admin/shipping_rates.go#tables/custom-data/1]{meta='title="admin/shipping_rates.go"'}

## Give each row a key

:::rust
Derive `halogen::Row` and `Serialize`. Mark the unique field with `#[row(key)]`. Implement `TableSource` and attach it with `PageTable::source`.
:::

:::go
Give each exported field a JSON name. Pass a function that selects the unique field to `halogen.NewSourceTable`. Attach the result to the page with `Table`.
:::

The key breaks ties in every sort. Include it among the fields your source can order.

## Return a page

Declare what you support in :rust[the constants of `TableSource`]:go[the `SourceCapabilities` returned by `Capabilities`]. The server passes the requested operations in `SourceQuery`.

| Option | Rust | Go | Does |
|---|---|---|---|
| Sort fields | `SORTABLE` | `Sortable` | List the field names the source can order. |
| Search | `SEARCHABLE` | `Searchable` | Accept the search text. |
| Filters | `FILTERABLE` | `Filterable` | List the filter names the source applies. |

The boot check compares the table’s controls with these capabilities. Custom summaries require a model query. Apply the user’s access restrictions before counting or paging. Search and filter the permitted rows, apply every sort level, then take the requested page.

::include[../../rust/examples/shop/docs/tables/src/custom_data.rs#tables/custom-data/2]{meta='title="src/admin/pages/shipping_rates.rs"'}

::include[../../go/examples/shop/docs/tables/custom-data/admin/carrier.go#tables/custom-data/2]{meta='title="admin/carrier.go"'}

Return the total number of matches before slicing when the service knows it. Otherwise omit the total. A full page keeps **Next** available.

## Client-side tables [#client-side]

A small collection such as the shop’s categories can travel to the browser in one response. Use :rust[`client_side`]:go[`ClientSide`] to search and sort the loaded records locally. Filters and tabs still ask the server for the matching collection.

::include[../../rust/examples/shop/docs/tables/src/custom_data/client_side.rs#tables/custom-data/client-side-1]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/tables/custom-data/client-side/admin/categories.go#tables/custom-data/client-side-1]{meta='title="admin/categories.go"'}

Keep the selection limit at or below 1,000 and the collection within it. Use a single page and columns the browser can read. Groups, custom summaries, search callbacks, searches of undisplayed fields and sorts through other fields need a server query.
