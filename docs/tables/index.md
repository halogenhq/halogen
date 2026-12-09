---
title: Tables
description: Declare typed table columns and control how a resource lists, searches, sorts and filters its records.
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

A resource's List page displays the columns and controls declared in its `table` method. Typed columns describe the values; search, sorting, filters and pagination determine which records appear. The server applies the resource's authorization and query scope to each read.

```mermaid
flowchart LR
    Declaration["Resource table in Rust"] --> Schema["Authorized schema and records"]
    Query["URL query"] --> Schema
    Schema --> List["Rendered list"]
```

## A table in a resource

Shop's products list shows the product, its category, its price and its status:

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="Products under a search box and Filters and View buttons, each with its SKU under the name, Headphones, a dollar price and a green Active badge."}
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

`columns` accepts a tuple of up to 32 mixed column types, or an array or `Vec` of one type. Repeated calls add columns in declaration order.

## Columns are typed

Builders take model columns such as `Product::price`. Their methods follow the value's type: `money` takes a number, `date_time` a date or timestamp, and `searchable` text. Invalid combinations fail to compile. [What the compiler and the boot check catch](../core-concepts/type-safety.md) explains these checks.

## The server runs the query

The URL records the list's query, for example `/admin/orders?tab=pending&search=lena&sort=-placed_at&page=2`. Bookmarks and shared links carry that query. The server accepts the searches, sorts and filters the table declares.

A policy denial returns `403`. The resource's scope also limits search results, counts and tab badges. Columns withheld by `visible_when` leave the schema and records sent to that user, along with operations on those columns. [Authorization](../core-concepts/authorization.md) explains the policy checks.

The browser remembers a user's list query and column layout. [Saved views](saved-views.md) store named queries and layouts in your database.

## Why it works this way

Typed builders let Rust check column names and formatting before a request reaches the panel. The [renderer](../core-concepts/frontend.md) draws an Inertia page, so changing a page or sort can reload the records while keeping the schema. The URL makes the query available to navigation, bookmarks and shared links.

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
