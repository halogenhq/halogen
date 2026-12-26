---
title: Viewing Records
description: Show a record read-only, give readers their own permission and move through a filtered list.
type: how-to
related:
  - resources/listing-records
  - resources/editing-records
  - resources/record-pages
  - infolists/index
filament: ViewRecord
---

## Introduction

The View page lets your team read a record without opening it for editing. By default, it shows the fields of your :rust[`form`]:go[`Form`]:php[`form`] method, read-only:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/view-page-3]{meta='title="src/admin/resources/orders.rs" preview="The View page for order 10263 with a read-only Number field and an Edit button."'}

::include[../../go/examples/shop/docs/resources/pages/view-page/reading/orders.go#resources/pages/view-page-3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Pages/Reading/OrderResource.php#resources/pages/view-page-3]{meta='title="app/Admin/OrderResource.php"'}

## Letting someone read a record they can't edit

By default, only users who may :rust[`update`]:go[`Update`]:php[`update`] a record can view it. To let others read it, add a :rust[`view`]:go[`View`]:php[`view`] ability to the policy.

For example, everyone on the team may read a shipped order, but only an admin may change it:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/view-page-2]{meta='title="src/models/order.rs"'}

::include[../../go/examples/shop/docs/resources/pages/view-page/policies/orders.go#resources/pages/view-page-2]{meta='title="policies/orders.go"'}

::include[../../php/examples/shop/docs/app/Pages/Reading/OrderPolicy.php#resources/pages/view-page-2]{meta='title="app/Policies/OrderPolicy.php"'}

:::go
Then set `View` to `policies.ViewOrder` in the resource's `Policy`.
:::

The **Edit** button only appears for someone who may edit that order.

## Choosing what to show

A form often isn't the best way to read a record. You may give View its own layout, called an [infolist](../infolists/index.md), using the :rust[`infolist`]:go[`Infolist`]:php[`infolist`] method. Here the packing team sees the customer, the dates and each item:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/view-page-1]{meta='title="src/admin/resources/orders.rs" preview="Order 10263 with a Shipped badge, the customer, total, dates, destination, two items and delivery notes."'}

::include[../../go/examples/shop/docs/resources/pages/view-page/admin/orders.go#resources/pages/view-page-1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Pages/Packing/OrderResource.php#resources/pages/view-page-1]{meta='title="app/Admin/OrderResource.php"'}

Create and Edit keep using the form.

View is as wide as the [form](../forms/layout.md#limiting-the-width-of-the-form), so the page doesn't move when someone opens Edit. It takes the whole page when its sections sit side by side, or when it also shows [related records](managing-relationships.md), widgets or [tabs](record-pages.md).

## Adding actions above the record

By default, the header offers **Edit**, unless the record's [tabs](record-pages.md) already lead to the Edit page. You may replace the header's actions using the :rust[`view_header_actions`]:go[`ViewHeaderActions`]:php[`viewHeaderActions`] method. This example adds a link to the packing slip and keeps the Edit action beside it:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/view-page-4]{meta='title="src/admin/resources/orders.rs" preview="Order 10263 with Packing slip and Edit buttons above the order number."'}

::include[../../go/examples/shop/docs/resources/pages/view-page/header/orders.go#resources/pages/view-page-4]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Pages/PackingSlip/OrderResource.php#resources/pages/view-page-4]{meta='title="app/Admin/OrderResource.php"'}

:rust[`UrlAction::new`]:go[`NewURLAction`]:php[`UrlAction::make`] makes a button that opens a link, and :rust[`url_with`]:go[`URLFunc`]:php[`urlUsing`] builds its address from the record. :rust[Pass it to `add_url`. ]The :rust[`open_url_in_new_tab`]:go[`OpenURLInNewTab`]:php[`openUrlInNewTab`] method keeps the order open.

You may also put an [action](../actions/index.md) that changes the order here.

## Opening a record in a modal

If someone only needs a quick look at a record, you may let them stay on the list. Add a View action to the row's menu using :rust[`record_actions`]:go[`RecordActions`]:php[`recordActions`], and call its :rust[`in_modal`]:go[`InModal`]:php[`inModal`] method:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/view-page-5]{meta='title="src/admin/resources/categories.rs" preview="The open row menu for Headphones offering View, Edit and Delete."'}

::include[../../go/examples/shop/docs/resources/pages/view-page/admin/categories.go#resources/pages/view-page-5]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/app/Pages/InModal/CategoryResource.php#resources/pages/view-page-5]{meta='title="app/Admin/CategoryResource.php"'}

:::rust
The `add_with` method is what lets you customize `ViewAction`.
:::

In a [simple resource](listing-records.md#simple-resources), Create and Edit already open in modals. View still has its own page, even when this action opens a modal.

## Moving through the list [#move-through-the-list]

When someone opens an order from the list, they can go to the **Next record** (`J`) or the **Previous record** (`K`) without returning to it. This works on View and Edit, and continues onto the next page of the list.

The address of the page remembers the tab, search, filters, grouping, sort and [lens](lenses.md) in its [`list` parameter](../shared/records-and-queries.md), so the user may reload the page or share the link. Without this parameter, the buttons don't appear. They also don't appear on a [record store](custom-data-sources.md).

A user only moves between records they can reach in their tenant and [scope](../users/authorization.md). View skips orders they can't view, and Edit skips orders they can't update. If about 100 records in a row are skipped, Halogen stops looking in that direction.

### Reading your position

The header shows a position such as **2 of 40**. If there are more than 10,000 records, it leaves out the total. If the record is past the first 10,000, it leaves out the position too.

:::rust
You may set a lower limit using the `count_limit` method on the [table](../tables/index.md). It applies to both numbers:

::include[../../rust/examples/shop/docs/tables/src/search/pagination.rs#tables/search/pagination-2]
:::

:::go
You may set a lower limit using the `CountLimit` method on the [table](../tables/index.md). It applies to both numbers:

::include[../../go/examples/shop/docs/tables/search/pagination/admin/tables.go#tables/search/pagination-2]{meta='title="admin/customers.go"'}
:::

:::php
You may set a lower limit using the `countLimit` method on the [table](../tables/index.md). It applies to both numbers:

::include[../../php/examples/shop/docs/tables/sorting-and-pagination.php#tables/search/pagination-2]{meta='title="app/Admin/CustomerResource.php"'}
:::

If an order leaves the **Pending** tab while it's open, it has no position, but the user can still move to the records around it. :rust[For named sorts and searches ordered by relevance, they can only move through the first 1,000 records.]:go[For named sorts and searches ordered by relevance, they can only move through the first 1,000 records.]:php[For searches ordered by relevance, sorts with a function of your own and orders that the `query` method sets, they can only move through the first 1,000 records.]

### Hiding the navigation buttons

If your team handles one record at a time, you may hide both buttons:rust[ using `without_record_navigation`]:go[ using `WithoutRecordNavigation`]:php[ by returning `false` from `hasRecordNavigation`]. You can then use `J` and `K` as shortcuts for your own actions:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/view-page-without-record-navigation]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/pages/view-page/customers/customers.go#resources/pages/view-page-without-record-navigation]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Pages/Focused/CustomerResource.php#resources/pages/view-page-without-record-navigation]{meta='title="app/Admin/CustomerResource.php"'}

## Available methods

These methods control how your team reads a record.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Permission | `view`, `update` | `View`, `Update` | `view`, `update` | Allow reading separately or use the edit permission. |
| Default layout | `form` | `Form` | `form` | Show the form read-only. |
| Summary | `infolist` | `Infolist` | `infolist` | Give View its own layout. |
| Header | `view_header_actions` | `ViewHeaderActions` | `viewHeaderActions` | Choose the buttons above the record. |
| Link | `add_url`, `UrlAction::new`, `url_with`, `open_url_in_new_tab` | `NewURLAction`, `URLFunc`, `OpenURLInNewTab` | `UrlAction`, `urlUsing`, `openUrlInNewTab` | Open a link built from the record. |
| Row | `record_actions`, `add_with::<ViewAction>`, `in_modal` | `RecordActions`, `NewViewAction`, `InModal` | `recordActions`, `ViewAction`, `inModal` | Open View over the list. |
| Position | `count_limit` | `CountLimit` | `countLimit` | Limit how far the table counts. |
| Navigation | `without_record_navigation` | `WithoutRecordNavigation` | `hasRecordNavigation` | Remove both buttons and their shortcuts. |
