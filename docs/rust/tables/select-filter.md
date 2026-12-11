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
---

`SelectFilter` keeps the records whose column holds one of the chosen options, or whose relation relates one of the chosen records.

## Usage

Offer product statuses and categories as independent restrictions. Several statuses match any of the chosen values.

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

**Binds to:** the columns that a form's `Select` writes, and their nullable equivalents. A relationship's title is a text column of the related model.

**Compiles only on:** those column types. A relationship's title column belongs to its related model, and `enum_options` needs a column whose type implements `HasOptions`.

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

Set the `(value, label)` choices in display order, each value one of the column's: an enum's variant, a number or text. Once choices are declared, the list ignores any other value in the URL. Without declared choices, any value that decodes as the column's type filters the list. An enum supplies its pairs through `HasOptions::options()`.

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

The panel fails to boot on a value that isn't one of the column's, with ``the option `{value}` of the `{name}` filter isn't a value of its column``, and on a value that serializes to neither text nor a number.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.options)

### Enum choices [#enum_options]

Call `enum_options()` when the column's type implements `HasOptions`, as an enum, or an `Option` of one, does. Its values supply the choices in declaration order, each labelled by its `HasLabel`.

```rust,standalone_crate
# use app::models::Product;
# use halogen::table::SelectFilter;
# fn main() {
SelectFilter::<Product>::new(Product::status).enum_options().multiple();
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.enum_options)

### Empty value text [#placeholder]

Name the unrestricted choice with `placeholder`. The translated default is **All**.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.placeholder)

### Multiple choices [#multiple]

Call `multiple()` to match any selected value, encoded with repeated `filter[name][]` keys. An empty-value choice can't combine with it. The rejected combinations report ``a select filter with an empty option can't be `multiple` `` or ``a `multiple` select filter can't have an empty option``.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.multiple)

### Empty choice [#has_empty_option]

Call `has_empty_option()` to offer the records without a value or a related record. The URL encodes this choice as `__empty`. A multiple select can't also offer it.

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

Call `searchable()` to search the choices. A relationship filter searches its related records on the server, and loads none with the page unless it preloads them. A control of eight or more choices offers a search too, and past 100 choices it renders the visible ones as the user moves through them.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.searchable)

### Default value [#default]

Set an initial option, or a list for a multiple filter. It applies while the URL sets none of the table's filters. A value serializes as text, a number, a boolean or a list of them.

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

Pass the relation and the related model's text title as paths. The filter offers the related records only through the related model's resource in the panel, to the users whom it lets `view_any`, and from its query scope, which leaves out the soft-deleted records; without that resource, or without that permission, it offers none. The page carries the first 50 records, ordered by title. A filter of more searches them on the server as the user types, and labels the chosen ones in one query.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.relationship)

### Initial related choices [#preload]

Call `preload()` to put the first 50 related records on the page, where a searchable relationship filter loads them as the user types.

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

Narrow the related records with a closure that takes their query, in the related resource's scope, and the panel's user. The filter's search, its first records and the labels of the chosen ones all come from the narrowed query. A key of a record that the closure leaves out matches no record, so a hand-written URL can't reach past the choices.

```rust,standalone_crate
# use app::models::{Category, Product, User};
# use halogen::table::SelectFilter;
# fn main() {
SelectFilter::relationship(Product::category, Category::name)
    .label("Shelf")
    .query_with(|query, _user: &User| query.filter(Category::parent_id.is_not_null()));
# }
```

A closure that takes another user type than the panel's answers `500`.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.query_with)

### Related choice labels [#option_label_with]

Label each related record with a closure over it, such as a customer's name and email. The search still looks in the title column, which orders the records too.

```rust,standalone_crate
# use app::models::{Customer, Order};
# use halogen::table::SelectFilter;
# fn main() {
SelectFilter::relationship(Order::customer, Customer::name)
    .searchable()
    .option_label_with(|customer: &Customer| format!("{} ({})", customer.name, customer.email));
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.option_label_with)

## Testing

Pass typed choices with `filter`, and related keys with `filter_relationship`. Test that a choice the user isn't offered can't widen the resource's scope. [Test tables](../testing/tables.md) covers the response helpers.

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
