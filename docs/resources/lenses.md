---
title: Lenses
description: Give your team a second list of the same records, with its own URL, columns and query.
type: how-to
related:
  - resources/listing-records
  - tables/tabs-and-saved-views
  - users/authorization
  - resources/exporting
---

## Introduction

A lens is another list of a resource's records. For example, the Products list shows the whole catalog, while a **To restock** lens shows only the active products that are running out. It has the columns that matter for that task, with the lowest stock first.

A lens opens the same records under the same policy. Only the list differs. If your team needs the same columns with one more condition, a [tab](../tables/tabs-and-saved-views.md) or a [filter](../tables/filters.md) on the main list may be enough.

## Adding a lens

Return the lenses from :rust[`lenses`]:go[`Lenses`]:php[`lenses`] on the resource. Each one has a name and a table with at least one column. This one also has a query:

::include[../../rust/examples/shop/docs/resources-data/src/lenses.rs#resources/lenses/1]{meta='title="src/admin/resources/products.rs" preview="The To restock list, with the products under ten units and the lowest stock first."'}

::include[../../go/examples/shop/docs/resources/lenses/admin/products.go#resources/lenses/1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Lenses/ProductResource.php#resources/lenses/1]{meta='title="app/Admin/ProductResource.php"'}

Links to the main list and its lenses appear beside the table, in the order you return them.

### Naming the lens

The name you pass to :rust[`Lens::new`]:go[`NewLens`]:php[`Lens::make`] is part of the URL. This lens is at `/admin/products/lenses/low-stock`. Write the name in kebab case and use each name once per resource. It can't be the name of a tab on the main list, or a word that a record's URL already uses, such as `edit` or `create`. :go[A nested resource can't have it as its slug either.]:php[A nested resource can't have it as its slug either.]

By default, the label comes from the name. You may set another using :rust[`label`]:go[`Label`]:php[`label`], and add an icon using :rust[`icon`]:go[`Icon`]:php[`icon`].

### Choosing the records

By default, a lens lists every record that the main list can. Use :rust[`query_with`]:go[`QueryFunc`]:php[`queryUsing`] to keep only some of them. The query it receives already follows the [resource's scope](../users/authorization.md), so your conditions add to it.:rust[ It also receives the user, in case the list depends on who is reading it.]:go[ It also receives the user, in case the list depends on who is reading it.]:php[ If the list depends on who is reading it, call Laravel's `auth()->user()`.]

Everything on the page follows this query, including tabs, summaries, selected rows and [exports](exporting.md).

### Building the table

The lens has its own :rust[`table`]:go[`Table`]:php[`table`]. You may use any column, filter, tab or group that a resource's table accepts:rust[, except for one. A lens can't be `reorderable`, because it shows only part of the list that the order belongs to]:go[, except for one. A lens can't be `Reorderable`, because it shows only part of the list that the order belongs to].

Set the starting order using :rust[`default_sort`]:go[`DefaultSort`]:php[`defaultSort`]. If some users shouldn't see a column, call :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`] on it here too, since the main table's rule doesn't carry over.

The widgets of the main list don't appear on a lens.

## Opening a record from a lens

A product opens at its usual URL, `/admin/products/{slug}`. Editing it uses the resource's form, where your team changes the stock. Once the stock reaches ten, or the product isn't active, it leaves this lens. It stays in the main list.

## Testing a lens

A good test has a record on each side of the limit:

::include[../../rust/examples/shop/docs/resources-data/tests/samples/lenses.rs#resources/lenses/2]{meta='title="tests/products.rs"'}

::include[../../go/examples/shop/docs/resources/lenses/tests/products_test.go#resources/lenses/2]{meta='title="tests/products_test.go"'}

::include[../../php/examples/shop/tests/Samples/LowStockTest.php#resources/lenses/2]{meta='title="tests/Feature/LowStockTest.php"'}

## Available methods

These methods define a lens and add it to its resource.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Registration | `lenses` | `Lenses` | `lenses` | Add lenses to a resource in order. |
| Name | `Lens::new` | `NewLens` | `Lens::make` | Create a lens and set the end of its URL. |
| Label | `label` | `Label` | `label` | Change the text of the link and the heading. |
| Icon | `icon` | `Icon` | `icon` | Add an icon to the link. |
| Table | `table` | `Table` | `table` | Choose the columns, filters and order. |
| Query | `query_with` | `QueryFunc` | `queryUsing` | Choose the records. |
