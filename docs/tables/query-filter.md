---
title: QueryFilter (custom filters)
description: A table filter that runs a query method of your resource, as a checkbox, a switch, or a typed form whose validated input the method receives.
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

`QueryFilter` is a table filter that hands its question to a method of your resource, which narrows the list's query: a checkbox or a switch for a condition that is on or off, or a form of its own for a filter that needs values, such as a price range.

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

Before placing an order with the suppliers, an admin switches on "Low stock" and reads what to reorder. `QueryFilter::new("low_stock")` reads `filter[low_stock]`, and while it holds `1` or `true`, the list's query goes through the method marked `#[filter("low_stock")]`. The method receives the query, the user and the raw value, a [`FilterValue`](https://docs.rs/halogen/latest/halogen/table/enum.FilterValue.html), and returns the narrowed query. The filter is a checkbox with its label beside it, or a switch with `toggle()`, and its chip is its label.

**Binds to:** a method of the resource, `fn(Builder<Model>, &User, &FilterValue) -> Builder<Model>`, or with a form, `fn(Builder<Model>, &User, &Input) -> Builder<Model>`.

**Compiles only with its method.** `#[halogen::resource]` pairs each filter with its method by name, and spells out the method to add:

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

A `#[filter]` method that no filter applies fails the boot instead:

```text
ProductResource's `#[filter("low_stock")]` method applies no filter: add `QueryFilter::new("low_stock")` to `table()`
```

## Options

| Method | Takes | Does |
|---|---|---|
| [`toggle`](#toggle) | | Shows a switch rather than a checkbox |
| [`default`](#default) | | Turns the filter on while the URL sets no filter |
| [`schema`](#schema) | `FnOnce(Form<I>) -> Form<I>` | Asks for the filter's value with a form |
| [`indicators`](#indicators) | `Fn(&I) -> Vec<Indicator>` | The chips that say what a form's input keeps |

`QueryFilter` also takes `label` and `always_on` from the [filter options](filter-basics.md). Its constructor names it, so it has no `name`.

## On or off

### `toggle`

Shows a switch rather than a checkbox, which reads as a setting of the list. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.QueryFilter.html#method.toggle)

### `default`

Turns the filter on whenever the list's URL sets none of the table's filters, as when it first opens. The staff work through the orders still to ship, so the orders list opens on them, and turning the switch off shows every order:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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

A filter with a form has no on state, so `default()` on one panics as the panel builds the table, with "QueryFilter `…` has a form, which can't be on by default". [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.QueryFilter.html#method.default)

## A form of its own

### `schema`

A filter that needs more than on or off asks for its value with a form. `schema` builds the form over an input type that derives [`halogen::Input`](../forms/extra-inputs.md), as an action's modal does, with the same fields and the same rules. The form's fields go into the URL under the filter's name, as `filter[price][min]=20&filter[price][max]=100`.

The server checks the fields against their rules before the method runs, and the method receives the typed input, `&PriceRange` here, in place of a `FilterValue`. Values that break the rules don't filter at all: the list treats the filter as unset and leaves it out of what it reports as applied.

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
                .indicators(|range: &PriceRange| {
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

`form.columns(2)` sets the two fields side by side wherever the filter's place holds two columns of 14 rem, and one above the other in a narrow popover. Where the filters apply as they change, the list waits half a second after the user stops typing in the form before it filters. A form has no on state, so `schema` after `toggle()` or `default()` panics as the panel builds the table, with "QueryFilter `…` with a form is neither a toggle nor on by default". [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.QueryFilter.html#method.schema)

### `indicators`

Gives the chips that say what the form's input keeps, in place of the one chip that shows the filter's label. The closure receives the validated input and returns a list of [`Indicator`](https://docs.rs/halogen/latest/halogen/table/struct.Indicator.html)s, one chip each:

- `Indicator::new(label)` is a chip without a button, so the filter clears only through **Reset** or its form;
- `.removable()` gives the chip a button that clears the whole filter;
- `.removing(PriceRange::min)` gives the chip a button that empties one field of the form and keeps the others.

`indicators` reads the input of the form that `schema` builds, so it comes after `schema` and takes the same input type. Otherwise it panics as the panel builds the table, with "QueryFilter `…`'s indicators read the input of the form that `schema` builds first". [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.QueryFilter.html#method.indicators)

## Testing

`filter_named` sets a query filter by its name, with `true` to turn it on, or with an object of a form's fields:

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

A form's fields go as an object, `filter_named("price", json!({ "min": "20", "max": "100" }))`, and values that break the form's rules leave the list unfiltered, as they do in the browser. [Test tables](../testing/tables.md) covers the other helpers.

## See also

- Reference: [`TernaryFilter`](ternary-filter.md), whose `TernaryFilter::query` asks yes, no or either
- How-to: [Add inputs the record doesn't store](../forms/extra-inputs.md), the `Input` types a form collects
- Reference: [`QueryBuilder`](query-builder.md), for rules the user writes
- Testing: [Test tables](../testing/tables.md)
- [`QueryFilter` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.QueryFilter.html)
