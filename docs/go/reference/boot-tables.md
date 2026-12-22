---
title: Table and data-source boot errors
description: Match a table, source or import boot error to the column, filter, page setting or capability that Register refuses.
type: reference
related:
  - reference/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Find the message that your panel's `Register` returns, then change the setting it names. `laravel.New` puts `laravel: the package *halogen.Panel[shop/models.User]: ` before the report. Each message below is its resource's only problem, after `halogen:`, the panel and the resource, and a table's after `its table:`. With several, the first carries those prefixes and the others follow on lines of their own. The messages below use Shop's names, and your report gives your types, columns and paths. [Types, boot checks and request checks](../concepts/type-safety.md) explains when these checks run.

## Tables

### A filter without its query closure

```text
halogen: the admin panel's products resource: its table's low_stock filter applies a query that it has none of: give it one with QueryFunc
```

`table.NewQueryFilter`, `table.NewFormQueryFilter`, `table.NewQueryTernaryFilter` and `table.NewQuerySelectFilter` keep the records through their `QueryFunc` alone, which takes the request's context, the model's query and the panel's user. Give the filter its function, as Shop's [low stock filter](../../tables/filters.md#query-filter) does. A custom filter without one fails with `its table: the low_stock filter has no query: give it one with QueryFunc`.

### A named sort without its order

```text
halogen: the admin panel's orders resource: its table: the table's default sort, level 1, orders by waiting_first, which has no function: give it one with QueryFunc
```

Give `table.NewNamedSort("waiting_first", table.SortDirectionAsc)` its `QueryFunc`, which orders the query in the direction it receives, as [Sort by an order that no column holds](../../tables/search.md#sort-by-an-order-that-no-column-holds) shows. A `table.NewSort` over a column orders by its column, so a `QueryFunc` on it fails with `a sort by a column orders by its column: give QueryFunc to a NewNamedSort`.

### A closure of another user type

A filter's, a tab's and the search's `QueryFunc` and `SearchFunc` are generic over the model and the user, so Go compiles any pair. The resource checks the pair against its own model and the panel's users at boot:

```text
halogen: the admin panel's orders resource: its table's late tab's function narrows a *model.Builder[Order] for the user type *Customer, but the resource lists Order for *User: write it over *model.Builder[Order] and *User
```

Write the function's user argument as the panel's user type, `user *models.User`. A named sort's `QueryFunc` over another model reports `its table's waiting_first sort orders a *model.Builder[Customer], but the resource lists Order: write it over *model.Builder[Order]`.

### A relation hidden from the macro

Go has no macro that reads the table's relationships. A relationship filter, group or column takes a pointer to the relationship's field of `p`, the probe that the resource's `Table` function receives. A pointer from any other value names no relationship of the probe:

```text
halogen: the admin panel's products resource: its table: a field of type *models.Category isn't a relationship of Product: pass a pointer to one of its relationships' fields, such as &p.Author
```

Take the pointer from the function's argument, as `table.NewRelationshipSelectFilter(&p.Category, "name")`. A field without a relationship's tag fails with `Product.Category isn't a relationship: tag it model:"belongs_to" or another relationship's kind`.

### A search column hidden from the macro

`Searchable` takes the probe's fields as `any`, so the compiler accepts a pointer to a field of another value, and the table can't find its column:

```text
halogen: the admin panel's products resource: its table: the table's search: a field of type string isn't a column of Product: pass a pointer to one of its columns' fields, such as &p.Name
```

Pass `&p.SKU` from the function's argument. `table.NewRelatedSearch(&p.Category, "name")` searches a related record's column.

### An engine search without its engine

`SearchMode(schema.SearchModeEngine)` searches through Laravel Go's `search.Query`, which matches the fields that the model tags for their text. A model that tags none fails:

```text
halogen: the admin panel's products resource: its table: the table searches its model's search engine: search: models.Product has no field that a search matches: tag the fields to search with search:"text", search:"prefix", or search:"fulltext", such as a Title string field
```

Tag a field, such as `search:"text"` on the product's `Name`, or choose another search mode. The boot can't see which models the application lists in `laravel.Options.Searchable`, so a panel over one that it leaves out boots, and the first search fails with Laravel Go's error:

```text
search: models.Product isn't searchable: list models.Product{} in laravel.Options.Searchable
```

List `models.Product{}` there. [Search-engine matching](../../tables/search.md#engine) sets up both.

### A column action absent from the row actions

```text
halogen: the admin panel's orders resource: its table's number column runs the mark-as-shipped action on a click, which isn't among its RecordActions
```

Register `MarkAsShipped` in `RecordActions`, or remove the column's `Action[MarkAsShipped]()`.

### A cell that can't link to its related record

```text
halogen: the admin panel's orders resource: its table: the table's column 1: the items__quantity column can't link to its related record: the items relationship relates several records. Link a column of a relationship to one record, or drop URLToRelated
```

A cell opens one page, so [`URLToRelated`](../../tables/column-basics.md#url_to_related) takes a relationship to one record, such as `&o.Customer`. That record's page comes from the model's resource, which the panel needs outside any parent:

```text
halogen: the admin panel's orders resource: its customer__name column can't link to its related record: the panel has no resource of models.Customer, or only one nested under a parent record. Add the model's resource, whose policy decides the page that the cell opens, or drop URLToRelated
```

Register `Customers()` in the panel, or link the cell with [`URLFunc`](../../tables/column-basics.md#url_with). On a column that shows no relationship, `URLToRelated` fails with `the number column shows no related record that URLToRelated can link to: show one with NewRelationshipTextColumn, or link with URLFunc`.

### A cell that can't peek at its related record

```text
halogen: the admin panel's orders resource can't peek at the related record of customer__name: the panel has no resource of models.Customer with an infolist, or only one nested under a parent record. Add an Infolist to the model's resource, whose entries the peek shows, or drop Peek
```

A [peek](../../tables/column-basics.md#peek) draws the related resource's infolist, so `Customers()` needs one and a place in the panel outside any parent. The same check covers an infolist's entries. An entry that `PeekFunc` chooses must be in that infolist:

```text
halogen: the admin panel's orders resource can't peek at the related record of customer__name: the infolist of the customers resource has no entry of notes: add it there, or choose another
```

A relationship to several records fails with `the items__quantity column can't peek at its related record: the items relationship relates several records. Peek from a relationship to one record, or drop Peek`.

### An empty-state action absent from the header

```text
halogen: the admin panel's customers resource: its table's empty state offers the action.ImportAction action, which isn't one of its IndexHeaderActions: add it there
```

Add `action.NewImportAction()` to `IndexHeaderActions`, or remove `EmptyStateAction[action.ImportAction]()` from the table. The [empty state](../../tables/layout.md#empty-state) offers the actions of the list's header alone.

### A filter laid out twice

```text
halogen: the admin panel's products resource: its table: the table's filters form lays the status filter out twice
```

Name the filter in one grid or section of `FiltersFormSchema`.

### A layout names an absent filter

```text
halogen: the admin panel's products resource: its table: the table's filters form lays out a status filter, which isn't among its table's filters
```

Declare the filter in `Filters`, or remove its name from the [filter layout](../../tables/filters.md#filter-layout).

### A default tab that no tab has

```text
halogen: the admin panel's orders resource: its table: the table's DefaultTab names everything, which isn't one of its tabs
```

Name one of the table's [tabs](../../tables/saved-views.md#open-another-tab-first) in `DefaultTab`, or remove it to open the first. Two tabs of one name fail with `the table has two tabs named pending: keep one`.

### A polling toggle without polling

```text
halogen: the admin panel's orders resource: its table: the table's PollingToggle toggles nothing: add Poll to the table
```

Set `Poll(30 * time.Second)` before you offer the toggle, or remove `PollingToggle()`.

### A count limit on a list that does not count

```text
halogen: the admin panel's orders resource: its table: the table counts no records, which SimplePaginate() pages without: remove CountLimit(500) or SimplePaginate()
```

Keep numbered pages with a count limit, or drop the limit from a list that pages without a total. `CursorPaginate()` counts no records either, and `WithoutPagination()` pages as `SimplePaginate()` does, as [Paginate and count](../../tables/search.md#pagination) explains.

### One page combined with a cursor

```text
halogen: the admin panel's orders resource: its table: a table without pagination cannot use CursorPaginate
```

`WithoutPagination()` followed by `CursorPaginate()` or `InfiniteScroll()`, which pages by cursor, reports this. Choose one page of every record, or cursor pages. `InfiniteScroll` with `LazyLoaded`, `SimplePaginate` or a later `WithoutPagination` fails with `InfiniteScroll needs cursor pages loaded with the list: remove LazyLoaded or SimplePaginate`.

### Full-text relevance combined with a cursor

```text
halogen: the admin panel's products resource: its table: the table orders what its full-text search finds by relevance, which CursorPaginate() can't page by: remove SearchMode(schema.SearchModeFullText) or CursorPaginate()
```

Keep numbered pages for relevance order, or choose another search mode for a cursor-paginated list.

### A search vector outside a full-text search

```text
halogen: the admin panel's products resource: its table: the table reads its search vector in a full-text search alone: add SearchMode(schema.SearchModeFullText), or remove SearchVector()
```

Search in full text through the stored `search_vector` column, which [Database compatibility](databases.md#postgresql) sets up, or drop `SearchVector()` from a list that matches substrings.

### An editable column without its form field

```text
halogen: the admin panel's products resource: its table's featured column writes through the form's field of the same column, which the form must have and its edit page write: add the field, or show the column with a column that doesn't edit
```

A cell's write is the Edit page's save of that field alone, so the form needs a field of the column that the Edit page writes. Shop's product form has `form.NewToggle(&p.Featured)` beside the list's `table.NewToggleColumn(&p.Featured)`. See [Edit records in the table](../../tables/editable-cells.md).

### A cursor-paginated table sorted by a nullable column

```text
halogen: the admin panel's orders resource: its table: the table pages by cursor, which can't sort by the shipped_at column, which may hold NULL: leave it unsortable, or page by number
```

Sort cursor pages only by columns whose fields aren't pointers, or page by number. A related record's column fails the same way when its own column or the foreign key may hold `NULL`. A default sort by such a column fails with `the table pages by cursor: the default sort by shipped_at may hold NULL`.

### Cursor groups ordered by labels

```text
halogen: the admin panel's orders resource: its table: the table pages by cursor, which can't order its status group by labels: drop its Labels or CursorPaginate
```

Shop's orders [group](../../tables/grouping.md) by status in its labels' order, which numbered pages allow. Remove the group's `Labels`, or keep numbered pages.

### Cursor groups on a nullable column

```text
halogen: the admin panel's orders resource: its table: the table pages by cursor: group shipped_at needs a non-null column on the record
```

Group cursor pages by a column whose field isn't a pointer, such as the order's status. A group by a related record's column fails the same way.

### A cursor sort through a closure

```text
halogen: the admin panel's orders resource: its table: the table pages by cursor, which can't sort by by_total, an order that no column holds: page by number
```

Replace the named sort with a sort by a column, or use numbered pages.

### A cursor sort by a count

```text
halogen: the admin panel's customers resource: its table: the table pages by cursor, which can't sort by the orders_count column, a count: leave it unsortable, or page by number
```

Leave the count column unsortable, or keep numbered pages.

### A page larger than the selection cap

```text
halogen: the admin panel's orders resource: its table: the table can't show 2000 records a page: no page may hold more than the 1000 that a selection may, so lower the page size or raise MaxSelectableRecords
```

Keep every size of `Paginated` within the cap, 1,000 by default, or raise it with `MaxSelectableRecords`.

### A client-side table the browser can't serve

```text
halogen: the admin panel's categories resource: its table: the table can't sort by path in the browser, which sorts a column by its own values: drop its sort or ClientSide
```

The browser sorts a column by the values it shows, so a computed column that `SortableBy` sorts by other columns needs the server. A search of a related record's column fails the same way, with `the table can't search a related record's column in the browser: drop its search or ClientSide`. Drop the sort or the search, or keep the table on the server. See [Search and sort loaded records in the browser](../../tables/custom-data.md#client-side).

### A client-side selection above the row cap

```text
halogen: the admin panel's categories resource: its table: the table sends its records to the browser at once, at most 1000: lower MaxSelectableRecords(2000) or drop ClientSide
```

Keep `MaxSelectableRecords` within 1,000 rows, or remove `ClientSide()`.

### Client-side groups

```text
halogen: the admin panel's categories resource: its table: the table can't group its records in the browser: drop its Groups or ClientSide
```

Remove the groups from the browser's table, or keep the table on the server.

### Client-side search through a closure

```text
halogen: the admin panel's products resource: its table: the table can't search through its SearchFunc in the browser: remove SearchFunc or ClientSide
```

Keep a `SearchFunc` on a server table, since the browser can't run it.

### Client-side search of an absent column

```text
halogen: the admin panel's products resource: its table: the table can't search sku in the browser, which searches the values that its columns show: show it in a column or drop ClientSide
```

Shop's products show the SKU as the name column's description, which the browser doesn't search. Show it in a column of its own, or keep the search on the server.

### A search mode on a client-side table

```text
halogen: the admin panel's products resource: its table: the table searches in the browser, which leaves its search mode unused: remove SearchMode(schema.SearchModeFullText) or ClientSide
```

Remove the search mode from a browser table, whose matching runs in the page.

### A search mode that goes unused

```text
halogen: the admin panel's products resource: its table: the table searches through its SearchFunc, which leaves its search mode unused: remove SearchFunc or SearchMode(schema.SearchModeFullText)
```

Choose a `SearchFunc` or a built-in mode, not both.

### A trashed filter without soft deletes

```text
halogen: the admin panel's customers resource: TrashedFilter needs SoftDeletes on its resource
```

Give the resource `SoftDeletes(func(c *models.Customer) **time.Time { return &c.DeletedAt })`, whose policy needs `Restore` and `ForceDelete`, or remove `table.NewTrashedFilter()`. The restore and force delete actions report `restore needs SoftDeletes on its resource` the same way. See [Delete, trash and restore records](../../resources/soft-deletes.md).

## Tables backed by a source

`halogen.NewSourceTable` checks its table against the source's `SourceCapabilities`. A schema page reports the problems after `the <slug> page table:`, as below for Shop's [shipping rates](../../tables/custom-data.md), with no `halogen:` before them.

A resource over a [record store](../../resources/record-stores.md) reports the same problems after `its store <type>:`. A source table also refuses what only a model's query serves: cursor pages, tabs, groups and `Reorderable`, as `a table source takes numbered pages, so remove cursor pagination` and `the table has tabs, which narrow a model's query: the source lists the records itself, from the list's query` show.

### A source cannot sort a column

```text
the shipping-rates page table: the source cannot sort by days
```

Add `days` to `Sortable` and order by it in `Records`, or remove the column's `Sortable()`.

### A paginated source cannot sort its key

```text
the shipping-rates page table: the source must sort by the row key service to keep rows in order
```

List the row key in `Sortable` and finish each sort with it, so that a row stays on one page.

### An unpaginated source cannot finish its sort

A table with `WithoutPagination()` whose source sorts reports the same message:

```text
the shipping-rates page table: the source must sort by the row key service to keep rows in order
```

Finish every sort with the row key, or offer no sort.

### A source cannot search

```text
the shipping-rates page table: the source cannot search
```

Set `Searchable: true` and read `query.Search` in `Records`, or make no column searchable.

### A source cannot apply a filter

```text
the shipping-rates page table: the source cannot apply filter service
```

List the filter's name in `Filterable` and apply it from `query.Filters`, or remove the filter from the table.

### A source table that expands its rows

```text
the shipping-rates page table: a page's source table has no endpoint that reads a row's expansion, so remove Expand
```

A row's expansion loads through a resource's record endpoint, and a page's source table has none. Remove `Expand` from the table, or show the details in a column.

## Imports

### An import without columns

```text
halogen: the admin panel's customers resource: its import: the import has no columns: give them to imports.New
```

Pass at least one `imports.NewColumn` to `imports.New`.

### An imported column without a form field

```text
halogen: the admin panel's customers resource: its import writes email through the form, which has no field for it: add one
```

An import writes each row through the resource's form. Add the column's field to the form, or remove the import column. A fill of a column without a field fails the same way, with `its import fills discount through the form, which has no field for it: add one`.

### Duplicate import columns

```text
halogen: the admin panel's customers resource: its import: the import has two email columns: keep one
```

Declare each imported column once.

### A fallback on an ordinary import column

```text
halogen: the admin panel's customers resource: its import: the import column email has a fallback, which only a relationship's column takes
```

Use `imports.NewRelationshipColumn` for a related record's fallback, or remove `Fallback`.

### An update-only import without a resolver

```text
halogen: the admin panel's customers resource: its import: the import only updates records, which it finds by ResolveRecord: add it
```

Give the import `ResolveRecord(&c.Email)`, so that an `UpdateOnly()` import finds the records it updates.

### An import resolver absent from its columns

```text
halogen: the admin panel's customers resource: its import: the import resolves records by email, which it doesn't import: add an imports.NewColumn for it
```

Import the column that `ResolveRecord` names. Shop's customer import resolves by email, which `imports.NewColumn(&c.Email)` imports. See [Import records](../../resources/exports.md#imports).

### Options that the dialog doesn't ask for

```text
halogen: the admin panel's customers resource: its import: the import's fill of discount reads admin.CustomerImportOptions, which the dialog doesn't ask for: add its fields with Options
```

Call `Options` on the importer with the struct that its functions read. A column of an [export](../../resources/exports.md#collect-export-options) that reads options needs them on the exporter in the same way.

## See also

- Reference: [Diagnose a failed boot](boot-errors.md)
- How-to: [Smoke-test every resource](../testing/smoke-tests.md)
- How-to: [Check a release with halogen:doctor](../deployment/doctor.md)
