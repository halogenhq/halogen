---
title: Relationship Columns
description: Show values from related records, count or total them, and add values you compute yourself.
---

## Introduction

An order stores the ID of its customer, but your team wants to see a name. A relationship column reads it from the related record. It may also count the order's lines or add up their quantities:

::include[../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/1]{meta='title="src/admin/resources/orders.rs" preview="A list of orders: each number beside its customer’s name, its count of lines and its sum of units."'}

::include[../../go/examples/shop/docs/tables/relationship-columns/admin/orders.go#tables/relationship-columns/1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Tables/RelationshipColumns/OrderResource.php#tables/relationship-columns/1]{meta='title="app/Admin/OrderResource.php"'}

Halogen reads the related records of a page together, so a long page doesn't mean a query for each row.

These are [text columns](text-column.md), so you may also format their values, color them or show them as badges.

## Showing a related value

:::rust
Pass the relationship to `TextColumn::relationship`, followed by the related column you want to show:
:::

:::go
Point `table.NewTextColumn` at a field of the related record, through the relationship:
:::

:::php
Read the related column through the relationship and pass it to `TextColumn::relationship`. The relationship's method needs its return type, as in `customer(): BelongsTo`. Halogen reads it to tell a relationship from a column, and the models of an older application may not have it:
:::

::include[../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/2]{meta='title="src/admin/resources/orders.rs" preview="A Customer column with each order’s customer: Ethan Carter, Poppy Turner and Hugo Fontaine."'}

::include[../../go/examples/shop/docs/tables/relationship-columns/admin/orders.go#tables/relationship-columns/2]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/relationship-columns.php#tables/relationship-columns/2]{meta='title="app/Admin/OrderResource.php"'}

If a record has no related record, the cell shows a dash. A list that tenants share shows the related records of the current tenant, and a dash for any other. It searches, sorts and groups by what it shows. You may also [link the name to the customer's page](columns.md#url_to_related).

You may make the column :rust[`searchable`]:go[`Searchable`]:php[`searchable`], as in the first example. If each record belongs to one related record, as an order belongs to a customer, it may be :rust[`sortable`]:go[`Sortable`]:php[`sortable`] too. With [cursor pagination](sorting-and-pagination.md#keep-a-cursor-stable), neither the foreign key nor the related column may be empty.

### Showing several related values

If a record has many related records, the column shows the value of each that has one. :go[Pass a pointer to the relationship to `table.NewRelationshipTextColumn`, and a function that returns the field to show. ]You may shorten the list using :rust[`limit_list`]:go[`LimitList`]:php[`limitList`]:

::include[../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/list]{meta='title="src/admin/resources/customers.rs" preview="Two order numbers and the words and 2 more beside Ethan Carter, and one order number beside Poppy Turner."'}

::include[../../go/examples/shop/docs/tables/relationship-columns/admin/customers.go#tables/relationship-columns/list]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/relationship-columns.php#tables/relationship-columns/list]{meta='title="app/Admin/CustomerResource.php"'}

For the other ways to show a list, see the [text column](text-column.md#showing-a-list).

### Peeking at the related record

While your team packs an order, they may need the customer's phone number. You may show more of the related record in a small card using :rust[`peek`]:go[`Peek`]:php[`peek`], so nobody has to leave the list:

::include[../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/peek]{meta='title="src/admin/resources/orders.rs" preview="The Orders list with a card open below Ethan Carter that shows the name, email, phone and country of the customer, and the date they joined."'}

::include[../../go/examples/shop/docs/tables/relationship-columns/admin/peeks.go#tables/relationship-columns/peek]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/relationship-columns.php#tables/relationship-columns/peek]{meta='title="app/Admin/OrderResource.php"'}

The name has a dotted line below it. The card opens when the user rests the pointer on the name, focuses it or presses it. If the name is also a link, a button beside it opens the card.

The card shows the [infolist](../infolists/index.md) of the customer's resource, so that resource needs one. It leaves out the sections that [load later](../infolists/entries.md#loading-a-section-later). The user only gets a card if they may view the customer.

To show only a few values, choose them with the :rust[`peek_with`]:go[`PeekFunc`]:php[`peekUsing`] method. They appear in the order you name them:

::include[../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/peek-with]{meta='title="src/admin/resources/orders.rs" preview="The same card with the email, phone and country of the customer alone."'}

::include[../../go/examples/shop/docs/tables/relationship-columns/admin/peeks.go#tables/relationship-columns/peek-with]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/relationship-columns.php#tables/relationship-columns/peek-with]{meta='title="app/Admin/OrderResource.php"'}

Each value must be an entry of the infolist, and the card uses the label and the format it has there. You may also show an entry that isn't a field of the customer.

:::rust
- `relationship` takes a relationship and a related column.
- `named` takes the name of a computed entry or a count, such as `orders_count`.
:::

:::go
- For a field of a related record, pass its pointer, as in `&p.Category.Name`.
- `Relationship` takes a relationship to several records and a function that returns the field.
- `Named` takes the name of a computed entry or a count, such as `orders_count`.
:::

:::php
- For an entry of a related column, add it as `$customer->relationship->column`.
- For a computed entry or a count, add its name, such as `'orders_count'`.
:::

A peek needs a relationship that leads to one record. You may also use it on an [entry](../infolists/text-entry.md#peeking-at-the-related-record).

## Counting related records

To count related records, use :rust[`TextColumn::count`]:go[`table.NewCountTextColumn`]:php[`TextColumn::count`]. A record without any shows 0:

::include[../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/3]{meta='title="src/admin/resources/customers.rs" preview="A sortable Orders column with the two customers’ order counts, 7 and 1."'}

::include[../../go/examples/shop/docs/tables/relationship-columns/admin/customers.go#tables/relationship-columns/3]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/relationship-columns.php#tables/relationship-columns/3]{meta='title="app/Admin/CustomerResource.php"'}

Your team may [sort by the count](#sorting-by-a-total), as in this example.

:::warning
In a list, the columns of this section and the next include every related record that isn't in the trash, even those the user may not view. In a list of records that several tenants share, they include the related records of the current tenant alone. If the value is private, [restrict the column](columns.md#restricting-access-to-a-column).
:::

:::go
Your model needs a field for the count. The other columns in this section and the next also need one. Each has a type, a JSON name and a `model` tag:

| Column | Field | JSON name | Tag |
|---|---|---|---|
| Count | `OrdersCount *int64` | `orders_count,omitzero` | `model:"count"` |
| Exists | `OrderItemsExists *bool` | `order_items_exists,omitzero` | `model:"exists=order_items"` |
| Sum | `OrdersSumTotal *float64` | `orders_sum_total,omitzero` | `model:"sum=orders.total"` |
| Average | `OrdersAvgTotal *float64` | `orders_avg_total,omitzero` | `model:"avg=orders.total"` |
| Largest | `OrdersMaxPlacedAt *time.Time` | `orders_max_placed_at,omitzero` | `model:"max=orders.placed_at"` |
| Smallest | `OrdersMinPlacedAt *time.Time` | `orders_min_placed_at,omitzero` | `model:"min=orders.placed_at"` |

A largest or smallest value has the type of its column. Use a pointer, so that a customer without orders has none.
:::

### Checking for related records

If the number doesn't matter, you may show whether there are any related records at all. :rust[Use `TextColumn::exists` to show "Yes" or "No":]:go[Use `table.NewExistsTextColumn` to show "Yes" or "No":]:php[Use `IconColumn::exists`, which shows a check or a cross.]

::include[../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/4]{meta='title="src/admin/resources/products.rs" preview="An Ever sold column reading Yes for one product and No for the other."'}

::include[../../go/examples/shop/docs/tables/relationship-columns/admin/products.go#tables/relationship-columns/4]{meta='title="admin/products.go"'}

:::rust
For a check or a cross instead, use `IconColumn::exists` from the [icon column](icon-column.md#checking-for-related-records).
:::

:::go
For a check or a cross instead, use `table.NewExistsIconColumn` from the [icon column](icon-column.md#checking-for-related-records).
:::

:::php
The [icon column](icon-column.md#checking-for-related-records) page has an example, and shows how to change the icons and their colors.
:::

## Adding up related values

To see how much each customer has spent, add up their orders using :rust[`TextColumn::sum`]:go[`table.NewSumTextColumn`]:php[`TextColumn::sum`]. :go[A function returns the field to add up. ]A customer without orders shows 0:

::include[../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/5]{meta='title="src/admin/resources/customers.rs" preview="A Spent column with the two customers’ order totals in dollars, $1,149.00 and $129.00."'}

::include[../../go/examples/shop/docs/tables/relationship-columns/admin/customers.go#tables/relationship-columns/5]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/relationship-columns.php#tables/relationship-columns/5]{meta='title="app/Admin/CustomerResource.php"'}

For an average, use :rust[`TextColumn::avg`]:go[`table.NewAvgTextColumn`]:php[`TextColumn::avg`]. If there is nothing to average, the cell shows a dash:

::include[../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/6]{meta='title="src/admin/resources/customers.rs" preview="An Average order column with $164.14 for the first customer and $129.00 for the second."'}

::include[../../go/examples/shop/docs/tables/relationship-columns/admin/customers.go#tables/relationship-columns/6]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/relationship-columns.php#tables/relationship-columns/6]{meta='title="app/Admin/CustomerResource.php"'}

### Showing the first or last value

To see when each customer last ordered, show the largest value of a related column using :rust[`TextColumn::max`]:go[`table.NewMaxTextColumn`]:php[`TextColumn::max`]. For the smallest, use :rust[`TextColumn::min`]:go[`table.NewMinTextColumn`]:php[`TextColumn::min`]:

::include[../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/max]{meta='title="src/admin/resources/customers.rs" preview="A First order and a Last order column: January 18 and November 14, 2026 for the first customer, and November 20, 2026 in both for the second."'}

::include[../../go/examples/shop/docs/tables/relationship-columns/admin/customers.go#tables/relationship-columns/max]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/relationship-columns.php#tables/relationship-columns/max]{meta='title="app/Admin/CustomerResource.php"'}

You may use them with dates, numbers and text, and format the result as you would the column itself. A customer without orders shows a dash.

### Sorting by a total

A total is often what your team wants to order the list by, such as the customers who spent the most. To let them sort by a count, a sum, an average, or a largest or smallest value, use :rust[`sortable`]:go[`Sortable`]:php[`sortable`]:

::include[../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/sort-total]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/tables/relationship-columns/admin/customers.go#tables/relationship-columns/sort-total]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/relationship-columns.php#tables/relationship-columns/sort-total]{meta='title="app/Admin/CustomerResource.php"'}

A customer without orders has a sum of 0, and sorts as 0. They have no average and no largest or smallest value, so they come last in both directions. To put them first, use :rust[`sort_nulls`]:go[`SortNulls`]:php[`sortNulls`], as for any [empty value](sorting-and-pagination.md#placing-empty-values).

To sort, the database works out the total of every record that matches, not only of those on the page. On a large table, add an index to the column that links the records, such as `customer_id` on the orders.

:::rust
On SQLite, sorting by a sum, an average, or a largest or smallest value gets slow if the related resource has [soft deletes](../resources/deleting-records.md) and the list has thousands of records. An index doesn't help there. Leave the column unsorted, or store the total in a column of the customer and sort by that one. A count stays fast.
:::

A table with [cursor pagination](sorting-and-pagination.md#keep-a-cursor-stable) can't sort by a total. No table can sort by an existence check, or search by a total.

To compare a total with a goal, you may show it as a [bar](progress-column.md).

### Adding a condition to a total [#with-a-condition]

Sometimes only some of the related records count, such as the orders that still wait to leave the warehouse. Give your model a relationship that finds only those:

::include[../../rust/examples/shop/src/models/customer.rs#tables/relationship-columns/open-orders]{meta='title="src/models/customer.rs"'}

::include[../../go/examples/shop/models/order.go#tables/relationship-columns/open-orders]{meta='title="models/order.go"'}

::include[../../go/examples/shop/models/customer.go#tables/relationship-columns/open-orders]{meta='title="models/customer.go"'}

::include[../../php/examples/shop/app/Models/Customer.php#tables/relationship-columns/open-orders]{meta='title="app/Models/Customer.php"'}

Then use it in the column like any other relationship. Your team may sort by it too:

::include[../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/open-orders-column]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/tables/relationship-columns/admin/customers.go#tables/relationship-columns/open-orders-column]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/relationship-columns.php#tables/relationship-columns/open-orders-column]{meta='title="app/Admin/CustomerResource.php"'}

## Showing a value from the link

A product may have many tags, and a tag may belong to many products. The row that links the two can hold details of its own, such as whether your team chose the tag. You may show them in a [relation manager](../resources/managing-relationships.md) :rust[using `TextColumn::join_row`]:go[using `table.NewJoinRowTextColumn`]:php[by passing `TextColumn::make` a column of the model that the relationship is `using`]:

::include[../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/join-row]{meta='title="src/admin/resources/products/tags.rs"'}

::include[../../go/examples/shop/docs/tables/relationship-columns/admin/products.go#tables/relationship-columns/join-row]{meta='title="admin/product_tags.go"'}

::include[../../php/examples/shop/docs/app/Tables/ProductTags.php#tables/relationship-columns/join-row]{meta='title="app/Admin/RelationManagers/ProductTags.php"'}

This only works in the relation manager of such a relationship. Your team can't sort or search by the value. For an icon, use :rust[`IconColumn::join_row`]:go[`table.NewJoinRowIconColumn`]:php[`IconColumn::boolean`].

:::php
The row needs a model of its own. Extend Laravel's `Pivot` class and name the model in your relationship, as in `$this->belongsToMany(Tag::class)->using(ProductTag::class)`.
:::

## Computing a value [#textcolumncomputed]

You may work out a value from the rest of the record. Pass a name and a function to :rust[`TextColumn::computed`]:go[`table.NewComputedTextColumn`]:php[`TextColumn::computed`]. This column shows a customer's phone number, or their email address if they left no number:

::include[../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/7]{meta='title="src/admin/resources/customers.rs" preview="A Contact column with a phone number for one customer and an email address for the other."'}

::include[../../go/examples/shop/docs/tables/relationship-columns/admin/customers.go#tables/relationship-columns/7]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/relationship-columns.php#tables/relationship-columns/7]{meta='title="app/Admin/CustomerResource.php"'}

Halogen makes the column's label from this name. It must differ from the names of your other columns:rust[ and of the model's fields]:go[ and of the model's fields].

:::php
An accessor is a computed value too. For a `fullName` accessor on your model, write `TextColumn::computed('full_name', fn (Customer $customer): string => $customer->full_name)`.
:::

The database can't run your function, so say which columns stand in for it. Pass the ones to sort by to :rust[`sortable_by`]:go[`SortableBy`]:php[`sortableBy`], and the ones to search to :rust[`searchable_by`]:go[`SearchableBy`]:php[`searchableBy`].

:::rust
The columns you pass in one call must have the same type. Call the method again for a column of another type, as this example does.
:::

### Loading a slow value later [#lazy]

If the value takes long to work out, the whole list waits for it. You may show the rows first and fill in the value afterwards using :rust[`lazy`]:go[`Lazy`]:php[`lazy`]:

::include[../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/8]{meta='title="src/admin/resources/orders.rs" preview="A Fraud risk column reading Low, Medium and Review."'}

::include[../../go/examples/shop/docs/tables/relationship-columns/admin/fraud_risk.go#tables/relationship-columns/8]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/relationship-columns.php#tables/relationship-columns/8]{meta='title="app/Admin/OrderResource.php"'}

The cell shows a placeholder while it waits. In a relation manager or a [table widget](../widgets/index.md), the value still arrives with the rows.

### Loading a page of values together [#textcolumnloaded]

A value may live in another service. For example, a carrier may provide the delivery status of each order. Asking once for each row would be slow, so :rust[`TextColumn::loaded`]:go[`table.NewLoadedTextColumn`]:php[`TextColumn::loaded`] asks once for the whole page:

::include[../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/10]{meta='title="src/admin/resources/orders.rs" preview="A Delivery column reading Out for delivery for one order and Not with the carrier for two others."'}

::include[../../go/examples/shop/docs/tables/relationship-columns/admin/deliveries.go#tables/relationship-columns/10]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Tables/Tracking.php#tables/relationship-columns/10]{meta='title="app/Admin/Tracking.php"'}

::include[../../php/examples/shop/docs/tables/relationship-columns.php#tables/relationship-columns/10]{meta='title="app/Admin/OrderResource.php"'}

:rust[The first function returns the key of a record, which is the order's number here. The second function receives every key on the page. It returns a map from each key to its value.]:go[The first function returns the key of a record, which is the order's number here. The second function receives every key on the page. It returns a map from each key to its value.]:php[The function receives the records of the page. It returns an array of values by the ID of each record.] A record missing from the :rust[map]:go[map]:php[array] shows the placeholder.

The column loads after the rows, so you don't need :rust[`lazy`]:go[`Lazy`]:php[`lazy`]. It can't be sorted or searched:rust[, and it stays empty in relation managers and table widgets]:go[, and it stays empty in relation managers and table widgets]. :php[In a relation manager or a table widget, it loads with the rows.]

### Reusing a loader

A form field or a plugin may already [load a value](../customization/custom-components.md) from a table of its own. Its :rust[`load`]:go[`Load`]:php[`load`] method receives the records of a page and returns :rust[one value for each, in the same order]:go[one value for each, in the same order]:php[their values by ID]. Pass it to :rust[`TextColumn::related`]:go[`table.NewRelatedTextColumn`]:php[`TextColumn::loaded`] to show the value in a column:

::include[../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/related]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/relationship-columns/admin/reorder_points.go#tables/relationship-columns/related]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/relationship-columns.php#tables/relationship-columns/related]{meta='title="app/Admin/ProductResource.php"'}

This column also loads after the rows.

## Available methods

The methods you may use on a [text column](text-column.md) and on [every column](columns.md) work here too.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Related value | `TextColumn::relationship` | `NewTextColumn`, `NewRelationshipTextColumn` | `TextColumn::relationship` | Show a column of the related records. |
| Card | `peek`, `peek_with` | `Peek`, `PeekFunc` | `peek`, `peekUsing` | Show more of the related record in a card. |
| Count | `TextColumn::count` | `NewCountTextColumn` | `TextColumn::count` | Count the related records. |
| Existence | `TextColumn::exists`, `IconColumn::exists` | `NewExistsTextColumn`, `NewExistsIconColumn` | `IconColumn::exists` | Show whether there are any related records. |
| Sum | `TextColumn::sum` | `NewSumTextColumn` | `TextColumn::sum` | Add up a related column. |
| Average | `TextColumn::avg` | `NewAvgTextColumn` | `TextColumn::avg` | Average a related column. |
| Largest | `TextColumn::max` | `NewMaxTextColumn` | `TextColumn::max` | Show the largest value of a related column, such as the last date. |
| Smallest | `TextColumn::min` | `NewMinTextColumn` | `TextColumn::min` | Show the smallest value of a related column, such as the first date. |
| Link | `TextColumn::join_row`, `IconColumn::join_row` | `NewJoinRowTextColumn`, `NewJoinRowIconColumn` | `TextColumn::make`, `IconColumn::boolean` | Show a column of the row that links two records. |
| Computed | `TextColumn::computed` | `NewComputedTextColumn` | `TextColumn::computed` | Show the result of your function. |
| Sorting | `sortable`, `sortable_by` | `Sortable`, `SortableBy` | `sortable`, `sortableBy` | Sort by a total, or choose the columns behind a sort. |
| Search | `searchable_by` | `SearchableBy` | `searchableBy` | Choose the columns behind a search. |
| Later | `lazy` | `Lazy` | `lazy` | Show the rows before the value. |
| Together | `TextColumn::loaded` | `NewLoadedTextColumn` | `TextColumn::loaded` | Load the values of a page in one call. |
| Your own value | `TextColumn::related` | `NewRelatedTextColumn` | `TextColumn::loaded` | Load a related value you wrote. |
