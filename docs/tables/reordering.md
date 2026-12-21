---
title: Reordering
description: Let authorized users arrange records by hand and save the order in an integer column.
type: how-to
related:
  - tables/search
  - tables/layout
  - tables/custom-data
---

Give staff a drag handle and keyboard controls to put the store’s categories in menu order.

::include[../../rust/examples/shop/docs/tables/src/reordering.rs#tables/reordering/1]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/tables/reordering/admin/categories.go#tables/reordering/1]{meta='title="admin/categories.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Position | `reorderable` | `Reorderable` | Store consecutive positions starting at 1 in an integer column. |
| Direction | `reorder_direction` | `ReorderDirection` | Count up by default or put the highest position first. |
| Write hooks | `before_reorder`, `after_reorder` | `BeforeReorder`, `AfterReorder` | Run resource code on the ordered records inside the transaction. |

## Show the entire menu

Use [one page](search.md#pagination) without groups. A [client-side table](custom-data.md#client-side) also works. Set the position column as the sole default sort in the same direction as the reorder. Keep the collection within the table’s selection limit.

The policy’s :rust[`reorder`]:go[`Reorder`] ability decides who can change the whole order. Give the policy a check that takes the user alone. A read-only table withholds the controls.

::include[../../rust/examples/shop/docs/tables/src/reordering.rs#tables/reordering/2]{meta='title="src/models/category.rs"'}

::include[../../go/examples/shop/policies/policies.go#tables/reordering/2]{meta='title="policies/policies.go"'}

### Count positions down

Use descending order if the largest position should appear first. Change both the default sort and the reorder direction.

::include[../../rust/examples/shop/docs/tables/src/reordering.rs#tables/reordering/3]

::include[../../go/examples/shop/docs/tables/reordering/admin/categories.go#tables/reordering/3]{meta='title="admin/categories.go"'}

## Save the complete order

The list sends every route key in order. Each must appear exactly once. The server checks the keys against the records in scope before writing. If someone added a category after the page loaded, reload the list and arrange it again.

Both hooks see the records in the requested order. The first runs before any position changes. The second sees the saved positions. An error from either rolls back the transaction.

::include[../../rust/examples/shop/docs/tables/src/reordering.rs#tables/reordering/4]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/admin/category_menu.go#tables/reordering/4]{meta='title="admin/category_menu.go"'}

## Use the order on the storefront

Read the position column in the same direction when building the public menu.

::include[../../rust/examples/shop/docs/tables/src/reordering.rs#tables/reordering/5]{meta='title="src/http/menu.rs"'}

::include[../../go/examples/shop/docs/tables/reordering/http/menu.go#tables/reordering/5]{meta='title="http/menu.go"'}
