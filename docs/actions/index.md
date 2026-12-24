---
title: Introduction
description: Write an action, choose where its button goes, customize how it looks and decide who may run it.
type: explanation
related:
  - actions/built-in-actions
  - actions/modals
  - actions/results-and-undo
  - resources/listing-records
  - users/authorization
filament: Action
api:
  rust: halogen::action::Action
  go: halogenhq.dev/halogen/action.Record
  php: Halogen\Action\Action
---

## Introduction

An action is a button that does one job, such as cancelling an order. You define how the action looks, who may run it and what it does.

For example, this action cancels an order after your team confirms:

::include[../../rust/examples/shop/docs/actions/src/index.rs#actions/index/write-an-action-2]{meta='title="src/admin/actions/cancel_order.rs" preview="A Cancel order confirmation for order 10265 with a warning icon, a line on what cancelling does, and a red Cancel order button beside Cancel."'}

::include[../../go/examples/shop/docs/actions/index/admin/cancel_order.go#actions/index/write-an-action-2]{meta='title="admin/cancel_order.go"'}

::include[../../php/examples/shop/docs/app/Actions/CancelOrder.php#actions/index/write-an-action-2]{meta='title="app/Admin/Actions/CancelOrder.php"'}

:rust[`definition`]:go[`Definition`]:php[`definition`] describes the button and its modal. :rust[`authorize`]:go[`Authorize`]:php[`ability`] :rust[asks your [policy](../users/authorization.md) whether the user may cancel this order.]:go[asks your [policy](../users/authorization.md) whether the user may cancel this order.]:php[names the method of your [policy](../users/authorization.md) that says who may cancel this order.] :rust[`handle`]:go[`Handle`]:php[`handle`] changes the record and returns the message to show.

Since those parts live in one type, you may put the same action in a row and a page header. Both places run the same checks.

Halogen also comes with actions for [editing, deleting, copying and more](built-in-actions.md).

## Writing an action [#write-an-action]

You may [generate the action](../reference/commands.md) and its test:

:::rust
```shell
laravel make:halogen-action CancelOrder --resource OrderResource
```
:::

:::go
```shell
laravel make:halogen-action CancelOrder --model Order
```

By default, the file goes in the `admin` package. Use `--dir` to choose another directory.
:::

:::php
```shell
php artisan make:halogen-action CancelOrder --model=Order --test
```

The file goes in `app/Admin/Actions`. In a panel with another ID, name it with `--panel`.
:::

Add `--input` if the action has [fields to fill in](modals.md), or `--bulk` if it runs on [selected records](bulk-actions.md). For an action on a page, use :rust[`--page Reports` instead of `--resource OrderResource`]:go[`--page Reports` instead of `--model Order`]:php[`--page` instead of `--model=Order`].

:::rust
Export the type from `crate::admin::actions` so your resources can use it. An action without fields uses `()` as its `Input`.
:::

:::go
An action without fields takes `struct{}` as its input.
:::

:::php
The parameters of `handle` keep the types of the base class. The `@extends` line tells PHPStan and your editor that the record is an order.
:::

### Adding the action to a resource

Pass the action to :rust[`record_actions`]:go[`RecordActions`]:php[`recordActions`] on your resource:php['s table] to show it on every row. Use :rust[`add` for each action and `group` for a menu]:go[`action.NewRecordAction` for each action of your own and `action.NewActionGroup` for a menu]:php[the class name for an action of your own and `ActionGroup::make` for a menu]:

::include[../../rust/examples/shop/docs/actions/src/index.rs#actions/index/write-an-action-3]{meta='title="src/admin/resources/orders.rs" preview="An order row with a truck button and an open menu offering Cancel order, Edit and Delete."'}

::include[../../go/examples/shop/docs/actions/index/admin/orders.go#actions/index/write-an-action-3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/actions/index.php#actions/index/write-an-action-3]{meta='title="app/Admin/OrderResource.php"'}

By default, a row has a menu with **Edit** and **Delete**. Your list replaces that menu, so add both again if you want to keep them.

## Choosing what an action runs on

Most actions run on one record. If yours doesn't, :rust[implement another trait]:go[implement another interface]:php[extend another class]:

| Runs on | Rust | Go | PHP | Button goes in |
|---|---|---|---|---|
| One record | `Action` | `action.Record` | `Action` | A row or the header of a record's page |
| Each selected record | `BulkAction` | `action.Bulk` | `BulkAction` | The [selection bar](bulk-actions.md) |
| All selected records at once | `BulkCollectionAction` | `action.BulkCollection` | `BulkCollectionAction` | The [selection bar](bulk-actions.md) |
| The resource as a whole | `ResourceAction` | `action.Resource` | `ResourceAction` | A list's header or toolbar |
| A page or dashboard | `PageAction` | `action.Page` | `PageAction` | The page's header |
| The signed-in user | `PanelAction` | `action.Panel` | `PageAction` | The user menu |
| Values in an unsaved form | `FormAction` | `action.Form` | `FormAction` | [A form](../forms/form-actions.md) |

A form action runs on the server and changes the values on the page. If you only need to copy a value or fill one field from another, use :rust[`ClientAction`]:go[`action.NewSetClientAction` or `action.NewCopyClientAction`]:php[`ClientAction`], which runs in the browser. In both cases, your team still has to save the form to keep the new values. See [Form actions](../forms/form-actions.md) for examples.

### Running an action without a record

Suppose an admin wants to cancel every order that waited too long for payment. No single order is involved, so use a resource action:

::include[../../rust/examples/shop/docs/actions/src/placing_actions.rs#actions/placing-actions/2]{meta='title="src/admin/actions/cancel_stale_orders.rs" preview="A Cancel stale orders confirmation over the orders list, saying that pending orders placed more than 30 days ago are cancelled."'}

::include[../../go/examples/shop/docs/actions/placing-actions/admin/cancel_stale_orders.go#actions/placing-actions/2]{meta='title="admin/cancel_stale_orders.go"'}

::include[../../php/examples/shop/docs/app/Policies/OrderPolicy.php#actions/placing-actions/2]{meta='title="app/Policies/OrderPolicy.php"'}

::include[../../php/examples/shop/docs/app/Actions/CancelStaleOrders.php#actions/placing-actions/2]{meta='title="app/Admin/Actions/CancelStaleOrders.php"'}

Put it in the list's header or toolbar:rust[ with `add_resource_action`]:go[ with `action.NewResourceAction`]. Halogen checks access once, before the action runs. If your team may only change some orders, narrow the query and check each order yourself.

### Adding an action to a page

You may add actions to the header of a [dashboard or page](../panels/custom-pages.md). :rust[Implement `PageAction` and pass the type to `add` in `header_actions`:]:go[Implement `action.Page` and pass it to `HeaderActions` with `action.NewPageAction`:]:php[Extend `PageAction`, name the model whose policy to ask with `abilityModel` and return the class from `headerActions`:]

::include[../../rust/examples/shop/docs/actions/src/placing_actions.rs#actions/placing-actions/3]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/actions/placing-actions/admin/dashboard.go#actions/placing-actions/3]{meta='title="admin/dashboard.go"'}

::include[../../php/examples/shop/app/Policies/ProductPolicy.php#actions/placing-actions/3]{meta='title="app/Policies/ProductPolicy.php"'}

::include[../../php/examples/shop/docs/app/Actions/ArchiveSoldOut.php#actions/placing-actions/3]{meta='title="app/Admin/Actions/ArchiveSoldOut.php"'}

::include[../../php/examples/shop/docs/app/Actions/Stock.php#actions/placing-actions/3]{meta='title="app/Admin/Stock.php"'}

The user needs access to both the page and the action.

### Adding an action to the user menu

An action in the [user menu](../panels/navigation.md) runs for the person who is signed in. For example, you may let your team change their own name:

::include[../../rust/examples/shop/docs/actions/src/placing_actions.rs#actions/placing-actions/5]{meta='title="src/admin/actions/change_my_name.rs"'}

::include[../../go/examples/shop/docs/actions/placing-actions/admin/change_my_name.go#actions/placing-actions/5]{meta='title="admin/change_my_name.go"'}

::include[../../php/examples/shop/docs/app/Actions/ChangeMyName.php#actions/placing-actions/5]{meta='title="app/Admin/Actions/ChangeMyName.php"'}

::include[../../php/examples/shop/docs/app/Actions/ChangeMyNameInput.php#actions/placing-actions/5]{meta='title="app/Admin/Actions/ChangeMyNameInput.php"'}

:rust[Then add `MenuItem::action::<ChangeMyName>()` to the panel's `user_menu_items`.]:go[Then add `navigation.NewActionMenuItem(action.NewPanelAction(ChangeMyName{}))` to the panel's `UserMenuItems`.]:php[Then add it to the panel's `userMenuItems`:]

::include[../../php/examples/shop/docs/app/Actions/AdminPanelProvider.php#actions/placing-actions/5]{meta='title="app/Providers/AdminPanelProvider.php"'}

## Placing actions

Each place on a resource has its own method. Calling one replaces the default list:

| Place | Rust | Go | PHP | By default |
|---|---|---|---|---|
| Each row | `record_actions` | `RecordActions` | `recordActions` | A menu with **Edit** and **Delete** |
| Toolbar and selection bar | `toolbar_actions` | `ToolbarActions` | `toolbarActions` | **Delete** for the selection |
| Above the list | `index_header_actions` | `IndexHeaderActions` | `indexHeaderActions` | :rust[**Import** and **Export**, if you set them up and the toolbar doesn't have them]:go[**Import** and **Export**, if you set them up and the toolbar doesn't have them]:php[**Import** and **Export**, if you set them up and the toolbar doesn't have them. They follow the actions you list] |
| Create page | `create_header_actions` | `CreateHeaderActions` | `createHeaderActions` | Nothing |
| Edit page | `edit_header_actions` | `EditHeaderActions` | `editHeaderActions` | **View** and **Delete**. **View** stays out if the record's [tabs](../resources/record-pages.md) lead there |
| View page | `view_header_actions` | `ViewHeaderActions` | `viewHeaderActions` | **Edit**, unless the record's tabs lead there |
| Dashboard or page | `header_actions` | `HeaderActions` | `headerActions` | Nothing |

:::rust
Use `add` for an action as you wrote it and `add_with` to change it in one place. The row and headers take `Actions`, the toolbar takes `BulkActions` and a page takes `PageActions`.
:::

:::go
The panel checks at startup that each action fits its place. If you call `WithoutEditPage`, the default row menu leaves out **Edit**.
:::

:::php
The first two are methods of the table, and the others are methods of the resource or the page. Each takes a list of class names. To change an action in one place, pass `CancelOrder::using(...)` instead of its name. The panel checks at startup that each action fits its place.
:::

You may list an action once in each place, counting the groups inside it. A [relation manager](../resources/managing-relationships.md) has lists of its own.

### Adding actions to a header

Four pages of a resource have a header. The list and the create page have no record, so their headers take resource actions and [links without a record](#list-header-links). The edit and view pages take actions that run on the open record:

::include[../../rust/examples/shop/docs/actions/src/index.rs#actions/index/resource-headers]{meta='title="src/admin/resources/orders.rs" preview="The page of order 10265 with a Mark as shipped button and a three-dot button in its header."'}

::include[../../go/examples/shop/docs/actions/placing-actions/admin/headers.go#actions/index/resource-headers]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Actions/Headers/OrderResource.php#actions/index/resource-headers]{meta='title="app/Admin/OrderResource.php"'}

The demo shows the edit page. A header keeps **Delete** in the menu behind the three dots.

:::rust
The second argument of `index_header_actions` is the resource's `Configuration`. It's `&()` unless you [set one](../resources/labels-and-urls.md#registering-the-same-resource-twice). Use it if one resource is registered several times and each list needs its own buttons.
:::

### Grouping actions in a menu

A row with many buttons is hard to read. Put the less common ones in :rust[an `ActionGroup`]:go[an `action.NewActionGroup`]:php[an `ActionGroup`]. A group inside another becomes a section with its own label:

::include[../../rust/examples/shop/docs/actions/src/placing_actions.rs#actions/placing-actions/1]{meta='title="src/admin/resources/orders.rs" preview="An order row with a truck button and an open menu holding a Customer section with Open customer, then Edit and Delete."'}

::include[../../go/examples/shop/docs/actions/placing-actions/admin/orders.go#actions/placing-actions/1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/actions/index.php#actions/placing-actions/1]{meta='title="app/Admin/OrderResource.php"'}

:::rust
Use `BulkActionGroup` in the toolbar and `PageActionGroup` on a page.
:::

:::go
The same group works in a row, a toolbar and a page header.
:::

:::php
The same `ActionGroup` works in a row, a toolbar and a page header.
:::

By default, a menu opens from a button with three dots. You may give the group a :rust[`label`]:go[`Label`]:php[`label`], an :rust[`icon`]:go[`Icon`]:php[`icon`] and a style such as :rust[`button`]:go[`Button`]:php[`button`]:

::include[../../rust/examples/shop/docs/actions/src/index.rs#actions/index/group-trigger]{meta='title="src/admin/resources/orders.rs" preview="An order row with a Documents button and its open menu holding Packing slip and Resend confirmation."'}

::include[../../go/examples/shop/docs/actions/index/triggers/group.go#actions/index/group-trigger]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/actions/index.php#actions/index/group-trigger]{meta='title="app/Admin/OrderResource.php"'}

By default, the menu opens below the button, aligned with its trailing edge. Use :rust[`dropdown_placement`]:go[`DropdownPlacement`]:php[`dropdownPlacement`] to open it somewhere else. It's as wide as its longest label. To make a long menu scroll, set its height in pixels with :rust[`max_height`]:go[`MaxHeight`]:php[`maxHeight`]:

::include[../../rust/examples/shop/docs/actions/src/index.rs#actions/index/group-menu]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/actions/index/triggers/group_menu.go#actions/index/group-menu]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/actions/index.php#actions/index/group-menu]{meta='title="app/Admin/OrderResource.php"'}

:::rust
Only `ActionGroup` has `max_height`.
:::

The same methods work on a page. This :rust[dashboard]:go[dashboard]:php[page] has a **Catalog** menu with a **Stock** section:

::include[../../rust/examples/shop/docs/actions/src/placing_actions.rs#actions/placing-actions/4]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/actions/placing-actions/menu/dashboard.go#actions/placing-actions/4]{meta='title="admin/dashboard.go"'}

::include[../../php/examples/shop/docs/app/Actions/Menu/Stock.php#actions/placing-actions/4]{meta='title="app/Admin/Stock.php"'}

### Joining buttons together

If two buttons belong together, use :rust[`button_group`]:go[`ButtonGroup`]:php[`buttonGroup`] to join them. A group inside it becomes a menu at the end:

::include[../../rust/examples/shop/docs/actions/src/index.rs#actions/index/button-group]{meta='title="src/admin/resources/orders.rs" preview="A Ship button joined to a three-dot button, whose open menu holds Packing slip and Resend confirmation."'}

::include[../../go/examples/shop/docs/actions/index/triggers/button_group.go#actions/index/button-group]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/actions/index.php#actions/index/button-group]{meta='title="app/Admin/OrderResource.php"'}

### Showing different actions in each panel

If two panels show the same resource, they may need different actions. For example, the warehouse edits orders but shouldn't delete them. :rust[Use `in_panel` with the panel's ID type:]:go[Register a separate resource value in the warehouse panel:]:php[Extend the resource for the warehouse panel, and register the new class there instead:]

::include[../../rust/examples/shop/docs/actions/src/placing_actions.rs#actions/placing-actions/6]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/actions/placing-actions/warehouse/panel.go#actions/placing-actions/6]{meta='title="warehouse/panel.go"'}

::include[../../php/examples/shop/docs/app/Actions/Warehouse/OrderResource.php#actions/placing-actions/6]{meta='title="app/Warehouse/OrderResource.php"'}

:::rust
Actions outside `in_panel` appear in every panel. You can't call `in_panel` inside another `in_panel`. An action that belongs to another panel answers `404`.
:::

Leaving out a button doesn't protect the record. Your [policy](../users/authorization.md) decides who may edit or delete it.

## Customizing the button

By default, an action's label comes from its name, so `CancelOrder` becomes "Cancel order". You may change the text with :rust[`label`]:go[`Label`]:php[`label`], the icon with :rust[`icon`]:go[`Icon`]:php[`icon`] and the color with :rust[`color`]:go[`Color`]:php[`color`]:

::include[../../rust/examples/shop/docs/actions/src/index.rs#actions/index/trigger-label]{meta='title="src/admin/resources/orders.rs" preview="Order 10265 with a solid green Ship button that has a parcel icon."'}

::include[../../go/examples/shop/docs/actions/index/triggers/label.go#actions/index/trigger-label]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/actions/index.php#actions/index/trigger-label]{meta='title="app/Admin/OrderResource.php"'}

In a row, a toolbar or a modal, the button takes this color. A page's header fills one action with the panel's primary color: the first with a color of its own that isn't outlined. The others there stay neutral. Only `danger` keeps its red, in the header and in its three-dot menu, since it warns of what the action does.

You may call these methods in the action's definition to change it everywhere. :rust[Call them in `add_with`]:go[Call them on the listed action]:php[Call them in `using` on the listed class] to change one place.

### Naming what it did

The [activity log](../resources/activity-log.md) writes "Ran Cancel order" when someone runs this action. Use :rust[`past_label`]:go[`PastLabel`]:php[`pastLabel`] in the definition to give it words of its own, such as "Cancelled the order".

### Choosing a style

An action may look like a :rust[`button`]:go[`Button`]:php[`button`], a :rust[`link`]:go[`Link`]:php[`link`], an :rust[`icon_button`]:go[`IconButton`]:php[`iconButton`] or a :rust[`badge`]:go[`Badge`]:php[`badge`]. An icon button shows its label when someone points at it. Use :rust[`tooltip`]:go[`Tooltip`]:php[`tooltip`] to say something more helpful:

::include[../../rust/examples/shop/docs/actions/src/index.rs#actions/index/trigger-styles]{meta='title="src/admin/resources/orders.rs" preview="Order 10265 with a Ship button, a Resend link, a download icon and an Open customer badge."'}

::include[../../go/examples/shop/docs/actions/index/triggers/styles.go#actions/index/trigger-styles]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/actions/index.php#actions/index/trigger-styles]{meta='title="app/Admin/OrderResource.php"'}

If the header has no room for all of its actions, the rest go into a menu. On a phone, a list keeps its main action beside the title. A record's actions move to a bar at the bottom of the screen, with the main one as a button and the rest in a menu. On the edit page, that menu sits beside **Save**.

### Changing the size and icon position

By default, a button is medium in a header or toolbar, and small in a row or the selection bar. Use :rust[`size`]:go[`Size`]:php[`size`] to change that and :rust[`outlined`]:go[`Outlined`]:php[`outlined`] to draw a border. The icon comes before the label unless you move it with :rust[`icon_position`]:go[`IconPosition`]:php[`iconPosition`]:

::include[../../rust/examples/shop/docs/actions/src/index.rs#actions/index/trigger-size]{meta='title="src/admin/resources/orders.rs" preview="Order 10265 with a very small outlined Mark as shipped button whose truck comes after the label."'}

::include[../../go/examples/shop/docs/actions/index/triggers/size.go#actions/index/trigger-size]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/actions/index.php#actions/index/trigger-size]{meta='title="app/Admin/OrderResource.php"'}

### Hiding the label on a narrow list

If a table would scroll sideways, its rows show an action's icon alone, and an action without an icon moves into the row's menu. An action with an icon also hides its label when the list is narrower than `4xl`. Use :rust[`labeled_from`]:go[`LabeledFrom`]:php[`labeledFrom`] to choose the width from which the label shows:

::include[../../rust/examples/shop/docs/actions/src/index.rs#actions/index/labeled-from]{meta='title="src/admin/resources/orders.rs" preview="A Mark as shipped button with its label in an order row."'}

::include[../../go/examples/shop/docs/actions/index/triggers/labeled_from.go#actions/index/labeled-from]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/actions/index.php#actions/index/labeled-from]{meta='title="app/Admin/OrderResource.php"'}

An action without an icon always shows its label.

### Adding a badge

Use :rust[`count_badge`]:go[`CountBadge`]:php[`countBadge`] to show a short note or a number inside the button:

::include[../../rust/examples/shop/docs/actions/src/index.rs#actions/index/count-badge]{meta='title="src/admin/resources/orders.rs" preview="Order 10265 with a Mark as shipped button that carries a blue Beta badge."'}

::include[../../go/examples/shop/docs/actions/index/triggers/count_badge.go#actions/index/count-badge]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/actions/index.php#actions/index/count-badge]{meta='title="app/Admin/OrderResource.php"'}

To count something when the page opens, use :rust[`count_badge_with`]:go[`CountBadgeFunc`]:php[`countBadgeUsing`] on an action that has no record. The count loads after the page, so a slow query doesn't hold it up. This link shows how many products are still drafts:

::include[../../rust/examples/shop/docs/actions/src/placing_actions.rs#actions/placing-actions/url-actions-5]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/actions/placing-actions/urlactions/products.go#actions/placing-actions/url-actions-5]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/actions/index.php#actions/placing-actions/url-actions-5]{meta='title="app/Admin/ProductResource.php"'}

If you return :rust[`None`]:go[`nil`]:php[`null`], the button shows its fixed badge or none. Start the count with :rust[`scoped_query`]:go[`ScopedQuery`]:php[`scopedQuery`] so it only includes products the user can reach.

:::rust
The function receives the user, so its user type must be the one your resource or page has. The panel won't start with another type. An action you [add to every resource from the panel](../resources/listing-records.md#extend-several-lists) can't count this way. Give it a fixed `count_badge` instead.
:::

:::go
The function receives the user, so its user type must be the one your resource or page has. The panel won't start with another type. An action you [add to every resource from the panel](../resources/listing-records.md#extend-several-lists) can't count this way. Give it a fixed `CountBadge` instead.
:::

### Changing the button for each record

A row's action may read its record. For example, a button may say **Feature** or **Unfeature** depending on the product. Use :rust[`label_with`]:go[`LabelFunc`]:php[`labelUsing`], :rust[`icon_with`]:go[`IconFunc`]:php[`iconUsing`] and :rust[`color_with`]:go[`ColorFunc`]:php[`colorUsing`], and :rust[`badge_with`]:go[`BadgeFunc`]:php[`countBadgeUsing`] for a badge:

::include[../../rust/examples/shop/docs/actions/src/index.rs#actions/index/per-record]{meta='title="src/admin/actions/toggle_featured.rs"'}

::include[../../go/examples/shop/docs/actions/index/definitions/toggle_featured.go#actions/index/per-record]{meta='title="admin/toggle_featured.go"'}

::include[../../php/examples/shop/docs/app/Actions/ToggleFeatured.php#actions/index/per-record]{meta='title="app/Admin/Actions/ToggleFeatured.php"'}

If :rust[`badge_with`]:go[`BadgeFunc`]:php[`countBadgeUsing`] returns :rust[`None`]:go[`nil`]:php[`null`], the button falls back to its fixed badge. Without one, it shows no badge. These methods work on record actions only.

## Adding a keyboard shortcut

If your team runs an action all day, give it a shortcut with :rust[`key_bindings`]:go[`KeyBindings`]:php[`keyBindings`]. This one ships the order with `Ctrl+Shift+S`, or `⌘⇧S` on a Mac:

::include[../../rust/examples/shop/docs/actions/src/index.rs#actions/index/key-bindings]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/actions/index/definitions/mark_as_shipped.go#actions/index/key-bindings]{meta='title="admin/mark_as_shipped.go"'}

::include[../../php/examples/shop/docs/app/Actions/Shortcut/MarkAsShipped.php#actions/index/key-bindings]{meta='title="app/Admin/Actions/MarkAsShipped.php"'}

The shortcut works in a page's header and on the focused row of a list. See [the command palette](../panels/command-palette.md#key-bindings) for the keys you may use and the ones Halogen keeps.

## Hiding and disabling an action

Use :rust[`visible_with`]:go[`VisibleFunc`]:php[`visibleUsing`] to show an action only when it makes sense, as **Cancel order** does for open orders. Use :rust[`disabled_with`]:go[`DisabledFunc`]:php[`disabledUsing`] to keep the button in view but stop anyone pressing it. Here an archived product can't receive stock, and the tooltip says why:

::include[../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/confirmation-5]{meta='title="src/admin/actions/restock.rs"'}

::include[../../go/examples/shop/docs/actions/modals/confirmation/restock.go#actions/modals/confirmation-5]{meta='title="admin/restock.go"'}

::include[../../php/examples/shop/docs/app/Actions/Denied/Restock.php#actions/modals/confirmation-5]{meta='title="app/Admin/Actions/Restock.php"'}

The server checks both again when the action runs. :rust[An action without a record passes `&()` to these functions.]:go[An action without a record passes `*struct{}` to these functions.]:php[For an action without a record, these functions take no argument.]

### Explaining who may run it

By default, an action disappears when :rust[`authorize`]:go[`Authorize`]:php[your policy] denies it. You may explain the denial instead:

- :rust[`authorization_tooltip`]:go[`AuthorizationTooltip`]:php[`authorizationTooltip`] disables the button and shows the reason in a tooltip, as in the sample above.
- :rust[`authorization_notification`]:go[`AuthorizationNotification`]:php[`authorizationNotification`] keeps the button and shows the reason in a toast when someone presses it.

Both use the message your policy returns. If it returns none, the action stays hidden unless you set :rust[`authorization_message`]:go[`AuthorizationMessage`]:php[`authorizationMessage`]. This check only answers yes or no, so the action brings its own message:

::include[../../rust/examples/shop/docs/actions/src/index.rs#actions/index/denial-notification]{meta='title="src/admin/actions/archive_order.rs"'}

::include[../../go/examples/shop/docs/actions/index/definitions/archive_order.go#actions/index/denial-notification]{meta='title="admin/archive_order.go"'}

::include[../../php/examples/shop/docs/app/Policies/OrderPolicy.php#actions/index/denial-notification]{meta='title="app/Policies/OrderPolicy.php"'}

::include[../../php/examples/shop/docs/app/Actions/ArchiveOrder.php#actions/index/denial-notification]{meta='title="app/Admin/Actions/ArchiveOrder.php"'}

## Linking to another page [#url-actions]

If a button only opens a page, you don't need a handler. Give a :rust[`UrlAction`]:go[`action.NewURLAction`]:php[`UrlAction`] a label and build its address from the record with :rust[`url_with`]:go[`URLFunc`]:php[`urlUsing`]. :rust[Add it to a row, a menu or a record's header with `add_url`:]:go[Add it to a row, a menu or a record's header like any other action:]:php[Add it to a row, a menu or a record's header like any other action:]

::include[../../rust/examples/shop/docs/actions/src/placing_actions.rs#actions/placing-actions/url-actions-1]{meta='title="src/admin/resources/customers.rs" preview="A customer row with an envelope button and an open menu offering New order, Edit and Delete."'}

::include[../../go/examples/shop/docs/actions/placing-actions/urlactions/customers.go#actions/placing-actions/url-actions-1]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/actions/index.php#actions/placing-actions/url-actions-1]{meta='title="app/Admin/CustomerResource.php"'}

You may link to a relative path or an address that starts with `http`, `https`, `mailto` or `tel`. The link hides when you return :rust[`None`]:go[an empty string]:php[`null`] or any other scheme. The panel won't start if you forget :rust[`url_with`]:go[`URLFunc`]:php[to set an address].

See [resource links](../resources/labels-and-urls.md#linking) for the address of a list, a record or a [form that's already filled in](../resources/labels-and-urls.md#prefill).

### Opening the link in a tab

Use :rust[`open_url_in_new_tab`]:go[`OpenURLInNewTab`]:php[`openUrlInNewTab`] to keep the panel open. You may also use :rust[`visible_with`]:go[`VisibleFunc`]:php[`visibleUsing`] to show the link for some records only:

::include[../../rust/examples/shop/docs/actions/src/index.rs#actions/index/new-tab]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/actions/index/triggers/track_parcel.go#actions/index/new-tab]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/actions/index.php#actions/index/new-tab]{meta='title="app/Admin/OrderResource.php"'}

### Checking a policy before showing a link

Halogen doesn't check where a link leads. The page it opens does that. To hide a link from someone who would only be turned away, pass the policy's check to :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`]:

::include[../../rust/examples/shop/docs/actions/src/placing_actions.rs#actions/placing-actions/url-actions-3]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/actions/placing-actions/urlactions/categories.go#actions/placing-actions/url-actions-3]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/actions/index.php#actions/placing-actions/url-actions-3]{meta='title="app/Admin/CategoryResource.php"'}

### Linking from a list's header [#list-header-links]

The header of a list or a create page has no record, so :rust[use `ResourceUrlAction` and add it with `add_resource_url`]:go[use `action.NewResourceURLAction`]:php[give the `UrlAction` a fixed address with `url`]. The **Drafts** link in [Adding a badge](#adding-a-badge) opens the products list with a filter already set.

### Adding a link beside a value

You may also put a link at the end of a value on a View page using :rust[`suffix_url_action`]:go[`SuffixURLAction`]:php[`suffixAction`]:

::include[../../rust/examples/shop/docs/actions/src/placing_actions.rs#actions/placing-actions/url-actions-2]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/actions/placing-actions/urlactions/entries.go#actions/placing-actions/url-actions-2]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/actions/entries.php#actions/placing-actions/url-actions-2]{meta='title="app/Admin/CustomerResource.php"'}

## Sharing an action between resources

:::rust
If two resources show the same model, you may write the action for any resource with that model and user:
:::

:::go
If two resources share the same model and user type, both may list the same action:
:::

:::php
If two resources show the same model, both may list the same action:
:::

::include[../../rust/examples/shop/docs/actions/src/index.rs#actions/index/write-an-action-4]{meta='title="src/admin/actions/cancel_order.rs"'}

::include[../../go/examples/shop/docs/actions/index/several/cancel_order.go#actions/index/write-an-action-4]{meta='title="admin/cancel_order.go"'}

::include[../../php/examples/shop/docs/app/Actions/Shared/CancelOrder.php#actions/index/write-an-action-4]{meta='title="app/Admin/Actions/CancelOrder.php"'}

:::rust
If an action should appear on resources with different models, [add it from the panel](../resources/listing-records.md#extend-several-lists).
:::

:::go
If an action should appear on resources with different models, [add it from the panel](../resources/listing-records.md#extend-several-lists).
:::

:::php
An action runs on one model, which its `$model` property names. Another model needs an action of its own.
:::

## Understanding what happens on a click

When someone runs an action, the server checks everything again. It doesn't trust what the browser showed:

1. It finds the record among those the user can reach. If the record is gone, the answer is `404`.
2. It checks that the action is visible, enabled and allowed. If not, the answer is `403`.
3. It :rust[asks for a [password](modals.md#asking-for-a-password) if the action needs one, then ]:go[asks for a [password](modals.md#asking-for-a-password) if the action needs one, then ]counts the run against its [rate limit](queued-actions.md#rate-limits).
4. It validates the fields. A mistake returns `422` and shows beside its field.
5. It calls your handler.

:::rust
If you turn on `database_transactions` for the panel, Halogen also locks the record and checks access once more before your handler. Return an error to undo everything the handler wrote.
:::

:::go
If you turn on `DatabaseTransactions` for the panel, Halogen also locks the record and checks access once more before your handler. Return an error to undo everything the handler wrote.
:::

:::php
An action on a record runs in a transaction. Halogen locks the record and checks access once more before your handler. Throw an exception to undo everything the handler wrote. An action without a record runs in no transaction, so open one yourself if it writes several rows.
:::

### Calling another service [#call-a-service]

A call to a payment provider or carrier can take seconds. Inside a transaction, the record stays locked all that time, and a rollback can't undo what the service did.

:rust[Use `without_database_transactions` to run the handler outside a transaction:]:go[Use `WithoutDatabaseTransactions` to run the handler outside a transaction:]:php[Leave the call to a [queued job](https://laravel.com/docs/queues) that starts after the transaction:]

::include[../../rust/examples/shop/docs/actions/src/index.rs#actions/index/call-a-service]{meta='title="src/admin/actions/book_pickup.rs"'}

::include[../../go/examples/shop/docs/actions/index/definitions/book_pickup.go#actions/index/call-a-service]{meta='title="admin/book_pickup.go"'}

::include[../../php/examples/shop/docs/app/Actions/BookPickup.php#actions/index/call-a-service]{meta='title="app/Admin/Actions/BookPickup.php"'}

:::php
`afterCommit` holds the job back until the order is saved. If the handler throws, the job never starts.
:::

:::rust
The record isn't locked while the handler runs. If several writes belong together, wrap those in `laravel::db::transaction`.

You can't use this method with [atomic bulk actions](bulk-actions.md), form actions, resource actions without a record or the built-in actions.
:::

:::go
The record isn't locked while the handler runs. If several writes belong together, wrap those in `db.Transaction`.

You can't use this method with [atomic bulk actions](bulk-actions.md), form actions, resource actions without a record or the built-in actions.
:::

## Keeping an action's address

Each action has an ID that appears in its address. By default, `MarkAsShipped` becomes `mark-as-shipped`. If you rename the :rust[type]:go[type]:php[class], that address changes too. To keep the old ID, :rust[set it with `#[action(id = "...")]`]:go[pass it to `Name` in the definition]:php[pass it to `name` in the definition]:

::include[../../rust/examples/shop/docs/actions/src/reference.rs#actions/reference/1]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/actions/reference/admin/ship_order.go#actions/reference/1]{meta='title="admin/ship_order.go"'}

::include[../../php/examples/shop/docs/app/Actions/ShipOrder.php#actions/reference/1]{meta='title="app/Admin/Actions/ShipOrder.php"'}

Use lowercase letters, digits and hyphens. :rust[An invalid ID doesn't compile.]:go[The panel won't start with an invalid ID.]:php[The panel won't start with an invalid ID.] A link takes its ID from its label.

## Testing an action

You may run an action in a test as one of your users. This test ships an order and checks the message:

::include[../../rust/examples/shop/docs/actions/tests/samples/index.rs#actions/index/write-an-action-5]{meta='title="tests/mark_as_shipped_action.rs"'}

::include[../../go/examples/shop/docs/actions/index/tests/mark_as_shipped_test.go#actions/index/write-an-action-5]{meta='title="tests/mark_as_shipped_test.go"'}

::include[../../php/examples/shop/tests/MarkAsShippedTest.php#actions/index/write-an-action-5]{meta='title="tests/MarkAsShippedTest.php"'}

See [Testing actions](../testing/actions-and-accounts.md) for input, denials and selections.

## Available methods

This table lists the methods on this page. An action also has methods for its [modal](modals.md), its [result](results-and-undo.md), a [selection](bulk-actions.md) and the [queue](queued-actions.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Text and color | `label`, `icon`, `color` | `Label`, `Icon`, `Color` | `label`, `icon`, `color` | Name the button and set its icon and color. |
| Activity | `past_label` | `PastLabel` | | Say in the activity log what a run did. |
| Per record | `label_with`, `icon_with`, `color_with`, `badge_with` | `LabelFunc`, `IconFunc`, `ColorFunc`, `BadgeFunc` | `labelUsing`, `iconUsing`, `colorUsing`, `countBadgeUsing` | Read the text, icon, color or badge from the record. |
| Style | `button`, `link`, `icon_button`, `badge` | `Button`, `Link`, `IconButton`, `Badge` | `button`, `link`, `iconButton`, `badge` | Choose how the action looks. |
| Border and size | `outlined`, `size` | `Outlined`, `Size` | `outlined`, `size` | Draw a border or change the size. |
| Icon position | `icon_position` | `IconPosition` | `iconPosition` | Put the icon before or after the label. |
| Narrow lists | `labeled_from` | `LabeledFrom` | `labeledFrom` | Choose the width from which the label shows. |
| Badge | `count_badge`, `count_badge_with` | `CountBadge`, `CountBadgeFunc` | `countBadge`, `countBadgeUsing` | Show a fixed badge, or load one after the page. |
| Hint | `tooltip` | `Tooltip` | `tooltip` | Explain the button when someone points at it. |
| Shortcut | `key_bindings` | `KeyBindings` | `keyBindings` | Run the action from the keyboard. |
| Visibility | `visible_with`, `disabled_with` | `VisibleFunc`, `DisabledFunc` | `visibleUsing`, `disabledUsing` | Hide or disable the action. |
| Denials | `authorization_tooltip`, `authorization_notification`, `authorization_message` | `AuthorizationTooltip`, `AuthorizationNotification`, `AuthorizationMessage` | `authorizationTooltip`, `authorizationNotification`, `authorizationMessage` | Explain why the user may not run it. |
| Transactions | `without_database_transactions` | `WithoutDatabaseTransactions` | | Run the handler outside a transaction. |
| ID | `#[action(id = "...")]` | `Name` | `name` | Keep the action's address when you rename the type. |
| Adding | `add`, `add_with`, `add_resource_action` | `NewRecordAction`, `NewResourceAction`, `NewPageAction`, `NewPanelAction` | `using` | List an action in one place. |
| Panel | `in_panel` |  | | List actions for one panel only. |
| Group | `group`, `ActionGroup`, `BulkActionGroup`, `PageActionGroup` | `NewActionGroup` | `ActionGroup` | Put actions in a menu or a section. |
| Joined buttons | `button_group` | `ButtonGroup` | `buttonGroup` | Join a group's buttons. |
| Menu | `dropdown_placement`, `max_height` | `DropdownPlacement`, `MaxHeight` | `dropdownPlacement`, `maxHeight` | Choose where a menu opens and how tall it is. |
| Record link | `UrlAction`, `add_url`, `url_with` | `NewURLAction`, `URLFunc` | `UrlAction`, `urlUsing` | Open an address built from the record. |
| List link | `ResourceUrlAction`, `add_resource_url` | `NewResourceURLAction` | `UrlAction`, `url` | Open an address from a list's header. |
| Link options | `visible_for`, `open_url_in_new_tab` | `VisibleFor`, `OpenURLInNewTab` | `visibleFor`, `openUrlInNewTab` | Check a policy first or open another tab. |
| Link beside a value | `suffix_url_action` | `SuffixURLAction` | `suffixAction` | Put a link at the end of an entry. |
