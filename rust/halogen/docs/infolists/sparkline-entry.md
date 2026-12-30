# Sparkline Entry

Draw how a record's numbers change over time as a small line on its page.

## Introduction

A sparkline entry draws a small line of how something changes over time. For example, a customer's page may show whether they order more or less often than before. Pass the relationship and its date to `SparklineEntry::trend`:

```rs title="src/admin/resources/customers.rs" preview="Orders per month above a line with several peaks."
use halogen::entries::{Infolist, SparklineEntry};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::widgets::Interval;

use crate::models::{Customer, CustomerPolicy, Order};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl halogen::ResourceHooks for CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([TextInput::new(Customer::name).required()])
    }

    fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
        infolist.components([SparklineEntry::trend(
            Customer::orders,
            Order::placed_at,
        )
        .per(Interval::Month)
        .last(12)
        .label("Orders per month")])
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns([TextColumn::new(Customer::name)])
    }
}
```

The line has no axes or numbers. If your team needs to read the values, use a [chart](../widgets/charts.md). A screen reader announces the lowest, the highest and the last value.

Halogen makes the default label from the names of the relationship and the date, so you'll usually want to write your own using `label`.

Write the relationship as a path, such as `Customer::orders`, inside the resource's own `infolist` method. The resource reads the relationship's name from there.

If the panel has a resource for the related records, the line only counts those the user may see. Someone who can't list them sees the entry's [placeholder](entries.md#explaining-a-value).

This entry only works in an infolist, because a form doesn't load related records. To draw a line in each row of a list, use a [sparkline column](../tables/sparkline-column.md).

## Choosing the period

By default, the line has a point for each of the last 30 days:

```rs title="src/admin/resources/customers.rs" preview="Orders in the last 30 days above a flat line with one peak in the middle."
SparklineEntry::trend(Customer::orders, Order::placed_at)
    .label("Orders in the last 30 days"),
```

If your customers order less often, a day is too short to show a pattern. You may choose a longer step using `per` and the number of points using `last`. The first example on this page draws 12 months, so it covers a year. A point may also stand for a minute, an hour, a week or a year.

The last point is the current day or month, so it may still grow. A period without orders is 0. Weeks start on Monday, and every day, week, month or year starts at midnight in the [user's time zone](../panels/languages.md#time-zones).

## Adding up a value

By default, the line counts the related records. To draw what the customer spent instead, pass the order's total to `sum`:

```rs title="src/admin/resources/customers.rs" preview="Spent per month above a line that ends at its highest peak."
SparklineEntry::trend(Customer::orders, Order::placed_at)
    .sum(Order::total)
    .per(Interval::Month)
    .last(12)
    .label("Spent per month"),
```

You may use `avg`, `min` and `max` in the same way for the average, the smallest or the largest value. The column must hold numbers.

An infolist may only hold one trend for the same relationship and date. For example, you can't show the orders per month and the amount per month side by side.

## Changing the color

The line has the primary color. You may choose another using the `color` method:

```rs title="src/admin/resources/customers.rs" preview="Orders per month above a green line."
SparklineEntry::trend(Customer::orders, Order::placed_at)
    .per(Interval::Month)
    .last(12)
    .color(Color::Success)
    .label("Orders per month"),
```

## Loading the numbers from another service

If the numbers live somewhere else, use `SparklineEntry::loaded`. Give the entry a name, a function that returns the key to look up and a function that loads the numbers. Here, an analytics service counts the visits to each product:

```rs title="src/admin/resources/products.rs" preview="Visits a day above a line that rises and falls every week."
use std::collections::HashMap;

use halogen::entries::{Infolist, SparklineEntry};
use laravel::http::client;

use crate::models::Product;

pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components([SparklineEntry::loaded(
        "views",
        |product: &Product| product.id,
        daily_views,
    )
    .label("Visits a day")
    .placeholder("No visits yet")])
}

async fn daily_views(products: Vec<i64>) -> laravel::Result<HashMap<i64, Vec<f64>>> {
    let answers = client::post("https://analytics.example/daily-views")
        .json(products)
        .ensure_successful()
        .await?
        .json()?;
    Ok(answers)
}
```

The second function, `daily_views`, receives a list of keys and returns the numbers for each, with the oldest first. You may share it with a [sparkline column](../tables/sparkline-column.md#loading-the-numbers-from-elsewhere), which asks for a whole page at once. On the View page, the list holds one key.

If the answer leaves the key out, the entry shows its `placeholder`.

Your function decides on the numbers, so `per`, `last` and `sum` aren't available here.

## Available methods

A sparkline entry also has the [methods that entries share](entries.md).

| Option | Method | Does |
|---|---|---|
| Related records | `SparklineEntry::trend` | Draw related records over time. |
| Period | `per`, `last` | Choose the step between two points and how many to draw. |
| Value | `count`, `sum`, `avg`, `min`, `max` | Count the records or work out a value from them. |
| Your own numbers | `SparklineEntry::loaded` | Load the numbers by key. |
| Color | `color` | Choose the color of the line. |
