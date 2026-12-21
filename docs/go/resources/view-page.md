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

Here the edit form asks for the order's number alone, while the View page's `Infolist` shows the customer, the status and the shipping details in two columns, each item with its quantity and unit price, and the items and the notes across the whole width.

::include[../../../go/examples/shop/docs/resources/view-page/admin/orders.go#resources/view-page/1]{meta='title="admin/orders.go"'}

`entries.New` takes the entries and the layout components that arrange them, and `Columns` lays them out in a grid. The status badge takes its words and colors from `Labels` and `Colors`, and [TextEntry](../infolists/text-entry.md) lists the other formats. The page receives the values that its visible entries read, and an entry that `VisibleFor` hides from the user leaves the page with its value.

Without `Infolist`, the View page shows the form, read-only: choices show their labels, empty values a dash, and rich content keeps its formatting. The renderer leaves out hints, placeholders and editing toolbars, and some complex fields keep their read-only controls.

## Separate reading from editing

The View page asks the policy's `View` when the policy has one, and its `Update` when it doesn't. This policy has a `ViewOrder` of its own, so staff read the shipped orders that they can't edit: staff edit the open orders alone, and admins any order.

::include[../../../go/examples/shop/docs/resources/view-page/policies/orders.go#resources/view-page/2]{meta='title="policies/orders.go"'}

Name it as the `View` of the resource's `halogen.Policy`. This version has no infolist, so its View page shows the order's number from the form.

::include[../../../go/examples/shop/docs/resources/view-page/reading/orders.go#resources/view-page/3]{meta='title="admin/orders.go"'}

A resource refuses to boot with a policy that leaves out `ViewAny`, `Create`, `Update` or `Delete`, while `View` may be left out. `make:halogen-resource --view` writes the resource with a `View` ability of its own. A list's row opens the edit page when the user may update the record, and else the View page when they may [read it](../../users-and-access/authorization.md#policies-and-scopes).

## Place record operations in the header

The View page offers **Edit** to the users who may update the order. `ViewHeaderActions` replaces that default, so add `action.NewEditAction()` to keep it beside **Packing slip**.

::include[../../../go/examples/shop/docs/resources/view-page/header/orders.go#resources/view-page/4]{meta='title="admin/orders.go"'}

The `packingSlip` helper builds an `action.URLAction` from the order's number, and your application serves and authorizes the print route. A URL action runs nothing on the server, and a record whose URL is empty, or whose scheme is none of `http`, `https`, `mailto` and `tel`, doesn't show it. Halogen checks each [header action](../actions/placing-actions.md) that runs on the record, as [Write an action](../actions/write-an-action.md) describes.

## Read without leaving the list

A category list groups **View**, **Edit** and **Delete** in the row's menu, with `action.NewViewAction().InModal()` opening the record in a modal.

::include[../../../go/examples/shop/docs/resources/view-page/admin/categories.go#resources/view-page/5]{meta='title="admin/categories.go"'}

The modal loads the record as a partial reload of the View page, which the server authorizes under the same policy as a visit to the page. It shows the category's name read-only, or the resource's infolist when it has one.

## Add related information

A [relation manager](relation-managers.md) on the View page keeps its rows' **View** action and leaves out the controls that write, which stay on the edit page. A [widget](widgets.md) on `widgets.PageView` gives a summary, and a [record page](record-pages.md) in the same sub-navigation gives a larger task its own page.

Test a reader and an editor, and check that the page's props hold no value that the reader shouldn't receive.

## See also

- Reference: [TextEntry](../infolists/text-entry.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
