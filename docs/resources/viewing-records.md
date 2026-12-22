---
title: Viewing Records
description: Show a record read-only, give readers their own permission and choose the buttons above it.
type: how-to
related:
  - resources/listing-records
  - resources/editing-records
  - resources/record-pages
  - infolists/index
filament: ViewRecord
---

## Introduction

The View page lets your team read a record without opening it for editing. By default, it shows a read-only copy of the form you define with :rust[`form`]:go[`Form`]. If the form only contains the order number, that's all the reader sees:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/view-page-3]{meta='title="src/admin/resources/orders.rs" preview="The View page for order 10263 with a read-only Number field and an Edit button."'}

::include[../../go/examples/shop/docs/resources/pages/view-page/reading/orders.go#resources/pages/view-page-3]{meta='title="admin/orders.go"'}

## Letting someone read a record they can't edit

By default, Halogen asks the policy's :rust[`update`]:go[`Update`] ability whether the user may view a record. You may give readers their own :rust[`view`]:go[`View`] ability instead.

For example, everyone on the team may read a shipped order, but only an admin may change it:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/view-page-2]{meta='title="src/models/order.rs"'}

::include[../../go/examples/shop/docs/resources/pages/view-page/policies/orders.go#resources/pages/view-page-2]{meta='title="policies/orders.go"'}

:::go
Set `View` to `policies.ViewOrder` in the resource's `Policy`, as in the first example.
:::

The **Edit** button only appears for someone who may edit that order.

## Choosing what to show

A packing team needs more than an order number. You may give View its own [infolist](../infolists/index.md) using the :rust[`infolist`]:go[`Infolist`] method:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/view-page-1]{meta='title="src/admin/resources/orders.rs" preview="Order 10263 with a Shipped badge, the customer, total, dates, destination, two items and delivery notes."'}

::include[../../go/examples/shop/docs/resources/pages/view-page/admin/orders.go#resources/pages/view-page-1]{meta='title="admin/orders.go"'}

An infolist lets you show each item and its price without adding fields to the order form. Changing the infolist leaves Create and Edit alone.

## Adding actions above the record

By default, the header offers **Edit**. The :rust[`view_header_actions`]:go[`ViewHeaderActions`] method replaces the actions in the header. Include the Edit action to keep it beside a link to the packing slip.

Use :rust[`UrlAction::new`]:go[`NewURLAction`] for a button that opens a link, and :rust[`url_with`]:go[`URLFunc`] to build the link from the record. :rust[Pass it to `add_url`. ]Use :rust[`open_url_in_new_tab`]:go[`OpenURLInNewTab`] to keep the order open:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/view-page-4]{meta='title="src/admin/resources/orders.rs" preview="Order 10263 with Packing slip and Edit buttons above the order number."'}

::include[../../go/examples/shop/docs/resources/pages/view-page/header/orders.go#resources/pages/view-page-4]{meta='title="admin/orders.go"'}

You may also put an [action](../actions/index.md) that changes the order here.

## Opening a record in a modal

If someone only needs to check a category name, you may keep them on the list. Use :rust[`record_actions`]:go[`RecordActions`] to add a View action.

:rust[The `add_with` method lets you customize `ViewAction`.]:go[Create the action with `NewViewAction`.] Call :rust[`in_modal`]:go[`InModal`] to open the category over the list:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/view-page-5]{meta='title="src/admin/resources/categories.rs" preview="The open row menu for Headphones offering View, Edit and Delete."'}

::include[../../go/examples/shop/docs/resources/pages/view-page/admin/categories.go#resources/pages/view-page-5]{meta='title="admin/categories.go"'}

A [simple resource](listing-records.md#simple-resources) already opens Create and Edit in modals. View still has its own page, even when this action opens a modal.

## Available methods

These methods control how your team reads a record.

| Option | Rust | Go | Does |
|---|---|---|---|
| Permission | `view`, `update` | `View`, `Update` | Allow reading separately or use the edit permission. |
| Default layout | `form` | `Form` | Show the form read-only. |
| Summary | `infolist` | `Infolist` | Give View its own layout. |
| Header | `view_header_actions` | `ViewHeaderActions` | Choose the buttons above the record. |
| Link | `add_url`, `UrlAction::new`, `url_with`, `open_url_in_new_tab` | `NewURLAction`, `URLFunc`, `OpenURLInNewTab` | Open a link built from the record. |
| Row | `record_actions`, `add_with::<ViewAction>`, `in_modal` | `RecordActions`, `NewViewAction`, `InModal` | Open View over the list. |
