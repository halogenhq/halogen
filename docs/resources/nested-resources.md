---
title: Nested Resources
description: Give related records their own list, create and edit pages under the record that owns them.
type: how-to
related:
  - resources/managing-relationships
  - resources/record-pages
  - resources/labels-and-urls
  - resources/global-search
filament: ParentResourceRegistration
---

## Introduction

A nested resource has its pages under a parent record. For example, the items of order 10263 are at `/admin/orders/10263/order-items`. The order has one page for creating items. Each item has its own Edit page.

A [relation manager](managing-relationships.md) opens its forms over the parent's page. That works well for a short form. If the form is long, or your team needs to share a link to one item, use a nested resource.:rust[ You may also use both, since a manager can show the [nested list](#list-the-records-in-a-relation-manager).]:go[ You may also use both, since a manager can show the [nested list](#list-the-records-in-a-relation-manager).]

## Nesting a resource under its parent

:::rust
Set `parent` to the parent's resource. Set `parent_relationship` to the relationship on the child that leads to it:
:::

:::go
Call `ParentResource` with the parent's resource and the child's relationship that leads to it:
:::

:::php
Return the relationship that leads to the parent from `parentRelationship`. Halogen finds the parent's resource by its model:
:::

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/nested-resources-1]{meta='title="src/admin/resources/order_items.rs" preview="The items of one order with their product, quantity and price each."'}

::include[../../go/examples/shop/docs/resources/relation-managers/nested-resources/admin/order_items.go#resources/relation-managers/nested-resources-1]{meta='title="admin/order_items.go"'}

::include[../../php/examples/shop/docs/app/Nested/OrderItemResource.php#resources/relation-managers/nested-resources-1]{meta='title="app/Admin/OrderItemResource.php"'}

The list only has the items of that order. When your team creates an item, Halogen fills in the order, so the form needs no order field.

Register both resources in the panel. A nested resource has no item in the sidebar, because its list only makes sense for one order. You need to link to it from the order's pages.

## Linking from the parent's pages

Add the nested resource to the order's [sub-navigation](record-pages.md) using :rust[`resource`]:go[`Resource`]:php[`SubNavigationPage::resource`]. The list then appears beside the order's View and Edit pages:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/nested-resources/sub-navigation]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/nested-resources/admin/order_items.go#resources/nested-resources/sub-navigation]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Nested/OrderResource.php#resources/nested-resources/sub-navigation]{meta='title="app/Admin/OrderResource.php"'}

### Showing a count

You may show the number of items beside the link using :rust[`navigation_badge`]:go[`ParentNavigationBadgeFunc`]:php[`navigationBadge`]. :rust[On a nested resource, the function also receives the parent record:]:go[On a nested resource, the function also receives the parent record:]:php[On a nested resource, `scopedQuery` holds the records of the parent that is open:]

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/nested-resources/badge]{meta='title="src/admin/resources/order_items.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/nested-resources/admin/order_items.go#resources/nested-resources/badge]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Nested/Badge/OrderItemResource.php#resources/nested-resources/badge]{meta='title="app/Admin/OrderItemResource.php"'}

### Linking from elsewhere

A URL to an item needs its order too. :rust[Pass the order's route key as the first argument of `url`:]:go[Name the order using `Under`, then ask for the page you want:]:php[Pass the order as `parent`:]

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/nested-resources/url]{meta='title="src/admin/links.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/nested-resources/admin/order_items.go#resources/nested-resources/url]{meta='title="admin/links.go"'}

::include[../../php/examples/shop/docs/app/Nested/ItemLinks.php#resources/nested-resources/url]{meta='title="app/Admin/ItemLinks.php"'}

The other pages work [as on any resource](labels-and-urls.md#linking).:rust[ Your team can also find an item in the command palette if you [include nested records in search](global-search.md#include-nested-records).]:go[ Your team can also find an item in the command palette if you [include nested records in search](global-search.md#include-nested-records).]:php[ `createUrl` takes `parent` too. `viewUrl` and `editUrl` find the order through the item.]

## Showing the nested list on the parent's page [#list-the-records-in-a-relation-manager]

You may also show the items below the order's form. :rust[Call `resource` in `relation_managers`]:go[Pass the nested resource to `NewResourceRelationManager`]:php[Pass the nested resource to `ResourceRelationManager::make` in `relationManagers`]. You then don't have to write a second form and table:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/nested-resources-relation-manager]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/nested-resources/manager/orders.go#resources/relation-managers/nested-resources-relation-manager]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Nested/Manager/OrderResource.php#resources/relation-managers/nested-resources-relation-manager]{meta='title="app/Admin/OrderResource.php"'}

The manager uses the nested resource's table, buttons and policy. Its tab shows the resource's navigation label and icon.:php[ Deleted items stay on the nested list, under its trash filter.]

You may load it with the page or leave it out of one page, as with [any manager](managing-relationships.md#loading-a-table-with-the-page). :rust[Use `resource_with` in place of `resource` to change these options:]:go[Call these methods on the manager:]:php[Call these methods on the manager:]

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/nested-resources/manager-options]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/nested-resources/manager/orders.go#resources/nested-resources/manager-options]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Nested/Options/OrderResource.php#resources/nested-resources/manager-options]{meta='title="app/Admin/OrderResource.php"'}

## Understanding who can open a nested page

Before each request, Halogen looks for the parent within its resource's scope. If the parent isn't there, the response is `404`. The user must then be able to view the parent. Otherwise, the response is `403`.

The nested resource's own policy decides what the user can do with an item. An item opened under another order also returns `404`, so changing the number in the URL doesn't reach it.

## What a nested resource can't do

A nested resource depends on one parent record, so some options of a resource don't apply:

- You can nest one level deep. A nested resource can't be the parent of another.
- It can't have :rust[soft deletes, ]:go[soft deletes, ][lenses](lenses.md) or a [cluster](../panels/navigation.md).:php[ It can't have [record pages](record-pages.md) of its own either.]
- It can't be a [simple resource](listing-records.md#simple-resources), since its records have their own pages.
- It needs a slug that no other resource under the same parent uses. The slug can't be a word that a record's URL already uses, such as `edit` or `create`.

If you break one of these rules, :rust[the code doesn't compile or the panel doesn't start]:go[the panel doesn't start]:php[the panel's test fails]. The error names the option to remove.

## Available methods

These methods place a resource under a parent and link to it.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Parent | `parent`, `parent_relationship` | `ParentResource` | `parentRelationship` | Nest the resource through the child's relationship. |
| Sub-navigation | `SubNavigation::resource` | `SubNavigation.Resource` | `SubNavigationPage::resource` | Link to the list from the parent's pages. |
| Count | `navigation_badge` | `ParentNavigationBadgeFunc` | `navigationBadge` | Show a badge for this parent. |
| URL | `url` | `Under` | `parent` | Name the parent when you link to a nested page. |
| Manager | `resource`, `resource_with` | `NewResourceRelationManager` | `ResourceRelationManager` | Show the nested list on the parent's page. |
| Loading | `eager` | `Eager` | `eager` | Send the manager's table with the page. |
| Visibility | `hidden_on` | `HiddenOn` | `hiddenOn` | Leave the manager out of Edit or View. |
