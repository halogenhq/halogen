---
title: SelectFilter
description: Filter records by one or several options, including enum values and authorized related records.
type: reference
related:
  - tables/filter-basics
  - tables/ternary-filter
  - forms/relationship-select
  - testing/tables
prerequisites:
  - tables
filament: SelectFilter
roadmap: [P49]
---

`SelectFilter` keeps records matching selected options or related record keys.

## Usage

Offer product statuses and categories as independent restrictions. Multiple statuses match any selected value.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::HasOptions;
use halogen::form::{Form, TextInput};
use halogen::table::{SelectFilter, Table, TextColumn};

use crate::models::{Category, Product, ProductPolicy, ProductStatus};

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
            .filters((
                SelectFilter::new(Product::status)
                    .options(ProductStatus::options())
                    .multiple()
                    .placeholder("Any status"),
                SelectFilter::relationship(Product::category, Category::name)
                    .label("Category"),
            ))
    }
}
# fn main() {}
```

**Binds to:** Selectable scalar columns and nullable equivalents. A relationship title must be a text column of the related model.

**Compiles only on:** the selectable column types. A relationship title column must belong to its related model.

<details>
<summary>A relationship filter titled by another model's column</summary>

```text
error[E0277]: `laravel::model::Column<Customer, std::string::String>` isn't a column of `app::models::Category`
  --> src/admin/resources/products.rs:18:69
   |
18 |             .filters((SelectFilter::relationship(Product::category, Customer::name),))
   |                       --------------------------                    ^^^^^^^^^^^^^^ expected a column of `app::models::Category`
   |                       |
   |                       required by a bound introduced by this call
   |
   = help: the trait `ModelColumn<app::models::Category>` is not implemented for `laravel::model::Column<Customer, std::string::String>`
   = note: a relationship's column is a column of its related model, as in `TextColumn::relationship(Post::user, User::name)`
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Choices](#options-1) | `options` | `(value, label)` pairs | Sets the choices. |
| [Enum choices](#enum_options) | `enum_options` | — | Sets an enum's values as the choices. |
| [Empty value text](#placeholder) | `placeholder` | `impl Into<String>` | Names the choice that keeps everything, "All" by default. |
| [Multiple choices](#multiple) | `multiple` | — | Lets the user pick several choices. |
| [Empty choice](#has_empty_option) | `has_empty_option` | — | Adds a choice for the records without a value. |
| [Empty choice label](#empty_option_label) | `empty_option_label` | `impl Into<String>` | Names that choice, "None" by default. |
| [Search](#searchable) | `searchable` | — | Adds a search field to the choices. |
| [Default value](#default) | `default` | a value, or a list of values | Opens the list filtered. |
| [Relationship choices](#selectfilterrelationship) | `SelectFilter::relationship` | a relation and a title column | Offers the related records. |
| [Initial related choices](#preload) | `preload` | — | Loads a searchable relationship filter's first records with the page. |
| [Related choice scope](#query_with) | `query_with` | `Fn(Builder<R>, &User) -> Builder<R>` | Narrows the related records offered. |
| [Related choice labels](#option_label_with) | `option_label_with` | `Fn(&R) -> impl Into<String>` | Labels each related record. |

Also use the shared [filter options](filter-basics.md).

## Choices

### Choices [#options-1]

Set the `(value, label)` choices in display order. Once choices are declared, unlisted URL values are ignored. Without declared choices, any decodable column value can apply. An enum can supply pairs through `HasOptions::options()`.

```rust,standalone_crate
# use app::models::{Order, OrderStatus};
# use halogen::table::SelectFilter;
# fn main() {
SelectFilter::<Order>::new(Order::status).options([
    (OrderStatus::Pending, "Waiting for payment"),
    (OrderStatus::Processing, "Packing"),
]);
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.options)

### Enum choices [#enum_options]

Call `enum_options()` when the column’s enum implements `HasOptions`. Its variants and labels supply the choices in declaration order.

```rust,ignore
SelectFilter::new(Product::status).enum_options().multiple()
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.enum_options)

### Empty value text [#placeholder]

Name the unrestricted choice with `placeholder`. The translated default is **All**.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.placeholder)

### Multiple choices [#multiple]

Call `multiple()` to match any selected value, encoded with repeated `filter[name][]` keys. An empty-value choice cannot combine with it. The rejected combinations report ``a select filter with an empty option can't be `multiple` `` or ``a `multiple` select filter can't have an empty option``.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.multiple)

### Empty choice [#has_empty_option]

Call `has_empty_option()` to offer records without a value or relation. The URL encodes this choice as `__empty`. A multiple select cannot also offer it.

```rust,standalone_crate
# use app::models::Category;
# use halogen::table::SelectFilter;
# fn main() {
SelectFilter::relationship(Category::parent, Category::name)
    .label("Parent")
    .has_empty_option()
    .empty_option_label("Top level");
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.has_empty_option)

### Empty choice label [#empty_option_label]

Set the label of the empty-value choice with `empty_option_label`. It defaults to **None**.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.empty_option_label)

### Search [#searchable]

Call `searchable()` to filter available choices. Relationship choices search on the server and load no initial choices unless preloaded. Controls with eight or more choices also provide search; above 100 choices the list renders visible options as users navigate.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.searchable)

### Default value [#default]

Set an initial option, or a list for a multiple filter. It applies when the URL sets no table filters. Values must serialize as text, numbers, booleans or a list of them.

```rust,standalone_crate
# use app::models::{Order, OrderStatus};
# use halogen::HasOptions;
# use halogen::table::SelectFilter;
# fn main() {
SelectFilter::<Order>::new(Order::status)
    .options(OrderStatus::options())
    .multiple()
    .default([OrderStatus::Pending, OrderStatus::Processing]);
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.default)

## Relationship choices [#selectfilterrelationship]

Pass the relation and related text title as paths. Choices require a registered related resource and its `view_any` authorization; denial or an absent resource yields none. The resource scope applies and soft-deleted choices are excluded. The first 50 title-ordered records are loaded for ordinary filters; larger sets use server search and selected labels are resolved together.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.relationship)

### Initial related choices [#preload]

Call `preload()` to include the first 50 related choices on the initial page even when a searchable relationship control would otherwise load them on demand.

```rust,standalone_crate
# use app::models::{Customer, Order};
# use halogen::table::SelectFilter;
# fn main() {
SelectFilter::relationship(Order::customer, Customer::name)
    .searchable()
    .preload();
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.preload)

### Related choice scope [#query_with]

Use a typed closure to narrow the related resource’s scoped query for choices. The user is available to the closure. A key outside that narrowed set cannot filter the list.

```rust,ignore {title="src/admin/resources/products.rs"}
SelectFilter::relationship(Product::category, Category::name)
    .label("Category")
    .query_with(|query: Builder<Category>, _user: &User| {
        query.filter(Category::parent_id.is_not_null())
    })
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.query_with)

### Related choice labels [#option_label_with]

Use a typed related-record closure to produce a choice label, such as a customer’s name and email. Search still uses the declared title column.

```rust,ignore {title="src/admin/resources/orders.rs"}
SelectFilter::relationship(Order::customer, Customer::name)
    .searchable()
    .option_label_with(|customer: &Customer| format!("{} ({})", customer.name, customer.email))
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.option_label_with)

## Testing

Pass typed choices with `filter` or related keys with `filter_relationship`. Test that unavailable choices cannot widen the resource’s scope. [Test tables](../testing/tables.md) covers the response helpers.

```rust,no_run,test_harness {title="tests/products.rs"}
use app::admin::resources::ProductResource;
use app::models::{Category, Product, ProductStatus, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_catalog_lists_one_shelfs_drafts(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let audio = Category::factory().create().await?;
    let draft =
        create!(Product::factory() { category: &audio, status: ProductStatus::Draft })
            .await?;
    let active = create!(Product::factory() { category: &audio }).await?;

    app.halogen()
        .filter(Product::status, ProductStatus::Draft)
        .filter_relationship(Product::category, audio.id)
        .index::<ProductResource>()
        .acting_as(&staff)
        .await
        .assert_halogen()
        .assert_count_table_records(1)
        .assert_can_see_table_records([&draft.slug])
        .assert_can_not_see_table_records([&active.slug]);
    Ok(())
}
```

## See also

- How-to: [Lay out filters](filter-layout.md)
- Reference: [Filter basics](filter-basics.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
