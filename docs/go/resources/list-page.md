---
title: Customize the List page
description: Customize a resource's list with header actions, widgets, tabs, an empty state and a width, and add actions, columns and filters to every list.
type: how-to
related:
  - tables
  - tables/tabs
  - tables/empty-state
  - resources/widgets
  - users-and-access/authorization
prerequisites:
  - resources
filament: ListRecords
---

Start with the team's most frequent tasks on the [orders list](create-a-resource.md). Give packers tabs for order status and let admins cancel overdue orders from the header. The resource's [table](../tables/index.md) supplies the records, search, filters and pagination.

## Offer header actions

Pass `CancelUnpaidOrders` to `IndexHeaderActions`, wrapped in `action.NewResourceAction`. It implements `action.Resource`, whose `Authorize` and `Handle` take the user and no record, so it runs without a selected order. After confirmation it cancels the pending orders placed more than 14 days ago and reports how many it changed.

::include[../../../go/examples/shop/docs/resources/list-page/actions/orders.go#resources/list-page/1]{meta='title="admin/orders.go"'}

The action's name, `cancel-unpaid-orders`, comes from its type's name. The handler queries the whole store through `model.Query`. For orders restricted by user or tenant, start its query from the resource's [`ScopedQuery`](../../users-and-access/authorization.md#reuse-the-scope-in-your-own-code) instead.

Only admins see **Cancel unpaid orders**. A direct request from staff answers `403` with the reason that `auth.Deny` gives. The action appears before the create button, whose visibility depends on the policy's `Create`. Actions that don't fit move into **More**.

`IndexHeaderActions` replaces the default placement of Export and Import. Add `action.NewExportAction()` or `action.NewImportAction()` to the list to keep them. The panel refuses to boot with a header action that needs a record:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its list's header actions hold the mark-as-shipped action, which runs on a record, and the page has none: show it in RecordActions, EditHeaderActions or ViewHeaderActions
```

## Add a summary above the records [#put-widgets-above-the-list]

Place `OrdersByStatus` between the page heading and the table. Import Halogen's `widgets` package as `halogenwidgets` beside Shop's `shop/admin/widgets`, and keep the widget to the list with `On(halogenwidgets.PageIndex)`.

::include[../../../go/examples/shop/docs/resources/list-page/widgets/orders.go#resources/list-page/2]{meta='title="admin/orders.go"'}

Users can read rows while [deferred widgets](widgets.md) load. For a summary after the rows, pass it to `FooterWidgets`.

## Offer task views [#split-the-list-into-tabs]

Use `Table.Tabs` to offer three views of the same list. **All** keeps every accessible order. **Pending** and **Shipped** each keep one status with `Filter`.

::include[../../../go/examples/shop/docs/resources/list-page/tabs/orders.go#resources/list-page/3]{meta='title="admin/orders.go"'}

`NewTab` labels each tab from its name unless `Label` sets another. The URL keeps the selected tab in `?tab=pending`. Users can switch tabs without changing their access scope. See [tab badges](../tables/tabs.md) to add the counts, and [lenses](lenses.md) for a view with columns or an order of its own.

## Explain an empty list

In the orders table, give a store awaiting its first sale a message that explains when orders appear.

::include[../../../go/examples/shop/docs/resources/list-page/emptystate/orders.go#resources/list-page/4]

To offer an action there, call [`EmptyStateAction`](../tables/empty-state.md) with the type of one of the resource's `IndexHeaderActions`. When a search or filter excludes every row, users see a separate message with reset controls.

## Set heading and width

The page heading defaults to the navigation label, and `PageHeadingFunc` sets another for the user. A top-level list omits the breadcrumb that would repeat it. For a wide table, set `MaxContentWidth` on the resource, which applies to each of its pages in place of the panel's width.

::include[../../../go/examples/shop/docs/resources/list-page/width/orders.go#resources/list-page/5]{meta='title="admin/orders.go"'}

The page places tabs after header widgets and the toolbar above the rows. Selecting rows brings up a count and bulk actions in the toolbar. Pagination follows the records. The [table layout](../tables/layout.md) switches to cards based on container width.

## Add actions, columns and filters to every resource [#add-actions-and-columns-to-every-resource]

Use `Panel.ResourcesFunc` to add **Flag for an admin** and a toggleable **Changes** column after each resource's own actions and columns. The function runs once per resource as the panel checks its configuration, plugins' resources included, and skips nested resources. It receives the resource as a `halogen.PanelResource` and returns the updated `ResourceAdditions`.

::include[../../../go/examples/shop/docs/resources/list-page/panel/panel.go#resources/list-page/6]{meta='title="admin/panel.go"'}

`FlagForAdmin` implements `action.PanelRecord`, whose `Handle` receives the resource's slug and the record's route key rather than a typed record. `Ability(schema.RecordAbilityView)` shows it to everyone who may view the record. It sends each admin a [database notification](../../panels/notifications.md#database).

The column's function receives the slug, the route keys of the current page and the user, `nil` for a guest, and returns the values by key. It counts the [activity log's](activity-log.md) entries, which key each record by its ID. That comparison works directly for customers, whose route key is their ID. For orders and products, translate numbers or slugs to IDs before counting and return the counts under the original route keys.

A record without a value shows an empty cell, or the column's `Placeholder`. Added columns support neither sorting nor search, and exports leave them out.

| Addition | Built with | Required access |
|---|---|---|
| `AddHeaderAction` | `action.NewPanelResourceAction` | Its `Ability`, `ViewAny` by default, then its `Authorize` |
| `AddRecordAction` | `action.NewPanelRecordAction` | Its `Ability` over the record: view, update (default) or delete |
| `AddRecordHeaderAction` | `action.NewPanelRecordAction` | As `AddRecordAction`, in the View and edit pages' headers |
| `AddBulkAction` | `action.NewPanelBulkAction` | Its `Ability` on each selected row, update by default |
| `AddColumn` | `halogen.NewPanelColumn` | The list's `ViewAny` |
| `AddFilter` | `halogen.NewPanelFilter` | The list's `ViewAny` |

The policy checks access again when an action runs. An out-of-scope record answers `404`, and a policy denial `403`. Sensitive actions can [ask for a password](../actions/confirmation.md#ask-for-the-password-first). Only a bulk action takes `Atomic`, which [writes the whole selection or none of it](../actions/bulk-actions.md#run-on-all-or-none).

The panel refuses to boot when an addition takes a name that the resource's own actions, columns or filters use, a lens's included, or another addition's. It refuses an added action that downloads, patches rows optimistically, starts its modal from a record, shows a record's `Content`, or reads its label, icon, color or badge from a record. It also refuses an added header action that is undoable, requires a version or is queued. Each problem names the resource:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's ResourcesFunc on its orders resource: it adds the changes column, whose name the resource's own columns or another addition use: give it another
```

An action added to one resource's own lists, rather than through `ResourcesFunc`, fails too: a panel-wide action runs on every resource of a panel.

### Filter by the plugin's own rows [#add-a-filter]

`AddFilter` adds a filter whose query reads your own tables and never the resource's, as a plugin that keeps its rows beside the host's models needs. This panel gives the products' list a **Tagged** filter, which keeps the products that hold any of the chosen tags. The function picks the products out by their slug and leaves every other resource as it is.

::include[../../../go/examples/shop/docs/resources/list-page/filter/panel.go#resources/list-page/tagged-filter]{meta='title="admin/panel.go"'}

`NewPanelFilter` takes the filter's name, its key in `?filter[tagged][]=`, and a function of the resource's slug, the chosen values and the user, `nil` for a guest. The function returns a `*db.Query` that selects one column, and the panel keeps the records whose primary key that column holds: `products.id in (select product_id from product_tag where tag_id in (…))`.

The filter is a select. `SearchResultsFunc` finds the options as the user types, from the table's filter-options endpoint, and `OptionLabelsFunc` labels the chosen values for the chips above the list. A value that `OptionLabelsFunc` leaves out never reaches the query, and a filter that keeps no value leaves the list whole. For a short, fixed list, give `Options` instead, as `form.Option("2", "Gift idea")`. `Multiple`, `Placeholder` and `AlwaysVisible` work as on a table's own [select filter](../tables/select-filter.md#selectfilterquery).

From there the filter works as one of the resource's own: in the filters form and its chips, in the URL, in [saved views](../tables/saved-views.md), in the `filter` of the [HTTP API](../../integrations/http-api.md#read-lists-and-records) and of the [MCP server](../../integrations/mcp-server.md), and in an export of the filtered list. A resource's [lenses](lenses.md) take it too, and a guest's list under [guest access](../../users-and-access/authorization.md#guest-access) passes `nil` as the user. It runs in the panel whose `ResourcesFunc` adds it, so a resource that two panels list has the filter in that panel alone. The resource's `ViewAny` still decides who reads the list.

The panel refuses to boot a filter without a name or without options, one that sets both `Options` and `SearchResultsFunc`, and one whose `SearchResultsFunc` and `OptionLabelsFunc` don't come together. It also refuses a filter on a resource over a [record store](record-stores.md), since the store lists its records itself:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's ResourcesFunc on its photos resource: it adds the tagged filter to a resource over a record store, which lists its records itself: a filter that the panel adds narrows a model's query
```

## Verify the list

Check the tabs and both empty states as a user with list access. Test a denied visit and each added action separately. For the count column, include a resource whose URL uses a different key from its activity entries. For the added filter, filter by a tag and by an ID that names no tag, which leaves the list whole.

## See also

- How-to: [Save and share views](../tables/saved-views.md)
- How-to: [Authorize a resource](../../users-and-access/authorization.md)
- Reference: [Plugin registration and lifecycle](../../extending/build-a-plugin.md#registration)
- Testing: [Test resource pages and writes](../testing/resources.md)
