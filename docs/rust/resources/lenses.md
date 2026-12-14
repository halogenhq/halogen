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

Give the packing team a low-stock list with the products closest to selling out first. A lens has its own table and URL within the [products resource](index.md).

## Declare the alternate table

Return a `Vec<Lens<Product>>` from `lenses`. Use the same kebab-case ID in the constructor, the query name and the `#[lens]` attribute.

::include[../../../rust/examples/shop/samples/roadmap/resources/lenses.rs#resources/lenses/1]{meta='title="src/admin/resources/products.rs"'}

Open `/admin/products/lenses/low-stock`. The query selects active products with fewer than ten units. The table adds SKU, category and stock to the name and sorts by stock ascending. The URL keeps search, sort, filters and pagination.

## Choose the right kind of view

| When the team needs | Use |
|---|---|
| A preset condition on the [main list](list-page.md) | A [tab](../tables/tabs.md) |
| A search, filter, sort or grouping users can share | A [saved view](../tables/saved-views.md) |
| A task with its own columns, query or actions | A lens |

## Preserve resource access

The lens checks `view_any`. Its query starts inside the [resource scope](scoping.md) and tenant boundary. Links and actions still check each record's policy.

## Read the same view from clients

An [HTTP API](../integrations/http-api.md) or MCP list request can select the declared lens. The same access rules apply.

In [client tests](../testing/mcp.md), include a visible product below ten units, one at ten and one below ten outside the user's scope. Only the first belongs in the result.

## See also

- How-to: [Save and share views](../tables/saved-views.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
