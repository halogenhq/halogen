# Custom Data

Show rows from another service in a table, or let the browser search and sort a short list.

## Introduction

A table usually reads its rows from one of your models. If they come from another service, such as the shipping rates of a carrier, you may show them on a [page](../panels/custom-pages.md) without storing them first.

You write three things: a type for one row, a source that reads the rows and a page with the table.

If you also want to view, edit or delete such records, use a [resource with its own data source](../resources/custom-data-sources.md) instead.

## Describing a row

Start with a type that holds one row. Each field may become a column:

```rs title="src/admin/pages/shipping_rates.rs"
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
```

Mark one field with `#[row(key)]`. Its value must be different in each row, because Halogen uses it to tell the rows apart.

## Reading the rows

The source returns one page of rows. Halogen passes it the state of the table and the signed-in user:

```rs title="src/admin/pages/shipping_rates.rs"
use halogen::table::{SortDirection, SourcePage, SourceQuery, TableSource};

use crate::models::User;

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
                if direction == SortDirection::Desc {
                    order.reverse()
                } else {
                    order
                }
            });
        }
        let total = rates.len() as u64;
        let rows = rates
            .into_iter()
            .skip(query.offset() as usize)
            .take(query.per_page as usize)
            .collect();
        Ok(SourcePage::new(rows).total(total))
    }
}
```

This carrier returns all of its rates at once, so the source sorts them, counts them and keeps the page that the user asked for. If your service can sort and page for you, pass the values on to it.

The order of these steps matters:

1. Remove the rows that the user may not see.
2. Search and filter the rest.
3. Count the rows that are left.
4. Sort them by every field in the query.
5. Skip `offset` rows and return one page.

### Reading the query

The query has these values:

| Value | In code | Holds |
|---|---|---|
| Search | `search` | The text in the search box. |
| Sort | `sort` | The fields to sort by, in order. |
| Filters | `filters` | The chosen filters by name. |
| Page | `page`, `per_page` | The page number and its size. |
| Offset | `offset` | How many rows to skip. |

If the table has pages, Halogen adds the key to the end of the sort unless it's there already. Two rows with the same price then keep their order, so no row appears on two pages.

### Saying what the source can do

A service may not be able to sort by every field. List the fields it can sort by in `SORTABLE`, including the key. The table may only make those columns sortable.

By default, a source doesn't search or filter. Set `SEARCHABLE` to `true` once yours looks at the search text. List the names of the filters it applies in `FILTERABLE`.

When the panel starts, Halogen compares the table with what the source can do. If the table offers something else, the panel doesn't start.

### Leaving out the total

If your service doesn't say how many rows it has, return `None` as the total. The table then shows **Previous** and **Next** without page numbers.

Halogen offers **Next** whenever a page is full. If the last page happens to be full, the user reaches one empty page after it.

## Adding the table to a page

You build the table with the same columns as any other. Pass it to your page together with the source:

```rs title="src/admin/pages/shipping_rates.rs"
use halogen::PageTable;
use halogen::form::Form;
use halogen::table::{SortDirection, Table, TextColumn};

use crate::models::User;
use crate::policies::AdminPolicy;

#[halogen::page(policy = AdminPolicy::view_panel)]
impl halogen::Page for ShippingRatesPage {
    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn table() -> Option<PageTable<User>> {
        let table = Table::new()
            .columns((
                TextColumn::new(ShippingRate::service),
                TextColumn::new(ShippingRate::price).money("USD").sortable(),
                TextColumn::new(ShippingRate::days)
                    .numeric(0)
                    .suffix(" days"),
            ))
            .default_sort(ShippingRate::price, SortDirection::Asc)
            .paginated([2, 10, 25]);
        Some(PageTable::source(CarrierRates, table))
    }
}
```

Anyone who may open the page sees the table. Its rows have no pages or actions of their own. A source table can't use tabs, groups, reordering, cursor pagination, expanded rows or a summary you wrote yourself.

A [built-in summary](summaries.md) covers only the rows on the page. If one page holds every row, that is the whole list.

## Searching and sorting in the browser

For a short list, such as a store's categories, you may send every record to the browser at once. Searching and sorting then don't need the server. Use `client_side` on the table of a resource:

```rs title="src/admin/resources/categories.rs" preview="Three categories and their product counts under a search box."
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, CategoryPolicy};

#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    record_title_attribute = Category::name
)]
impl halogen::ResourceHooks for CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components([TextInput::new(Category::name).required()])
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table
            .columns((
                TextColumn::new(Category::name).sortable().searchable(),
                TextColumn::count(Category::products)
                    .label("Products")
                    .sortable(),
            ))
            .client_side()
    }
}
```

The table shows its records on one page. [Filters](filters.md) and [tabs](tabs-and-saved-views.md) still ask the server for their records.

Use this for a list of up to 1,000 records. If you raise the table's [selection limit](../actions/bulk-actions.md#limiting-the-selection) above that, the panel doesn't start.

The browser only knows the text it has, so you can't combine this with:

- groups and summaries you wrote yourself
- a search through your own query, or in a field that the table doesn't show
- a [search mode](searching.md) other than the default
- a sort by another column or through your own query

## Available methods

| Option | Method | Does |
|---|---|---|
| Row | `halogen::Row`, `#[row(key)]` | Describe one row and its key. |
| Source | `TableSource`, `records` | Read a page of rows. |
| Abilities | `SORTABLE`, `SEARCHABLE`, `FILTERABLE` | Say what the source can sort, search and filter. |
| Result | `SourcePage` | Return the rows and their total. |
| Page | `offset` | Work out which rows to return. |
| Table | `PageTable::source` | Show the source on a page. |
| Browser | `client_side` | Search and sort in the browser. |
