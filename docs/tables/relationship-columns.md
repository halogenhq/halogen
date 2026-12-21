---
title: Relationship and aggregate columns
description: Show related values, aggregate records or load a page of computed values together.
type: reference
related:
  - tables/text-column
  - tables/icon-column
  - tables/column-basics
  - tables/grouping
---

Use a relationship column to show a customer’s name on each order without copying it onto the order.

::include[../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/1]{meta='title="src/admin/resources/orders.rs" preview="A list of orders: each number beside its customer’s name, its count of lines and its sum of units."'}

::include[../../go/examples/shop/docs/tables/relationship-columns/admin/orders.go#tables/relationship-columns/1]{meta='title="admin/orders.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Related values | `TextColumn::relationship` | `NewRelationshipTextColumn` | Read one field, or a list of values for a relationship to many records. |
| Count | `TextColumn::count` | `NewCountTextColumn` | Count the related records. |
| Existence | `TextColumn::exists`, `IconColumn::exists` | `NewExistsTextColumn`, `NewExistsIconColumn` | Show whether any related record exists. |
| Total and mean | `TextColumn::sum`, `TextColumn::avg` | `NewSumTextColumn`, `NewAvgTextColumn` | Aggregate a related numeric field. |
| Join row | `TextColumn::join_row`, `IconColumn::join_row` | `NewJoinRowTextColumn`, `NewJoinRowIconColumn` | Read the linking row in a many-to-many relation manager. |
| Computed value | `TextColumn::computed` | `NewComputedTextColumn` | Calculate a value per record. |
| Query fields | `sortable_by`, `searchable_by` | `SortableBy`, `SearchableBy` | Name the stored fields behind a computed value. |
| Delayed work | `lazy` | `Lazy` | Compute after the list appears. |
| Batch load | `TextColumn::loaded`, `TextColumn::related` | `NewLoadedTextColumn`, `NewRelatedTextColumn` | Load values for a page by key or through a related value. |

## Show a field or a total

:::rust
Pass the relationship and the related model’s typed column.
:::

:::go
Pass a pointer to the relationship and the related field’s column name.
:::

::include[../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/2]{meta='preview="A Customer column with each order’s customer: Ethan Carter, Poppy Turner and Hugo Fontaine."'}

::include[../../go/examples/shop/docs/tables/relationship-columns/admin/orders.go#tables/relationship-columns/2]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/3]{meta='preview="A sortable Orders column with the two customers’ order counts, 7 and 1."'}

::include[../../go/examples/shop/docs/tables/relationship-columns/admin/customers.go#tables/relationship-columns/3]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/4]{meta='preview="An Ever sold column reading Yes for both the headphones and the earbuds."'}

::include[../../go/examples/shop/docs/tables/relationship-columns/admin/products.go#tables/relationship-columns/4]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/5]{meta='preview="A Spent column with the two customers’ order totals in dollars, $1,149.00 and $129.00."'}

::include[../../go/examples/shop/docs/tables/relationship-columns/admin/customers.go#tables/relationship-columns/5]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/6]{meta='preview="An Average order column with $164.14 for the first customer and $129.00 for the second."'}

::include[../../go/examples/shop/docs/tables/relationship-columns/admin/customers.go#tables/relationship-columns/6]{meta='title="admin/customers.go"'}

### Choose a sortable value

A related field supports sorting through a belongs-to relationship. A count supports sorting unless the table pages by cursor. An empty relationship gives a count and sum of zero. An average stays empty if no related record has a value.

:::go
Declare the aggregate field on the model. For example, the sum of order totals uses the tag `model:"sum=orders.total"` and the name `orders_sum_total`.
:::

## Calculate a value [#textcolumncomputed]

Give the result a name distinct from other columns and model attributes. The database sorts and searches the source fields. It can’t run your display callback.

::include[../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/7]

::include[../../go/examples/shop/docs/tables/relationship-columns/admin/customers.go#tables/relationship-columns/7]{meta='title="admin/customers.go"'}

### Defer a slow calculation [#lazy]

The cell shows a placeholder until its value arrives.

::include[../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/8]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/relationship-columns/admin/fraud_risk.go#tables/relationship-columns/8]{meta='title="admin/orders.go"'}

### Fetch a page in one call [#textcolumnloaded]

For delivery updates, collect the page’s keys and ask the carrier once. Loaded columns already defer their work.

::include[../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/10]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/relationship-columns/admin/deliveries.go#tables/relationship-columns/10]{meta='title="admin/deliveries.go"'}
