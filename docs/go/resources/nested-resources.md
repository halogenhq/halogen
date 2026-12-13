---
title: Nest a resource under its parent
description: Place related records beneath a parent's URL, with full pages, links under the parent, a badge on the parent's sub-navigation and parent-scoped authorization.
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

Give child records their own List, Create, Edit and View pages under their parent record's URL, with the parent's breadcrumbs and sub-navigation around them.

Use a relation manager for short modal edits beside the parent's form. Choose nesting when the child records need pages of their own. [Resources](index.md) explains the shared record workflow.

## Declare the parent relationship

Call `ParentResource` on the child with the parent resource and a function that points at the child's belongs-to relationship, then list the nested resource in the parent's `RecordSubNavigation`:

::include[../../../go/examples/shop/docs/resources/nested-resources/admin/order_items.go#resources/nested-resources/1]{meta='title="admin/order_items.go"'}

Register both resources on the panel, the parent too: a nested resource whose parent the panel doesn't register stops the boot. A relationship that isn't a belongs-to stops it as well. The parent's record pages gain the **Items** item, which the user sees when the parent's `View` and the nested resource's `ViewAny` allow it.

## Follow parent-scoped routes

| Page | URL |
|---|---|
| List | `/admin/orders/10263/order-items` |
| Create | `/admin/orders/10263/order-items/create` |
| View | `/admin/orders/10263/order-items/{key}` |
| Edit | `/admin/orders/10263/order-items/{key}/edit` |

Every endpoint of the list and its records answers under the same prefix: the record and bulk actions, the editable cells, the exports and imports, the saved views, the uploads, the form's live state and form actions, the select options, the relation managers and the record pages. `/admin/orders/10263/order-items/bulk-actions/delete` deletes a selection of that order's lines.

Each request resolves the parent first: the order must be inside its resource's scope and tenant, or the request answers `404`, and the user must pass its `View`, or it answers `403`. Then the child's own ability runs, over the parent's related records alone. A line asked for under another order answers `404`, and so does the nested resource's slug without a parent, as `/admin/order-items`: a nested resource has no pages of its own. A create sets the parent's foreign key whatever the input holds.

Inside the parent record's pages, the nested resource's URL helpers build its URLs under that record. From anywhere else, name the parent with `Under`: `items.Under(&order).IndexURL(ctx)`. Breadcrumbs lead through the parent's list and record. [Link to pages and actions](linking.md) lists the helpers.

## Count records on the parent's sub-navigation

A nested resource's `ParentNavigationBadgeFunc` takes the context, the user and the parent record, so it counts under the record whose page shows it. Its badge sits on the nested resource's item of the parent's sub-navigation, on the parent's View and Edit pages and on the nested list. The page loads it after it shows, as the deferred prop `subNavigationBadges`, keyed by the item's URL, so the count holds up no visit.

A nested resource takes no `NavigationBadgeFunc`, since it has no item of its own to count for, and one with it stops the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's order-items resource: a nested resource needs ParentNavigationBadgeFunc instead of NavigationBadgeFunc
```

## Retain parent context in other operations

The parent boundary reaches every part that a resource of its own has. A header or footer widget's `Context.Scope` narrows a query of the nested model to the parent record's records on the nested list's pages. An export writes the parent record's records. Child query functions and validation narrow work within that boundary.

The table's saved views belong to the declared path `orders/order-items`, so a view that a user saves under one order applies under every order. The view keeps the list's search, filters and sort, never the parent's key.

Global search finds a nested resource's records under their parent record and links each result under it.

## Check configuration and indexes

Nested resources have no item in the sidebar. They can't be `Simple`, use `SoftDeletes` or join a cluster. Their slug can't be `create` or one of a record's own route segments, `edit`, `columns`, `fields`, `actions`, `action-downloads`, `relations`, `discussion`, `access-tokens` and `ai-clients`, and two resources nested under one parent can't share a slug:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's create resource has the slug create, which a record's own path takes under its parent: give it another with Slug
```

A nested resource nests one level deep: its parent is a resource of its own, and a parent that is nested itself stops the boot too. Its own record sub-navigation lists its View, Edit, relation and record pages.

Index the parent foreign key that every child query filters on, such as `order_items(order_id)`. Tenant-owned data also needs an index that serves its tenant boundary.

## See also

- How-to: [Link to pages and actions](linking.md)
- How-to: [Keep lists, records and widgets live](../realtime/live-data.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
