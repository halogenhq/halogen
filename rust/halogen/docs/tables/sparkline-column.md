# Sparkline Column

Draw how a record's numbers change over time as a small line in its row.

## Introduction

A count tells you how many orders a customer has placed, but not whether they still buy from you. A sparkline column draws their orders over time as a small line. Pass the relationship and its date to `SparklineColumn::trend`:

```rs title="src/admin/resources/customers.rs" preview="Customers beside a line of their orders per month: several peaks for Ethan Carter, and one at the end for Poppy Turner."
use halogen::form::{Form, TextInput};
use halogen::table::{SparklineColumn, Table, TextColumn};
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

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            TextColumn::new(Customer::name),
            SparklineColumn::trend(Customer::orders, Order::placed_at)
                .per(Interval::Month)
                .last(12)
                .label("Orders per month"),
        ))
    }
}
```

The line has no axes or numbers. If your team needs to read the values, use a [chart](../widgets/charts.md). A screen reader announces the lowest, the highest and the last value.

One query reads the orders of every customer on the page, so a long page doesn't mean a query for each row.

Your team can't sort or search by this column, and an [export](../resources/exporting.md) leaves it out.

The line includes every related record that isn't in the trash, even those the user may not view. In a panel with tenants, it also includes related records of other tenants. If that is private, [restrict the column](columns.md#restricting-access-to-a-column).

## Choosing the period

By default, the line has a point for each of the last 30 days. You may choose a longer step using `per` and the number of points using `last`. This line shows the last eight weeks:

```rs title="src/admin/resources/customers.rs" preview="An Orders per week column with three peaks for Ethan Carter and one at the end for Poppy Turner."
SparklineColumn::trend(Customer::orders, Order::placed_at)
    .per(Interval::Week)
    .last(8)
    .label("Orders per week"),
```

The last point is the current week, so it may still grow. A week without orders is 0. Weeks start on Monday, and every day, week, month or year starts at midnight in the [user's time zone](../panels/languages.md#time-zones).

## Adding up a value

By default, the line counts the related records. To draw what the customers spent instead, pass the order's total to `sum`:

```rs title="src/admin/resources/customers.rs" preview="A Spent per month column whose highest peak for Ethan Carter is the last month."
SparklineColumn::trend(Customer::orders, Order::placed_at)
    .sum(Order::total)
    .per(Interval::Month)
    .last(12)
    .label("Spent per month"),
```

You may use `avg`, `min` and `max` in the same way for the average, the smallest or the largest value.

A table may only hold one trend for the same relationship and date. For example, you can't show the orders per month and the amount per month side by side.

## Changing the color

The line has the primary color. You may choose another using the `color` method:

```rs title="src/admin/resources/customers.rs" preview="An Orders per month column with green lines."
SparklineColumn::trend(Customer::orders, Order::placed_at)
    .color(Color::Success)
    .per(Interval::Month)
    .last(12)
    .label("Orders per month"),
```

## Loading the numbers from elsewhere

The numbers may live in another service, such as the visits that your analytics count. You may ask once for the whole page using `SparklineColumn::loaded`:

```rs title="src/admin/resources/products.rs" preview="A Views column with a rising line for Aria Wireless Headphones and No visits yet for Pulse Sport Earbuds."
use std::collections::HashMap;

use halogen::table::{SparklineColumn, Table, TextColumn};
use laravel::http::client;

use crate::models::Product;

pub fn table(table: Table<Product>) -> Table<Product> {
    table.columns((
        TextColumn::new(Product::name),
        SparklineColumn::loaded("views", |product: &Product| product.id, daily_views)
            .placeholder("No visits yet"),
    ))
}

/// Asks the analytics service for the daily visits of `products`, in one request, and
/// returns its answers by key.
async fn daily_views(products: Vec<i64>) -> laravel::Result<HashMap<i64, Vec<f64>>> {
    let views = client::post("https://api.analytics.example/daily-views")
        .json(products)
        .ensure_successful()
        .await?
        .json()?;
    Ok(views)
}
```

This works like a [text column that loads its values](relationship-columns.md#textcolumnloaded). The first function returns the key of a record. The second receives every key on the page and returns a map from each key to its numbers, with the oldest first.

The rows appear before the numbers arrive. If a record is missing from the map, its cell shows the text you pass to `placeholder`.

Your function decides on the numbers, so methods such as `per` and `sum` don't apply here.

## Available methods

A sparkline column also has the [methods that columns share](columns.md), except for sorting and searching.

| Option | Method | Does |
|---|---|---|
| Related records | `SparklineColumn::trend` | Draw related records over time. |
| Period | `per`, `last` | Choose the step between two points and how many to draw. |
| Value | `count`, `sum`, `avg`, `min`, `max` | Count the records or work out a value from them. |
| Your own numbers | `SparklineColumn::loaded` | Load the numbers of a page in one call. |
| Color | `color` | Choose the color of the line. |
| Missing value | `placeholder` | Show text for a record without numbers. |
