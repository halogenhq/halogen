---
title: TernaryFilter
description: A table filter that asks a yes-or-no question about a boolean or a nullable column, or a condition of your own, and lets the user leave it open.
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

`TernaryFilter` is a table filter that asks a yes-or-no question, which the user may also leave open: "Featured?", "Shipped?", "Has ordered?".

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

The filter offers three choices: "Shipped or not", which keeps every order, then "Shipped" and "Not shipped yet". `Order::shipped_at` is an `Option<Timestamp>`, so the question is whether it holds a value: yes keeps the orders that have a shipping time, and no those that don't. The chip above the list reads "Shipped: Not shipped yet" while the filter applies.

In the URL, `filter[shipped_at]=1` or `true` stands for yes and `0` or `false` for no. Any other value leaves the list unfiltered by it.

**Binds to:** `bool`, on its value; `Option<bool>`, on its value, so no finds `false` rather than null; any other `Option<T>`, on whether it holds a value. [`TernaryFilter::query`](#ternaryfilterquery) binds to a method of the resource instead.

**Compiles only on those columns.**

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

`TernaryFilter` also takes every [filter option](filter-basics.md): `label`, `name` and `always_on`.

## Choices

### `placeholder`

Names the choice that leaves the question open and keeps every record. It reads "All" unless set. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.placeholder)

### `true_label`

Names the choice that keeps the `true` records, or those with a value. It reads "Yes" unless set. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.true_label)

### `false_label`

Names the choice that keeps the `false` records, or those without a value. It reads "No" unless set. Words that fit the question read better than yes and no: "With a phone" and "Without a phone" for a customer's phone. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.false_label)

### `default`

Opens the list on the yes records with `default(true)`, or on the no records with `default(false)`, whenever its URL sets none of the table's filters. The products list opens on the featured products this way, which is what the store's home page shows:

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

Some questions reach beyond a column, such as whether a customer has ever ordered, which only the customer's orders know. `TernaryFilter::query("has_orders")` reads `filter[has_orders]` and leaves the answer to the resource's method marked `#[ternary("has_orders")]`:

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

The method receives the list's query, the user and the choice as an `Option<bool>`: `Some(true)` for yes, `Some(false)` for no, and `None` while the question is open or the URL holds a value that is neither. It returns the narrowed query. It runs on every list query, so its `None` arm says what the open question keeps, usually every record.

`#[halogen::resource]` pairs the filters with their methods, and the panel refuses to boot when one lacks the other:

```text
CustomerResource can't apply `TernaryFilter::query("has_orders")`: add a `#[ternary("has_orders")]` method
CustomerResource's `#[ternary("has_orders")]` method applies nothing: add `TernaryFilter::query("has_orders")` to `table()`
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.query)

## Testing

`filter` sets the filter by its typed column, and `filter_named` sets one by name, as a `TernaryFilter::query` needs:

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

[Test tables](../testing/tables.md) covers the other helpers.

## See also

- Reference: [Filter basics](filter-basics.md)
- Reference: [`QueryFilter`](query-filter.md), for a condition that is on or off
- Reference: [`SelectFilter`](select-filter.md), for more than two answers
- Testing: [Test tables](../testing/tables.md)
- [`TernaryFilter` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html)
