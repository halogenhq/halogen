---
title: Build a table over other data
description: Display rows from a TableSource, or search and sort a bounded set of model records in the browser.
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

Display API data with typed table columns, or let the browser search and sort a small collection of model records.

Before you start: configure a panel as described in [Tables](index.md). A source-backed table also needs a [schema page](../panels/schema-pages.md).

## Describe the rows

Derive `halogen::Row` on the source's row type. Each field gets a typed key such as `ShippingRate::price`; mark the unique row identifier with `#[row(key)]`:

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

Implement `TableSource<U>` and return a `SourcePage` from `records(&query, &user)`. Return rows in the requested order and a total when the source can count them. Declare the supported operations:

- `SORTABLE` names sortable fields. Sources that sort or paginate must include the row key as a tie-breaker.
- `SEARCHABLE` enables search.
- `FILTERABLE` names supported filters.

`SourceQuery` contains the accepted trimmed search, sort levels, filter values, page and page size. Pages start at 1; `offset()` computes how many rows precede the requested page. Paginated sorts end with the row key.

Attach the table with `PageTable::source`:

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

The page builds its table on each request. Query parameters sit under `table`, such as `table[page]=2`, and table changes reload that table alone. Source rows have no record pages or row actions. A known total enables numbered pagination. Without one, a full page enables **Next**.

## What the boot checks

The panel checks the table against its source capabilities. A declared sort must appear in `SORTABLE`, search requires `SEARCHABLE`, and each filter must appear in `FILTERABLE`. A sorted or paginated source must also sort by its row key.

For example, a missing sort reports "ShippingRatesPage's table sorts by `days`, which its source `app::admin::pages::shipping_rates::CarrierRates` doesn't sort by". Call `source_problems::<User, CarrierRates>("Shipping rates", &table)` in a unit test to inspect the same checks.

For record pages and writes over external storage, see [Build a resource over other data](../resources/record-stores.md).

## Sort and search in the browser

Use `client_side()` for a small model-backed collection. It loads the filtered and tabbed records as [`without_pagination()`](pagination.md#show-every-record-on-one-page) does:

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

Header sorts, global search and column searches run on the loaded rows without a request. Their state remains in the URL. Filters and tabs still request records from the server.

Browser text comparisons ignore case. Other values compare directly, including ISO 8601 dates. Browser search matches the complete input without folding accents or splitting words; `zoe` does not match "Zoë". See [Search a table](search.md) for server search semantics.

The boot check rejects groups, custom sort methods, sorts through other columns, custom search methods, non-`Contains` modes, searches over unshown model columns, and cursor or infinite pagination. It also rejects `max_selectable_records` above `MAX_CLIENT_SIDE_RECORDS`, the 1,000-row cap.

If more records match than the cap allows, previous and next navigation loads further batches. Browser search and sort operate on the current batch.

## See also

- Guide: [Build a page from fields, tables and widgets](../panels/schema-pages.md)
- Guide: [Build a resource over other data](../resources/record-stores.md)
- Guide: [Paginate and count](pagination.md)
- Testing: [Test tables](../testing/tables.md)
