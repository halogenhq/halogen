---
title: QueryBuilder
description: A table filter in which the user writes rules over typed constraints, joined by and with or groups, checked whole on the server.
type: reference
related:
  - tables/filter-basics
  - tables/filter-layout
  - tables/saved-views
  - testing/tables
prerequisites:
  - tables/filters
filament: QueryBuilder
---

`QueryBuilder` is a table filter in which the user writes the filter: rules that a record must all match, and "or" blocks of groups of rules, each over a constraint that you declare on a column or a relation of the model.

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::HasOptions;
use halogen::form::{Form, TextInput};
use halogen::table::{
    DateConstraint, NumberConstraint, QueryBuilder, RelationshipConstraint,
    SelectConstraint, Table, TextColumn, TextConstraint,
};

use crate::models::{Order, OrderPolicy, OrderStatus};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required().max_length(20),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((TextColumn::new(Order::number).searchable(),))
            .filters((QueryBuilder::new().label("Segment").constraints((
                TextConstraint::new(Order::shipping_country).label("Ships to"),
                NumberConstraint::new(Order::total),
                SelectConstraint::new(Order::status).options(OrderStatus::options()),
                DateConstraint::new(Order::placed_at).label("Placed"),
                DateConstraint::new(Order::shipped_at).label("Shipped"),
                RelationshipConstraint::new(Order::items),
            )),))
    }
}
# fn main() {}
```

Before the year's sales report, an admin segments the orders: "Total is at least 500" and "Ships to equals Germany", then an "or" block of two groups, "Status is Cancelled" or "Shipped is blank". Each rule picks a constraint under **Field**, an operator under **Condition**, and a value under **Value** for the operators that read one. A record matches an "or" block when it matches every rule of at least one of its groups.

**Binds to:** the columns and relations of the table's model, through its constraints. Each constraint offers the operators that its column's type can compare.

**Compiles only on columns its operators compare.**

<details>
<summary>A <code>NumberConstraint</code> on a text column</summary>

```text
error[E0277]: a number modifier or constraint can't apply to a column of type `std::string::String`
  --> src/admin/resources/orders.rs:18:78
   |
18 |             .filters((QueryBuilder::new().constraints((NumberConstraint::new(Order::number),)),))
   |                                                        --------------------- ^^^^^^^^^^^^^ this column isn't a number
   |                                                        |
   |                                                        required by a bound introduced by this call
   |
   = help: the trait `halogen::Numeric` is not implemented for `std::string::String`
   = note: `min_value`, `max_value`, `step` and `NumberConstraint::new` take an integer, `f32`, `f64` or `Decimal` column, or an `Option` of one; `numeric()` and `integer()` check that text reads as a number
```

</details>

## Options

| Method | Takes | Does |
|---|---|---|
| [`constraints`](#constraints) | a tuple, array or `Vec` of constraints | What the rules may constrain |
| [`max_rules`](#max_rules) | `u32`, 1 to 100 | Lowers the most rules |
| [`max_depth`](#max_depth) | `u32`, 1 to 5 | Lowers how deep "or" blocks nest |

`QueryBuilder` also takes every [filter option](filter-basics.md) but `default`. It is named `builder` unless `name` says otherwise, and it spans the filters' grid's whole width.

### `constraints`

Supplies the constraints, a tuple of up to 16 of mixed types, or an array or a `Vec` of one type. Calls add up. Two constraints with one name panic as the panel builds the table, with "QueryBuilder `builder` has two constraints named `…`". [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.QueryBuilder.html#method.constraints)

### `max_rules`

A builder holds up to 100 rules, the rules inside "or" blocks included. `max_rules` sets a lower limit. The **Add rule** buttons switch off once the rules run out, with the limit beside them, as "At most 10 rules", and the server enforces the same limit. A limit of 0 or above 100 panics, with "a query builder takes from 1 to 100 rules". [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.QueryBuilder.html#method.max_rules)

### `max_depth`

A builder nests up to five levels, its top-level rules being the first and each "or" block's groups one deeper. `max_depth` sets a lower limit, and a depth of 1 offers no "or" block at all. The builder offers "or" blocks only where they may nest. A depth of 0 or above 5 panics, with "a query builder nests from 1 to 5 levels".

```rust,standalone_crate
# use app::models::{Order, OrderStatus};
# use halogen::HasOptions;
# use halogen::table::{QueryBuilder, SelectConstraint};
# fn main() {
QueryBuilder::<Order>::new()
    .constraints((
        SelectConstraint::new(Order::status).options(OrderStatus::options()),
    ))
    .max_rules(10)
    .max_depth(2);
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.QueryBuilder.html#method.max_depth)

## Constraints

| Constraint | Columns | Operators |
|---|---|---|
| [`TextConstraint`](#textconstraint) | `String`, `Option<String>` | contains, starts with, ends with, equals; is filled on a nullable column |
| [`NumberConstraint`](#numberconstraint) | integers, floats, `Decimal`, or an `Option` of one | is at least, is at most, equals; is filled with `nullable()` |
| [`DateConstraint`](#dateconstraint) | `Timestamp`, `civil::Date`, `civil::DateTime`, or an `Option` of one | is after, is before, is on, is in the month, is in the year; is filled on a nullable column |
| [`BooleanConstraint`](#booleanconstraint) | `bool` | is true |
| [`SelectConstraint`](#selectconstraint) | the columns a `Select` writes | is one of the options; is filled with `nullable()` |
| [`RelationshipConstraint`](#relationshipconstraint) | a relation | has any related record |

Each operator comes with its inverse, which keeps the records the operator rejects: "doesn't contain", "is less than", "isn't after", "is false", "isn't", "is blank", "has none".

Every constraint takes `label`, which names it under **Field** in words or a key of your [catalog](../panels/languages.md). Without it, the constraint is called by its column's or relation's name in sentence case, as "Shipping country".

### `TextConstraint`

Compares text, ignoring case as the database's `like` does. A value is trimmed, and an empty one, or one longer than a search may be, doesn't filter. `operators` narrows the operators to those listed, in that order, typed as `TextOperator`:

```rust,standalone_crate
# use app::models::Customer;
# use halogen::table::{TextConstraint, TextOperator};
# fn main() {
// The customers of one company, by their email's domain.
TextConstraint::<Customer>::new(Customer::email)
    .operators([TextOperator::EndsWith, TextOperator::Equals]);
# }
```

An empty list panics, and so does an operator that the column can't take, such as `TextOperator::IsFilled` on a column that never holds null. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextConstraint.html)

### `NumberConstraint`

Compares numbers: at least, at most, equals. `operators` takes `NumberOperator`s. A nullable number column offers "is filled" only with `nullable()`, since a number constraint can't tell from its type alone. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.NumberConstraint.html)

### `DateConstraint`

Compares days: after a day, before a day, on a day, in a month as `YYYY-MM`, in a year as `YYYY`. A `Timestamp` column's days are those of the request's time zone, as a [`DateFilter`](date-filter.md#where-a-day-begins) reads them. `operators` takes `DateOperator`s. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.DateConstraint.html)

### `BooleanConstraint`

Asks whether a `bool` column is true, or with its inverse, false.

```rust,standalone_crate
# use app::models::Product;
# use halogen::table::BooleanConstraint;
# fn main() {
BooleanConstraint::<Product>::new(Product::featured).label("On the home page");
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.BooleanConstraint.html)

### `SelectConstraint`

Keeps the records whose column holds one of the chosen options, which `options` sets as `(value, label)` pairs, as an enum's `OrderStatus::options()` gives them. Only those values constrain the list. `nullable()` adds "is filled". [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectConstraint.html)

### `RelationshipConstraint`

Asks whether the record has any related record through a relation of the model, or with its inverse, none: the customers who never ordered are `RelationshipConstraint::new(Customer::orders)` with "has none". [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.RelationshipConstraint.html)

## The rules in the URL

A builder's rules go into `filter[builder]`, each keyed by its position, so a segment can be bookmarked or shared like any filtered list, and a [saved view](saved-views.md) keeps it:

```text
filter[builder][0][constraint]=total&filter[builder][0][operator]=is_min&filter[builder][0][value]=500
filter[builder][1][or][0][0][constraint]=status&filter[builder][1][or][0][0][operator]=is&filter[builder][1][or][0][0][value][]=cancelled
filter[builder][1][or][1][0][constraint]=shipped_at&filter[builder][1][or][1][0][operator]=is_filled.inverse
```

The `.inverse` suffix marks an inverse operator. The server takes the tree whole or not at all: when a rule names a constraint or an operator that the builder lacks, carries a value its operator can't read, or the tree exceeds the limits, the builder doesn't filter the list, and no part of the tree reaches the database. A rule still being written, whose operator waits for a value, stays on screen and out of the URL until it can filter.

A constraint on a column that the user may not see leaves the builder for that user, so its rules can't probe the column's values. The chip of a builder in effect shows its label.

## Testing

`filter_named` sets the builder's rules by its name, `builder`, as a JSON tree keyed by position:

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_segment_keeps_the_orders_not_shipped(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let waiting = Order::factory().create().await?;
    let shipped =
        create!(Order::factory() { shipped_at: Some(laravel::now().timestamp()) })
            .await?;

    app.halogen()
        .filter_named(
            "builder",
            json!({
                "0": { "constraint": "shipped_at", "operator": "is_filled.inverse" },
            }),
        )
        .index::<OrderResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .assert_can_see_table_records([&waiting.number])
        .assert_can_not_see_table_records([&shipped.number]);
    Ok(())
}
```

[Test tables](../testing/tables.md) covers the other helpers.

## See also

- How-to: [Lay out filters](filter-layout.md), where a builder spans the filters' width
- How-to: [Save and share views](saved-views.md), which keep a segment under a name
- Reference: [`DateFilter`](date-filter.md)
- Testing: [Test tables](../testing/tables.md)
- [`QueryBuilder` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.QueryBuilder.html)
