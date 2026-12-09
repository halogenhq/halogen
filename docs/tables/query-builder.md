---
title: QueryBuilder
description: Let users compose bounded rule trees from typed column and relationship constraints.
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

`QueryBuilder` lets users combine rules over the typed constraints you expose on a table.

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

Each rule selects a **Field**, **Condition** and, when needed, **Value**. Rules in a group all apply. An **or** block matches when any one of its groups matches every rule within that group.

**Binds to:** declared columns and relations of the table's model.

**Compiles only on:** types supported by each constraint, such as numeric columns for `NumberConstraint`.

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

`QueryBuilder` also accepts shared [filter options](filter-basics.md) except `default`. Its name defaults to `builder`, and its control spans the filter grid.

### `constraints`

Adds a tuple of up to 16 mixed constraints, or an array or `Vec` of one type. Repeated calls append constraints. Duplicate names panic with "QueryBuilder `builder` has two constraints named `…`".

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.QueryBuilder.html#method.constraints)

### `max_rules`

Sets a limit between 1 and 100 rules, counting nested rules. The default is 100. **Add rule** disables at the limit, and the server checks the same bound. Invalid declarations panic with "a query builder takes from 1 to 100 rules".

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.QueryBuilder.html#method.max_rules)

### `max_depth`

Sets a nesting limit between 1 and 5. Top-level rules count as depth 1; each **or** group's rules add a level. A limit of 1 disables **or** blocks. Invalid declarations panic with "a query builder nests from 1 to 5 levels".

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

Operators also offer inverses, such as **doesn't contain**, **is less than**, **is blank** and **has none**. Each constraint accepts `label` with text or a [catalog](../panels/languages.md) key. Without it, **Field** uses the column or relation name in sentence case.

| Constraint | Columns | Operators |
|---|---|---|
| [`TextConstraint`](#textconstraint) | `String`, `Option<String>` | contains, starts with, ends with, equals; is filled on a nullable column |
| [`NumberConstraint`](#numberconstraint) | integers, floats, `Decimal`, or an `Option` of one | is at least, is at most, equals; is filled with `nullable()` |
| [`DateConstraint`](#dateconstraint) | `Timestamp`, `civil::Date`, `civil::DateTime`, or an `Option` of one | is after, is before, is on, is in the month, is in the year; is filled on a nullable column |
| [`BooleanConstraint`](#booleanconstraint) | `bool` | is true |
| [`SelectConstraint`](#selectconstraint) | the columns a `Select` writes | is one of the options; is filled with `nullable()` |
| [`RelationshipConstraint`](#relationshipconstraint) | a relation | has any related record |

### `TextConstraint`

Compares text using the database's `LIKE` case behavior. Values are trimmed; empty values and values exceeding the search-length limit cannot apply. Use `operators` to select and order `TextOperator` variants. Empty operator sets and unsupported choices, such as `IsFilled` on non-null text, fail at boot.

```rust,standalone_crate
# use app::models::Customer;
# use halogen::table::{TextConstraint, TextOperator};
# fn main() {
// The customers of one company, by their email's domain.
TextConstraint::<Customer>::new(Customer::email)
    .operators([TextOperator::EndsWith, TextOperator::Equals]);
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextConstraint.html)

### `NumberConstraint`

Offers at-least, at-most and equality comparisons. Select operators with `NumberOperator`. Use `nullable()` to expose **is filled** for nullable numbers.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.NumberConstraint.html)

### `DateConstraint`

Compares days, months (`YYYY-MM`) and years (`YYYY`). Timestamp boundaries follow the request time zone, matching [`DateFilter`](date-filter.md#where-a-day-begins). Use `DateOperator` to restrict operators.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.DateConstraint.html)

### `BooleanConstraint`

Checks a non-null boolean for true, or false through the inverse operator.

```rust,standalone_crate
# use app::models::Product;
# use halogen::table::BooleanConstraint;
# fn main() {
BooleanConstraint::<Product>::new(Product::featured).label("On the home page");
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.BooleanConstraint.html)

### `SelectConstraint`

Matches one of the values declared by `options`, using `(value, label)` pairs such as `OrderStatus::options()`. Unlisted values cannot constrain the query. `nullable()` exposes **is filled**.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectConstraint.html)

### `RelationshipConstraint`

Checks whether the declared relation has any record. Its inverse finds records without related records, such as customers who have never ordered.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.RelationshipConstraint.html)

## The rules in the URL

Rules are nested under `filter[builder]` and keyed by position. The `.inverse` suffix selects an inverse operator. A [saved view](saved-views.md) can preserve the tree.

The server validates the entire tree. An unknown constraint, unsupported operator, invalid value or exceeded limit discards the whole builder filter. Incomplete rules remain in the editing control but stay out of the submitted URL until complete.

Constraints on withheld columns are removed for that user. An active builder displays its label as a chip.

```text
filter[builder][0][constraint]=total&filter[builder][0][operator]=is_min&filter[builder][0][value]=500
filter[builder][1][or][0][0][constraint]=status&filter[builder][1][or][0][0][operator]=is&filter[builder][1][or][0][0][value][]=cancelled
filter[builder][1][or][1][0][constraint]=shipped_at&filter[builder][1][or][1][0][operator]=is_filled.inverse
```

## Testing

Pass a position-keyed JSON tree through `filter_named("builder", ..)`. [Test tables](../testing/tables.md) covers assertions on the filtered records.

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

## See also

- How-to: [Lay out filters](filter-layout.md), where a builder spans the filters' width
- How-to: [Save and share views](saved-views.md), which keep a segment under a name
- Reference: [`DateFilter`](date-filter.md)
- Testing: [Test tables](../testing/tables.md)
- [`QueryBuilder` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.QueryBuilder.html)
