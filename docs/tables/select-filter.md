---
title: SelectFilter
description: A table filter that keeps the records whose column equals the options picked, from a list, an enum or the records of a relation.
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

`SelectFilter` is a table filter that offers choices and keeps the records whose column equals the one picked, or one of several. [`SelectFilter::relationship`](#selectfilterrelationship) offers the records of a related model instead.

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

A user ticks Draft and Active to see the catalog that isn't archived, and picks Headphones to see one shelf. The status filter reads `filter[status][]=draft&filter[status][]=active`, decodes each value as the column's type, and keeps the products that match one of them. The category filter is named after the relation and reads the picked category's key, as `filter[category]=3`. While they apply, the chips read "Status: Draft, Active" and "Category: Headphones".

**Binds to:** the columns that a form's `Select` writes: text, a number, an enum, or an `Option` of one. `SelectFilter::relationship` binds to a relation and a text column of the related model.

**Compiles only on those,** and the title of a relationship filter must be a column of the related model:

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
| [`modify_query`](#modify_query) | `Fn(Builder<R>, &User) -> Builder<R>` | Narrows the related records offered |
| [`option_label`](#option_label) | `Fn(&R) -> impl Into<String>` | Labels each related record |

`SelectFilter` also takes every [filter option](filter-basics.md): `label`, `name` and `always_on`.

## Choices

### `options`

Sets the choices as `(value, label)` pairs, in the order the filter shows them. The values are the column's own type, so the status filter takes `ProductStatus` variants, and a pair of another type doesn't compile. Once the filter has options, only their values filter the list, and any other value in the URL is ignored. Without options, the filter takes any value of the column's type.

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

An enum that derives `HasOptions` gives its pairs with `OrderStatus::options()`. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.options)

### `enum_options`

Sets the choices to every value of the column's enum, in the order of its variants, each labelled by its `HasLabel`. It is `options(ProductStatus::options())` without naming the enum, and compiles only on a column whose type implements `HasOptions`.

```rust,ignore
SelectFilter::new(Product::status).enum_options().multiple()
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.enum_options)

### `placeholder`

Names the choice that keeps every record, "All" unless set. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.placeholder)

### `multiple`

Lets the user tick several choices, and keeps every record that matches one of them. The URL repeats the key, as `filter[status][]=draft&filter[status][]=active`, or numbers it, as `filter[status][0]=draft`. Each choice shows a checkbox, and the trigger names the choice picked, or counts them, as "2 selected".

`multiple` and `has_empty_option` exclude each other, since one list query can't ask for some values and for none at once. A filter with both panics as the panel builds the table, with "a select filter with an empty option can't be `multiple`" or "a `multiple` select filter can't have an empty option", whichever came second. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.multiple)

### `has_empty_option`

Adds a first choice that finds the records whose column is empty, or whose relation relates nothing. The URL names it `__empty`. A category's parent is `None` for a top-level shelf, so the categories list finds the top level this way:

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

Names the empty choice, "None" unless set. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.empty_option_label)

### `searchable`

Adds a search field at the top of the choices, which narrows them with each letter typed. A filter of eight choices or more has one without it. Past a hundred choices, the list draws only the rows in sight, whether the user scrolls or walks it with the arrow keys. On a phone, a searching filter opens in a sheet the height of the screen, which keeps the choices clear of the keyboard. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.searchable)

### `default`

Filters the list by a value whenever its URL sets none of the table's filters, as when the list first opens. A `multiple` filter takes a list. The staff open the orders list on the orders they still have to ship:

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

A value that isn't text, a number, a boolean or a list of them panics as the panel builds the table. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.default)

## SelectFilter::relationship

`SelectFilter::relationship(Product::category, Category::name)` picks related records rather than values. The first argument is a relation of the table's model, a `#[belongs_to]` or another relation the model declares, and the second a text column of the related model that titles each choice. The filter is named after the relation and keeps the records that the relation ties to the picked record.

The filter offers what the panel's resource for the related model shows the user: the records inside that resource's `query` scope, and none at all to a user whom its `view_any` refuses, or in a panel without such a resource. A related resource that soft-deletes its records leaves its trash out of the choices. The page brings the first 50 records in title order. When there are more, the filter searches the server as the user types, and shows those 50 until then. Once records are picked, the chip shows their titles, read in one query however many there are. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.relationship)

### `preload`

A `searchable()` relationship filter searches the server from the start, and its page brings no records at all, so a list of thousands of customers opens without reading one. `preload()` brings the first 50 with the page anyway, so the choices show before any search.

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

### `modify_query`

Narrows the related records that the filter offers. The closure takes the related model's query, inside its resource's scope, and the panel's user, and returns the narrowed query. The choices keep their order by title after any order it gives. The catalog's products sit on the shelves under a top-level department, so the category filter offers those shelves alone:

```rust,ignore {title="src/admin/resources/products.rs"}
SelectFilter::relationship(Product::category, Category::name)
    .label("Category")
    .modify_query(|query: Builder<Category>, _user: &User| {
        query.filter(Category::parent_id.is_not_null())
    })
```

A value in the URL outside the narrowed records doesn't filter the list. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.modify_query)

### `option_label`

Labels each related record with what the closure returns, in place of its title. Two customers may share a name, so the orders' customer filter shows each one's email beside it:

```rust,ignore {title="src/admin/resources/orders.rs"}
SelectFilter::relationship(Order::customer, Customer::name)
    .searchable()
    .option_label(|customer: &Customer| format!("{} ({})", customer.name, customer.email))
```

The search still looks in the title column. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html#method.option_label)

## Testing

`filter` sets a select filter by its typed column, and `filter_relationship` a relationship filter by the related record's key. Shop's products list has both:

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

[Test tables](../testing/tables.md) covers the other helpers.

## See also

- Reference: [Filter basics](filter-basics.md)
- Reference: [Relationship selects](../forms/relationship-select.md), whose options come from the same place
- Reference: [`TernaryFilter`](ternary-filter.md), for a yes-or-no question
- Testing: [Test tables](../testing/tables.md)
- [`SelectFilter` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectFilter.html)
