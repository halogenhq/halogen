---
title: Place actions on pages
description: List actions in rows, headers, menus, dashboards and the user menu, and give each panel its own, with every placement checked at boot.
type: how-to
related:
  - actions/write-an-action
  - actions/bulk-actions
  - actions/key-bindings
  - actions/built-in-actions
prerequisites:
  - actions
filament: Action
---

Place an [action](write-an-action.md) where the team chooses its target. A row supplies one record, the selection bar supplies several, and a page header can offer work that needs neither.

## List a resource's actions

Each method of `halogen.Resource` sets one place's actions:

| Method | Place | Default |
|---|---|---|
| `RecordActions` | List rows | A menu of Edit and Delete |
| `ToolbarActions` | Toolbar and selection bar | Bulk Delete |
| `IndexHeaderActions` | List header | Import and Export when the resource has them and the toolbar doesn't |
| `CreateHeaderActions` | Create page header | None |
| `EditHeaderActions` | Edit page header | View and Delete |
| `ViewHeaderActions` | View page header | Edit |

A list that you declare replaces its defaults. `WithoutEditPage` takes Edit out of the row's default menu, and the edit and View headers' defaults with it. These orders ship from a button in the row, beside a menu that links to the customer and holds two [built-in actions](built-in-actions.md):

::include[../../../go/examples/shop/docs/actions/placing-actions/admin/orders.go#actions/placing-actions/1]{meta='title="admin/orders.go"'}

`customers` is the panel's own customers resource, whose `EditURL` gives the link its address. Wrap a record action in `action.NewRecordAction`, a bulk one in `action.NewBulkAction` and an action that runs on no record in `action.NewResourceAction`. The panel checks each place when it boots, so a bulk action among the rows stops the application with the list that takes it.

## Group actions in a menu

`action.NewActionGroup` opens its actions from one icon button, whatever it holds: record, bulk, resource or page actions, links and other groups. A group inside a menu is a section of it, with a divider and an optional label, as **Customer** is above. `ButtonGroup` shows the actions side by side instead, which keeps shipping in view.

| Method | Takes | Does |
|---|---|---|
| `Label`, `Tooltip` | `string` or an `i18n.Label` | Names the menu, even when only its icon shows, and explains it on hover. |
| `Icon`, `Color` | `schema.Icon`, `schema.Color` | Chooses the symbol and tone. |
| `Button`, `Link`, `IconButton`, `Badge` | None | Chooses how the trigger looks. |
| `Outlined`, `Size`, `IconPosition` | None, `schema.ActionSize`, `schema.IconPosition` | Controls the outline, dimensions and side of the icon. |
| `LabeledFrom` | `schema.ContainerSize` | Shows the icon alone below this width. |
| `CountBadge` | `schema.NavigationBadge` | Puts a badge on the trigger. |
| `DropdownPlacement` | `schema.DropdownPlacement` | Sets where the menu opens beside its trigger. |
| `DropdownWidth` | `schema.Width` | Sets how wide the menu is at most. |
| `MaxHeight` | `int64`, in pixels | Scrolls a taller menu. |
| `ButtonGroup` | None | Shows the actions as a row of buttons. |

Place each action once across a list and its groups. A second one stops the application at boot, as `its record actions hold the mark-as-shipped action twice: show it once` for a resource's rows.

## Run an action on no record

`action.Resource` is an action that chooses its own records. `CancelStaleOrders` asks an admin to confirm, then cancels the pending orders placed more than 30 days ago:

::include[../../../go/examples/shop/docs/actions/placing-actions/admin/cancel_stale_orders.go#actions/placing-actions/2]{meta='title="admin/cancel_stale_orders.go"'}

List `action.NewResourceAction(CancelStaleOrders{})` in `IndexHeaderActions`, another header or `ToolbarActions`. `Authorize` receives the user alone, and the update covers every order that matches. When access differs by record, scope the query and check each write in `Handle`.

To send the user to a list with a count instead, use a [link in the list's header](url-actions.md#open-a-list-from-its-header).

## On a page or a dashboard

A page's action implements `action.Page`. `ArchiveSoldOut` archives the active products with no units left and reports how many, from the header of the dashboard:

::include[../../../go/examples/shop/docs/actions/placing-actions/admin/dashboard.go#actions/placing-actions/3]{meta='title="admin/dashboard.go"'}

`HeaderActions` takes page actions on a dashboard, a [schema page](../pages/index.md) or a [custom page](../pages/custom-pages.md), each wrapped in `action.NewPageAction`. A run checks access to the page, then the action's `Authorize`. A denied action is hidden unless its definition sets `AuthorizationTooltip` or `AuthorizationNotification`. `CountBadgeFunc` reads a badge for the user once the page shows.

To gather the upkeep in one place, declare a `ReorderLowStock` page action and group both. This header opens an outlined **Catalog** menu with a **Stock** section:

::include[../../../go/examples/shop/docs/actions/placing-actions/menu/dashboard.go#actions/placing-actions/4]{meta='title="admin/dashboard.go"'}

The menu disappears for a user who can see none of its actions. Each action keeps its own confirmation and checks.

## In the user menu

A change to the signed-in account implements `action.UserMenu`. `ChangeMyName` asks for a name of up to 255 characters and writes it on the user:

::include[../../../go/examples/shop/docs/actions/placing-actions/admin/change_my_name.go#actions/placing-actions/5]{meta='title="admin/change_my_name.go"'}

Pass `navigation.NewActionMenuItem(action.NewUserMenuAction(ChangeMyName{}))` to the panel's [`UserMenuItems`](../panels/user-menu.md). The menu has no record and no upload endpoint, so its modal can hold neither a relationship select nor a file upload.

## Show other actions in each panel

Each call of `admin.Orders()` returns a resource of its own, so another panel lists other actions on it and leaves the admin panel's as they are. The warehouse ships orders and adds packing notes to them, and has no Delete:

::include[../../../go/examples/shop/docs/actions/placing-actions/warehouse/panel.go#actions/placing-actions/6]{meta='title="warehouse/panel.go"'}

Another label doesn't narrow what the edit page shows, and the policy still decides who may open it. [Run several panels](../panels/multiple-panels.md) covers the rest of the second panel. [Relation managers](../resources/relation-managers.md) list their own actions and check the parent before its records.

## See also

- How-to: [Act on many records](bulk-actions.md)
- How-to: [Link out with an action](url-actions.md)
- Reference: [Action definitions and results](reference.md)
- Testing: [Test actions](../testing/actions.md)
