---
title: Add a View page
description: Display a record with an infolist or read-only form, a view policy, header actions, related records and the way to the next record.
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

Give users an order's summary at `/admin/orders/10263`. A [registered resource](create-a-resource.md) shows its form on the View page, or an [infolist](../../infolists/index.md) of its own.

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

The `packing_slip` helper builds a `UrlAction<Order>` from the order's number, and your application serves and authorizes the print route. Halogen checks each [header action](../../actions/placing-actions.md) that runs on the record.

## Read without leaving the list

A category list groups **View**, **Edit** and **Delete** in the row's menu, with `ViewAction` opening in a modal through `in_modal()` inside `add_with`.

::include[../../../rust/examples/shop/docs/resources/src/view_page.rs#resources/view-page/5]{meta='title="src/admin/resources/categories.rs"'}

The modal asks the same policy and shows the category's name read-only, or the resource's infolist when it has one.

## Move through the list

A user who opens a record from a list goes on to the next one from its page. **Previous record** and **Next record** stand beside the header's actions on the View and [Edit](edit-page.md) pages, with the record's place, such as **2 of 40**, and `K` and `J` press them. Support staff open the first order of the **Pending** tab and work to the end of it without going back.

The pages follow the list as it was: its tab, search, filters, sort and group, or its [lens](lenses.md). The record's URL carries them in `list`, so a reload, the history and a shared link keep the same order, and a save stays in the list. A page that was opened from elsewhere, such as from global search or a notification, shows neither button.

- The list's own query finds the neighbours, for the user who looks: the [scope](../../users-and-access/authorization.md), the tenant and `view_any` apply as they do on the list. A shared link shows its reader their own records alone.
- The policy answers for each neighbour. The View page skips a record whose `view` refuses the user, and the edit page one whose `update` does, and either stops after 100 refusals in a row.
- A record that leaves the list, as an approved order leaves **Pending**, keeps its neighbours and loses its place.
- The place and the total stop at the table's `count_limit`, and at 10,000 without one. Past it, the page shows the place alone, then neither.

The page reads its neighbours after it shows, with queries that read a few rows along the sort. An index on the sorted column keeps them short on a large table. A sort by a closure of its own, `Sort::named`, and a search by relevance have no such order, and lead through the first 1,000 records.

Turn it off where the next record means nothing to the reader. Staff open a customer for the call they are on, so this resource does:

::include[../../../rust/examples/shop/docs/resources/src/view_page.rs#resources/view-page/without-record-navigation]{meta='title="src/admin/resources/customers.rs"'}

A [record store](record-stores.md) lists its records itself, so its pages have no neighbours.

## Add related information

[Relation managers](relation-managers.md) on the View page keep their rows' **View** actions and leave out the controls that write. A [widget](widgets.md) on `WidgetPage::View` gives a summary, and a [record page](record-pages.md) in the same sub-navigation gives a larger task its own page.

Test a reader and an editor, and check that the page's props hold no value that the reader shouldn't receive.

## See also

- Reference: [TextEntry](../../infolists/text-entry.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
