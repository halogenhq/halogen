---
title: Place actions on pages
description: Register actions in resource rows, headers, menus, relation managers and pages, with placement and panel checks at boot.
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

Place actions where the team uses them: record rows, menus, page headers, entries, dashboards and the user menu.

Before you start: [Write an action](write-an-action.md) defines the action types registered by these lists.

## List a resource's actions

Each resource method receives an empty action list. Return that list with the actions for the placement, in display order:

| Method | Placement | Default |
|---|---|---|
| `record_actions(Actions<Self>)` | List rows | Edit and Delete in a menu |
| `toolbar_actions(BulkActions<Self>)` | Toolbar and selection bar | Bulk Delete |
| `index_header_actions(Actions<Self>)` | List header beside **New** | Configured export and import unless placed in the toolbar |
| `create_header_actions(Actions<Self>)` | Create header | Empty |
| `edit_header_actions(Actions<Self>)` | Edit header | View and Delete |
| `view_header_actions(Actions<Self>)` | View header | Edit |

Declaring a method replaces its default list. Record headers combine actions on their record with resource actions that need no record.

| List method | Adds |
|---|---|
| `add::<A>()` | Record action, or bulk action in `BulkActions` |
| `add_with::<A>(\|definition\| ..)` | Action with placement-specific definition options |
| `add_collection::<A>()` | [Collection action](bulk-actions.md#handle-the-selection-in-one-call) in `BulkActions` |
| `add_resource_action::<A>()` | [Resource-wide action](#run-an-action-on-no-record) |
| `add_url(action)` | [URL action](url-actions.md) |
| `add_export()`, `add_import()` | Configured [export](../resources/exports.md) and [import](../resources/imports.md) |
| `group(group)` | Menu of record or bulk actions |
| `in_panel::<P>(\|actions\| ..)` | Actions restricted to panel `P`; see [panel-specific lists](#show-other-actions-in-each-panel) |

The compiler checks resource membership. `Actions<OrderResource>` accepts an `Action<OrderResource>` and rejects an action implemented only for products. [Simple resources](../resources/simple-resources.md) open Edit in a list modal. [Nested resources](../resources/nested-resources.md) use the same lists under the parent URL.

## Group actions in a menu

Use `ActionGroup` to keep secondary record and URL actions together. Here shipping stays inline, and the menu separates the customer link from Edit and Delete:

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
            .url_using(|order: &Order| {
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

Record groups default to an **Open actions** icon button. `BulkActionGroup` defaults to a **Bulk actions** button. Both accept [trigger options](reference.md#triggers).

| `ActionGroup` method | Effect |
|---|---|
| `group(ActionGroup::new().label("..").add::<A>())` | Nested section with a divider and optional heading |
| `button_group()` | Joined buttons, with nested sections as menus at the end |
| `dropdown_placement(DropdownPlacement::TopStart)` | Menu position; defaults below the trigger, aligned to its end |
| `dropdown_width(Width::Small)` | Explicit menu width; otherwise fits the longest label |
| `max_height(240)` | Maximum height in pixels before scrolling |

Delete is separated from preceding menu items. Empty groups and sections disappear for records that offer none of their actions. Resource actions, exports and imports sit outside record groups. Each action name may occur only once in a placement.

## Lay out a table's row actions

Rows reserve consistent action slots so buttons align even when some records hide an action. At most one non-danger action or joined button group stays inline. The rest enter **Open actions**. Edit and View enter that menu when clicking the row already opens the record. Danger actions always enter the menu.

Below 56 rem of table width, inline labels give way to icons, with labels retained as accessible names and tooltips. Action columns stay visible during horizontal scrolling. Cards on phones place actions at the bottom.

The default position follows the data columns. `Table::record_actions_position(RecordActionsPosition::BeforeColumns)` puts actions after checkboxes but before data; `BeforeCells` puts them before checkboxes too. [Table layout](../tables/layout.md) covers the surrounding controls.

Arrow keys move row focus; [key bindings](key-bindings.md) run on the focused row. Read-only tables omit their actions.

## Fill a page's header

Header actions occupy one row beside the title. As space narrows, secondary actions move into **More**. The primary action stays last and filled: **New** on lists, **Edit** on View pages, or the first colored action on a custom page. Other buttons are outlined.

Danger actions finish the More menu behind a divider. Create and edit headers have no primary action because their form's Save is primary.

## Offer an action beside a value

Reuse registered actions beside values and in empty states:

| Method | Placement and registration |
|---|---|
| `TextColumn::action::<A>()` | Turns a cell value into a trigger; `A` must be in `record_actions` |
| Entry `suffix_action::<A>()` | Follows a View value; `A` must be in `record_actions` or `view_header_actions` |
| Entry `suffix_url_action(action)` | Follows a View value with a [URL action](url-actions.md) |
| `Table::empty_state_action::<A>()` | Appears beside **New** when empty; `A` must be in `index_header_actions` |
| `TableWidget::record_actions()` | Enables authorized record actions on [table widget](../dashboards-and-widgets/table-widgets.md) rows |

These triggers share the registered action's access checks and modal. A cell trigger's accessible name includes its value and action, such as “Pending: Mark as shipped”. For direct single-field writes, use [editable columns](../tables/editable-cells.md).

## Run an action on no record

Implement `ResourceAction<R>` for work on the resource as a whole. This order action cancels overdue unpaid orders:

```rust,standalone_crate {title="src/admin/actions/cancel_stale_orders.rs" preview="A Cancel stale orders confirmation over the orders list, saying that pending orders placed more than 30 days ago are cancelled."}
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

Its definition is `ActionDefinition<(), I>`, and authorization and handling receive the user without a record. Register it with `add_resource_action::<CancelStaleOrders>()` in any resource header or the list toolbar. It runs at `/admin/orders/actions/cancel-stale-orders` without requiring a selection.

There is no record lock or automatic record transaction. Open a transaction in `handle` if the work needs one. Recordless actions cannot use `requires_version()` or `undoable()`.

## Place an action on a page or dashboard [#on-a-page-or-a-dashboard]

Implement `PageAction<P>` and register it in the page's `header_actions`. This applies to [schema pages](../panels/schema-pages.md), [custom pages](../panels/custom-pages.md) and [dashboards](../dashboards-and-widgets/dashboards.md):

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

Within `impl Dashboard for ShopDashboard`, the list is `PageActions<Self>`. Use `PageActionGroup` for menus. The endpoint is `POST {panel}/{slug}/actions/{name}`. Page authorization runs before the action's authorization, visibility and disabled checks. Denied actions hide unless configured to [explain the denial](confirmation.md#show-what-a-denied-user-may-not-do).

Page modals collect input and files. Relationship selects require a resource form and cannot appear here. Custom pages use the panel's header components regardless of how their content is rendered.

## Place an action in a relation manager [#in-a-relation-manager]

A [relation manager](../resources/relation-managers.md) uses `record_actions(Actions<Self>)` and `toolbar_actions(BulkActions<Self>)`. Its `header_actions(HeaderActions<Self>)` holds Create, Attach and Associate. Implement `Action` for the manager to reuse an action on its records.

The manager restricts requests to its related records and checks the related policy's `update` alongside the action's authorization. On the owner's edit page it also requires the owner's `update`. A manager on the View page is read-only; a manager on a [relation page](../resources/record-pages.md) requires the owner's View access.

Completed runs refresh the manager table. Manager actions support [queuing](queued-actions.md), [Undo](undo.md) and [optimistic patches](optimistic.md).

## Place an action in the user menu [#in-the-user-menu]

Implement `UserMenuAction<User>` to run work for the signed-in user:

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

Register `MenuItem::action::<ChangeMyName>()` with `user_menu_items`. The [user menu](../panels/user-menu.md) hides the action when authorization denies it. Its endpoint is `/admin/user-menu/actions/change-my-name`.

Without fields or confirmation it runs immediately on selection. User menu modals accept neither uploads nor relationship selects.

## Show other actions in each panel

A shared resource can register different actions and trigger styles for each [panel](../panels/multiple-panels.md). Use `in_panel::<P>` on `Actions`, `BulkActions` or `PageActions`:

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

A panel can run only actions registered there. The same action may have separate registrations for separate panels, as Edit does here. Registering it globally and again for one panel creates a duplicate and panics while building the list. Inside a handler or queued job, `halogen::is_panel::<Warehouse>()` identifies the originating panel.

## Check invalid placements at boot [#what-the-boot-check-refuses]

After the compiler checks trait membership, the boot check verifies placements in each panel. It rejects:

- record actions without a record, or resource actions in rows;
- exports or imports outside list headers and toolbars, without their configuration, or configured but displayed nowhere;
- duplicate names within a placement, including reserved built-in names;
- cycles between modal field conditions;
- conflicting or unsupported [key bindings](key-bindings.md#what-the-boot-check-refuses);
- `ImpersonateAction` without panel [impersonation](../users-and-access/impersonation.md);
- queued actions without database notifications.

[Boot checks and errors](../reference/boot-errors.md) lists the reports.

## See also

- How-to: [Act on many records](bulk-actions.md)
- Reference: [Built-in actions](built-in-actions.md)
- How-to: [Customize the user menu](../panels/user-menu.md)
- Testing: [Test actions](../testing/actions.md)
