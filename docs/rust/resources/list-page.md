---
title: Customize the List page
description: Customize a resource's list with header actions, widgets, tabs, an empty state and a width, and add actions and columns to every list.
type: how-to
related:
  - tables
  - tables/tabs
  - tables/empty-state
  - resources/widgets
  - resources/authorization
prerequisites:
  - resources
filament: ListRecords
---

Start with the team's most frequent tasks on the [orders list](create-a-resource.md). Give packers tabs for order status and let admins cancel overdue orders from the header. The resource's [table](../tables/index.md) supplies the records, search, filters and pagination.

## Offer header actions

Add `CancelUnpaidOrders` to `index_header_actions`. It implements `ResourceAction<OrderResource>`, so it can run without a selected order. After confirmation it cancels pending orders older than 14 days and reports how many it changed.

::include[../../../rust/examples/shop/docs/resources/src/list_page.rs#resources/list-page/1]{meta='title="src/admin/resources/orders.rs" preview="An Orders list with Cancel unpaid orders and New order buttons in its header, a search field and three order numbers."'}

The action queries the whole store through `Order::query()`. For orders restricted by user or tenant, start the handler's query with [`OrderResource::scoped_query`](scoping.md) and the acting user.

Only admins see **Cancel unpaid orders**. A direct request from staff returns `403`. The action appears before the create button, whose visibility depends on `create`. Actions that don't fit move into **More**.

The header method replaces default import and export placement. Add `add_import()` or `add_export()` to retain them. Boot rejects a header action that needs a record.

## Add a summary above the records [#put-widgets-above-the-list]

Place `OrdersByStatus` between the page heading and the table. Import the widget from `crate::admin::widgets` and restrict its registration to `WidgetPage::Index`.

::include[../../../rust/examples/shop/docs/resources/src/list_page.rs#resources/list-page/2]{meta='title="src/admin/resources/orders.rs"'}

Users can read rows while [deferred widgets](widgets.md) load. For a summary after the rows, register it in `footer_widgets`.

## Offer task views [#split-the-list-into-tabs]

Use `Table::tabs` to offer three views of the same list. **All** keeps every accessible order. **Pending** and **Shipped** each apply one status condition.

::include[../../../rust/examples/shop/docs/resources/src/list_page.rs#resources/list-page/3]{meta='title="src/admin/resources/orders.rs" preview="An Orders list with All, Pending and Shipped tabs above three order numbers."'}

The URL keeps the selected tab in `?tab=pending`. Users can switch tabs without changing their access scope. See [tab badges](../tables/tabs.md) to add the counts, and [lenses](lenses.md) for a view with columns or an order of its own.

## Explain an empty list

In `OrderResource::table`, give a store awaiting its first sale a message that explains when orders appear.

::include[../../../rust/examples/shop/docs/resources/src/list_page.rs#resources/list-page/4]

To offer a header action there, call `empty_state_action::<A>()`. When a search or filter excludes every row, users see a separate message with reset controls.

## Set heading and width

The page heading defaults to the navigation label. A top-level list omits the breadcrumb that would repeat it. For a wide table, import `halogen::Width` and use this attribute on `impl OrderResource`.

::include[../../../rust/examples/shop/docs/resources/src/list_page.rs#resources/list-page/5]{meta='title="src/admin/resources/orders.rs"'}

The page places tabs after header widgets and the toolbar above the rows. Selecting rows brings up a count and bulk actions in the toolbar. Pagination follows the records. The [table layout](../tables/layout.md) switches to cards based on container width.

## Add actions and columns to every resource

Use `Panel::resources_with` to add **Flag for an admin** and a toggleable **Changes** column after each resource's own actions and columns. The closure runs once per resource at boot after plugin registration. It reads `ResourceIdentity` to skip nested resources and returns the updated `ResourceAdditions`.

::include[../../../rust/examples/shop/docs/resources/src/list_page.rs#resources/list-page/6]{meta='title="src/admin/mod.rs"'}

The row action uses View access. Its handler receives the slug and route key through the resource identity and key arguments. It sends each admin a [database notification](../notifications/database.md).

The column callback receives the slug, the current page's route keys and an optional user. It looks up [activity entries](activity-log.md) by primary key. This comparison works directly for customers, whose route key is their ID. For orders and products, translate numbers or slugs to IDs before counting and return the counts under the original route keys.

A record without a value shows an empty cell, or the column's `placeholder`. Added columns support neither sorting nor search, and exports leave them out.

| Addition | Type | Required access |
|---|---|---|
| `add_header_action::<A>()` | `PanelResourceAction<User>` | `ABILITY` (default `view_any`), then `authorize` |
| `add_record_action::<A>()` | `PanelRecordAction<User>` | `view`, `update` (default) or `delete` |
| `add_bulk_action::<A>()` | `PanelBulkAction<User>` | `ABILITY` on each selected row |
| `add_column` | `PanelColumn` | The list's `view_any` |

The policy checks access again when an action runs. An out-of-scope record returns `404`. A policy denial returns `403`. Sensitive actions can [ask for a password](../actions/confirmation.md#ask-for-the-password-first).

With `database_transactions`, the action locks each record from the check through completion. Bulk runs normally use a transaction per record. An [atomic run](../actions/bulk-actions.md#run-on-all-or-none) uses one for the selection, even when the panel disables transactions. A failure rolls back the selection and marks the other rows unattempted. A skip rolls back its own row. Stores refuse atomic runs before writing.

Boot rejects duplicate names, rate limits and file inputs on these additions. Record and bulk actions can't require restore or force-delete access. Only bulk actions accept `atomic`, `success_notification_title` or `failure_notification_title`.

## Verify the list

Check the tabs and both empty states as a user with list access. Test a denied visit and each added action separately. For the count column, include a resource whose URL uses a different key from its activity entries.

## See also

- How-to: [Save and share views](../tables/saved-views.md)
- How-to: [Authorize a resource](authorization.md)
- Reference: [Plugin registration and lifecycle](../plugins/reference.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
