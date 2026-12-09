---
title: Build a table over other data
description: Show rows that come from an API rather than a model with a TableSource, and let the browser sort and search a small list on its own.
type: how-to
related:
  - panels/schema-pages
  - resources/record-stores
  - tables/pagination
  - testing/tables
prerequisites:
  - tables
filament: Custom data
---

Show the carrier's shipping rates, which live in its API rather than the shop's database, in a table with Halogen's columns, sorts and pages, and let the browser sort the shop's few categories without asking the server.

Before you start: a panel, as in [Tables](index.md), and for the first part a [schema page](../panels/schema-pages.md) to put the table on.

## Describe the rows

Rows that no model holds are a struct that derives `halogen::Row`. The derive gives each field a typed key, an associated constant of the field's name, which columns and filters take as their column, as `TextColumn::new(ShippingRate::price)`. The field marked `#[row(key)]` tells the rows apart:

```rust,standalone_crate {title="src/admin/pages/shipping_rates.rs"}
# use app::*;
use laravel::numeric::Decimal;
use serde::Serialize;

/// A service of the carrier's, with what it costs to ship one of the shop's parcels.
#[derive(halogen::Row, Serialize, Clone)]
pub struct ShippingRate {
    #[row(key)]
    pub service: String,
    pub price: Decimal,
    pub days: i32,
}
# fn main() {}
```

## Read them from their source

A `TableSource<U>` reads one page of rows for a user of type `U`. Its `records(&query, &user)` returns a `SourcePage`: the page's `rows`, in the query's order, and the `total` number of rows when the source knows it. Three constants say what the source can do, and a source that sets none of them neither sorts, searches nor filters:

- `SORTABLE` names the fields it sorts by. A source that sorts at all, or fills a table over pages, sorts by the row's key as well, with which every sort ends, so no row repeats or goes missing between pages.
- `SEARCHABLE` says whether it searches its rows.
- `FILTERABLE` names the table's filters it applies.

The `SourceQuery` that `records` reads holds what the table keeps of the list's query: `search`, trimmed, when the table searches; `sort`, the fields and directions in turn, ending with the row's key; `filters`, the values of the table's filters by name; and `page`, from 1, with `per_page`, one of the sizes the table offers. `offset()` gives how many rows the pages before it hold.

A schema page puts the source's table under its form with `PageTable::source`:

```rust,standalone_crate {title="src/admin/pages/shipping_rates.rs"}
# use app::*;
use halogen::form::Form;
use halogen::table::{
    SortDirection, SourcePage, SourceQuery, Table, TableSource, TextColumn,
};
use halogen::PageTable;
use laravel::numeric::Decimal;
use serde::Serialize;

use crate::models::User;
use crate::policies::AdminPolicy;

#[derive(halogen::Row, Serialize, Clone)]
pub struct ShippingRate {
    #[row(key)]
    pub service: String,
    pub price: Decimal,
    pub days: i32,
}

/// The carrier's rates, which its API returns all at once.
pub struct CarrierRates;

impl TableSource<User> for CarrierRates {
    type Row = ShippingRate;

    const SORTABLE: &'static [&'static str] = &["price", "service"];

    async fn records(
        &self,
        query: &SourceQuery,
        _user: &User,
    ) -> laravel::Result<SourcePage<ShippingRate>> {
        let mut rates = carrier::rates().await?;
        for &(field, direction) in query.sort.iter().rev() {
            rates.sort_by(|a, b| {
                let order = match field {
                    "price" => a.price.cmp(&b.price),
                    _ => a.service.cmp(&b.service),
                };
                if direction == SortDirection::Desc { order.reverse() } else { order }
            });
        }
        let total = rates.len() as u64;
        let rows = rates
            .into_iter()
            .skip(query.offset() as usize)
            .take(query.per_page as usize)
            .collect();
        Ok(SourcePage { rows, total: Some(total) })
    }
}

#[halogen::page(policy = AdminPolicy::view_panel)]
impl ShippingRatesPage {
    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn table() -> PageTable<User> {
        let table = Table::new()
            .columns((
                TextColumn::new(ShippingRate::service),
                TextColumn::new(ShippingRate::price).money("USD").sortable(),
                TextColumn::new(ShippingRate::days).numeric(0).suffix(" days"),
            ))
            .default_sort(ShippingRate::price, SortDirection::Asc)
            .paginated([10, 25]);
        PageTable::source(CarrierRates, table)
    }
}
# mod carrier {
#     pub async fn rates() -> laravel::Result<Vec<super::ShippingRate>> {
#         Ok(Vec::new())
#     }
# }
# fn main() {}
```

The page builds the table for each request. Its search, sort and page live in the query string under `table`, as `table[page]=2`, apart from the page's form, and a change reloads the table alone. The rows have no record pages and no row actions. The table pages by number when the source counts its rows, and by previous and next otherwise: without a total, the pager offers a next page while this one is full.

## What the boot checks

The panel refuses to boot when the table claims what its source can't do, and names the column or the filter:

- a sortable column that `SORTABLE` doesn't name, as "ShippingRatesPage's table sorts by `days`, which its source `app::admin::pages::shipping_rates::CarrierRates` doesn't sort by";
- a table over pages whose source doesn't sort by the row's key, or a source that sorts but not by its key;
- a search without `SEARCHABLE`, or a filter that `FILTERABLE` doesn't name.

`source_problems::<User, CarrierRates>("Shipping rates", &table)` lists the same problems in a unit test, empty for a table the source can fill.

A whole resource can run over another store than a model, with its pages and writes: see [Build a resource over other data](../resources/record-stores.md).

## Sort and search in the browser

A table of a few dozen records that users sort and search often can leave both to the browser. `client_side()` sends every record that the filters and the tab keep, as [`without_pagination()`](pagination.md#show-every-record-on-one-page) does, and the browser sorts and searches them without a request:

```rust,standalone_crate {title="src/admin/resources/categories.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, CategoryPolicy};

#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    record_title_attribute = Category::name
)]
impl CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((TextInput::new(Category::name).required(),))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table
            .columns((
                TextColumn::new(Category::name).sortable().searchable(),
                TextColumn::count(Category::products).label("Products").sortable(),
            ))
            .client_side()
    }
}
# fn main() {}
```

A click on a header, or a word in the search box or a column's own box, reorders or narrows the rows at once. The URL still records the sort and the searches, so a reload or a link opens the same rows, and the filters and tabs still go to the server.

The browser sorts text regardless of case and every other value by comparing it, which puts ISO 8601 dates in time order. It searches the searchable columns' values for the input as one piece, regardless of case. Unlike the server's [search](search.md), it neither splits the input into words nor ignores accents, so `zoe` doesn't find "Zoë".

The browser can't do everything the server does, so the panel refuses to boot when a client-side table asks for:

- a group;
- a sort through a `Sort::using` method, or through other columns than the column's own, as a computed column's `sortable_by` sorts;
- a search through `search_using`, in a mode other than `Contains`, or in a model column that no column of the table shows;
- pages by cursor, as `cursor_paginate` or `infinite_scroll` ask for;
- a `max_selectable_records` above the row cap, the 1,000 records a client-side table sends at most (`MAX_CLIENT_SIDE_RECORDS`).

Past the row cap, previous and next page past the other records, and the browser sorts and searches the page it holds.

## See also

- Guide: [Build a page from fields, tables and widgets](../panels/schema-pages.md)
- Guide: [Build a resource over other data](../resources/record-stores.md)
- Guide: [Paginate and count](pagination.md)
- Testing: [Test tables](../testing/tables.md)
