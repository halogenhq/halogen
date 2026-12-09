---
title: Offer other views of a resource
description: Give a resource's records another table at a URL of its own, with its own columns and query, under the resource's policy and scope.
type: how-to
related:
  - tables/tabs
  - tables/saved-views
  - resources/list-page
  - ai-and-apis/mcp-tools
prerequisites:
  - resources
roadmap: [P49]
---

Give the team a "Low stock" view of the products, with the columns a restock needs, beside the products list.

Before you start: a lens is a second table of a resource, so set up its [list](list-page.md) first.

## Choose a lens, a tab or a saved view

Three things narrow a resource's records, and they differ in what they keep:

| | Columns | Query | Who makes it |
|---|---|---|---|
| A [tab](../tables/tabs.md) | The list's | A condition on the list's query | You, in code |
| A [saved view](../tables/saved-views.md) | The list's, as the user arranged them | The list's search, filters, sort and group | Each user, in the panel |
| A lens | Its own | Its own query of the resource's records | You, in code |

A lens is for a question the list's table doesn't answer: other columns, another order, its own filters and actions.

## Add a lens

A lens has a name, a table and a query. Its table is built as the resource's is, and its query is a method of the resource marked with the lens's name:

```rust,ignore {title="src/admin/resources/products.rs"}
use halogen::Lens;
use halogen::table::{SortDirection, Table, TextColumn};
use laravel::db::Builder;

use crate::models::{Category, Product, ProductPolicy, ProductStatus, User};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn lenses() -> Vec<Lens<Product>> {
        vec![
            Lens::new("low_stock")
                .table(|table: Table<Product>| {
                    table
                        .columns((
                            TextColumn::new(Product::name).description(Product::sku),
                            TextColumn::relationship(Product::category, Category::name),
                            TextColumn::new(Product::stock).numeric(0).sortable(),
                        ))
                        .default_sort(Product::stock, SortDirection::Asc)
                })
                .query("low_stock"),
        ]
    }

    /// The active products below 10 units, the next to restock.
    #[lens("low_stock")]
    fn low_stock(query: Builder<Product>, _user: &User) -> Builder<Product> {
        query
            .filter(Product::status.eq(ProductStatus::Active))
            .filter(Product::stock.lt(10))
    }

    // form, table ...
}
```

The lens lives at `/admin/products/lenses/low_stock`, a URL of the resource's own, and its table pages, sorts, searches and filters as the list does, with every query value whitelisted by the lens's table.

## What a lens keeps from its resource

- The policy's `view_any` authorizes the lens, as it does the list. A user it refuses gets a `403`.
- The lens's query runs on the resource's [scope](scoping.md) and, in a panel with tenants, the request's tenant, never in their place: a lens narrows what the list reaches, and never widens it.
- Each row's actions run under the policy, as the list's rows do, and a row opens the record's pages.

## Read a lens from an agent or a script

A lens is a named read of the resource. The [MCP server's](../ai-and-apis/mcp-tools.md) `list-records` tool and the [HTTP API's](../ai-and-apis/http-api.md) lists take it by name through `read`, beside the list's tabs, so an agent asking for the products low on stock gets the rows the lens shows, under the same policy.

## See also

- How-to: [Add tabs to a list](../tables/tabs.md)
- How-to: [Save and share views](../tables/saved-views.md)
- How-to: [Customize the List page](list-page.md)
- Reference: [MCP tools](../ai-and-apis/mcp-tools.md)
