---
title: Offer another view of a resource
description: Give a resource a second list with its own table, query and URL, behind the policy and the scope that the resource already has.
type: how-to
related:
  - tables/tabs
  - tables/saved-views
  - resources/scoping
  - testing/resources
prerequisites:
  - resources
---

Give the staff who restock the shop a list of the products that are running out, the lowest stock first. A lens is another list of a [resource](index.md), with its own table, query and URL. The rest is the resource's: its records, their pages and actions, and the policy.

## Declare a lens

Build each lens with `NewLens`, from its name in kebab case, and pass it to the resource's `Lenses`. A lens needs a table and, when it lists only some of the records, a query:

::include[../../../go/examples/shop/docs/resources/lenses/admin/products.go#resources/lenses/1]{meta='title="admin/products.go"'}

The **Low stock** lens lists the active products below 10 units, with their SKU, category and stock.

| Setter | Takes | Does |
|---|---|---|
| `Table` | `func(p *M) *table.Table` | Builds the columns, filters, [tabs](../tables/tabs.md), groups, default sort and everything else that the resource's `Table` may have, except `Reorderable` |
| `QueryFunc` | `func(ctx context.Context, query *model.Builder[M], user *U) *model.Builder[M]` | Keeps some of the records. The rows, tab counts, summaries, selections and exports all start from this query |
| `Label` | Words, or a [catalog's label](../panels/languages.md#label-your-own-fields-from-a-catalog) | Replaces the label that the name gives, such as **Low stock** |
| `Icon` | `schema.Icon` | Puts an icon before the label in the sub-navigation |

Give the order to the table's `DefaultSort`, which a user can change, rather than to the query. An editable column saves through the resource's form, so the form needs that field.

The boot refuses a lens without a column, and one whose name isn't in kebab case, repeats another lens or a tab of the list, or takes one of a record's own routes, such as `edit`. It names the resource and the lens:

```text
halogen: the admin panel's products resource: its low-stock lens: it has no columns: give it some in its Table
```

A [nested resource](nested-resources.md) has no lenses, since its list is a page of its parent record: give its table a tab. A resource over a [record store](record-stores.md) has none either. A lens can't share its name with a resource nested under the same records either, as their routes would clash.

## Open a lens

`/admin/products/lenses/low-stock` is the lens's address. The products list links to it: a resource with lenses shows a sub-navigation with the list first, then each lens in the order that `Lenses` takes them. In a [cluster](../panels/clusters.md), the lenses follow the resource in the cluster's sub-navigation.

The lens's label is the page's heading, under a breadcrumb back to the list. A lens has the list's header actions and none of its [widgets](widgets.md). The URL keeps the search, sort, filters and page, as the list's does, and each lens keeps its own [saved views](../tables/saved-views.md), column layout and remembered query.

## Choose between a lens, a tab and a saved view

| The team needs | Use |
|---|---|
| The same columns over a part of the records | A [tab](../tables/tabs.md) |
| A search, sort and filters that a user names and shares | A [saved view](../tables/saved-views.md) |
| Other columns, filters or another order for one task | A lens |
| An item of its own in the sidebar, with its own scope | A [clone of the resource](labels-and-urls.md#register-a-configured-resource) |

## Keep the resource's access

Whoever passes the policy's `ViewAny` opens the resource's lenses. A lens's query starts from the records that the resource's [scope](scoping.md) and the tenant let the user reach, so it never shows more of them. Each row's links and actions ask the policy about its record. [Guests](../users-and-access/guest-access.md) who may read the list don't reach its lenses.

A column that `VisibleFor` hides in the resource's `Table` stays out of its lenses too, with the filters, the groups and the `Export` columns over it. A lens that declares the column itself decides for itself, so give it the same `VisibleFor`.

:::warning
A lens's query shapes a list and protects nothing. A product with 40 units isn't on the lens, and its page still opens for whoever the policy allows. Put a limit on access in the resource's `QueryFunc`.
:::

## Read a lens from a client

The [HTTP API](../integrations/http-api.md) and the [MCP server](../integrations/mcp-server.md) read a lens by its name, in the `read` parameter that also names a tab:

```shell
curl 'https://shop.example.com/admin/api/products?read=low-stock' \
  --header "Authorization: Bearer $SHOP_API_TOKEN"
```

The lens's own filters, sorts and groups apply to the request. An MCP client finds them in the `reads` of `describe-resources`. A field that the resource keeps out of a client stays out of its lenses too.

## Test a lens

Request the lens's path and read it as any list. Check a record on each side of the query's limit:

::include[../../../go/examples/shop/docs/resources/lenses/tests/products_test.go#resources/lenses/2]{meta='title="tests/products_test.go"'}

The other helpers of a list take the lens's path too, such as `halogentest.CallBulkAction`.

## See also

- How-to: [Add tabs to a list](../tables/tabs.md)
- How-to: [Scope the records a user sees](scoping.md)
- Reference: [Resource definition](definition.md#page-content-and-access)
- Testing: [Test resource pages and writes](../testing/resources.md)
