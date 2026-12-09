---
title: Place actions on pages
description: List actions in a table's rows, page headers, menus, the toolbar, dashboards, the user menu and each panel, and learn what the boot check refuses.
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

Put each action where the user reaches for it: inline on a table's rows, in a row's menu, in a page's header, beside a value, on a dashboard or in the user menu.

Before you start: [Write an action](write-an-action.md) shows the action type that these places list.

## List a resource's actions

Each place on a resource's pages has its own function on the resource, and shows its actions in the order the function adds them:

| Function | Place | Default |
|---|---|---|
| `record_actions(actions: Actions<Self>)` | Each row of the list | Edit and Delete, in the row's menu |
| `toolbar_actions(actions: BulkActions<Self>)` | The list's toolbar: bulk actions in the selection bar; resource actions, the export and the import in the toolbar's row | The bulk delete |
| `index_header_actions(actions: Actions<Self>)` | The list's header, beside **New** | The export and the import the resource configures, unless the toolbar shows them |
| `create_header_actions(actions: Actions<Self>)` | The create page's header | None |
| `edit_header_actions(actions: Actions<Self>)` | The edit page's header | View, then Delete |
| `view_header_actions(actions: Actions<Self>)` | The View page's header | Edit |

Each function receives an empty list and returns it with what it adds. A list the resource declares replaces the default whole, so the edit page keeps Delete only when `edit_header_actions` adds `DeleteAction`. The edit and View pages show each record action as the record's row would, beside the resource actions.

| Method | Adds |
|---|---|
| `add::<A>()` | A record action, or a bulk action to `BulkActions` |
| `add_with::<A>(\|definition\| ..)` | An action with its definition adjusted for this place: a label, an icon, a color or a visibility of its own |
| `add_collection::<A>()` | A [collection action](bulk-actions.md#handle-the-selection-in-one-call) to `BulkActions` |
| `add_resource_action::<A>()` | A [resource action](#run-an-action-on-no-record), which runs on no record |
| `add_url(action)` | A [URL action](url-actions.md), which opens a page |
| `add_export()`, `add_import()` | The list's [export](../resources/exports.md) and [import](../resources/imports.md) |
| `group(group)` | An `ActionGroup` or a `BulkActionGroup`: one menu of several actions |
| `in_panel::<P>(\|actions\| ..)` | Actions that show and run in the panel `P` alone (see [Show other actions in each panel](#show-other-actions-in-each-panel)) |

The compiler accepts an action into a list only when the action belongs to the list's resource: `Actions<OrderResource>` takes an `Action<OrderResource>` and refuses a product's action.

A [simple resource](../resources/simple-resources.md) edits in a modal over its list, so its rows' Edit opens that modal. A [nested resource](../resources/nested-resources.md) lists its actions as any resource does, under its parent record's URL.

## Group actions in a menu

An `ActionGroup` gathers record actions into one dropdown menu, and a `BulkActionGroup` does the same for bulk actions. A record group's menu opens from an icon button named **Open actions**, and a bulk group's from a **Bulk actions** button. Both take the [trigger options](reference.md#triggers) that shape that button, such as `label`, `icon`, `color` and `button()`.

Shop's orders show **Mark as shipped** as a button on each row. The row's menu holds a link to the order's customer in a section of its own, above Edit and Delete:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction, UrlAction};
use halogen::{Icon, ResourcePage};

use crate::admin::actions::MarkAsShipped;
use crate::admin::resources::{CustomerResource, OrderResource};
use crate::models::Order;

fn record_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
    let open_customer =
        UrlAction::new("Open customer")
            .icon(Icon::User)
            .url(|order: &Order| {
                CustomerResource::url(ResourcePage::Edit(&order.customer_id)).ok()
            });

    actions
        .group(ActionGroup::new().button_group().add::<MarkAsShipped>())
        .group(
            ActionGroup::new()
                .group(ActionGroup::new().label("Customer").add_url(open_customer))
                .add::<EditAction>()
                .add::<DeleteAction>(),
        )
}
# fn main() {}
```

| `ActionGroup` option | Does |
|---|---|
| `group(ActionGroup::new().label("..").add::<A>())` | Adds a section to the menu, set apart by a divider and headed by its label when it has one. Sections nest. The built-in Delete is always set apart from the actions above it. |
| `button_group()` | Shows the actions as a row of joined buttons rather than a menu. An icon button takes a button's outline, and each section becomes a menu at the end of the row. |
| `dropdown_placement(DropdownPlacement::TopStart)` | Where the menu opens beside its trigger, from `halogen::schema`. It opens below the trigger, aligned with its end, unless set. |
| `dropdown_width(Width::Small)` | The menu's width, one of the panel's widths. The menu fits its longest label unless set. |
| `max_height(240)` | The height in pixels up to which the menu grows before it scrolls. |

A group, or a section of one, in which the record offers none of the actions is left out. An `ActionGroup` takes record actions and URL actions, through `add`, `add_with` and `add_url`. Resource actions, the export and the import belong to the list itself, outside any group. A list holds each action once, inline or in a menu: the boot check refuses two actions with one name in one place.

## Lay out a table's row actions

Every table lays out its rows' actions by the same rules, so the panel's lists look alike and each trigger sits where the user found it on the row above:

- **A click on the row opens the record,** so the built-in Edit and View belong in the row's menu. A table whose rows open nothing may show them inline.
- **One action at most shows inline:** the list's first action that isn't a danger action, or one `button_group()` group.
- **Every other action waits in the row's menu,** behind the **Open actions** button. A danger action, such as Delete, never shows as a link on the row, so a stray click can't start one.
- **The slots line up.** An action that some rows show and others hide leaves its slot empty on the rows that hide it, so the triggers run in a straight line down the table.
- **Labels give way before the records do.** In a table narrower than 56 rem, an inline action shows its icon alone, with its label as its accessible name and its tooltip.

The actions' column comes after the other columns. `Table::record_actions_position(RecordActionsPosition::BeforeColumns)` puts it between the checkboxes and the other columns, and `RecordActionsPosition::BeforeCells` before every column, the checkboxes included. It stays in view while the table scrolls sideways, and on a phone, where each record is a card, the row's actions close the card. [Lay out a table on every screen](../tables/layout.md) covers the rest of the table's layout.

The keyboard moves the focus from row to row, and an action's [key binding](key-bindings.md) runs it on the row that has the focus. A user for whom a table is read-only gets none of its actions.

## Fill a page's header

A page's header sets its actions in one row at the end of the page's title, and keeps that row to one line at every width:

- The page's primary action comes last and is filled: the list's **New**, the View page's **Edit**, or on a custom page the first action with a color. The others are outlined.
- The actions that don't fit the header's width move into a **More** menu, measured as the header narrows rather than counted, so a phone shows the primary action and the menu while a wide screen shows every button.
- A danger action, such as Delete, never stands in the row as a filled button. It ends the **More** menu, set apart by a divider.
- The create and edit pages have no primary header action, since their form's **Save** is the page's primary action.

## Offer an action beside a value

A few places offer an action that one of the resource's lists already holds, and run it as that list would, with the same checks and the same modal:

| Option | Offers | Taken from |
|---|---|---|
| `TextColumn::action::<A>()` | A button around a cell's value that runs the action on the row. Screen readers name it by the value and the action, as in "Pending: Mark as shipped". | `record_actions`, or the panel doesn't boot |
| `suffix_action::<A>()` on an entry | A button after an entry's value on the View page, hidden or disabled as the record decides | `record_actions` or `view_header_actions` |
| `suffix_url_action(action)` on an entry | A [URL action](url-actions.md) after the value, on each record whose URL the action opens | |
| `Table::empty_state_action::<A>()` | A button in the empty list beside **New**, as the way to fill a list with no records yet | `index_header_actions`, or the panel doesn't boot |
| `TableWidget::with_actions()` | The table's record actions on each row of a [table widget](../dashboards-and-widgets/table-widgets.md), authorized as on the resource's list | `record_actions` |

A change to a single value needs no action at all: an [editable column](../tables/editable-cells.md) writes its record from the row.

## Run an action on no record

A resource action works for the resource as a whole and runs on no record. It implements `ResourceAction<R>`: its `authorize` and `handle` take the user alone, and its definition is an `ActionDefinition<(), I>`. The orders list cancels the orders that waited too long for their payment:

```rust,standalone_crate {title="src/admin/actions/cancel_stale_orders.rs"}
# use app::*;
use halogen::action::ResourceAction;
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;
use laravel::time::{Dates, ToSpan};

use crate::admin::resources::OrderResource;
use crate::models::{Order, OrderStatus, User};

/// Cancels the orders whose payment hasn't cleared in 30 days.
#[derive(Action)]
pub struct CancelStaleOrders;

impl ResourceAction<OrderResource> for CancelStaleOrders {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .icon(Icon::Clock)
            .requires_confirmation()
            .modal_description(
                "Pending orders placed more than 30 days ago are cancelled.",
            )
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(match user.is_admin() {
            true => Access::allow(),
            false => Access::deny("Only an admin cancels orders in bulk."),
        })
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let cutoff = laravel::now().minus(30.days()).timestamp();
        let stale = Order::query()
            .filter(Order::status.eq(OrderStatus::Pending) & Order::placed_at.lt(cutoff))
            .get()
            .await?;
        let count = stale.len();
        for mut order in stale {
            order.update().status(OrderStatus::Cancelled).await?;
        }
        Ok(ActionResult::success(format!(
            "Cancelled {count} stale orders."
        )))
    }
}
# fn main() {}
```

The resource places it with `add_resource_action::<CancelStaleOrders>()`, in the header of any of its pages or in its list's toolbar, where it runs at once rather than waiting for a selection. It runs at `/admin/orders/actions/cancel-stale-orders`. Having no record, it locks none, so its `handle` opens a transaction itself when its writes need one, and it takes neither `requires_version()` nor `undoable()`.

## On a page or a dashboard

A page action runs from the header of a [schema page](../panels/schema-pages.md), a [custom page](../panels/custom-pages.md) or a [dashboard](../dashboards-and-widgets/dashboards.md). It implements `PageAction<P>` for its page, with the same shape as a resource action. The page lists it in `header_actions`, and gathers several into one menu with a `PageActionGroup`:

```rust,standalone_crate {title="src/admin/dashboard.rs"}
# use app::*;
use halogen::action::{PageAction, PageActionGroup, PageActions};
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;

use crate::admin::dashboard::ShopDashboard;
use crate::models::{Product, ProductStatus, User};

/// Takes the active products that sold out off the store.
#[derive(Action)]
pub struct ArchiveSoldOut;

impl PageAction<ShopDashboard> for ArchiveSoldOut {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Archive sold-out products")
            .icon(Icon::Archive)
            .requires_confirmation()
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(match user.is_admin() {
            true => Access::allow(),
            false => Access::deny("Only an admin changes the catalog."),
        })
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let sold_out = Product::query()
            .filter(Product::status.eq(ProductStatus::Active) & Product::stock.eq(0))
            .get()
            .await?;
        let count = sold_out.len();
        for mut product in sold_out {
            product.update().status(ProductStatus::Archived).await?;
        }
        Ok(ActionResult::success(format!("Archived {count} products.")))
    }
}

fn header_actions(actions: PageActions<ShopDashboard>) -> PageActions<ShopDashboard> {
    actions.group(
        PageActionGroup::new()
            .label("Catalog")
            .icon(Icon::Store)
            .button()
            .outlined()
            .add::<ArchiveSoldOut>(),
    )
}
# fn main() {}
```

Inside `impl Dashboard for ShopDashboard`, the function takes `PageActions<Self>`. An action runs at `POST {panel}/{slug}/actions/{name}`, under the page's own authorization first, then the action's `authorize`, `visible` and `disabled`. The page shows each action as the user may see it: hidden where `authorize` denies it, unless it [shows the denial](confirmation.md#show-what-a-denied-user-may-not-do), and disabled with its reason where `disabled` says so.

A page action's modal collects input as a record action's does, and its file fields upload for it. It holds no relationship select, since such a select needs a resource's form. On a custom page, the panel draws the header with its own components, whatever renders the page's content.

## In a relation manager

A [relation manager](../resources/relation-managers.md) lists its table's actions as a resource lists its list's: `record_actions` takes `Actions<Self>`, `toolbar_actions` takes `BulkActions<Self>`, and `header_actions` takes `HeaderActions<Self>`, which holds Create, Attach and Associate. An action runs in a manager's rows once it implements `Action` for the manager, so one type can serve the orders list and a customer's orders manager.

A manager's run reaches the manager's own records alone, needs the related policy's `update` beside the action's `authorize`, and refreshes the manager's table. Its runs [queue](queued-actions.md), offer an [Undo](undo.md) and show their [outcome at once](optimistic.md) as a resource's do. Where the manager stands decides what the owner needs: on the owner's edit page, the owner's `update`; on the owner's View page, the manager only reads; on a [relation page](../resources/record-pages.md), the owner's View alone.

## In the user menu

A user menu action works on behalf of the user who is logged in. It implements `UserMenuAction<User>` for the panel's user type, and the panel adds it to the [user menu](../panels/user-menu.md):

```rust,standalone_crate {title="src/admin/actions/change_my_name.rs"}
# use app::*;
use halogen::action::UserMenuAction;
use halogen::form::TextInput;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Action)]
pub struct ChangeMyName;

#[derive(Input, Serialize, Deserialize)]
pub struct ChangeMyNameInput {
    pub name: String,
}

impl UserMenuAction<User> for ChangeMyName {
    type Input = ChangeMyNameInput;

    fn definition(
        definition: ActionDefinition<(), ChangeMyNameInput>,
    ) -> ActionDefinition<(), ChangeMyNameInput> {
        definition
            .icon(Icon::UserPen)
            .schema((TextInput::new(ChangeMyNameInput::name)
                .required()
                .max_length(255),))
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(
        user: &User,
        input: ChangeMyNameInput,
    ) -> laravel::Result<ActionResult> {
        let mut me = user.clone();
        me.update().name(input.name).await?;
        Ok(ActionResult::success("Your name is changed."))
    }
}
# fn main() {}
```

The panel lists it with `user_menu_items([MenuItem::action::<ChangeMyName>()])`, and hides it from a user whom `authorize` denies. It runs at `/admin/user-menu/actions/change-my-name`. An action without a modal or a confirmation runs as soon as the user picks it. The menu belongs to no resource, so its modal holds no relationship select and takes no uploads.

## Show other actions in each panel

An application with [several panels](../panels/multiple-panels.md) writes an action once. Each panel decides only where the action shows and how its trigger looks, through the lists of the resources and pages it registers, and a panel that lists the action nowhere doesn't run it.

A resource that several panels register has one list of actions for every panel, and `in_panel::<P>` adds actions that show and run in the panel `P` alone. `Actions`, `BulkActions` and `PageActions` all take it:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::action::{Actions, DeleteAction, EditAction};
use halogen::{Admin, PanelId};

use crate::admin::actions::MarkAsShipped;
use crate::admin::resources::OrderResource;

/// The warehouse's panel, where the packers work.
pub struct Warehouse;

impl PanelId for Warehouse {
    const ID: &'static str = "warehouse";
}

fn record_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
    actions
        .add::<MarkAsShipped>()
        .in_panel::<Admin>(|actions| actions.add::<EditAction>().add::<DeleteAction>())
        .in_panel::<Warehouse>(|actions| {
            actions.add_with::<EditAction>(|action| action.label("Add a packing note"))
        })
}
# fn main() {}
```

One action may be added once for each panel, with a look of its own in each, as `EditAction` is here. Adding an action for every panel and again for one of them panics while the list is built, with a message that names the action. In the action's own code, `halogen::is_panel::<Warehouse>()` says whether that panel serves the request, or served the request that queued the current job.

## What the boot check refuses

The compiler accepts an action into a list only when it belongs to the list's resource or page. When the application starts, the panel checks every place again in every panel, and refuses to boot, with a report that names the place and the action, when:

- a record action stands where there is no record, such as the list's header or the create page's, or a resource action stands in a row;
- the export or the import stands somewhere other than the list's header or the toolbar, stands without the resource's `fn export` or `fn import`, or is configured and shown nowhere;
- two actions in one place of one panel share a name, or an action takes a [built-in action's](built-in-actions.md) name;
- a modal could never be submitted, because its fields' conditions depend on one another in a cycle;
- two [key bindings](key-bindings.md#what-the-boot-check-refuses) of one page clash, or a binding is one the browser can't match;
- an `ImpersonateAction` stands in a panel without [impersonation](../users-and-access/impersonation.md);
- a [queued action](queued-actions.md) stands in a panel without database notifications.

[Boot checks and errors](../reference/boot-errors.md) quotes each report.

## See also

- How-to: [Act on many records](bulk-actions.md)
- Reference: [Built-in actions](built-in-actions.md)
- How-to: [Customize the user menu](../panels/user-menu.md)
- Testing: [Test actions](../testing/actions.md)
