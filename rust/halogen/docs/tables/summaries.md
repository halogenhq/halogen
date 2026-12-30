# Summaries

Show totals, averages, counts and ranges below the columns of a table.

## Introduction

A summary shows a result below a column, such as a total. You may add one using the column's `summarize` method:

```rs title="src/admin/resources/products.rs" preview="Two products with 1240 and 6 in stock, above a Sum of 1,246 for This page and 1,366 for All products."
use halogen::form::{Form, TextInput};
use halogen::table::{Sum, Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::name).required()])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name),
            TextColumn::new(Product::stock).summarize(Sum::new()),
        ))
    }
}
```

The first row covers the page your team is looking at. The second covers every record that matches the search, the filters and the current tab. If all the records fit on one page, only the second row appears.

When the table is [grouped](grouping.md), each group gets its own summary too. If a policy hides a column from a user, its summary is hidden as well.

## Showing a sum or an average

To add up the values, use `Sum`. To find their average, use `Average`. You may pass both together:

```rs title="src/admin/resources/products.rs" preview="Two products above a Sum of 1,246 and an Average of 623 for This page, then 1,366 and 455.33 for All products."
table.columns((
    TextColumn::new(Product::name),
    TextColumn::new(Product::stock).summarize((Sum::new(), Average::new())),
))
```

The average leaves out records without a value.

Both need a number. If you add up a column that holds text, your code doesn't compile:

```rust,compile_fail
use halogen::table::{Sum, TextColumn};

use crate::models::Order;

fn main() {
    let _ = TextColumn::new(Order::number).summarize(Sum::new());
}
```

The compiler reports:

```text
error[E0277]: a stat or a trend can't add up a column of type `String`
```

Amounts in several currencies don't add up either. If a column shows [each record's own currency](text-column.md#text-formatting), the panel won't start with a sum, an average or a range on it. Summarize a column that holds the amounts in one currency instead, or [write your own summary](#writing-your-own-summary).

On a decimal column, such as a price, both are exact. The average has as many decimals as the prices, so 10.10 and 10.15 average 10.13.

## Showing a range or a count

To show the lowest and the highest value, use `Range`. To show how many records have a value, use `Count`. Here, the count tells your team how many orders have shipped:

```rs title="src/admin/resources/orders.rs" preview="Two orders above their range, Nov 14, 2026 to Nov 20, 2026, and a Count of 1 shipped order."
table.columns((
    TextColumn::new(Order::number),
    TextColumn::new(Order::placed_at)
        .date()
        .summarize(Range::new()),
    TextColumn::new(Order::shipped_at)
        .date()
        .summarize(Count::new()),
))
```

A range works on numbers, dates and text.

## Counting each icon

On an [icon column](icon-column.md), a count may show how many records have each icon. Add the `icons` method:

```rs title="src/admin/resources/orders.rs" preview="A Gift wrap column with a count beside each icon: one gift wrapped and one plain on this page, one and two in all."
table.columns((
    TextColumn::new(Order::number),
    IconColumn::new(Order::gift_wrap)
        .true_icon(Icon::Gift)
        .labels([(true, "Gift wrapped"), (false, "Plain")])
        .summarize(Count::new().icons()),
))
```

The column must list its icons by value, as this one does. If a function picks the icon for each record, the database can't count them.

An icon column takes one count and no other summary.

## Writing your own summary

You may show another result from the database, such as the number of different countries you ship to. Give `CustomSummary::new` a name and the calculation:

```rs title="src/admin/resources/orders.rs" preview="Orders to the United States and the United Kingdom above Countries, with 2 for This page and 3 for All orders."
table.columns((
    TextColumn::new(Order::number),
    TextColumn::new(Order::shipping_country).summarize(
        CustomSummary::<i64>::new(
            "countries",
            Order::shipping_country.count_distinct(),
        )
        .label("Countries"),
    ),
))
```

The type in brackets is the type of the result. A count is a whole number, so this one uses `i64`.

Your calculation runs in the same query as the other summaries.

The name starts with a lowercase letter and may also hold digits and underscores. If you don't set a label, Halogen makes one from the name.

This needs a table that reads from a model. A table with [custom data](custom-data.md) can't use it.

## Changing the label and number format

You may rename a summary using `label`. Numbers follow the panel's language, unless you pass a language tag such as `de-DE` to `locale`:

```rs title="src/admin/resources/products.rs" preview="A Stock column with its sum labelled Units, written as 1.246 and 1.366."
table.columns((
    TextColumn::new(Product::name),
    TextColumn::new(Product::stock)
        .summarize(Sum::new().label("Units").locale("de-DE")),
))
```

## Available methods

| Option | Method | Does |
|---|---|---|
| Summaries | `summarize` | Add one or more summaries to a column. |
| Total | `Sum` | Add up the values. |
| Average | `Average` | Find the mean of the values. |
| Range | `Range` | Show the lowest and highest value. |
| Count | `Count` | Count the records with a value. |
| Icons | `icons` | Split a count by the column's icons. |
| Your own | `CustomSummary::new` | Show the result of your own calculation. |

| Label | `label` | Change the text above the result. |
| Format | `locale` | Choose the language for numbers and dates. |
