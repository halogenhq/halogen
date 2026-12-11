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
  - tables
filament: TernaryFilter
---

`TernaryFilter` narrows records with yes, no or unrestricted answers.

## Usage

Ask whether an order has a shipment timestamp and label the answers for that workflow.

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

**Binds to:** `bool` and `Option<bool>` compare boolean values; other `Option<T>` columns compare presence. A non-null text or number is rejected by the type bound.

**Compiles only on:** the boolean-or-nullable filter bound. Non-null text is rejected.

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

| Option | Method | Takes | Does |
|---|---|---|---|
| [Empty value text](#placeholder) | `placeholder` | `impl Into<String>` | Names the choice that keeps everything, "All" by default. |
| [Yes label](#true_label) | `true_label` | `impl Into<String>` | Names the yes choice, "Yes" by default. |
| [No label](#false_label) | `false_label` | `impl Into<String>` | Names the no choice, "No" by default. |
| [Default value](#default) | `default` | `bool` | Opens the list on the yes or the no records. |
| [Query condition](#ternaryfilterquery) | `TernaryFilter::query` | a name | Leaves the answer to a method of the resource. |

Also use the shared [filter options](filter-basics.md).

## Choices

### Empty value text [#placeholder]

Name the unrestricted answer with `placeholder`. The translated default is **All**.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.placeholder)

### Yes label [#true_label]

Set `true_label` to describe the yes branch in the domain’s terms. The default label is **Yes**.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.true_label)

### No label [#false_label]

Set `false_label` to describe the no branch, such as **Awaiting shipment**. The default label is **No**.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.false_label)

### Default value [#default]

Pass `true` or `false` to `default` to apply that branch when the URL sets none of the table’s filters. Boolean columns compare the stored value, including `Option<bool>`; other nullable columns compare presence.

```rust,standalone_crate
# use app::models::Product;
# use halogen::table::TernaryFilter;
# fn main() {
TernaryFilter::<Product>::new(Product::featured)
    .label("On the home page")
    .default(true);
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.default)

## Query condition [#ternaryfilterquery]

Name a `#[ternary]` resource method with `TernaryFilter::query`. The method receives the scoped query, user and `Option<bool>` on each list query. `Some(true)` and `Some(false)` select the branches; `None` covers unrestricted or invalid input. Return the unchanged query for that branch unless the domain requires another rule. Unpaired methods and declarations fail boot.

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

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.query)

## Testing

Use `filter` for a column question and `filter_named` for a named query question. Test both boolean branches and the unrestricted case, including nullable booleans. [Test tables](../testing/tables.md) covers query helpers.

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

- How-to: [Lay out filters](filter-layout.md)
- Reference: [Filter basics](filter-basics.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
