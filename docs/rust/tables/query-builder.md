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
  - tables
filament: QueryBuilder
---

`QueryBuilder` lets users combine rules over the typed constraints exposed by your table.

## Usage

Expose only the product attributes that users need to combine. Rules within a group all apply; an **or** block accepts any group whose own rules all apply.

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

**Binds to:** Columns and relations of the table model. Each constraint has its own value bound, such as numeric columns for `NumberConstraint`.

**Compiles only on:** the table model and each constraint’s value bound. A number constraint on text fails at compilation.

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

| Option | Method | Takes | Does |
|---|---|---|---|
| [Allowed constraints](#constraints) | `constraints` | a tuple, array or `Vec` of constraints | What the rules may constrain. |
| [Rule limit](#max_rules) | `max_rules` | `u32`, 1 to 100 | Lowers the most rules. |
| [Nesting limit](#max_depth) | `max_depth` | `u32`, 1 to 5 | Lowers how deep "or" blocks nest. |

Also use the shared [filter options](filter-basics.md).

### Allowed constraints [#constraints]

Append allowed constraints with `constraints`. Tuples mix up to 16 constraint types; arrays and vectors hold one type. Duplicate constraint names panic while building the declaration.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.QueryBuilder.html#method.constraints)

### Rule limit [#max_rules]

Set `max_rules` between 1 and 100, including nested rules. The default is 100. Both the editor and server enforce the bound; values outside it panic with `a query builder takes from 1 to 100 rules`.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.QueryBuilder.html#method.max_rules)

### Nesting limit [#max_depth]

Set `max_depth` between 1 and 5. The top level counts as one, so a limit of one permits no **or** blocks. Out-of-range declarations panic with `a query builder nests from 1 to 5 levels`.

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

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.QueryBuilder.html#method.max_depth)

## Constraint types [#constraints-1]

Each constraint exposes only operations valid for its value type. Inverse operators express the opposite restriction. Supply `label` for a literal or catalog label; otherwise the field or relation name becomes sentence case. The constraint types below define the editor’s available fields.

### Text constraints [#textconstraint]

Expose contains, starts-with, ends-with and equality operations on text. Nullable text can also offer **is filled**. `operators` selects their order and subset. Empty operator sets and unsupported nullable operations fail at boot. Inputs are trimmed and bounded by the search-length limit.

```rust,standalone_crate
# use app::models::Customer;
# use halogen::table::{TextConstraint, TextOperator};
# fn main() {
// The customers of one company, by their email's domain.
TextConstraint::<Customer>::new(Customer::email)
    .operators([TextOperator::EndsWith, TextOperator::Equals]);
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextConstraint.html)

### Number constraints [#numberconstraint]

Expose equality and lower or upper numeric bounds. Select a subset with `NumberOperator`. Call `nullable()` to offer **is filled** for nullable numbers.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.NumberConstraint.html)

### Date constraints [#dateconstraint]

Expose day, month and year comparisons with `DateOperator`. Timestamp day boundaries follow the request’s time zone, as in [DateFilter](date-filter.md). Calendar and wall-time values retain their stored interpretation.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.DateConstraint.html)

### Boolean constraints [#booleanconstraint]

Expose a true comparison on a non-null boolean. Its inverse finds false values.

```rust,standalone_crate
# use app::models::Product;
# use halogen::table::BooleanConstraint;
# fn main() {
BooleanConstraint::<Product>::new(Product::featured).label("On the home page");
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.BooleanConstraint.html)

### Choice constraints [#selectconstraint]

Supply `(value, label)` pairs with `options` to allow membership comparisons. Unlisted values cannot become rules. `nullable()` offers **is filled**.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectConstraint.html)

### Relationship constraints [#relationshipconstraint]

Expose whether the declared relation contains any record. Its inverse identifies records with no related items, such as customers without orders.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.RelationshipConstraint.html)

## The rules in the URL

The URL encodes position-keyed rules beneath `filter[builder]`. An operator’s `.inverse` suffix selects its inverse. Unknown constraints, unsupported operators, malformed values or exceeded bounds discard the whole builder filter. Incomplete editor rules stay out of the URL. Constraints withheld from the user are removed before query construction.

```text
filter[builder][0][constraint]=total&filter[builder][0][operator]=is_min&filter[builder][0][value]=500
filter[builder][1][or][0][0][constraint]=status&filter[builder][1][or][0][0][operator]=is&filter[builder][1][or][0][0][value][]=cancelled
filter[builder][1][or][1][0][constraint]=shipped_at&filter[builder][1][or][1][0][operator]=is_filled.inverse
```

## Testing

Pass the position-keyed rule tree to `filter_named("builder", ..)`. Check inverse operations, mixed groups and rejection of a malformed whole tree. [Test tables](../testing/tables.md) covers these assertions.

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

- How-to: [Lay out filters](filter-layout.md)
- Reference: [Filter basics](filter-basics.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
