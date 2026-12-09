---
title: Offer other views of a resource
description: Declare a separate table and query for a resource, with its own URL inside the resource’s policy and scope.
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

Give the team a dedicated low-stock table alongside the products list.

Before you start: configure the resource's [List page](list-page.md).

## Add a lens

Declare its table with `Lens` and its query with a method marked by the lens name:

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

The example serves `/admin/products/lenses/low_stock`. Its URL carries sorting, search, filters and pagination, constrained by the lens's table.

## Choose a lens, a tab or a saved view

| View | Columns | Query | Defined by |
|---|---|---|---|
| [Tab](../tables/tabs.md) | Resource table | An additional condition | You, in Rust |
| [Saved view](../tables/saved-views.md) | Resource table, arranged by the user | Search, filters, sort and groups | The user |
| Lens | Its own table | A dedicated query within the resource | You, in Rust |

Use a lens when the task needs different columns, filters or actions. Use a tab for a condition on the existing table.

## What a lens keeps from its resource

`view_any` authorizes the lens. The query starts inside the resource's [scope](scoping.md) and the request's tenant; it can't widen either boundary. Rows retain their policy checks and links to the record's pages.

## Read a lens from an agent or a script

Choose the lens by name through `read` in [MCP tools](../ai-and-apis/mcp-tools.md) or [HTTP API](../ai-and-apis/http-api.md) list requests. Both return the named view under the same policy.

## See also

- How-to: [Add tabs to a list](../tables/tabs.md)
- How-to: [Save and share views](../tables/saved-views.md)
- How-to: [Customize the List page](list-page.md)
- Reference: [MCP tools](../ai-and-apis/mcp-tools.md)
