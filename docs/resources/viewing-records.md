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

The View page lets your team read a record without opening it for editing. By default, it shows a read-only copy of the form you define with :rust[`form`]:go[`Form`]:php[`form`]. If the form only contains the order number, that's all the reader sees:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/view-page-3]{meta='title="src/admin/resources/orders.rs" preview="The View page for order 10263 with a read-only Number field and an Edit button."'}

::include[../../go/examples/shop/docs/resources/pages/view-page/reading/orders.go#resources/pages/view-page-3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Pages/Reading/OrderResource.php#resources/pages/view-page-3]{meta='title="app/Admin/OrderResource.php"'}

## Letting someone read a record they can't edit

By default, Halogen asks the policy's :rust[`update`]:go[`Update`]:php[`update`] ability whether the user may view a record. You may give readers their own :rust[`view`]:go[`View`]:php[`view`] ability instead.

For example, everyone on the team may read a shipped order, but only an admin may change it:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/view-page-2]{meta='title="src/models/order.rs"'}

::include[../../go/examples/shop/docs/resources/pages/view-page/policies/orders.go#resources/pages/view-page-2]{meta='title="policies/orders.go"'}

::include[../../php/examples/shop/docs/app/Pages/Reading/OrderPolicy.php#resources/pages/view-page-2]{meta='title="app/Policies/OrderPolicy.php"'}

:::go
Set `View` to `policies.ViewOrder` in the resource's `Policy`, as in the first example.
:::

The **Edit** button only appears for someone who may edit that order.

## Choosing what to show

A packing team needs more than an order number. You may give View its own [infolist](../infolists/index.md) using the :rust[`infolist`]:go[`Infolist`]:php[`infolist`] method:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/view-page-1]{meta='title="src/admin/resources/orders.rs" preview="Order 10263 with a Shipped badge, the customer, total, dates, destination, two items and delivery notes."'}

::include[../../go/examples/shop/docs/resources/pages/view-page/admin/orders.go#resources/pages/view-page-1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Pages/Packing/OrderResource.php#resources/pages/view-page-1]{meta='title="app/Admin/OrderResource.php"'}

An infolist lets you show each item and its price without adding fields to the order form. Changing the infolist leaves Create and Edit alone.

## Adding actions above the record

By default, the header offers **Edit**, unless the record's [tabs](record-pages.md) already lead to the Edit page. The :rust[`view_header_actions`]:go[`ViewHeaderActions`]:php[`viewHeaderActions`] method replaces the actions in the header. Include the Edit action to keep it beside a link to the packing slip.

Use :rust[`UrlAction::new`]:go[`NewURLAction`]:php[`UrlAction::make`] for a button that opens a link, and :rust[`url_with`]:go[`URLFunc`]:php[`urlUsing`] to build the link from the record. :rust[Pass it to `add_url`. ]Use :rust[`open_url_in_new_tab`]:go[`OpenURLInNewTab`]:php[`openUrlInNewTab`] to keep the order open:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/view-page-4]{meta='title="src/admin/resources/orders.rs" preview="Order 10263 with Packing slip and Edit buttons above the order number."'}

::include[../../go/examples/shop/docs/resources/pages/view-page/header/orders.go#resources/pages/view-page-4]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Pages/PackingSlip/OrderResource.php#resources/pages/view-page-4]{meta='title="app/Admin/OrderResource.php"'}

You may also put an [action](../actions/index.md) that changes the order here.

## Opening a record in a modal

If someone only needs to check a category name, you may keep them on the list. Use :rust[`record_actions`]:go[`RecordActions`]:php[`recordActions`] to add a View action.

:rust[The `add_with` method lets you customize `ViewAction`.]:go[Create the action with `NewViewAction`.]:php[Create the action with `ViewAction::make`.] Call :rust[`in_modal`]:go[`InModal`]:php[`inModal`] to open the category over the list:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/view-page-5]{meta='title="src/admin/resources/categories.rs" preview="The open row menu for Headphones offering View, Edit and Delete."'}

::include[../../go/examples/shop/docs/resources/pages/view-page/admin/categories.go#resources/pages/view-page-5]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/app/Pages/InModal/CategoryResource.php#resources/pages/view-page-5]{meta='title="app/Admin/CategoryResource.php"'}

A [simple resource](listing-records.md#simple-resources) already opens Create and Edit in modals. View still has its own page, even when this action opens a modal.

## Moving through the list [#move-through-the-list]

Open an order from the **Pending** tab. On View or Edit, choose **Next record** (`J`) or **Previous record** (`K`). You can keep going across page boundaries without returning to the table.

The [list parameter](../shared/records-and-queries.md) in the URL remembers the tab, search, filters, grouping, sort and [lens](lenses.md). You may reload the page or share the link. Neither button appears without `list`:rust[ or on a [record store](custom-data-sources.md)]:go[ or on a [record store](custom-data-sources.md)].

Halogen looks up the neighbouring records after the page opens. It uses the reader's tenant, [scope](../users/authorization.md) and :rust[`view_any`]:go[`ViewAny`]:php[`viewAny`] permission.

View skips orders the reader can't view. Edit skips orders they can't update. If about 100 records in a row are refused, Halogen stops looking in that direction.

### Reading your position

The header shows a position such as **2 of 40**. Halogen hides the total if it exceeds 10,000, then hides the position if it also exceeds that limit.

:::rust
If you set a lower limit using `count_limit` on the [table](../tables/index.md), it applies to both numbers. For example, you may set the limit explicitly on the Customers list:

::include[../../rust/examples/shop/docs/tables/src/search/pagination.rs#tables/search/pagination-2]
:::

:::go
If you set a lower limit using `CountLimit` on the [table](../tables/index.md), it applies to both numbers. For example, you may set the limit explicitly on the Customers list:

::include[../../go/examples/shop/docs/tables/search/pagination/admin/tables.go#tables/search/pagination-2]{meta='title="admin/customers.go"'}
:::

If you sort by a column and an order leaves **Pending**, you lose its position but can still move to its neighbours.:rust[ For named sorts and searches ordered by relevance, navigation covers the first 1,000 records.]:go[ For named sorts and searches ordered by relevance, navigation covers the first 1,000 records.]:php[ If the `query` of your resource sets an order of its own, navigation covers the first 1,000 records.]

### Hiding the navigation buttons

If your team handles one customer per call, you may hide both buttons:rust[ using `without_record_navigation`]:go[ using `WithoutRecordNavigation`]:php[ by returning `false` from `hasRecordNavigation`]. You can then use `J` and `K` as shortcuts for actions:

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
| List access | `view_any` | `ViewAny` | `viewAny` | Decide who may browse the list. |
| Position | `count_limit` | `CountLimit` | | Limit how far the table counts. |
| Navigation | `without_record_navigation` | `WithoutRecordNavigation` | `hasRecordNavigation` | Remove both buttons and their shortcuts. |
