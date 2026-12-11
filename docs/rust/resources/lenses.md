---
title: Offer another view of a resource
description: Declare a separate table and query for a resource, with its own URL inside the resource’s policy and scope.
type: how-to
related:
  - tables/tabs
  - tables/saved-views
  - resources/list-page
  - testing/mcp
prerequisites:
  - resources
roadmap: [P49]
---

Offer a dedicated table for a task that needs different columns and query behaviour from the resource's main list.

Configure the [List page](list-page.md) first. [Resources](index.md) explains the record workflow shared by both views.

## Declare the alternate table

Give the lens its own table and named query:

```rust,ignore {title="src/admin/resources/products.rs"}
use halogen::Lens;
use halogen::form::{Form, TextInput};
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
            Lens::new("low-stock")
                .table(|table: Table<Product>| {
                    table
                        .columns((
                            TextColumn::new(Product::name).description(Product::sku),
                            TextColumn::relationship(Product::category, Category::name),
                            TextColumn::new(Product::stock).numeric(0).sortable(),
                        ))
                        .default_sort(Product::stock, SortDirection::Asc)
                })
                .query("low-stock"),
        ]
    }

    /// The active products below 10 units, the next to restock.
    #[lens("low-stock")]
    fn low_stock(query: Builder<Product>, _user: &User) -> Builder<Product> {
        query
            .filter(Product::status.eq(ProductStatus::Active))
            .filter(Product::stock.lt(10))
    }

    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required(),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
```

The low-stock view opens at `/admin/products/lenses/low-stock`. Its URL carries its table's search, sort, filters and pagination. IDs use the contract's kebab-case naming rule; use the same identifier in declaration and query marker.

## Choose the right kind of view

| View | Table | Query owner |
|---|---|---|
| Tab | Main resource table | Application-defined additional condition. |
| Saved view | Main table, arranged by the user | User-selected search, filters, sort and grouping. |
| Lens | Dedicated table | Application-defined resource view. |

Choose a lens for a separate task with different columns, filters or actions. A tab is sufficient when only the condition differs. A saved view lets users keep and share their own arrangements.

## Preserve resource access

The lens requires `view_any`. Its query begins inside the resource and tenant scopes and can't widen either boundary. Record links and actions retain their policy checks. Another table layout doesn't create another access rule.

## Read the same view from clients

MCP and HTTP API list requests can choose the declared lens. They return that view under the same access boundary. [HTTP API integration](../integrations/http-api.md) describes resource exposure, and [MCP tests](../testing/mcp.md) covers client requests.

Test the alternate view with accessible and excluded records. A correct low-stock condition doesn't replace the resource scope; both need to hold.


## See also

- How-to: [Save and share views](../tables/saved-views.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
