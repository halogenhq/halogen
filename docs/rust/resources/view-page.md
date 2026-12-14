---
title: Add a View page
description: Display a record with an infolist or read-only form, separate view authorization, header actions and related records.
type: how-to
related:
  - infolists
  - resources/record-pages
  - resources/authorization
  - testing/resources
prerequisites:
  - resources
filament: ViewRecord
---

Give users an order summary at `/admin/orders/10263`. A [registered resource](create-a-resource.md) can reuse its form for View or show a separate [infolist](../infolists/index.md).

## Build a read-only summary

Here Edit asks only for the order number. View uses `Infolist<Order>` to show the customer, status and shipping details in two columns. Each item shows its quantity and unit price. The items and notes span the full width.

::include[../../../rust/examples/shop/docs/resources/src/view_page.rs#resources/view-page/1]{meta='title="src/admin/resources/orders.rs" preview="The View page of order 10263 with an Edit button, showing its customer, Shipped status, total, dates, destination, two items and delivery notes."'}

`HasOptions` and `HasColor` supply the status badge's labels and colors. The page receives the values its visible entries need. A hidden entry's value stays on the server.

Omit `infolist` to show the form read-only. Choices show their labels, empty values show a dash and rich content keeps its formatting. The renderer omits hints, placeholders and editing toolbars. Some complex fields keep read-only controls.

## Separate reading from editing

By default, View checks `update`. Give `OrderPolicy` a separate `view` ability so staff can read shipped orders. In this policy, staff can edit only open orders. Admins can edit any order.

::include[../../../rust/examples/shop/docs/resources/src/view_page.rs#resources/view-page/2]{meta='title="src/models/order.rs"'}

Bring `OrderPolicy` into scope in the resource module and set `view = true`. This version omits the infolist, so View shows the order number from the form.

::include[../../../rust/examples/shop/docs/resources/src/view_page.rs#resources/view-page/3]{meta='title="src/admin/resources/orders.rs" preview="The View page of order 10263, showing its number, with an Edit button in its header."'}

With that flag, a missing `view` fails compilation. Pass `--view` when generating a policy to include it. A list row opens Edit if allowed, then falls back to View if the user has [read access](../concepts/authorization.md).

## Place record operations in the header

View offers **Edit** to users who can update the order. Defining `view_header_actions` replaces the default. Add `EditAction` explicitly to keep it beside **Packing slip**.

::include[../../../rust/examples/shop/docs/resources/src/view_page.rs#resources/view-page/4]{meta='title="src/admin/resources/orders.rs" preview="The View page of order 10263 with Packing slip and Edit buttons in its header."'}

The `packing_slip` helper builds a `UrlAction<Order>` from the order number. Your application serves and authorizes the print route. Halogen checks each [header action](../actions/placing-actions.md) that runs on the record.

## Read without leaving the list

For a category list, group **View**, **Edit** and **Delete** in the row menu. Configure `ViewAction` with `in_modal()` inside `add_with`.

::include[../../../rust/examples/shop/docs/resources/src/view_page.rs#resources/view-page/5]{meta='title="src/admin/resources/categories.rs"'}

The modal uses the same policy and displays the category name read-only. If the resource declares an infolist, the modal uses it too.

## Add related information

[Relation managers](relation-managers.md) on View keep row **View** actions and omit controls that write. Place a [widget](widgets.md) on `WidgetPage::View` for a summary. Give a larger task a [record page](record-pages.md) in the same sub-navigation.

Test both a reader and an editor. Check the page props for values the reader shouldn't receive.

## See also

- Reference: [TextEntry](../infolists/text-entry.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
