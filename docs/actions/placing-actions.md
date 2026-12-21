---
title: Placing actions
description: Place triggers on rows, in menus and in headers, or link to a filtered list without running a handler.
type: how-to
related:
  - actions
  - actions/reference
  - actions/bulk-actions
  - panels/command-palette
  - resources/linking
prerequisites:
  - actions
filament: Action
api:
  rust: halogen::action::Actions
  go: halogenhq.dev/halogen/action.Item
---

Put **Mark as shipped** on the order row and group less frequent tasks in a menu.

::include[../../rust/examples/shop/docs/actions/src/placing_actions.rs#actions/placing-actions/1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/actions/placing-actions/admin/orders.go#actions/placing-actions/1]{meta='title="admin/orders.go"'}

## Options

Declaring a list replaces its defaults. Each action ID must be unique across that list and its groups.

| Option | Rust | Go | Does |
|---|---|---|---|
| Row | `record_actions` | `RecordActions` | Replaces the **Edit** and **Delete** menu. |
| Toolbar | `toolbar_actions` | `ToolbarActions` | Sets toolbar and selection actions, initially bulk **Delete**. |
| List header | `index_header_actions` | `IndexHeaderActions` | Offers work without a record, such as Import or Export. |
| Create header | `create_header_actions` | `CreateHeaderActions` | Adds actions to an initially empty list. |
| Edit header | `edit_header_actions` | `EditHeaderActions` | Replaces **View** and **Delete**. |
| View header | `view_header_actions` | `ViewHeaderActions` | Replaces **Edit**. |
| Page header | `header_actions` | `HeaderActions` | Lists page actions. |

:::rust
Use `Actions::add` for a record and `add_with` to customize one placement. Use `BulkActions` for the toolbar and `PageActions` for pages. Each list takes `group`. Use `ActionGroup`, `BulkActionGroup` or `PageActionGroup` to match it.
:::

:::go
Wrap a record action in `action.NewRecordAction`. Use `action.NewActionGroup` to group items. The panel checks the placement of each item at boot. With `WithoutEditPage`, the default row menu omits **Edit**.
:::

### Triggers

An action group has its own trigger. Use the fixed styles for that trigger. Record actions can also read a label, icon, color or badge from the row.

| Option | Rust | Go | Does |
|---|---|---|---|
| Label | `label`, `label_with` | `Label`, `LabelFunc` | Names even an icon-only trigger. |
| Icon | `icon`, `icon_with` | `Icon`, `IconFunc` | Chooses the symbol. |
| Color | `color`, `color_with` | `Color`, `ColorFunc` | Sets the tone. |
| Style | `button`, `link`, `icon_button`, `badge` | `Button`, `Link`, `IconButton`, `Badge` | Chooses the trigger's appearance. |
| Outline | `outlined` | `Outlined` | Draws a border. |
| Layout | `size`, `icon_position` | `Size`, `IconPosition` | Sets size and icon placement. |
| Responsive label | `labeled_from` | `LabeledFrom` | Hides text below a container width. |
| Count | `count_badge`, `badge_with` | `CountBadge`, `BadgeFunc` | Shows a fixed or per-record badge. |
| Deferred count | `count_badge_with` | `CountBadgeFunc` | Loads a badge for the user after the page appears. |
| Hint | `tooltip` | `Tooltip` | Explains the trigger on hover or focus. |
| [Shortcuts](../panels/command-palette.md#key-bindings) | `key_bindings` | `KeyBindings` | Binds keys to an action. |
| Menu | `dropdown_placement`, `dropdown_width` | `DropdownPlacement`, `DropdownWidth` | Positions and sizes the dropdown. |
| Scrolling | `max_height` | `MaxHeight` | Caps menu height in pixels. |
| Button row | `button_group` | `ButtonGroup` | Shows grouped actions side by side. |

## Run an action on no record

Register **Cancel stale orders** in a header or toolbar with :rust[`add_resource_action`]:go[`action.NewResourceAction`]. The action checks the user once. If access varies by order, scope the query and check each write.

::include[../../rust/examples/shop/docs/actions/src/placing_actions.rs#actions/placing-actions/2]{meta='title="src/admin/actions/cancel_stale_orders.rs" preview="A Cancel stale orders confirmation over the orders list, saying that pending orders placed more than 30 days ago are cancelled."'}

::include[../../go/examples/shop/docs/actions/placing-actions/admin/cancel_stale_orders.go#actions/placing-actions/2]{meta='title="admin/cancel_stale_orders.go"'}

## Group tasks on a page

A [page](../panels/pages.md) or dashboard checks access to both the page and the action. Register the action with :rust[`PageActions::add` or `add_with`]:go[`action.NewPageAction`].

::include[../../rust/examples/shop/docs/actions/src/placing_actions.rs#actions/placing-actions/3]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/actions/placing-actions/admin/dashboard.go#actions/placing-actions/3]{meta='title="admin/dashboard.go"'}

Nest a group to give **Stock** its own section inside **Catalog**.

::include[../../rust/examples/shop/docs/actions/src/placing_actions.rs#actions/placing-actions/4]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/actions/placing-actions/menu/dashboard.go#actions/placing-actions/4]{meta='title="admin/dashboard.go"'}

## Place actions in a form

Use :rust[`FormActions::new().add`]:go[`form.NewActions` with `action.NewFormAction`] for a row of [form actions](../rust/forms/form-actions.md). The handler changes unsaved state. The form still needs to be submitted.

## In the user menu

Add :rust[`MenuItem::action::<ChangeMyName>()` to `user_menu_items`]:go[`navigation.NewActionMenuItem(action.NewPanelAction(ChangeMyName{}))` to `UserMenuItems`] in the [user menu](../panels/navigation.md#user-menu).

::include[../../rust/examples/shop/docs/actions/src/placing_actions.rs#actions/placing-actions/5]{meta='title="src/admin/actions/change_my_name.rs"'}

::include[../../go/examples/shop/docs/actions/placing-actions/admin/change_my_name.go#actions/placing-actions/5]{meta='title="admin/change_my_name.go"'}

## Vary the list by panel

:rust[Use `in_panel` with the panel's `PanelId`.]:go[Configure a separate resource value for the warehouse.] Renaming **Edit** doesn't restrict the fields staff can change. [Relation managers](../rust/resources/relation-managers.md) declare their own lists.

::include[../../rust/examples/shop/docs/actions/src/placing_actions.rs#actions/placing-actions/6]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/actions/placing-actions/warehouse/panel.go#actions/placing-actions/6]{meta='title="warehouse/panel.go"'}

## URL actions

The label supplies the link's kebab-case ID. Omitting the URL builder fails the boot check. A link has no run endpoint. Its destination checks access. Add :rust[a `UrlAction` with `add_url`]:go[an `action.NewURLAction`] to a row, group or Edit or View header.

::include[../../rust/examples/shop/docs/actions/src/placing_actions.rs#actions/placing-actions/url-actions-1]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/actions/placing-actions/urlactions/customers.go#actions/placing-actions/url-actions-1]{meta='title="admin/customers.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Destination | `url_with` | `URLFunc` | Builds the URL. Unsafe schemes hide the link. |
| Record | `visible_with` | `VisibleFunc` | Hides the link when false. |
| Ability | `visible_for` | `VisibleFor` | Shows the link to allowed users. |
| Separate tab | `open_url_in_new_tab` | `OpenURLInNewTab` | Keeps the panel open. |

Use a relative path, `http`, `https`, `mailto` or `tel`. Return :rust[`None`]:go[an empty string] to omit a record link. An entry takes :rust[`suffix_url_action`]:go[`SuffixURLAction`].

::include[../../rust/examples/shop/docs/actions/src/placing_actions.rs#actions/placing-actions/url-actions-2]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/actions/placing-actions/urlactions/entries.go#actions/placing-actions/url-actions-2]{meta='title="admin/customers.go"'}

Check the create ability before offering **Add product**.

::include[../../rust/examples/shop/docs/actions/src/placing_actions.rs#actions/placing-actions/url-actions-3]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/actions/placing-actions/urlactions/categories.go#actions/placing-actions/url-actions-3]{meta='title="admin/categories.go"'}

### Open a list from its header

Register :rust[`ResourceUrlAction` with `add_resource_url`]:go[`action.NewResourceURLAction`] in the List or Create header. Use :rust[`ListUrl`]:go[`widgets.NewListURL`] to open the filtered list. Count drafts with :rust[`scoped_query`]:go[`ScopedQuery`] so the badge includes only products the user can reach.

::include[../../rust/examples/shop/docs/actions/src/placing_actions.rs#actions/placing-actions/url-actions-5]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/actions/placing-actions/urlactions/products.go#actions/placing-actions/url-actions-5]{meta='title="admin/products.go"'}

If the count callback returns :rust[`None`]:go[`nil`], the trigger keeps its fixed badge, if any. A deferred badge needs the resource's or page's user type and an action without a record. Panel-wide additions can't load one.

## Add actions across resources

:::rust
In `Panel::resources_with`, use `PanelResourceAction`, `PanelRecordAction` or `PanelBulkAction`. Each receives the resource identity. Record and bulk handlers receive the route key.
:::

:::go
In `Panel.ResourcesFunc`, use `NewPanelResourceAction`, `NewPanelRecordAction` or `NewPanelBulkAction` from the action package. Set the policy check with `Ability`. Handlers receive the resource slug and, for record or bulk work, the route key.
:::
