---
title: Filters
description: Narrow resource lists with typed filters whose accepted state appears in the URL and active-filter chips.
type: concept
related:
  - tables/filter-basics
  - tables/filter-layout
  - tables/select-filter
  - tables/query-builder
  - testing/tables
prerequisites:
  - tables
filament: Filters
---

Filters narrow a resource list to records that meet declared conditions. A filter can compare a typed column, follow a relation or call a resource query method. The server combines those conditions with the resource's authorized query scope.

```mermaid
flowchart LR
    Controls["Filter controls"] --> URL["URL filter values"]
    URL --> Checks["Declared filters and validation"]
    Checks --> Query["Scoped list query"]
    Query --> Result["Records and active chips"]
```

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::HasOptions;
use halogen::form::{Form, TextInput};
use halogen::table::{SelectFilter, Table, TernaryFilter, TextColumn};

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
                SelectFilter::new(Product::status).options(ProductStatus::options()),
                SelectFilter::relationship(Product::category, Category::name)
                    .label("Category"),
                TernaryFilter::new(Product::featured),
            ))
    }
}
# fn main() {}
```

## Filters are typed

The products list offers statuses, categories and a featured flag. Each declaration names something Rust or the boot check can verify. Filters from another model fail to compile. Unsupported comparisons fail too: a ternary filter on a string reports "a ternary filter can't split a column of type `std::string::String`".

## The URL holds the filters

A filter reads `filter[name]`. For example, `/admin/products?filter[status]=active&filter[category]=3` opens the active products in category 3. Multiple choices repeat a key, as `filter[status][]=draft&filter[status][]=active`. Structured values nest under their name, such as `filter[price][min]=20`.

Only declared filters and usable values apply. Each filter accepts at most 1,000 values, and keys nested beyond 16 levels are dropped. Controls reflect the accepted state: selects retain offered choices and custom forms retain validated input.

## What the user sees

Active filters display removable chips beneath the toolbar in every [layout](filter-layout.md). A chip describes its restriction, such as **Status: Draft, Active**. **Reset** restores default filters and clears searches.

Defaults apply when the URL sets none of the table's filters. Explicitly removing all chips leaves the list unfiltered. [Saved views](saved-views.md) retain filters alongside the rest of the query and validate them again when applied.

## Filters follow authorization

Withholding a model column through `visible_when` or `hidden` removes filters on that attribute unless another visible declaration exposes it. Query builders remove constraints on withheld columns. Relationship choices come from the related resource's authorized scope.

## Why it works this way

The URL gives navigation, reloads and shared links the same query state. Typed declarations restrict what a request can ask, and server checks apply those restrictions on every read. Browser controls cannot expand the declared query surface.

## See also

Guides:

- [Lay out filters](filter-layout.md): where the filters show, deferred filters, sheets on phones
- [Test tables](../testing/tables.md): filters in tests

Reference:

- [Filter basics](filter-basics.md): the options every filter has
- [`TernaryFilter`](ternary-filter.md): yes, no or either
- [`SelectFilter`](select-filter.md): options, enums and related records
- [`DateFilter`](date-filter.md): a span of days or minutes
- [`TrashedFilter`](trashed-filter.md): the records in the trash
- [`QueryFilter`](query-filter.md): your own query, with or without a form
- [`QueryBuilder`](query-builder.md): rules the user writes
