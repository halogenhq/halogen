---
title: Build a table over another data source
description: Present typed rows from another service through a TableSource on a schema page.
type: how-to
related:
  - pages/schema-pages
  - resources/record-stores
  - tables/pagination
  - testing/tables
prerequisites:
  - tables
filament: Custom data
---

Display shipping-rate rows from a carrier with typed table columns and server-controlled pagination.

Before you start, define a [schema page](../pages/schema-pages.md) and decide which operations the carrier’s data can support.

## Describe each row

Derive `halogen::Row` and `Serialize` on the row struct. Mark one unique field with `#[row(key)]`. The derive supplies typed field keys for columns and filters; it does not turn the row into a database model.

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

## Implement the source and page

Implement `TableSource<User>` and return `SourcePage<Row>` from `records`. `SourceQuery` supplies accepted search, sort levels, filters, a one-based page and page size. `offset()` calculates the preceding row count.

This carrier returns all rates together. The source applies the requested sort before slicing the page. A remote API that paginates should receive the same accepted query instead. Use the supplied user to enforce access to the carrier’s data.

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

Register the page in your panel as described in [Build a page from fields, tables and widgets](../pages/schema-pages.md). `PageTable::source` connects the row declaration to its source. Page table query parameters use a `table` prefix, such as `table[page]=2`, and table changes reload that table.

## Declare supported operations

| Capability | Declaration | Guarantee |
|---|---|---|
| Sorting | `SORTABLE` | Names every sortable field, including the unique row key for sorted or paginated sources. |
| Search | `SEARCHABLE` | Allows the table’s search input to reach the source. |
| Filters | `FILTERABLE` | Names each filter the source applies. |

The panel checks these capabilities at boot. It rejects a table that declares a sort, search or filter its source cannot perform. Sorted queries end with the unique key; unsorted paginated queries use that key alone. This keeps equal values in a stable order across pages. Your source must honor every supplied sort level.

Use `source_problems::<User, CarrierRates>(owner, &table)` to inspect the same checks directly. A source error propagates through the page request; do not replace a failed carrier read with an empty successful result.

## Choose count behavior

Return `total: Some(count)` for numbered navigation over all matches. Return `None` when the source cannot count; a full page then enables **Next**. The total describes all matches before slicing, not the current page length.

Source rows have no model record pages or row actions. For writable records over external storage, use a resource record store. For model records queried locally after loading, choose a browser table instead.

## See also

- How-to: [Build a resource over other data](../resources/record-stores.md)
- How-to: [Search and sort loaded records in the browser](client-side.md)
- Reference: [TextColumn](text-column.md)
- Testing: [Test tables](../testing/tables.md)
