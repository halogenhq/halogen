---
title: Table and data-source boot errors
description: Find exact diagnostics, their causes and configuration fixes for this declaration area.
type: reference
related:
  - reference/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Find the message reported by your declaration, then correct the named configuration. Examples use Shop names; your report substitutes application types, columns and paths. [Types and boot checks](../concepts/type-safety.md) explains when these checks run.

## Tables

### A filter without its query closure

```text
ProductResource's `low_stock` filter keeps every record: give it its query with `query_with`
```

A `QueryFilter`, a `TernaryFilter::query` or a custom filter keeps the records through its `query_with` alone. Give the filter its closure, which takes the model's query and the panel's user.

### A named sort without its order

```text
OrderResource's `waiting_first` sort orders nothing: give `Sort::named("waiting_first", ..)` its order with `query_with`
```

Give the named sort a closure that orders the query in the direction it receives.

### A closure of another user type

```text
OrderResource's `late` tab's `query_with` takes a `app::models::Customer`, but the panel's user is a `app::models::User`
```

A filter's, a tab's or the search's closure takes the panel's user. Annotate the closure's user argument with the type the panel registers, such as `_user: &User`.

### A relation hidden from the macro

```text
ProductResource can't filter through `category`: write its relation as `Product::category` in `table()`
```

Write the typed relation directly in the table’s relationship filter declaration.

### A search column hidden from the macro

```text
ProductResource can't search `sku`: write its column as `Product::sku` in `table()`
```

Name the searchable model column directly in `table()`.

### An engine search without its engine

```text
ProductResource searches a search engine that it doesn't name: replace `search_mode(SearchMode::Engine)` with `search_engine(Post::search)`, the query of the model's `#[model(searchable)]`
```

Pass the searchable model's query to [`search_engine`](../tables/search.md), here `Product::search`. It sets the mode too.

### A column action absent from the row actions

```text
OrderResource's `number` column runs `mark-as-shipped` on a click, which isn't among its `record_actions`
```

Register the clicked action in `record_actions`, or remove the column’s action.

### An empty-state action absent from the header

```text
ProductResource's table offers `create` in its empty state, which isn't among its `index_header_actions`
```

Add the empty-state action to `index_header_actions`, or remove its empty-state placement.

### A filter laid out twice

```text
ProductResource's filters form lays the `status` filter out twice
```

Place the filter once in the filter-form layout.

### A layout names an absent filter

```text
ProductResource's filters form lays out a `status` filter, which isn't among its table's filters
```

Declare the named filter in the table or remove the layout reference.

### A polling toggle without polling

```text
OrderResource's `polling_toggle()` toggles nothing: add `poll(..)` to the table
```

Configure a polling duration before adding its toggle, or remove the toggle.

### A count limit on a list that does not count

```text
OrderResource counts no records, which `simple_paginate()` pages without: remove `count_limit(500)` or `simple_paginate()`
```

Use numbered pagination with a count cap, or remove the cap from a count-free list.

### One page combined with a cursor

```text
OrderResource shows its records on one page, which pages by no cursor: remove `without_pagination()` or `infinite_scroll()`
```

Choose either one unpaginated result or cursor/infinite pagination.

### Full-text relevance combined with a cursor

```text
ProductResource orders what its full-text search finds by relevance, which `cursor_paginate()` can't page by: remove `search_mode(SearchMode::FullText)` or `cursor_paginate()`
```

Choose numbered pages for relevance order, or replace full-text relevance with a cursor-compatible order.

### A search vector outside a full-text search

```text
ProductResource reads its search vector in a full-text search alone: add `search_mode(SearchMode::FullText)`, or remove `search_vector()`
```

Search in full through [the stored vector](../tables/search.md#fulltext), or drop the setter from a list that matches substrings.

### An editable column without its form field

```text
ProductResource's ToggleColumn `featured` writes through the form's field of its name, which the form must have and its edit page write
```

Add the corresponding writable field to the Edit form so cell writes can use its validation and write path.

### A cursor-paginated table sorted by a nullable column

```text
OrderResource can't sort by `shipped_at`: a cursor-paginated table can't sort by a column that holds NULL. Remove `sortable()` or `cursor_paginate()`
```

Sort cursors only by non-nullable columns, or use numbered pagination.

### Cursor groups ordered by labels

```text
OrderResource can't order its `status` groups by their labels: a cursor-paginated table orders by columns alone. Remove the group's `labels(..)` or `cursor_paginate()`
```

Remove label-based group ordering or select numbered pages.

### Cursor groups on a nullable column

```text
OrderResource can't group by `shipped_at`: a cursor-paginated table can't order by a column that holds NULL. Remove the group or `cursor_paginate()`
```

Group cursor pages by a non-nullable column, such as order status.

### A cursor sort through a closure

```text
OrderResource can't sort by `by_total`: a cursor-paginated table can't sort through a closure. Remove `Sort::named("by_total", ..)` or `cursor_paginate()`
```

Replace the named sort with a direct column sort, or use numbered pagination.

### A cursor sort by a count

```text
CustomerResource can't sort by `orders_count`: a cursor-paginated table can't sort by a count. Remove `sortable()` or `cursor_paginate()`
```

Remove sortable count ordering or choose numbered pagination.

### A page larger than the selection cap

```text
OrderResource can't show 2000 records a page: no page may hold more than the 1000 that a selection may. Lower the page size or raise `max_selectable_records`
```

Keep every permitted page size within the selection cap, or raise the cap deliberately.

### A client-side table the browser can't serve

```text
CategoryResource can't sort by `products_count` in the browser, which sorts a column by its own values: remove its sort's method or columns, or `client_side()`
```

Use displayed column values for browser-side ordering, or keep the table on the server.

### A client-side selection above the row cap

```text
CategoryResource sends its records to the browser at once, at most 1000: lower `max_selectable_records(2000)` or remove `client_side()`
```

Keep `max_selectable_records` within the client-side row limit, or remove client-side delivery.

### Client-side groups

```text
CategoryResource can't group its records in the browser: remove `groups(..)` or `client_side()`
```

Remove grouping from the browser table, or move that table back to server queries.

### Client-side search through a closure

```text
ProductResource can't search through its `search_with` in the browser: remove `search_with(..)` or `client_side()`
```

Keep a search closure on a server table, since the browser can't run it.

### Client-side search of an absent column

```text
ProductResource can't search `sku` in the browser, which searches the values that its columns show: show it in a column or remove `client_side()`
```

Include the searched attribute in a displayed column or use server search.

### A search mode on a client-side table

```text
ProductResource searches in the browser, which leaves its search mode unused: remove `search_mode(SearchMode::FullText)` or `client_side()`
```

Remove the unused search mode from a browser table, whose matching runs locally.

### A search mode that goes unused

```text
ProductResource searches through its `search_with`, which leaves its search mode unused: remove `search_with(..)` or `search_mode(SearchMode::FullText)`
```

Choose a search closure or a built-in mode rather than configuring both.

### A trashed filter without soft deletes

```text
OrderResource's `TrashedFilter` lists the trash, and the resource deletes its records for good: soft-delete them with `soft_deletes = Order::deleted_at`
```

Configure soft deletes and the nullable deletion timestamp, or remove `TrashedFilter`.

## Tables backed by a source

### A source cannot sort a column

```text
RecentOrders sorts by `number`, which its source `app::admin::sources::RecentOrders` doesn't sort by
```

Add the offered column to `TableSource::SORTABLE` and implement its ordering, or remove the offered sort.

### A paginated source cannot sort its key

```text
RecentOrders pages its rows, but its source `app::admin::sources::RecentOrders` doesn't sort by the row's key `id`, which keeps each row on one page
```

Include the row key in sortable capabilities and apply it last so pages remain stable.

### An unpaginated source cannot finish its sort

```text
RecentOrders's source `app::admin::sources::RecentOrders` sorts, but not by the row's key `id`, with which every sort ends
```

Finish each source sort with the row key, including on an unpaginated sortable table.

### A source cannot search

```text
RecentOrders searches, which its source `app::admin::sources::RecentOrders` doesn't
```

Implement source search and declare `SEARCHABLE`, or remove searchable columns.

### A source cannot apply a filter

```text
RecentOrders has the filter `status`, which its source `app::admin::sources::RecentOrders` doesn't apply
```

Implement the filter and list it in `FILTERABLE`, or remove it from the table.

## Imports

### An import without columns

```text
CustomerResource: the import has no columns: add them with `columns`
```

Declare at least one import column through `columns`.

### An imported column without a form field

```text
CustomerResource: the import writes `email` through the form, which has no field for it: add one
```

Add the imported value’s writable field to the resource form, or remove that import mapping/fill.

### Duplicate import columns

```text
CustomerResource: the import has two `email` columns
```

Keep one declaration for each imported column.

### A fallback on an ordinary import column

```text
CustomerResource: the import column `email` has a fallback, which only a relationship column takes
```

Use a relationship import column for a related-record fallback, or remove the fallback.

### An update-only import without a resolver

```text
CustomerResource: the import only updates records, which it finds by `resolve_record`: add it
```

Set `resolve_record` so an update-only import can find existing records.

### An import resolver absent from its columns

```text
CustomerResource: the import resolves records by `email`, which it doesn't import: add an `ImportColumn` for it
```

Import the resolver’s column by adding its `ImportColumn` declaration.

## See also

- Reference: [Diagnose a failed boot](boot-errors.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- How-to: [Check a release with halogen:doctor](../deployment/doctor.md)
