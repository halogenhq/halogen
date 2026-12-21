---
title: Nest a resource under its parent
description: Place related records beneath a parent's URL, with full pages, links under the parent, a badge on the parent's sub-navigation, a manager on its pages and parent-scoped authorization.
type: how-to
related:
  - resources/record-pages
  - resources/relation-managers
  - resources/linking
  - resources/global-search
  - testing/smoke-tests
prerequisites:
  - resources
filament: Nested resource
---

Give order items [resource pages](index.md) of their own under each order. The order supplies the URL's prefix, the breadcrumbs and the sub-navigation. For short edits in a modal beside the order's form, use a [relation manager](relation-managers.md) instead, or [list the nested resource in a manager](#list-the-records-in-a-relation-manager) on the order's pages.

## Declare the parent relationship

Call `ParentResource` on the child with the parent resource and a function that points at the child's belongs-to relationship, then list the nested resource in the parent's `RecordSubNavigation`, after View and Edit.

::include[../../../go/examples/shop/docs/resources/nested-resources/admin/order_items.go#resources/nested-resources/1]{meta='title="admin/order_items.go"'}

Register both resources on the panel. A nested resource whose parent the panel doesn't register stops the boot, and so does a relationship that isn't a belongs-to. The order's record pages gain the **Items** item, which the user sees when the order's `View` and the items' `ViewAny` allow it.

## Follow parent-scoped routes

| Page | URL |
|---|---|
| List | `/admin/orders/10263/order-items` |
| Create | `/admin/orders/10263/order-items/create` |
| View | `/admin/orders/10263/order-items/{key}` |
| Edit | `/admin/orders/10263/order-items/{key}/edit` |

Every endpoint of the list and its records answers under the same prefix: the record and bulk actions, the editable cells, the exports and imports, the saved views, the uploads, the form's live state and form actions, the select options, the relation managers and the [record pages](record-pages.md). `/admin/orders/10263/order-items/bulk-actions/delete` deletes a selection of that order's lines.

Each request finds the parent first. The order must be inside its resource's scope and tenant, or the request answers `404`, and the user must pass its `View`, or it answers `403`. Then the child's own ability runs, over that order's lines alone. A line asked for under another order answers `404`, and so does the nested resource's slug on its own, as `/admin/order-items`. A create sets the parent's foreign key whatever the input holds.

Inside the parent record's pages, the nested resource's URL helpers build its URLs under that record. From anywhere else, name the parent with `Under`: `items.Under(&order).IndexURL(ctx)`. Breadcrumbs lead through the parent's list and record. [Link to pages and actions](linking.md) lists the helpers.

## Count records on the parent's sub-navigation

A nested resource's `ParentNavigationBadgeFunc` takes the context, the user and the parent record, so it counts under the record whose page shows it. The example counts the order's lines and returns `nil` for an empty order. When the child's query narrows the rows further, apply that restriction to the count too.

The badge follows **Items** in the order's sub-navigation, on its View and Edit pages and on the nested list. The page loads it after it shows, as the deferred prop `subNavigationBadges` keyed by the item's URL, so the count holds up no visit.

A nested resource has no item of its own to count for, so it takes no `NavigationBadgeFunc`, and one with it stops the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's order-items resource: a nested resource needs ParentNavigationBadgeFunc instead of NavigationBadgeFunc
```

## List the records in a relation manager

To show an order's lines on its own Edit and View pages as well, pass the nested resource to `halogen.NewResourceRelationManager` and list the manager in the order's `RelationManagers`. The manager takes the nested list's table, actions and policy, under the order, so the **Items** tab and `/admin/orders/10263/order-items` show the same lines and run the same writes.

::include[../../../go/examples/shop/docs/resources/nested-resources/manager/orders.go#resources/nested-resources/relation-manager]{meta='title="admin/orders.go"'}

The manager is named for the nested resource's slug in snake case, here `order_items`, which names its tab, its `?relation=order_items` and its endpoints under `/admin/orders/10263/relations/order_items`. Its tab takes the nested resource's navigation label and icon. Its header creates a line in a modal when the items' `Create` allows it, and offers **Export** and **Import** when the nested resource declares them. A line of another order answers `404` from the manager too.

A manager over a resource that doesn't nest under the owner's stops the boot, and so does a panel whose resource of the items is another one:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its relation manager over the order-items resource lists records that don't nest under it: nest that resource with ParentResource(orders, ..)
```

When the order's edit form writes the lines already, as a [has-many repeater](../../forms/repeater.md) does, show the manager on the View page alone with `HiddenOn(schema.OperationEdit)`.

## Retain parent context in other operations

The parent's boundary reaches every part that a resource of its own has. On the nested list, a header or footer widget's `Context.Scope` narrows a query of the child's model to the order's lines. An export writes that order's lines alone. The child's query function and its validation work within that boundary.

The table's saved views belong to the declared path `orders/order-items`. A view leaves out the parent's key, so a user reuses its search, filters and sort on another order.

[Global search](global-search.md#include-nested-records) finds items across the orders that the user reaches, and each result links under its order.

## Check configuration and indexes

Nesting goes one level deep: a parent that is nested itself stops the boot. The child arranges its own View, Edit, relation and record pages in its record sub-navigation. It has no item in the sidebar, and it can't be `Simple`, use `SoftDeletes` or join a cluster.

Its slug can't be one of a record's [own segments](labels-and-urls.md#avoid-the-panels-own-paths), `create`, `edit`, `action-modal`, `expansion`, `record-view`, `columns`, `fields`, `actions`, `action-downloads`, `relations`, `discussion`, `access-tokens` and `ai-clients`, and two resources nested under one parent can't share a slug:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's create resource has the slug create, which a record's own path takes under its parent: give it another with Slug
```

[The resource boot errors](../reference/boot-resources.md) list the other refusals.

Index the parent's foreign key that every child query filters on, here `order_items(order_id)`, and the tenant's condition for data that a tenant owns.

## See also

- How-to: [Add pages under a record](record-pages.md)
- How-to: [Manage related records](relation-managers.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test resource pages and writes](../testing/resources.md)
