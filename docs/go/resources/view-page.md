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

Give readers a record page with an infolist or a read-only rendering of the resource form.

Every resource has a View page at its record's URL. [Decide who may use a panel](../users-and-access/panel-access.md) covers who reaches the panel; the resource's policy decides who reads each record and who changes it.

## Build a read-only summary

Declare an infolist with `Resource.Infolist` when the read page needs a different structure from Edit:

::include[../../../go/examples/shop/docs/resources/view-page/admin/orders.go#resources/view-page/1]{meta='title="admin/orders.go"'}

`entries.New` takes the entries and the layout components that arrange them, and `Columns` lays them out in a grid. Only the attributes that the entries read reach the page. An entry that `VisibleFor` hides from the user leaves the page with its value. Layout components such as `form.NewSection` and `form.NewGrid` arrange the summary into sections and columns.

The View route is `/admin/orders/10263`, by the order's route key. Without an infolist, the form displays values under labels: choices use labels, empty values use a dash and rich content renders as content. Hints, placeholders and editing toolbars are omitted. Complex fields can retain read-only controls.

## Separate reading from editing

Write an ability that lets a user read an order, beside the others of the order's policy:

::include[../../../go/examples/shop/docs/resources/view-page/policies/orders.go#resources/view-page/2]{meta='title="policies/orders.go"'}

Then name it as the `View` of the resource's `halogen.Policy`:

::include[../../../go/examples/shop/docs/resources/view-page/reading/orders.go#resources/view-page/3]{meta='title="admin/orders.go"'}

A policy without `View` lets each user view the records they may update. `View` is the one ability that a resource may leave out: the boot refuses a policy without `ViewAny`, `Create`, `Update` or `Delete`. A list row opens Edit when the user may update the record, otherwise View when they may view it.

## Place record operations in the header

The View page's header shows **Edit**, to the users who may update the record. `ViewHeaderActions` replaces that default:

::include[../../../go/examples/shop/docs/resources/view-page/header/orders.go#resources/view-page/4]{meta='title="admin/orders.go"'}

Each action checks its own authorization. A URL action links elsewhere and runs nothing on the server; a record whose URL is empty, or whose scheme is none of `http`, `https`, `mailto` and `tel`, doesn't show it. A record action runs under its own checks of the record. [Write an action](../actions/write-an-action.md) covers the actions that run on the server.

## Read without leaving the list

Open the record from the list's row with `action.NewViewAction().InModal()`:

::include[../../../go/examples/shop/docs/resources/view-page/admin/categories.go#resources/view-page/5]{meta='title="admin/categories.go"'}

The modal loads the View page's record as a partial reload, which the server authorizes as a visit to the page, under the same policy, and shows its infolist or its read-only form. It changes presentation rather than access.

## Add related information

A relation manager shows on the View page below the record, and there it only reads: its rows offer the built-in **View** alone, and its header and toolbar offer nothing. Its writes stay on the edit page.

Test a reader who can't update the record as well as an editor. Assert that hidden entry values don't appear in page props.

## See also

- How-to: [Write an action](../actions/write-an-action.md)
- Reference: [Relationship and aggregate columns](../tables/relationship-columns.md)
- Explanation: [How a panel handles a request](../concepts/request-lifecycle.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
