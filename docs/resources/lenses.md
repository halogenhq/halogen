---
title: Lenses
description: Give your team a second list of the same records, with its own URL, columns and query.
---

## Introduction

A lens is another list of the same records, with its own columns and query. For example, the Products list shows the whole catalog, while a **To restock** lens shows the active products that are running out, lowest stock first.

The policy is the same on both lists, and you may [open a lens to some of its users only](#visible-for). If your team needs the same columns with one more condition, a [tab](../tables/tabs-and-saved-views.md) or a [filter](../tables/filters.md) on the main list may be enough.

## Adding a lens

Return the lenses from the :rust[`lenses`]:go[`Lenses`]:php[`lenses`] method of your resource. Each one needs a name and a table with at least one column. This one also has a query:

::include[../../rust/examples/shop/docs/resources-data/src/lenses.rs#resources/lenses/1]{meta='title="src/admin/resources/products.rs" preview="The To restock list, with the products under ten units and the lowest stock first."'}

::include[../../go/examples/shop/docs/resources/lenses/admin/products.go#resources/lenses/1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Lenses/ProductResource.php#resources/lenses/1]{meta='title="app/Admin/ProductResource.php"'}

Links to the main list and its lenses appear beside the table, in the order you return them.

### Naming the lens

The name you pass to :rust[`Lens::new`]:go[`NewLens`]:php[`Lens::make`] is part of the address. This lens is at `/admin/products/lenses/low-stock`. Write the name in kebab case, and use each name once per resource. It can't be the name of a tab on the main list, or a word that a record's address already uses, such as `edit` or `create`. :go[A nested resource can't have it as its slug either.]:php[A nested resource can't have it as its slug either.]

By default, the label comes from the name. You may set another using the :rust[`label`]:go[`Label`]:php[`label`] method, and add an icon using :rust[`icon`]:go[`Icon`]:php[`icon`].

### Choosing the records

By default, a lens lists every record that the main list can. To keep only some of them, use the :rust[`scope`]:go[`Scope`]:php[`queryUsing`] method. The query you receive already follows the [resource's scope](../users/authorization.md), and your conditions add to it.:rust[ If the list depends on who is reading it, use `query_with`, whose function also receives the user. If you use both, both apply.]:go[ If the list depends on who is reading it, use `QueryFunc`, whose function also receives the context and the user. If you use both, both apply.]:php[ If the list depends on who is reading it, call Laravel's `auth()->user()`.]

Tabs, summaries, selected rows and [exports](exporting.md) on this page follow the query too.

### Building the table

The lens has its own :rust[`table`]:go[`Table`]:php[`table`], which accepts the same columns, filters, tabs and groups as a resource's table. You can't make it :rust[`reorderable`]:go[`Reorderable`]:php[`reorderable`], because it only shows some of the records in that order.

You may set the starting order using :rust[`default_sort`]:go[`DefaultSort`]:php[`defaultSort`]. If you hide a column from some users with :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`] on the main table, do it here too. The lens doesn't copy that rule.

The widgets of the main list don't appear on a lens.

### Opening a lens to some users [#visible-for]

By default, everyone who may open the main list may open its lenses. To ask for more, pass a policy ability to :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`], such as :rust[`.visible_for(ProductPolicy::view_cost)`]:go[`VisibleFor(policies.ViewProductCost)`]:php[`->visibleFor('viewCost')`]. The ability receives the user without a record, and Halogen checks it on every request.

A user who doesn't pass has no link to the lens, and its address answers them with a 403. The API and MCP know no such lens.

:::warning
This tidies the panel, and the same records stay within reach on the main list. To keep records from a user, use the [policy and the query](../users/authorization.md).
:::

## Opening a record from a lens

A product opens at its usual address, `/admin/products/{slug}`, with the resource's form. Once its stock reaches ten, or it isn't active, it leaves this lens but stays in the main list.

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
| Query | `scope`, `query_with` | `Scope`, `QueryFunc` | `queryUsing` | Choose the records. |
| Some users | `visible_for` | `VisibleFor` | `visibleFor` | Open the lens only to the users who pass an ability. |
