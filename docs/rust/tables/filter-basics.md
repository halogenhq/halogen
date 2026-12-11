---
title: Filter basics
description: Configure shared filter labels, URL names, visibility in the filter form and default values.
type: reference
related:
  - tables
  - tables/filter-layout
  - tables/select-filter
  - testing/tables
prerequisites:
  - tables
filament: BaseFilter
---

Shared filter options identify a query restriction and control how its input appears.

## Usage

Declare a persistent status filter and a separate shipment filter on the orders table.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="Orders 10264 and 10265 under a Filters button that counts one active filter, and a Status: Pending, Processing chip beside Reset."}
# use app::*;
use halogen::HasOptions;
use halogen::form::{Form, TextInput};
use halogen::table::{DateFilter, SelectFilter, Table, TernaryFilter, TextColumn};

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
            .filters((
                SelectFilter::new(Order::status)
                    .options(OrderStatus::options())
                    .multiple()
                    .default([OrderStatus::Pending, OrderStatus::Processing])
                    .always_visible(),
                TernaryFilter::new(Order::shipped_at)
                    .name("shipped")
                    .label("Shipped"),
                DateFilter::new(Order::placed_at).label("Placed"),
            ))
    }
}
# fn main() {}
```

**Binds to:** The table’s model, through the concrete filter’s column, relation or query method.

**Compiles only on:** the filter’s table model; a column from another model fails the filter bound.

### Filter declarations [#tablefilters]

Pass a tuple of up to 32 mixed filters, or an array or vector of one type, to `Table::filters`. Repeated calls append. A filter for another model fails to compile. The name `tab` is reserved and rejected with the diagnostic below.

```text
error[E0277]: `TernaryFilter<Customer>` isn't a filter of a `Table<app::models::Order>`
  --> src/admin/resources/orders.rs:18:23
   |
18 |             .filters((TernaryFilter::new(Customer::phone),))
   |              -------  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ this filter isn't bound to a column of `app::models::Order`
   |              |
   |              required by a bound introduced by this call
   |
   = note: a table's filters take its own model's columns, as in `TernaryFilter::new(Post::published)` in a `Table<Post>`
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Label](#label) | `label` | words or a catalog key | The filter's label. |
| [Query name](#name) | `name` | `&'static str` | The key the filter reads from the URL. |
| [Persistent control](#always_visible) | `always_visible` | — | Keeps the filter on screen whatever the user does. |
| [Default value](#default) | `default` | the filter's value | Filters the list while the URL sets no filter. |

These options are shared by the family’s builders.

## Every filter's options

### Label

Give the control a literal label or an application catalog key. Without one, the stored column name becomes sentence case. Use an explicit label for generated relationship names.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.label)

### Query name [#name]

Set `name` to select the key inside `filter[name]`. The default comes from the column or relation. `QueryFilter` instead takes its name in the constructor. The name `tab` is reserved.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.name)

### Persistent control [#always_visible]

Call `always_visible()` for a filter users need in view. Once any filter declares it, other filters appear only while active or after **Add filter**.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.always_visible)

### Default value [#default]

Defaults apply only while the URL sets none of the table’s filters. Removing every chip explicitly suppresses defaults; **Reset** restores them. Ternary filters take a boolean, selects take choices, and on/off query filters use `default()`. Date, trash and query-builder filters have no default.

## Hidden columns take their filters

Withholding a model attribute also removes filters that query it, unless another visible column exposes the attribute. Query builders drop its constraints too. URL values cannot restore operations withheld from the user.

## Testing

Use `filter` for model columns, `filter_relationship` for related keys and `filter_named` for renamed or query filters. Assert both the matching rows and excluded rows under the user’s scope. [Test tables](../testing/tables.md) covers the helpers.

```rust,no_run,test_harness {title="tests/products.rs"}
use app::admin::resources::ProductResource;
use app::models::{Category, Product, ProductStatus, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_catalog_filters_by_status_and_category(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let audio = Category::factory().create().await?;
    let aria =
        create!(Product::factory() { category: &audio, status: ProductStatus::Active })
            .await?;
    let draft =
        create!(Product::factory() { category: &audio, status: ProductStatus::Draft })
            .await?;
    let elsewhere = Product::factory().create().await?;

    app.halogen()
        .filter(Product::status, ProductStatus::Active)
        .filter_relationship(Product::category, audio.id)
        .index::<ProductResource>()
        .acting_as(&staff)
        .await
        .assert_halogen()
        .resource::<ProductResource>()
        .assert_table_filter_exists("status")
        .assert_can_see_table_records([&aria.slug])
        .assert_can_not_see_table_records([&draft.slug, &elsewhere.slug]);
    Ok(())
}
```

## See also

- How-to: [Lay out filters](filter-layout.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
