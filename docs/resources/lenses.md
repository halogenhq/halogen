---
title: Lenses
description: Offer another list of a resource's records with its own URL, table and query.
type: how-to
related:
  - resources/pages
  - resources/labels-and-urls
  - users-and-access/authorization
  - resources/exports
---

A lens gives a task such as restocking its own list while keeping the resource's scope, policy and record pages.

::include[../../rust/examples/shop/docs/resources-data/src/lenses.rs#resources/lenses/1]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/lenses/admin/products.go#resources/lenses/1]{meta='title="admin/products.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Name | `Lens::new` | `NewLens` | Choose a unique kebab-case segment under `{resource}/lenses`. |
| Registration | `lenses` | `Lenses` | Link the lists in declaration order. |
| Navigation | `label`, `icon` | `Label`, `Icon` | Override the label derived from the name and add an icon. |
| Table | `table` | `Table` | Choose columns, filters, tabs, groups and a default sort. |
| Query | `query_with` | `QueryFunc` | Narrow the records the current user can reach. |

## List low stock

Open `/admin/products/lenses/low-stock`. The lens shares the resource's list permission and leaves out the main list's widgets. Staff see active products below ten units, with the lowest stock first. Set the order with the table's :rust[`default_sort`]:go[`DefaultSort`]. Leave out :rust[`reorderable`]:go[`Reorderable`] because reordering belongs to the full list.

Start from the builder the lens receives. The [resource scope](../users-and-access/authorization.md) already applies. Tab counts, summaries, selections and [exports](exports.md) follow the narrowed query. Use :rust[`visible_for`]:go[`VisibleFor`] on a column to restrict who can see it.

## Open a record

A product still opens under `/admin/products/{slug}`. Editing stock uses the resource's form. A product that leaves the lens after restocking can still appear in the main list.

Check the boundary with two products on opposite sides of the stock limit.

::include[../../rust/examples/shop/docs/resources-data/tests/samples/lenses.rs#resources/lenses/2]{meta='title="tests/products.rs"'}

::include[../../go/examples/shop/docs/resources/lenses/tests/products_test.go#resources/lenses/2]{meta='title="tests/products_test.go"'}
