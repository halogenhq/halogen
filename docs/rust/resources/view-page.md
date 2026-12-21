---
title: Add a View page
description: Display a record with an infolist or read-only form, separate view authorization, header actions and related records.
type: how-to
related:
  - infolists
  - resources/record-pages
  - users-and-access/authorization
  - testing/resources
prerequisites:
  - resources
filament: ViewRecord
---

Give users an order's summary at `/admin/orders/10263`. A [registered resource](create-a-resource.md) shows its form on the View page, or an [infolist](../infolists/index.md) of its own.

## Build a read-only summary

Here the edit form asks for the order's number alone, while the View page's `Infolist<Order>` shows the customer, the status and the shipping details in two columns, each item with its quantity and unit price, and the items and the notes across the whole width.

::include[../../../rust/examples/shop/docs/resources/src/view_page.rs#resources/view-page/1]{meta='title="src/admin/resources/orders.rs" preview="The View page of order 10263 with an Edit button, showing its customer, Shipped status, total, dates, destination, two items and delivery notes."'}

`HasOptions` and `HasColor` give the status badge its labels and colors. The page receives the values that its visible entries need, and a hidden entry's value stays on the server.

Without `infolist`, the View page shows the form, read-only: choices show their labels, empty values a dash, and rich content keeps its formatting. The renderer leaves out hints, placeholders and editing toolbars, and some complex fields keep their read-only controls.

## Separate reading from editing

The View page asks the policy's `view` when the policy has one, and its `update` when it doesn't. This `OrderPolicy` has a `view` of its own, so staff read the shipped orders that they can't edit: staff edit the open orders alone, and admins any order.

::include[../../../rust/examples/shop/docs/resources/src/view_page.rs#resources/view-page/2]{meta='title="src/models/order.rs"'}

The resource takes the policy as it is, with no argument about `view`. This version has no infolist, so its View page shows the order's number from the form.

::include[../../../rust/examples/shop/docs/resources/src/view_page.rs#resources/view-page/3]{meta='title="src/admin/resources/orders.rs" preview="The View page of order 10263, showing its number, with an Edit button in its header."'}

`make:halogen-resource --view` writes the policy's `view` with the resource. A list's row opens the edit page when the user may update the record, and else the View page when they may [read it](../../users-and-access/authorization.md#policies-and-scopes).

## Place record operations in the header

The View page offers **Edit** to the users who may update the order. A `view_header_actions` replaces that default, so add `EditAction` to keep it beside **Packing slip**.

::include[../../../rust/examples/shop/docs/resources/src/view_page.rs#resources/view-page/4]{meta='title="src/admin/resources/orders.rs" preview="The View page of order 10263 with Packing slip and Edit buttons in its header."'}

The `packing_slip` helper builds a `UrlAction<Order>` from the order's number, and your application serves and authorizes the print route. Halogen checks each [header action](../actions/placing-actions.md) that runs on the record.

## Read without leaving the list

A category list groups **View**, **Edit** and **Delete** in the row's menu, with `ViewAction` opening in a modal through `in_modal()` inside `add_with`.

::include[../../../rust/examples/shop/docs/resources/src/view_page.rs#resources/view-page/5]{meta='title="src/admin/resources/categories.rs"'}

The modal asks the same policy and shows the category's name read-only, or the resource's infolist when it has one.

## Add related information

[Relation managers](relation-managers.md) on the View page keep their rows' **View** actions and leave out the controls that write. A [widget](widgets.md) on `WidgetPage::View` gives a summary, and a [record page](record-pages.md) in the same sub-navigation gives a larger task its own page.

Test a reader and an editor, and check that the page's props hold no value that the reader shouldn't receive.

## See also

- Reference: [TextEntry](../infolists/text-entry.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
