---
title: Tables, queries and filters
description: Choose typed columns and server queries for lists that staff can search, sort, filter and paginate.
type: explanation
related:
  - tables/column-basics
  - tables/text-column
  - tables/search
  - resources/list-page
prerequisites:
  - concepts/authorization
filament: Table
---

A table presents a resource’s records as typed columns. Search, sort, filters, tabs and pagination choose which records the panel user receives. Start with the query behavior your team needs, then choose how to display each value.

```mermaid
flowchart LR
    Declaration["Resource table in Rust"] --> Schema["Authorized schema and records"]
    Query["URL query"] --> Schema
    Schema --> List["Rendered list"]
```

## A table in a resource

Declare columns in the resource’s `table` method. This product list shows identifying text, a related category, a price and a status filter.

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

Tuples mix up to 32 column types; arrays and vectors hold one type. Repeated `columns` and `filters` calls append declarations.

## Query and access

The server applies the resource’s policy and query scope to list reads. That scope also bounds counts and badges. Denied access returns `403`. Column policy abilities withhold schema, values and query operations before serialization.

Each filter accepts at most 1,000 values and at most 16 nested key levels. Only declared filters with usable values apply. Removing every chip suppresses defaults; **Reset** restores them and clears searches.

Search, sort and filter state lives in the URL. Filters narrow the same query and display removable indicators above the results. For example, `?search=headphones&sort=-price&filter[status]=active` describes a shareable list state.

Use a model table for database records, a TableSource for another service’s rows, or browser querying for a bounded collection already loaded.

## Why it works this way

Halogen keeps Filament’s column and filter names while using Rust value types to reject incompatible operations at compilation. The contract carries schema and records separately. Inertia partial reloads can refresh records while retaining the surrounding page and schema.

## Guides

- [Search a table](search.md)
- [Sort a table](sort.md)
- [Paginate and count](pagination.md)
- [Add tabs to a list](tabs.md)
- [Group rows](grouping.md)
- [Summarize columns](summaries.md)
- [Edit records in the table](editable-cells.md)
- [Let users reorder records](reordering.md)
- [Lay out a table on every screen](layout.md)
- [Design the empty state](empty-state.md)
- [Save and share views](saved-views.md)
- [Build a table over another data source](custom-data.md)
- [Search and sort loaded records in the browser](client-side.md)
- [Keep large tables fast](large-tables.md)
- [Lay out filters](filter-layout.md)

## Reference

- [Column basics](column-basics.md)
- [TextColumn](text-column.md)
- [TextColumn formatting](text-formatting.md)
- [Relationship and aggregate columns](relationship-columns.md)
- [IconColumn](icon-column.md)
- [ImageColumn](image-column.md)
- [ColorColumn](color-column.md)
- [ToggleColumn](toggle-column.md)
- [CheckboxColumn](checkbox-column.md)
- [SelectColumn](select-column.md)
- [TextInputColumn](text-input-column.md)
- [Filter basics](filter-basics.md)
- [TernaryFilter](ternary-filter.md)
- [SelectFilter](select-filter.md)
- [DateFilter](date-filter.md)
- [TrashedFilter](trashed-filter.md)
- [QueryFilter](query-filter.md)
- [QueryBuilder](query-builder.md)

## See also

- Explanation: [Policies and record scopes](../concepts/authorization.md)
- How-to: [Customize the List page](../resources/list-page.md)
- Testing: [Test tables](../testing/tables.md)
