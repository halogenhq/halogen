---
title: Table and data-source boot errors
description: Match a table, table source or import boot error to the column, filter, paging setting or source capability that the panel refuses.
type: reference
related:
  - reference/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Find the message that your panel's boot reports, then change the setting it names. The report starts with ``the panel at `/admin` can't boot:`` and gives each problem a line of its own, which names the resource or page that has it. The messages below use Shop's names, and your report gives your types, columns and paths. [Types, boot checks and request checks](../concepts/type-safety.md) explains when these checks run.

## Tables

### A filter without its query closure

```text
ProductResource's `low_stock` filter keeps every record: give it its query with `query_with`
```

A [`QueryFilter`](../../tables/filters.md#query-filter), a `TernaryFilter::query`, a `SelectFilter::query` and a custom filter keep the records through their `query_with` alone. Give the filter its closure, which takes the model's query and the panel's user.

### A named sort without its order

```text
OrderResource's `waiting_first` sort orders nothing: give `Sort::named("waiting_first", ..)` its order with `query_with`
```

Give the named sort a closure that orders the query in the direction it receives, as [Sort a table](../../tables/search.md#sort) shows.

### A closure of another user type

```text
OrderResource's `late` tab's `query_with` takes a `app::models::Customer`, but the panel's user is a `app::models::User`
```

A filter's, a tab's, the search's and a lens's closure take the panel's user. Annotate the closure's user argument with the type that the panel registers, such as `_user: &User`.

### A relation hidden from the macro

```text
ProductResource can't filter through `category`: write its relation as `Product::category` in `table()`
```

`#[halogen::resource]` reads the relations that `table()` names. Write the typed relation in the relationship filter's declaration, where the macro reads it.

### A search column hidden from the macro

```text
ProductResource can't search `sku`: write its column as `Product::sku` in `table()`
```

Name the searchable model column in `table()` itself.

### An engine search without its engine

```text
ProductResource searches a search engine that it doesn't name: replace `search_mode(SearchMode::Engine)` with `search_engine(Post::search)`, the query of the model's `#[model(searchable)]`
```

The message names `Post::search` as its example. Pass your searchable model's query to [`search_engine`](../../tables/search.md#engine), here `Product::search`, which sets the mode too. `search_engine` needs Halogen's `search` feature.

### A column action absent from the row actions

```text
OrderResource's `number` column runs `mark-as-shipped` on a click, which isn't among its `record_actions`
```

Register the clicked action in `record_actions`, or remove the column's action.

### A cell that can't link to its related record

```text
OrderResource can't link `items__quantity` to its related record: `items` relates several records. Link a column of a relation to one record, or drop `url_to_related()`
```

A cell opens one page, so [`url_to_related`](../../tables/column-basics.md#url_to_related) takes a relation to one record, such as `Order::customer`. That record's page comes from the model's resource, which the panel needs outside any parent:

```text
the `orders` resource can't link `customer__name` to its related record: the panel has no resource for its model, or only one nested under a parent record. Add the model's resource, whose policy decides the page that the cell opens, or drop `url_to_related()`
```

Register `CustomerResource` in the panel, or link the cell with [`url_with`](../../tables/column-basics.md#url_with).

### A cell that can't peek at its related record

```text
the `orders` resource can't peek at the related record of `customer__name`: the panel has no resource of its model with an infolist, or only one nested under a parent record. Add an `infolist()` to the model's resource, whose entries the peek shows, or drop the peek
```

A [peek](../../tables/column-basics.md#peek) draws the related resource's infolist, so `CustomerResource` needs one and a place in the panel outside any parent. The same check covers an infolist's entries. An entry that `peek_with` chooses must be in that infolist:

```text
the `orders` resource can't peek at the related record of `customer__name`: the infolist of the `customers` resource has no entry of `notes`: add it there, or choose another
```

A relation to several records fails with `its relation relates several records. Peek from a relation to one record, or drop the peek`.

### An empty-state action absent from the header

```text
ProductResource's table offers `create` in its empty state, which isn't among its `index_header_actions`
```

Add the action to `index_header_actions`, or remove it from the [empty state](../../tables/layout.md#empty-state), which offers the actions of the list's header alone.

### A filter laid out twice

```text
ProductResource's filters form lays the `status` filter out twice
```

Name the filter in one grid or section of the [filter layout](../../tables/filters.md#filter-layout).

### A layout names an absent filter

```text
ProductResource's filters form lays out a `status` filter, which isn't among its table's filters
```

Declare the filter in the table, or remove its name from the layout.

### A default tab that no tab has

```text
the table's `default_tab` names `everything`, which isn't one of its tabs
```

The boot panics with this message as it builds the table's schema. Name one of the table's [tabs](../../tables/saved-views.md#open-another-tab-first) in `default_tab`, or remove it to open the first.

### A polling toggle without polling

```text
OrderResource's `polling_toggle()` toggles nothing: add `poll(..)` to the table
```

Set a polling interval before you offer its toggle, or remove the toggle.

### A count limit on a list that does not count

```text
OrderResource counts no records, which `simple_paginate()` pages without: remove `count_limit(500)` or `simple_paginate()`
```

Keep numbered pages with a count limit, or drop the limit from a list that pages without a total. `cursor_paginate()`, `infinite_scroll()` and `without_pagination()` count no records either, and the message names the one you set. See [Paginate and count](../../tables/search.md#pagination).

### One page combined with a cursor

```text
OrderResource shows its records on one page, which pages by no cursor: remove `without_pagination()` or `infinite_scroll()`
```

`without_pagination()` followed by `infinite_scroll()` or `cursor_paginate()` reports this, and the message names the setter. Choose one page of every record, or cursor pages. `infinite_scroll()` appends each page's records to those the list holds, so beside `lazy_loaded()` it fails with ``OrderResource can't load its records after its page and scroll infinitely, which appends each page's records to those it holds: remove `lazy_loaded()` or `infinite_scroll()` ``.

### Full-text relevance combined with a cursor

```text
ProductResource orders what its full-text search finds by relevance, which `cursor_paginate()` can't page by: remove `search_mode(SearchMode::FullText)` or `cursor_paginate()`
```

Keep numbered pages for relevance order, or choose another search mode for a cursor-paginated list.

### A search vector outside a full-text search

```text
ProductResource reads its search vector in a full-text search alone: add `search_mode(SearchMode::FullText)`, or remove `search_vector()`
```

Search in full text through [the stored vector](../../tables/search.md#fulltext), or drop `search_vector()` from a list that matches substrings.

### An editable column without its form field

```text
ProductResource's ToggleColumn `featured` writes through the form's field of its name, which the form must have and its edit page write
```

A cell's write is the Edit page's save of that field alone, so the form needs a field of the column's name that the Edit page writes. Shop's product form has `Toggle::new(Product::featured)` beside the list's `ToggleColumn`. See [Edit records in the table](../../tables/editable-cells.md).

### A cursor-paginated table sorted by a nullable column

```text
OrderResource can't sort by `shipped_at`: a cursor-paginated table can't sort by a column that holds NULL. Remove `sortable()` or `cursor_paginate()`
```

Sort cursor pages only by columns that hold no `NULL`, or page by number. A column sorted by other columns, one of which holds `NULL`, fails with its own message that names both.

### Cursor groups ordered by labels

```text
OrderResource can't order its `status` groups by their labels: a cursor-paginated table orders by columns alone. Remove the group's `labels(..)` or `cursor_paginate()`
```

Shop's orders [group](../../tables/grouping.md) by status in its labels' order, which numbered pages allow. Remove the group's `labels(..)`, or keep numbered pages.

### Cursor groups on a nullable column

```text
OrderResource can't group by `shipped_at`: a cursor-paginated table can't order by a column that holds NULL. Remove the group or `cursor_paginate()`
```

Group cursor pages by a column that holds no `NULL`, such as the order's status.

### A cursor sort through a closure

```text
OrderResource can't sort by `by_total`: a cursor-paginated table can't sort through a closure. Remove `Sort::named("by_total", ..)` or `cursor_paginate()`
```

Replace the named sort with a sort by a column, or use numbered pages.

### A cursor sort by a count

```text
CustomerResource can't sort by `orders_count`: a cursor-paginated table can't sort by a count. Remove `sortable()` or `cursor_paginate()`
```

Leave the count column unsortable, or keep numbered pages.

### A page larger than the selection cap

```text
OrderResource can't show 2000 records a page: no page may hold more than the 1000 that a selection may. Lower the page size or raise `max_selectable_records`
```

Keep every page size within the selection cap, or raise the cap with `max_selectable_records`.

### A client-side table the browser can't serve

```text
CategoryResource can't sort by `products_count` in the browser, which sorts a column by its own values: remove its sort's method or columns, or `client_side()`
```

The browser sorts a column by the values it shows. Sort by those, or keep the table on the server. See [Search and sort loaded records in the browser](../../tables/custom-data.md#client-side).

### A client-side selection above the row cap

```text
CategoryResource sends its records to the browser at once, at most 1000: lower `max_selectable_records(2000)` or remove `client_side()`
```

Keep `max_selectable_records` within 1,000 rows, or remove `client_side()`.

### Client-side groups

```text
CategoryResource can't group its records in the browser: remove `groups(..)` or `client_side()`
```

Remove the groups from the browser's table, or keep the table on the server.

### Client-side search through a closure

```text
ProductResource can't search through its `search_with` in the browser: remove `search_with(..)` or `client_side()`
```

Keep a search closure on a server table, since the browser can't run it.

### Client-side search of an absent column

```text
ProductResource can't search `sku` in the browser, which searches the values that its columns show: show it in a column or remove `client_side()`
```

Show the searched attribute in a column of its own, or keep the search on the server.

### A search mode on a client-side table

```text
ProductResource searches in the browser, which leaves its search mode unused: remove `search_mode(SearchMode::FullText)` or `client_side()`
```

Remove the search mode from a browser table, whose matching runs in the page.

### A search mode that goes unused

```text
ProductResource searches through its `search_with`, which leaves its search mode unused: remove `search_with(..)` or `search_mode(SearchMode::FullText)`
```

Choose a search closure or a built-in mode, not both.

### A trashed filter without soft deletes

```text
OrderResource's `TrashedFilter` lists the trash, and the resource deletes its records for good: soft-delete them with `soft_deletes = Order::deleted_at`
```

Give the resource soft deletes over a nullable timestamp, or remove `TrashedFilter`. See [Delete, trash and restore records](../../resources/soft-deletes.md).

## Tables backed by a source

A schema page's `PageTable::source` checks its table against what its `TableSource` declares in `SORTABLE`, `SEARCHABLE` and `FILTERABLE`. Its problems start with the page's type and its table, as below for Shop's [shipping rates](../../tables/custom-data.md), whose source is `CarrierRates`.

A resource over a [record store](../../resources/record-stores.md) reports the same problems under its own name. It also refuses what only a model's query serves: tabs, groups, `reorderable(..)`, cursor pagination, a filter's or the search's closure and a named sort, as in ``ProductPhotoResource's table has tabs, which narrow a model's query: its store lists the records itself, from the list's query``.

### A source cannot sort a column

```text
ShippingRatesPage's table sorts by `days`, which its source `app::admin::pages::shipping_rates::CarrierRates` doesn't sort by
```

Add `days` to `TableSource::SORTABLE` and order by it in `records`, or remove the column's `sortable()`.

### A paginated source cannot sort its key

```text
ShippingRatesPage's table pages its rows, but its source `app::admin::pages::shipping_rates::CarrierRates` doesn't sort by the row's key `service`, which keeps each row on one page
```

List the row's key in `SORTABLE` and end each sort with it, so that a row stays on one page.

### An unpaginated source cannot finish its sort

```text
ShippingRatesPage's table's source `app::admin::pages::shipping_rates::CarrierRates` sorts, but not by the row's key `service`, with which every sort ends
```

End every sort with the row's key, on a table without pages too, or offer no sort.

### A source cannot search

```text
ShippingRatesPage's table searches, which its source `app::admin::pages::shipping_rates::CarrierRates` doesn't
```

Set `SEARCHABLE` to `true` and read `query.search` in `records`, or make no column searchable.

### A source cannot apply a filter

```text
ShippingRatesPage's table has the filter `service`, which its source `app::admin::pages::shipping_rates::CarrierRates` doesn't apply
```

List the filter's name in `FILTERABLE` and apply it from `query.filters`, or remove the filter from the table.

### A source table that expands its rows

```text
ShippingRatesPage's table expands its rows, which a page's source table has no endpoint to read, so remove `expand`
```

A row's expansion loads through a resource's record endpoint, and a page's source table has none. Remove `expand` from the table, or show the details in a column.

## Imports

The boot reports an import's first problem, after the resource's name.

### An import without columns

```text
CustomerResource: the import has no columns: add them with `columns`
```

Declare at least one import column through `columns`.

### An imported column without a form field

```text
CustomerResource: the import writes `email` through the form, which has no field for it: add one
```

An import writes each row through the resource's form. Add the column's field to the form, or remove the import column.

### Duplicate import columns

```text
CustomerResource: the import has two `email` columns
```

Declare each imported column once.

### A fallback on an ordinary import column

```text
CustomerResource: the import column `email` has a fallback, which only a relationship column takes
```

Use a relationship import column for a related record's fallback, or remove the fallback.

### An update-only import without a resolver

```text
CustomerResource: the import only updates records, which it finds by `resolve_record`: add it
```

Set `resolve_record`, so that an `update_only` import finds the records it updates.

### An import resolver absent from its columns

```text
CustomerResource: the import resolves records by `email`, which it doesn't import: add an `ImportColumn` for it
```

Import the column that `resolve_record` names with an `ImportColumn`. See [Import records](../../resources/exports.md#imports).

### Options that the dialog doesn't ask for

```text
CustomerResource: the import's fill of `discount` reads `CustomerImportOptions`, which the dialog doesn't collect: add its fields with `options::<CustomerImportOptions>`
```

Call `options::<I>` on the import with the input that its closures read. A column of an [export](../../resources/exports.md#collect-export-options) that reads options needs them on the export in the same way.

## See also

- Reference: [Diagnose a failed boot](boot-errors.md)
- How-to: [Smoke-test every resource](../testing/smoke-tests.md)
- How-to: [Check a release with halogen:doctor](../deployment/doctor.md)
