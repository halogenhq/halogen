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

Put an operation beside the record, selection or page it acts on. Define its [action type](write-an-action.md) first, then register it in the appropriate list.

## List a resource's actions

| Resource method | Placement | Default |
|---|---|---|
| `record_actions` | List rows | Edit and Delete menu |
| `toolbar_actions` | Toolbar and selection bar | Bulk Delete |
| `index_header_actions` | List header | Configured export and import |
| `create_header_actions` | Create header | Empty |
| `edit_header_actions` | Edit header | View and Delete |
| `view_header_actions` | View header | Edit |

Declaring a method replaces that placement's defaults. Return its list in the desired order:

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

`Actions<R>` accepts record actions with `add`, placement overrides with `add_with`, URLs with `add_url` and recordless work with `add_resource_action`. `BulkActions<R>` adds bulk and collection actions. Resource membership is checked at compilation.

## Group actions in a menu

`ActionGroup` puts related record actions in a menu. Groups can contain groups and URL actions, or use `button_group` for adjacent buttons. Configure dropdown placement, width and maximum height on the group. An icon-only trigger keeps its label for assistive technology.

## Run an action on no record

Use `ResourceAction<R>` for a task over the resource without a target record:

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

Register it with `add_resource_action` on a resource header or toolbar. Its authorization receives the user alone. Resolve and authorize any records the handler subsequently changes; header access doesn't authorize an unbounded write.

## On a page or a dashboard

A `PageAction<P>` targets a schema page, custom page or dashboard:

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

Register it in `header_actions(PageActions<Self>)`. Page groups use `PageActionGroup`. The endpoint checks page admission and the action's own authorization. A custom page uses the shared [header integration](../../shared/custom-pages.md) to display the registered actions.

## In the user menu

Implement `UserMenuAction<User>` for a task on the signed-in account:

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

Place it through the panel's user-menu builder. Input belongs to that action; it doesn't receive a resource record or its upload scope.

## Show other actions in each panel

Use typed panel identity to specialize a shared resource's list:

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

Each panel still performs its own admission and destination checks. Relation managers use their own action lists with parent access checked before related operations. Entries and notification buttons reference typed record actions rather than duplicating their handlers.

## See also

- How-to: [Act on many records](bulk-actions.md)
- How-to: [Link out with an action](url-actions.md)
- Reference: [Action definitions and results](reference.md)
- Testing: [Test actions](../testing/actions.md)
