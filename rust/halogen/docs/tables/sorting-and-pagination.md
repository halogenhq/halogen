# Sorting & Pagination

Choose the order of your records and how many appear on each page.

## Introduction

To let your team sort a table by a column, use `sortable`. Clicking the heading sorts the records, and clicking it again reverses the order:

```rs title="src/admin/resources/orders.rs" preview="Orders 10263, 10264 and 10265 with an arrow beside Total, running from $378.00 down to $64.50."
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required(),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            TextColumn::new(Order::number),
            TextColumn::relationship(Order::customer, Customer::name)
                .label("Customer")
                .sortable(),
            TextColumn::new(Order::total).money("USD").sortable(),
        ))
    }
}
```

If several records share a value, your team may hold `Shift` and click another heading to break the tie. They may sort by up to five columns at once.

Below the table, your team can move between pages and choose how many records each one shows.

## Setting the default order

You may choose the order your team sees first using `default_sort`. In this example, the latest orders come first:

```rs title="src/admin/resources/orders.rs" preview="Orders with an arrow beside Placed at, from November 21 for order 10265 down to November 14 for order 10263."
table
    .columns((
        TextColumn::new(Order::number),
        TextColumn::new(Order::placed_at).date_time().sortable(),
    ))
    .default_sort(Order::placed_at, SortDirection::Desc)
```

You may use any of the model's columns, even one that the table doesn't show.

To sort by more than one column, pass a list to `default_sort_by`. Here, customers are sorted by country, then by name:

```rs title="src/admin/resources/customers.rs" preview="Customers sorted by country, with Poppy Turner in the United Kingdom above Ethan Carter in the United States."
table
    .columns((
        TextColumn::new(Customer::country),
        TextColumn::new(Customer::name),
    ))
    .default_sort_by([Sort::asc(Customer::country), Sort::asc(Customer::name)])
```

Use `Sort::asc` for A to Z or oldest first, and `Sort::desc` for the reverse.

### Indexing the default order

Most visits to the table use its default order, so give it an index in your database. List the columns in the order that they sort, then add the primary key. Halogen always sorts by the key last, so records with equal values stay in the same place on every page.

A column that may be empty needs an index of its own shape, which depends on your database. [This table](../reference/databases.md#adding-an-index-for-a-column-that-may-be-empty) shows each one.

## Sorting by something that isn't a column

You may also write the order yourself. Give it a name using `Sort::named`, then sort the query in the `order_with` method. In this example, orders that haven't shipped come first:

```rs title="src/admin/resources/orders.rs" preview="Orders 10265 and 10264 with no shipping date above order 10263, which shipped on November 15."
table
    .columns((
        TextColumn::new(Order::number),
        TextColumn::new(Order::shipped_at).date_time(),
    ))
    .default_sort_by([Sort::named("waiting_first", SortDirection::Desc)
        .order_with(|query: Builder<Order>, direction: Direction| {
            query
                .order_by(expr(Order::shipped_at.is_null()).order(direction))
                .order_by(Order::placed_at.expr().order(direction))
        })])
```

The function receives the direction, so it can reverse the order when asked. The panel won't start if you leave the function out. A link to the table may use the name too, as in `?sort=waiting_first` or `?sort=-waiting_first`.

## Placing empty values

By default, records without a value come last in both directions. To put them first, use `sort_nulls` on the column:

```rs title="src/admin/resources/orders.rs" preview="Shipped at sorted upwards, with two empty dates above November 15, 2026."
TextColumn::new(Order::shipped_at)
    .date_time()
    .sortable()
    .sort_nulls(Nulls::First),
```

## Sorting codes

By default, text sorts alphabetically, and most databases keep capital and small letters together. If a column holds codes, you may tell the two apart using `sort_collation`:

```rs title="src/admin/resources/products.rs"
TextColumn::new(Product::sku)
    .sortable()
    .sort_collation(Collation::Binary),
```

## Choosing the page sizes

By default, a table shows 10 records per page, and your team may switch to 25, 50 or 100. To offer other sizes, use `paginated`:

```rs title="src/admin/resources/orders.rs" preview="The last three of 103 orders above a page size select set to 50."
table
    .columns((
        TextColumn::new(Order::number),
        TextColumn::new(Order::total).money("USD"),
    ))
    .paginated([25, 50, 100])
    .default_pagination_page_option(50)
```

The table starts with the first size. You may start with another using `default_pagination_page_option`, as above. A size that isn't in your list joins it. If a link asks for a size that you don't offer, the table uses the default.

Each size must be at least 1 and no more than the [selection limit](#limiting-bulk-selection).

If every size would show the whole list, there's no page size select. A narrow table hides it too, to make room for the buttons.

### Offering all records

If your team sometimes needs the whole list, you may add **All** to the page sizes using `all_pagination_page_option`:

```rs title="src/admin/resources/orders.rs" preview="The last three of 1,003 orders above a page size select set to All."
table
    .columns((
        TextColumn::new(Order::number),
        TextColumn::new(Order::total).money("USD"),
    ))
    .paginated([25, 50])
    .all_pagination_page_option()
```

**All** shows as many records as the selection limit allows, which is 1,000 by default.

### Showing everything on one page

For a short list, such as your categories, you may remove the page sizes using `without_pagination`:

```rs title="src/admin/resources/categories.rs" preview="A list holding the Headphones category, with no page size select below it."
table
    .columns([TextColumn::new(Category::name)])
    .without_pagination()
```

If the list ever grows past the selection limit, the previous and next buttons come back.

## Adding first and last buttons

You may let your team jump to either end of the list using `extreme_pagination_links`:

```rs title="src/admin/resources/orders.rs" preview="Page 1 of 14 between the Previous and Next buttons, with arrow buttons for the first and last page on either side."
table
    .columns((
        TextColumn::new(Order::number),
        TextColumn::new(Order::total).money("USD"),
    ))
    .extreme_pagination_links()
```

If the table doesn't count its records, only the first button appears.

## Paginating large tables

To show the total and the last page, the database counts every matching record. This can be slow on a large table, so you may limit or skip the count.

### Limiting the count

You may stop the count at a number you choose using `count_limit`. A longer list shows that number with a plus sign, and a shorter one shows its exact total:

```rs title="src/admin/resources/customers.rs" preview="Two customers above the text 1 to 2 of 10000+ and the Previous and Next buttons."
table
    .columns([TextColumn::new(Customer::name)])
    .count_limit(10_000)
```

The badges on your [tabs](tabs-and-saved-views.md) stop at the same limit. The options below show no total, and the limit still counts for the badges.

### Skipping the count

If your team doesn't need the total, use `simple_paginate`. The table keeps its previous and next buttons but has no total or last page:

```rs title="src/admin/resources/orders.rs"
table
    .columns((
        TextColumn::new(Order::number),
        TextColumn::new(Order::total).money("USD"),
    ))
    .simple_paginate()
```

To reach a page, the database still reads every record before it. If people go hundreds of pages deep, use `cursor_paginate`, which continues from the last record shown:

```rs title="src/admin/resources/orders.rs"
table
    .columns((
        TextColumn::new(Order::number),
        TextColumn::new(Order::placed_at).date_time(),
    ))
    .cursor_paginate()
    .default_sort(Order::placed_at, SortDirection::Desc)
```

### Loading more records while scrolling

You may replace the page buttons with a list that grows using `infinite_scroll`. When the user reaches the end, the table loads the next records:

```rs title="src/admin/resources/orders.rs"
table
    .columns((
        TextColumn::new(Order::number),
        TextColumn::new(Order::placed_at).date_time(),
    ))
    .infinite_scroll()
    .default_sort(Order::placed_at, SortDirection::Desc)
```

A table inside another page, such as one that [manages a relationship](../resources/managing-relationships.md), shows previous and next buttons instead.

### Keeping a cursor stable

Cursor pagination and infinite scroll both continue from the values of the last record. For this to work:

- Only sort and group by columns that can't be `null`.
- Don't use an order you wrote yourself, since it has no column to continue from.
- Don't use [custom group titles](grouping.md#naming-each-group), which sort by their position in your list.
- Don't sort by a [total of related records](relationship-columns.md#sorting-by-a-total), such as a count or a sum.

Text sorts in the column's own order here, so `sort_collation` has no effect.

Neither works with full-text search or with `without_pagination`. If your table combines options that can't work together, Halogen tells you when the panel starts.

## Limiting bulk selection

By default, a bulk action runs on up to 1,000 records. You may change this limit using `max_selectable_records`:

```rs title="src/admin/resources/orders.rs"
table
    .columns([TextColumn::new(Order::number)])
    .max_selectable_records(200)
```

No page size can be larger than the limit. If you go below 100, set your own page sizes too.

When your team selects a whole page, the table offers to select every record that matches the search and filters. The offer needs a total, and one within the limit. With a [queued action](../actions/queued-actions.md#queuing-a-selection), it goes up to 100,000 records. To remove it, use `select_current_page_only`:

```rs title="src/admin/resources/orders.rs"
table
    .columns([TextColumn::new(Order::number)])
    .select_current_page_only()
```

Your team may still select records on several pages by hand. You may read more about selection under [bulk actions](../actions/bulk-actions.md).

## Loading a slow table

If the query takes a while, you may show the page before its records using `lazy_loaded`. The table's outline appears first, and the records follow:

```rs title="src/admin/resources/orders.rs"
table
    .columns([TextColumn::new(Order::number)])
    .lazy_loaded()
```

A list with infinite scroll still loads its first records with the page. You can't use this on a table that manages a relationship.

## Available methods

These methods go on the table:

| Option | Method | Does |
|---|---|---|
| Default order | `default_sort`, `default_sort_by` | Sort by one column, or by several in turn. |
| Direction | `Sort::asc`, `Sort::desc` | Choose a direction for each column. |
| Your own order | `Sort::named`, `order_with` | Name an order and sort the query yourself. |
| Page sizes | `paginated`, `default_pagination_page_option` | Offer page sizes and choose the first one. |
| All records | `all_pagination_page_option`, `without_pagination` | Add **All** to the sizes, or show one page without sizes. |
| Ends | `extreme_pagination_links` | Add buttons for the first and last page. |
| Count | `count_limit`, `simple_paginate` | Stop counting at a limit, or don't count. |
| Deep pages | `cursor_paginate` | Continue from the last record shown. |
| Scrolling | `infinite_scroll` | Load more records at the end of the list. |
| Selection | `max_selectable_records`, `select_current_page_only` | Limit bulk selection, or remove the offer to select every match. |
| Loading | `lazy_loaded` | Show the page before its records. |

These methods go on a column:

| Option | Method | Does |
|---|---|---|
| Sorting | `sortable` | Let your team sort by the column. |
| Empty values | `sort_nulls` | Place empty values first or last. |
| Letters | `sort_collation` | Choose how the database compares text. |
