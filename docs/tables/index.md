---
title: Tables
description: How a resource's list is declared in Rust over typed columns, and how its search, sorts, filters and pages run on the server under the policy.
type: concept
related:
  - tables/column-basics
  - tables/text-column
  - tables/search
  - tables/filters
  - resources/list-page
prerequisites:
  - core-concepts/authorization
filament: Table
---

A resource's List page shows the table that the resource's `table` method builds: its columns, and everything around them that finds and orders records, from the search box to the pager. You declare it once in Rust, and Halogen runs every query it implies on the server, for the user who asks.

## A table in a resource

The products list of Shop names each column by a typed model column, and the rest of the chain says what the user may do with it:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{SelectFilter, Table, TextColumn};
use halogen::{HasColor, HasOptions};

use crate::models::{Category, Product, ProductPolicy, ProductStatus};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required(),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table
            .columns((
                TextColumn::new(Product::name)
                    .description(Product::sku)
                    .sortable()
                    .searchable(),
                TextColumn::relationship(Product::category, Category::name)
                    .label("Category"),
                TextColumn::new(Product::price).money("USD").sortable(),
                TextColumn::new(Product::status)
                    .badge()
                    .labels(ProductStatus::options())
                    .colors(ProductStatus::colors()),
            ))
            .filters((
                SelectFilter::new(Product::status).options(ProductStatus::options()),
            ))
    }
}
# fn main() {}
```

`columns` takes a tuple of up to 32 columns of any kinds, or an array or a `Vec` of one kind, and each call adds its columns after those already there.

## Columns are typed

A column names `Product::price`, never the string `"price"`, so a renamed field breaks the build rather than the page. Its options exist only where the value's type suits them: `money("USD")` compiles on a number, `date_time()` on a timestamp or a date, `searchable()` on text, and `IconColumn::boolean()` on a `bool`. Anything else is a compile error that names the column's type. [What the compiler and the boot check catch](../core-concepts/type-safety.md) lists the rest of what's checked before the first request.

## The server runs the query

Search, sort, filters, tabs, groups and pages all run in the database, through the resource's query. The list's URL holds the whole query, as in `/admin/orders?tab=pending&search=lena&sort=-placed_at&page=2`, so a reload, a bookmark or a link a colleague sends opens the same records. The server reads only what the table declares, such as its sortable columns and its filters, and ignores every other parameter.

Every read goes through the resource's policy and its query scope. A user who may not list orders gets a `403`, a scope that narrows the records narrows the search, the counts and the tabs' badges too, and a column that `visible_when` hides from a user is gone from their page: its values never leave the server, and they can't search, sort or filter by it. [Authorization](../core-concepts/authorization.md) explains why every read checks the policy.

The browser keeps each user's last query of every list and the layout of its columns, so a list opened from the sidebar comes back as they left it. [Saved views](saved-views.md) keep a query and a layout under a name, in your database.

## Why it works this way

Filament builds a table from string column names and runs it in Livewire. Halogen keeps the same vocabulary, `TextColumn`, `sortable`, `searchable`, `SelectFilter`, but types every column by the model's field, so the options a column offers follow its value. The list is an Inertia page drawn by the [renderer](../core-concepts/frontend.md), so a change of sort or page reloads the records alone, and the query lives in the URL rather than in component state.

## See also

**Guides:**
[Search a table](search.md),
[Sort a table](sort.md),
[Paginate and count](pagination.md),
[Add tabs to a list](tabs.md),
[Group rows](grouping.md),
[Summarize columns](summaries.md),
[Edit records in the table](editable-cells.md),
[Let users reorder records](reordering.md),
[Lay out a table on every screen](layout.md),
[Design the empty state](empty-state.md),
[Save and share views](saved-views.md),
[Build a table over other data](client-side.md),
[Keep large tables fast](large-tables.md),
[Lay out filters](filter-layout.md),
[Test tables](../testing/tables.md).

**Reference:**
[Column basics](column-basics.md),
[`TextColumn`](text-column.md),
[Relationship and aggregate columns](relationship-columns.md),
[`IconColumn`](icon-column.md),
[`ImageColumn`](image-column.md),
[`ColorColumn`](color-column.md),
[`ToggleColumn`](toggle-column.md),
[`CheckboxColumn`](checkbox-column.md),
[`SelectColumn`](select-column.md),
[`TextInputColumn`](text-input-column.md),
[Filters](filters.md),
[Filter basics](filter-basics.md),
[`TernaryFilter`](ternary-filter.md),
[`SelectFilter`](select-filter.md),
[`DateFilter`](date-filter.md),
[`TrashedFilter`](trashed-filter.md),
[`QueryFilter`](query-filter.md),
[`QueryBuilder`](query-builder.md).
