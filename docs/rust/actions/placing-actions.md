---
title: Place actions on pages
description: Register actions in resource rows, headers, menus, relation managers and pages, with placement and panel checks at boot.
type: how-to
related:
  - actions/write-an-action
  - actions/bulk-actions
  - panels/command-palette
  - actions/built-in-actions
prerequisites:
  - actions
filament: Action
---

Place an [action](write-an-action.md) where the team chooses its target. A row supplies one record, the selection bar supplies several and a page header can offer work independent of either.

## List a resource's actions

| Resource method | Placement | Default |
|---|---|---|
| `record_actions` | List rows | Menu with Edit and Delete |
| `toolbar_actions` | Toolbar and selection bar | Selection delete |
| `index_header_actions` | List header | Export and import when configured |
| `create_header_actions` | Create header | No actions |
| `edit_header_actions` | Edit header | View and Delete |
| `view_header_actions` | View header | Edit |

Declaring a list replaces its defaults. This `record_actions` function takes and returns `Actions<OrderResource>`. It puts shipping beside a menu containing a link to the customer and two built-in actions.

::include[../../../rust/examples/shop/docs/actions/src/placing_actions.rs#actions/placing-actions/1]{meta='title="src/admin/resources/orders.rs"'}

Use `add` for a record action, `add_with` to adjust it at this placement and `add_url` for a record link. For work without a record use `add_resource_action` or `add_resource_url`. `BulkActions<R>` accepts per-record and collection actions. The compiler checks the target type.

## Group actions in a menu

Groups open behind an icon button by default. Choose the group type that matches the list.

| Group | Where it belongs | Contents |
|---|---|---|
| `ActionGroup<R>` | Row or record header | Record actions, links and nested groups |
| `BulkActionGroup<R>` | Selection bar | [Bulk and collection actions](bulk-actions.md) |
| `PageActionGroup<P>` | Page or dashboard header | Page actions and nested groups |

A nested group forms a section with a divider and optional label. Above, **Customer** groups the link before **Edit** and **Delete**. `button_group` keeps shipping visible without opening the menu.

Record and page groups share these controls.

| Method | Takes | Does |
|---|---|---|
| `add`, `add_with` | An action type | Register an action and optionally adjust its definition here. |
| `group` | A group of the same kind | Start a menu section. |
| `label`, `tooltip` | `impl Into<Label>` | Name the group, even when only its icon is visible, and explain it on hover and focus. |
| `icon`, `color` | `Icon`, `Color` | Choose the symbol and tone. |
| `button`, `link`, `icon_button`, `badge` | Nothing | Choose how the user opens the menu. |
| `outlined`, `size`, `icon_position` | Nothing, `ActionSize`, `IconPosition` | Control the outline, dimensions and icon position. |
| `labeled_from` | `ContainerSize` | Hide the label below this width. |
| `count_badge` | `Badge` | Show a badge after the label, or on the corner of an icon button. |
| `dropdown_placement` | `DropdownPlacement` | Set the opening direction and alignment. |
| `dropdown_width` | `Width` | Override sizing to the longest label. |

`ActionGroup` also takes `add_url`, `max_height` in pixels before scrolling and `button_group`. A nested section in a button group becomes a menu at the end of the row.

Register each action once across the list and its groups. Duplicates fail boot with “the action `archive-sold-out` is added twice: add it once”. If two types share an ID, the error names both types and that ID.

## Run an action on no record

Use `ResourceAction<OrderResource>` for a command that chooses its own records. `CancelStaleOrders` asks an admin to confirm and cancels pending orders placed more than 30 days ago.

::include[../../../rust/examples/shop/docs/actions/src/placing_actions.rs#actions/placing-actions/2]{meta='title="src/admin/actions/cancel_stale_orders.rs" preview="A Cancel stale orders confirmation over the orders list, saying that pending orders placed more than 30 days ago are cancelled."'}

Register it with `add_resource_action` in a header or toolbar. `authorize` receives only the user. This example gives admins authority over all matching orders through `Order::query()`. If access varies by record, scope the query and check each write in the handler.

For navigation to a list with a count, use a [resource link](url-actions.md#open-a-list-from-its-header).

## On a page or a dashboard

Implement `PageAction<ShopDashboard>` for `ArchiveSoldOut`. The handler finds active products at zero stock and reports how many it archives. The `header_actions` function shows the registration in `PageActions<ShopDashboard>`.

::include[../../../rust/examples/shop/docs/actions/src/placing_actions.rs#actions/placing-actions/3]{meta='title="src/admin/dashboard.rs"'}

Use `header_actions` on a dashboard, schema page or [custom page](../../panels/pages.md#draw-a-custom-page). The endpoint checks both page admission and action authorization. `count_badge_with` reads a badge for the current user, which loads after the page. Denied actions disappear unless you choose a tooltip or notification.

To collect maintenance tasks, define `ReorderLowStock` as another action on `ShopDashboard` and bring both types into scope. This alternative header opens an outlined **Catalog** menu with a **Stock** section.

::include[../../../rust/examples/shop/docs/actions/src/placing_actions.rs#actions/placing-actions/4]{meta='title="src/admin/dashboard.rs"'}

The group disappears when the user can't see any of its actions. Each visible action keeps its confirmation and endpoint checks.

## In the user menu

For a change to the signed-in account, implement `PanelAction<User>`. `ChangeMyName` accepts one required name of up to 255 characters and updates the signed-in user.

::include[../../../rust/examples/shop/docs/actions/src/placing_actions.rs#actions/placing-actions/5]{meta='title="src/admin/actions/change_my_name.rs"'}

Pass `MenuItem::action::<ChangeMyName>()` to the panel's [user menu](../../panels/navigation.md#user-menu) through `user_menu_items`. The action has its own input and receives no resource record or upload scope.

## Show other actions in each panel

Use `in_panel` to vary a shared resource's list by `PanelId`. This version of `record_actions` offers shipping everywhere. The admin panel adds editing and deletion. The warehouse labels its edit operation **Add a packing note**.

::include[../../../rust/examples/shop/docs/actions/src/placing_actions.rs#actions/placing-actions/6]{meta='title="src/admin/resources/orders.rs"'}

A different label doesn't restrict editable fields. Each panel checks admission and the destination still checks access. [Relation managers](../../resources/relation-managers.md) have separate action lists and check the parent before related work. Entries and notification buttons can reuse a registered record action by type.

## See also

- How-to: [Act on many records](bulk-actions.md)
- How-to: [Link out with an action](url-actions.md)
- Reference: [Action definitions and results](reference.md)
- Testing: [Test actions](../testing/actions.md)
