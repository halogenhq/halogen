---
title: QueryFilter (custom filters)
description: Narrow a table through a resource query method, using a boolean control or a validated typed form.
type: reference
related:
  - tables/filter-basics
  - tables/ternary-filter
  - forms/extra-inputs
  - testing/tables
prerequisites:
  - tables/filters
filament: Filter
---

`QueryFilter` runs a resource method to apply an on/off condition or values collected by a typed form.

## Usage

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{FilterValue, QueryFilter, Table, TextColumn};
use laravel::db::Builder;

use crate::models::{Product, ProductPolicy, User};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required().max_length(255),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table
            .columns((TextColumn::new(Product::name).searchable(),))
            .filters([QueryFilter::new("low_stock").label("Low stock").toggle()])
    }

    /// "Low stock": the products to reorder, below 10 units.
    #[filter("low_stock")]
    fn low_stock(
        query: Builder<Product>,
        _user: &User,
        _value: &FilterValue,
    ) -> Builder<Product> {
        query.filter(Product::stock.lt(10))
    }
}
# fn main() {}
```

The low-stock filter helps admins prepare supplier orders. `filter[low_stock]=1` or `true` activates the method marked `#[filter("low_stock")]`. The method receives the query, user and raw [`FilterValue`](https://docs.rs/halogen/latest/halogen/table/enum.FilterValue.html), then returns the narrowed query. Its chip uses the filter label.

**Binds to:** `fn(Builder<Model>, &User, &FilterValue) -> Builder<Model>`, or a method taking the form's typed `&Input`.

**Compiles only with:** a matching query method. A declaration without its method fails to compile; a marked method without a declaration fails at boot.

<details>
<summary>A <code>QueryFilter</code> without its method</summary>

```text
error: `QueryFilter::new("low_stock")` needs a method that applies it: `#[filter("low_stock")] fn low_stock(query: Builder<Product>, user: &User, value: &FilterValue) -> Builder<Product>`, or with a form, `input: &YourInput` in this `impl`
  --> src/admin/resources/products.rs:18:40
   |
18 |             .filters([QueryFilter::new("low_stock").label("Low stock").toggle()])
   |                                        ^^^^^^^^^^^
```

</details>

```text
ProductResource's `#[filter("low_stock")]` method applies no filter: add `QueryFilter::new("low_stock")` to `table()`
```

## Options

| Method | Takes | Does |
|---|---|---|
| [`toggle`](#toggle) | | Shows a switch rather than a checkbox |
| [`default`](#default) | | Turns the filter on while the URL sets no filter |
| [`schema`](#schema) | `FnOnce(Form<I>) -> Form<I>` | Asks for the filter's value with a form |
| [`indicators_with`](#indicators_with) | `Fn(&I) -> Vec<Indicator>` | The chips that say what a form's input keeps |

`QueryFilter` accepts `label` and `always_visible` from the shared [filter options](filter-basics.md). Its constructor determines its name.

## On or off

### `toggle`

Displays an on/off switch instead of the default checkbox.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.QueryFilter.html#method.toggle)

### `default`

Activates an on/off filter when the URL supplies no table filters. A form-backed filter cannot use it; boot fails with "QueryFilter `…` has a form, which can't be on by default".

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="Orders 10264 and 10265 under a Filters button that counts one active filter, and a To ship chip beside Reset."}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{FilterValue, QueryFilter, Table, TextColumn};
use laravel::db::Builder;

use crate::models::{Order, OrderPolicy, OrderStatus, User};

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
            .filters([QueryFilter::new("open").label("To ship").toggle().default()])
    }

    #[filter("open")]
    fn open(query: Builder<Order>, _user: &User, _value: &FilterValue) -> Builder<Order> {
        query.filter(Order::status.is_in([OrderStatus::Pending, OrderStatus::Processing]))
    }
}
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.QueryFilter.html#method.default)

## A form of its own

### `schema`

Builds a filter form over a type deriving [`halogen::Input`](../forms/extra-inputs.md). Fields use the same builders and rules as action input. Their values nest under the filter name, such as `filter[price][min]=20`.

Validation runs before the query method receives typed input. If validation fails, the entire filter is treated as unset and omitted from applied state.

Form columns fit the available container, keeping at least 14 rem each. Live forms apply 500 ms after typing stops. Combining a form with `toggle()` or `default()` fails at boot with "QueryFilter `…` with a form is neither a toggle nor on by default".

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::Input;
use halogen::form::{Form, TextInput};
use halogen::table::{Indicator, QueryFilter, Table, TextColumn};
use laravel::db::Builder;
use laravel::numeric::Decimal;
use serde::{Deserialize, Serialize};

use crate::models::{Product, ProductPolicy, User};

/// The cheapest and the dearest price a customer asked about, in dollars.
#[derive(Input, Serialize, Deserialize)]
pub struct PriceRange {
    pub min: Option<Decimal>,
    pub max: Option<Decimal>,
}

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required().max_length(255),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table
            .columns((TextColumn::new(Product::name).searchable(),))
            .filters([QueryFilter::new("price")
                .label("Price")
                .schema(|form: Form<PriceRange>| {
                    form.columns(2).components((
                        TextInput::new(PriceRange::min)
                            .label("From")
                            .prefix("$")
                            .min_value(0.0),
                        TextInput::new(PriceRange::max)
                            .label("To")
                            .prefix("$")
                            .min_value(0.0),
                    ))
                })
                .indicators_with(|range: &PriceRange| {
                    let mut chips = Vec::new();
                    if let Some(min) = &range.min {
                        chips.push(
                            Indicator::new(format!("From ${min}"))
                                .removing(PriceRange::min),
                        );
                    }
                    if let Some(max) = &range.max {
                        chips.push(
                            Indicator::new(format!("Up to ${max}"))
                                .removing(PriceRange::max),
                        );
                    }
                    chips
                })])
    }

    /// "Price": the products from `min` to `max` dollars, either bound left open.
    #[filter("price")]
    fn price(
        query: Builder<Product>,
        _user: &User,
        range: &PriceRange,
    ) -> Builder<Product> {
        let query = match range.min.clone() {
            Some(min) => query.filter(Product::price.ge(min)),
            None => query,
        };
        match range.max.clone() {
            Some(max) => query.filter(Product::price.le(max)),
            None => query,
        }
    }
}
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.QueryFilter.html#method.schema)

### `indicators_with`

Computes chips from validated form input, replacing the default label chip. Return [`Indicator`](https://docs.rs/halogen/latest/halogen/table/struct.Indicator.html) values:

- `Indicator::new(label)` displays a chip without a removal button.
- `removable()` clears the entire filter.
- `removing(PriceRange::min)` clears one field while retaining the others.

Call this after `schema` with the same input type. A mismatch fails at boot with "QueryFilter `…`'s indicators read the input of the form that `schema` builds first".

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.QueryFilter.html#method.indicators_with)

## Testing

Use `filter_named` with `true` for an on/off filter. For a form, pass an object such as `json!({ "min": "20", "max": "100" })`. Invalid form input leaves the query unfiltered. [Test tables](../testing/tables.md) describes the assertions.

```rust,no_run,test_harness {title="tests/products.rs"}
use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn low_stock_lists_the_products_to_reorder(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let short = create!(Product::factory() { stock: 3 }).await?;
    let stocked = create!(Product::factory() { stock: 40 }).await?;

    app.halogen()
        .filter_named("low_stock", true)
        .index::<ProductResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .assert_can_see_table_records([&short.slug])
        .assert_can_not_see_table_records([&stocked.slug]);
    Ok(())
}
```

## See also

- Reference: [`TernaryFilter`](ternary-filter.md), whose `TernaryFilter::query` asks yes, no or either
- How-to: [Add inputs the record doesn't store](../forms/extra-inputs.md), the `Input` types a form collects
- Reference: [`QueryBuilder`](query-builder.md), for rules the user writes
- Testing: [Test tables](../testing/tables.md)
- [`QueryFilter` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.QueryFilter.html)
