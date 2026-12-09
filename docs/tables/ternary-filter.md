---
title: TernaryFilter
description: Filter boolean values, nullable columns or query conditions with yes, no and unrestricted choices.
type: reference
related:
  - tables/filter-basics
  - tables/query-filter
  - tables/select-filter
  - testing/tables
prerequisites:
  - tables/filters
filament: TernaryFilter
---

`TernaryFilter` offers yes, no and unrestricted choices for a column or resource query method.

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TernaryFilter, TextColumn};

use crate::models::{Order, OrderPolicy};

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
            .filters((TernaryFilter::new(Order::shipped_at)
                .label("Shipped")
                .placeholder("Shipped or not")
                .true_label("Shipped")
                .false_label("Not shipped yet"),))
    }
}
# fn main() {}
```

The shipped filter asks whether `Order::shipped_at` holds a value. Its choices keep every order, shipped orders or orders awaiting shipment. An active chip describes the selected restriction.

The URL uses `1` or `true` for yes and `0` or `false` for no. Other values leave the filter unrestricted.

**Binds to:** `bool` and `Option<bool>` by their boolean value; other `Option<T>` columns by presence. On `Option<bool>`, no matches `false`, not null. [`TernaryFilter::query`](#ternaryfilterquery) delegates to a resource method.

**Compiles only on:** boolean or nullable columns.

<details>
<summary>A <code>TernaryFilter</code> on a text column</summary>

```text
error[E0277]: a ternary filter can't split a column of type `std::string::String`
  --> src/admin/resources/products.rs:18:42
   |
18 |             .filters((TernaryFilter::new(Product::sku),))
   |                       ------------------ ^^^^^^^^^^^^ this column is neither `bool` nor an `Option`
   |                       |
   |                       required by a bound introduced by this call
   |
   = help: the trait `Ternary` is not implemented for `std::string::String`
   = note: `TernaryFilter` takes a `bool` column, or an `Option<_>` column to filter on null
```

</details>

## Options

| Method | Takes | Does |
|---|---|---|
| [`placeholder`](#placeholder) | `impl Into<String>` | Names the choice that keeps everything, "All" by default |
| [`true_label`](#true_label) | `impl Into<String>` | Names the yes choice, "Yes" by default |
| [`false_label`](#false_label) | `impl Into<String>` | Names the no choice, "No" by default |
| [`default`](#default) | `bool` | Opens the list on the yes or the no records |
| [`TernaryFilter::query`](#ternaryfilterquery) | a name | Leaves the answer to a method of the resource |

`TernaryFilter` also accepts the shared [filter options](filter-basics.md).

## Choices

### `placeholder`

Labels the unrestricted choice. Its default text is **All**.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.placeholder)

### `true_label`

Labels the yes choice, which defaults to **Yes**. Its matching behavior follows the bound column's type.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.true_label)

### `false_label`

Labels the no choice, which defaults to **No**. Use wording suited to the question, such as **Without a phone** for an optional phone number.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.false_label)

### `default`

Applies yes with `default(true)` or no with `default(false)` when the URL sets none of the table's filters.

```rust,standalone_crate
# use app::models::Product;
# use halogen::table::TernaryFilter;
# fn main() {
TernaryFilter::<Product>::new(Product::featured)
    .label("On the home page")
    .default(true);
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.default)

## TernaryFilter::query

Names a method marked `#[ternary]` to implement a question such as whether a customer has orders. The method receives the query, user and `Option<bool>` choice, then returns the narrowed query.

It runs for every list query. `Some(true)` and `Some(false)` represent the two restrictions; `None` covers unrestricted or invalid input, and usually returns the query unchanged. Unpaired methods and declarations fail at boot.

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TernaryFilter, TextColumn};
use laravel::db::Builder;

use crate::models::{Customer, CustomerPolicy, User};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::name).required().max_length(255),))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table
            .columns((TextColumn::new(Customer::name).searchable(),))
            .filters((TernaryFilter::query("has_orders")
                .label("Has ordered")
                .true_label("Has ordered")
                .false_label("Never ordered"),))
    }

    /// "Has ordered": the customers with an order, or with no, those without any.
    #[ternary("has_orders")]
    fn has_orders(
        query: Builder<Customer>,
        _user: &User,
        value: Option<bool>,
    ) -> Builder<Customer> {
        match value {
            Some(true) => query.has(Customer::orders),
            Some(false) => query.doesnt_have(Customer::orders),
            None => query,
        }
    }
}
# fn main() {}
```

```text
CustomerResource can't apply `TernaryFilter::query("has_orders")`: add a `#[ternary("has_orders")]` method
CustomerResource's `#[ternary("has_orders")]` method applies nothing: add `TernaryFilter::query("has_orders")` to `table()`
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.query)

## Testing

Use `filter` for a typed column or `filter_named` for the query constructor. [Test tables](../testing/tables.md) covers response assertions.

```rust,no_run,test_harness {title="tests/customers.rs"}
use app::admin::resources::CustomerResource;
use app::models::{Customer, Order, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_list_finds_the_customers_who_never_ordered(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let buyer = Customer::factory().create().await?;
    create!(Order::factory() { customer: &buyer }).await?;
    let browser = Customer::factory().create().await?;

    app.halogen()
        .filter_named("has_orders", false)
        .index::<CustomerResource>()
        .acting_as(&staff)
        .await
        .assert_halogen()
        .assert_can_see_table_records([browser.id])
        .assert_can_not_see_table_records([buyer.id]);
    Ok(())
}
```

## See also

- Reference: [Filter basics](filter-basics.md)
- Reference: [`QueryFilter`](query-filter.md), for a condition that is on or off
- Reference: [`SelectFilter`](select-filter.md), for more than two answers
- Testing: [Test tables](../testing/tables.md)
- [`TernaryFilter` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html)
