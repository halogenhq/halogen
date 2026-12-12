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

Put an operation beside the record, the selection or the page it acts on. Define its [action type](write-an-action.md) first, then register it in the list of its place.

## List a resource's actions

| Resource method | Placement | Default |
|---|---|---|
| `record_actions` | List rows | Edit and Delete menu |
| `toolbar_actions` | Toolbar and selection bar | Bulk Delete |
| `index_header_actions` | List header | Configured export and import |
| `create_header_actions` | Create header | Empty |
| `edit_header_actions` | Edit header | View and Delete |
| `view_header_actions` | View header | Edit |

Declaring a method replaces that place's defaults. Return its list in the order the page shows it:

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
            .url_with(|order: &Order| {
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

`Actions<R>` takes record actions with `add`, a placement override with `add_with`, record links with `add_url`, work on no record with `add_resource_action` and links on no record with `add_resource_url`. `BulkActions<R>` adds bulk and collection actions. The compiler checks that each action belongs to the resource.

## Group actions in a menu

A group shows related actions behind one trigger, an icon button unless the group shows it otherwise. Each place has its group, which takes that place's actions:

| Group | Place | Takes |
|---|---|---|
| `ActionGroup<R>` | A row's actions and a record page's header | Record actions, URL actions and groups of its kind |
| `BulkActionGroup<R>` | The table's selection | Bulk and collection actions, as [Act on many records](bulk-actions.md) shows |
| `PageActionGroup<P>` | A schema page's, a custom page's or a dashboard's header | Page actions and groups of its kind |

A group added to a group with `group` is a section of the menu, set apart from the actions around it by a divider and under its label when it has one. In the sample above, the row's menu holds a **Customer** section with the customer's link, then **Edit** and **Delete**, and `button_group` shows **Mark as shipped** as a row of joined buttons rather than a menu.

A record's and a page's group share their options:

| Method | Takes | Does |
|---|---|---|
| `add`, `add_with` | An action type | Adds the action, as the place's list does, with `add_with` changing its definition there |
| `group` | A group of the same kind | Adds a section |
| `label` | `impl Into<Label>` | Names the trigger, for assistive technology when it shows only its icon |
| `icon`, `color`, `tooltip` | `Icon`, `Color`, `impl Into<String>` | Sets the trigger's icon, its color through the panel's tokens and the text that shows on hover or focus |
| `button`, `link`, `icon_button`, `badge` | Nothing | Shows the trigger as a button, a link, an icon alone or a badge |
| `outlined`, `size`, `icon_position` | Nothing, `ActionSize`, `IconPosition` | Styles the trigger |
| `labeled_from` | `ContainerSize` | Shows the label from that container size, and the icon alone below it |
| `count_badge` | `Badge` | Shows a badge, such as a count, on the trigger's corner |
| `dropdown_placement` | `DropdownPlacement` | Opens the menu elsewhere than below the trigger, up to its end |
| `dropdown_width` | `Width` | Sets the menu's width, which defaults to its longest label |

`ActionGroup` adds `add_url` for a link of the record, `max_height` for the menu's height in pixels before it scrolls, and `button_group`, in which a section is a menu of its own at the end of the row. A list holds each action once, in its groups or beside them: an action added twice panics at boot with "the action `archive-sold-out` is added twice: add it once", and two actions that share an ID panic with both types and the ID they share.

:::note[Coming from Filament]
Filament's one `ActionGroup` holds any action. Halogen's actions are typed by their place, so each place has its own group, and a record action added to a page's menu doesn't compile.
:::

## Run an action on no record

`ResourceAction<R>` runs a task over the resource without a record:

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

Register it with `add_resource_action` in a resource's header or toolbar. Its authorization receives the user alone, so the handler resolves and authorizes each record it changes: access to the header authorizes no unbounded write. A header link that opens a list, with a count read for the user, is a [`ResourceUrlAction`](url-actions.md#open-a-list-from-its-header).

## On a page or a dashboard

A `PageAction<P>` acts on a schema page, a custom page or a dashboard:

```rust,standalone_crate {title="src/admin/dashboard.rs"}
# use app::*;
use halogen::action::{PageAction, PageActions};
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
    actions.add::<ArchiveSoldOut>()
}
# fn main() {}
```

Register it in `header_actions(PageActions<Self>)`. The endpoint checks the page's admission and the action's own authorization. The header shows each action as it is for the user, with the badge that `count_badge_with` reads. A denied action is hidden, disabled with the denial's text under `authorization_tooltip`, or shown with a toast of the denial under `authorization_notification`. A custom page's header shows them through the shared [header integration](../../shared/custom-pages.md).

A page's upkeep, reached for less often than its main task, waits in a `PageActionGroup`. Here the dashboard's **Catalog** button opens a menu with the archive, then a **Stock** section:

```rust,standalone_crate {title="src/admin/dashboard.rs"}
# use app::*;
# use halogen::{Action, ActionDefinition, ActionResult};
# use laravel::auth::Access;
# use crate::models::User;
# #[derive(Action)]
# pub struct ArchiveSoldOut;
# impl PageAction<ShopDashboard> for ArchiveSoldOut {
#     type Input = ();
#     fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
#         definition.label("Archive sold-out products")
#     }
#     async fn authorize(_user: &User) -> laravel::Result<Access> {
#         Ok(Access::allow())
#     }
#     async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
#         Ok(ActionResult::success("Archived 0 products."))
#     }
# }
# #[derive(Action)]
# pub struct ReorderLowStock;
# impl PageAction<ShopDashboard> for ReorderLowStock {
#     type Input = ();
#     fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
#         definition.label("Reorder low stock")
#     }
#     async fn authorize(_user: &User) -> laravel::Result<Access> {
#         Ok(Access::allow())
#     }
#     async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
#         Ok(ActionResult::success("Reordered 0 products."))
#     }
# }
use halogen::Icon;
use halogen::action::{PageAction, PageActionGroup, PageActions};
use halogen::schema::DropdownPlacement;

use crate::admin::dashboard::ShopDashboard;

fn header_actions(actions: PageActions<ShopDashboard>) -> PageActions<ShopDashboard> {
    actions.group(
        PageActionGroup::new()
            .label("Catalog")
            .icon(Icon::Store)
            .button()
            .outlined()
            .dropdown_placement(DropdownPlacement::BottomStart)
            .add::<ArchiveSoldOut>()
            .group(PageActionGroup::new().label("Stock").add::<ReorderLowStock>()),
    )
}
# fn main() {}
```

Each action in the menu keeps its own authorization and confirmation, and runs through the same endpoint as one in the header. The menu shows the actions that the user may see, and a group that hides every action from the user doesn't show.

## In the user menu

`UserMenuAction<User>` runs a task on the signed-in account:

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

Place it through the panel's user menu builder. Its input is its own; it receives no resource record and no upload scope.

## Show other actions in each panel

The panel's typed identity tailors a shared resource's list to each panel:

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

Each panel still runs its own admission and its destinations' checks. Relation managers have action lists of their own, and check access to the parent before a related operation. Entries and notification buttons name typed record actions rather than repeating their handlers.

## See also

- How-to: [Act on many records](bulk-actions.md)
- How-to: [Link out with an action](url-actions.md)
- Reference: [Action definitions and results](reference.md)
- Testing: [Test actions](../testing/actions.md)
