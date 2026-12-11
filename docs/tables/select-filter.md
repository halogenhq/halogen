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
  - tables/filters
filament: SelectFilter
roadmap: [P49]
---

`SelectFilter` narrows a list by selected values or related records.

## Usage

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

The status control matches any selected status, while category selection matches the chosen related key. Multiple statuses use `filter[status][]=draft&filter[status][]=active`; a category uses `filter[category]=3`. Chips display the selected labels.

**Binds to:** text, numbers, enums and nullable forms supported by a form `Select`. [`SelectFilter::relationship`](#selectfilterrelationship) binds to a model relation and related text title.

**Compiles only on:** supported selectable types, with relationship title columns belonging to the related model.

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

| Method | Takes | Does |
|---|---|---|
| [`options`](#options-1) | `(value, label)` pairs | Sets the choices |
| [`enum_options`](#enum_options) | | Sets an enum's values as the choices |
| [`placeholder`](#placeholder) | `impl Into<String>` | Names the choice that keeps everything, "All" by default |
| [`multiple`](#multiple) | | Lets the user pick several choices |
| [`has_empty_option`](#has_empty_option) | | Adds a choice for the records without a value |
| [`empty_option_label`](#empty_option_label) | `impl Into<String>` | Names that choice, "None" by default |
| [`searchable`](#searchable) | | Adds a search field to the choices |
| [`default`](#default) | a value, or a list of values | Opens the list filtered |
| [`SelectFilter::relationship`](#selectfilterrelationship) | a relation and a title column | Offers the related records |
| [`preload`](#preload) | | Loads a searchable relationship filter's first records with the page |
| [`query_using`](#query_using) | `Fn(Builder<R>, &User) -> Builder<R>` | Narrows the related records offered |
| [`option_label_using`](#option_label_using) | `Fn(&R) -> impl Into<String>` | Labels each related record |

`SelectFilter` also accepts the shared [filter options](filter-basics.md).

## Choices

### `options`

Declares `(value, label)` choices in display order. Typed values follow the column's type. Once choices exist, unlisted URL values are ignored. Without choices, any decodable column value can apply.

Enums implementing `HasOptions` supply pairs through `OrderStatus::options()`.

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

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.options)

### `enum_options`

Uses the column enum's `HasOptions` values and labels, in variant order. This requires a column type implementing that trait.

```rust,ignore
SelectFilter::new(Product::status).enum_options().multiple()
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.enum_options)

### `placeholder`

Labels the unrestricted choice. The default is **All**.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.placeholder)

### `multiple`

Allows several choices and matches any selected value. Repeated or indexed URL keys are accepted. The trigger displays one selected label or a count.

This cannot combine with `has_empty_option`. Depending on call order, boot fails with "a select filter with an empty option can't be `multiple`" or "a `multiple` select filter can't have an empty option".

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.multiple)

### `has_empty_option`

Adds a choice for null values or an absent related record. The URL value is `__empty`. This can identify top-level categories whose parent is missing.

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

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.has_empty_option)

### `empty_option_label`

Names the empty-value choice, which defaults to **None**.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.empty_option_label)

### `searchable`

Adds search within the choices. Controls with eight or more options enable it automatically. Above 100 choices, the list renders visible rows as users scroll or navigate by keyboard. On phones, searchable choices open in a full-height sheet.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.searchable)

### `default`

Sets the initial choice when the URL supplies no table filters. Multiple filters take a collection of values. Defaults must serialize as scalar text, number or boolean values, or a list of them; unsupported shapes fail at boot.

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

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.default)

## SelectFilter::relationship

Offers related records through a declared relation, titled by a text column of the related model. The filter name defaults to the relation name.

Choices follow the related resource's query scope and `view_any` authorization. A missing related resource or denied access yields no choices. Soft-deleted related records are excluded.

Ordinary relationship filters load the first 50 title-ordered records. Larger sets search the server. Selected labels are resolved together in one query.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.relationship)

### `preload`

Includes the first 50 choices even when `searchable()` would otherwise wait for a server search before loading options.

```rust,standalone_crate
# use app::models::{Customer, Order};
# use halogen::table::SelectFilter;
# fn main() {
SelectFilter::relationship(Order::customer, Customer::name)
    .searchable()
    .preload();
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.preload)

### `query_using`

Narrows the related resource's already-scoped query with a closure receiving that query and the panel user. Choices retain title ordering. URL keys outside the narrowed set do not filter the list.

```rust,ignore {title="src/admin/resources/products.rs"}
SelectFilter::relationship(Product::category, Category::name)
    .label("Category")
    .query_using(|query: Builder<Category>, _user: &User| {
        query.filter(Category::parent_id.is_not_null())
    })
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.query_using)

### `option_label_using`

Computes each related choice's label, for example a customer name plus email. Search continues to match the title column.

```rust,ignore {title="src/admin/resources/orders.rs"}
SelectFilter::relationship(Order::customer, Customer::name)
    .searchable()
    .option_label_using(|customer: &Customer| format!("{} ({})", customer.name, customer.email))
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.option_label_using)

## Testing

Use `filter` for column options and `filter_relationship` for related record keys. [Test tables](../testing/tables.md) describes assertions on the resulting records.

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

- Reference: [Filter basics](filter-basics.md)
- Reference: [Relationship selects](../forms/relationship-select.md), whose options come from the same place
- Reference: [`TernaryFilter`](ternary-filter.md), for a yes-or-no question
- Testing: [Test tables](../testing/tables.md)
- [`SelectFilter` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html)
