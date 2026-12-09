---
title: Filters
description: How a list's filters narrow its query on the server, show what they keep as chips, and live in the URL.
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

A filter narrows a list to the records a user is after: the pending orders, the products of one category, the customers who signed up last month. Each filter is a typed builder in the resource's `table`, bound to a column or a relation of the model, and each one becomes a condition on the list's query, which runs on the server under the policy's scope.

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

Every filter names something the compiler or the boot check can verify: a column of the table's model, a relation of that model, a method of the resource that writes the query, the resource's trash, or, for the query builder, constraints over the model's columns. A filter over another model's column doesn't compile, and neither does a filter that can't compare its column's type: a `TernaryFilter` over a `String` column fails with "a ternary filter can't split a column of type `std::string::String`".

## The URL holds the filters

The list keeps each filter's state in its URL, as `filter[name]`. A link such as `/admin/products?filter[status]=active&filter[category]=3` opens the same filtered list for whoever follows it, from a bookmark or a colleague's message. A filter of several values repeats its key, `filter[status][]=draft&filter[status][]=active`, and a value of several parts nests under it, as a custom filter's fields do in `filter[price][min]=20`.

The server reads a `filter[..]` key only when it belongs to a declared filter, and a value only when that filter can use it. One filter takes at most 1,000 values, and a key nested more than 16 levels under the filter's name is dropped, so no query string grows into an unbounded condition. Everything else is ignored, and the list's controls show what the server applied rather than what the URL asked for: a select filter shows only the offered options it applied, and a custom filter only the values its form's rules accepted.

## What the user sees

Each filter in effect has a chip under the list's toolbar, whichever [layout](filter-layout.md) the table chose. The chip says what the filter keeps, as "Status: Draft, Active" or "Placed from 2026-11-01", and its button removes the filter. Reset puts every filter back to its default and empties the searches.

A filter can open the list already filtered with a `default`, which applies whenever the URL sets none of the table's filters, as when the list first opens. A [saved view](saved-views.md) keeps the filters with the rest of the list's query, and goes through the same checks each time it applies, so a view that names a filter the table has since dropped applies without it.

## Filters follow authorization

A column that the user may not see takes its filter with it: a column hidden by `visible_when` or `hidden` leaves no filter on its column on that user's page, and a query builder drops its constraints on that column, so nobody filters by what they may not read. A relationship filter offers only the related records that the related model's resource lets the user see.

## Why it works this way

Filament keeps a table's filters in its Livewire component, and offers `persistFiltersInSession()` to keep them across visits. Halogen's lists are Inertia pages, so the URL is the state: a reload, the back button and a shared link all land on the same filtered list, and the server checks every value against the declared filters on every request. Typed filters move most mistakes to compile time, where Filament finds them when the page runs.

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
