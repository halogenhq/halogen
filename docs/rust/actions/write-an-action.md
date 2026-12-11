---
title: Write an action
description: Build a record action with a policy check, confirmation, model write and result, then register and test it.
type: how-to
related:
  - actions/placing-actions
  - actions/modals
  - actions/reference
  - testing/actions
prerequisites:
  - actions
  - concepts/authorization
filament: Action
---

Add a **Cancel order** action that checks the order policy, changes the status and reports success. Start with a registered resource and its [authorization rules](../concepts/authorization.md).

## Generate the action

```shell
laravel make:halogen-action CancelOrder --resource OrderResource
```

The command writes an action module and test, then prints the registration to add. `--bulk` generates a bulk action; `--page PageType` targets a page instead. Add `--input` for a typed modal input. [Console commands](../reference/commands.md) lists the generator flags.

## Write what it does

Use `Action<OrderResource>` to bind cancellation to the orders resource:

```rust,standalone_crate {title="src/admin/actions/cancel_order.rs" preview="A Cancel order confirmation for order 10265 with a warning icon, a line on what cancelling does, and a red Cancel order button beside Cancel."}
# use app::*;
use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
use laravel::auth::Access;

use crate::admin::resources::OrderResource;
use crate::models::{Order, OrderPolicy, OrderStatus, User};

/// Calls off an order that hasn't left the warehouse.
#[derive(Action)]
pub struct CancelOrder;

impl Action<OrderResource> for CancelOrder {
    type Input = ();

    fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition
            .icon(Icon::CircleX)
            .color(Color::Danger)
            .requires_confirmation()
            .modal_description(
                "The customer gets no parcel, and the order leaves the open tabs.",
            )
            .visible_with(|order: &Order| order.status.is_open())
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(OrderPolicy::update(user, order).into())
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        order.update().status(OrderStatus::Cancelled).await?;
        Ok(ActionResult::success(format!(
            "Order #{} cancelled.",
            order.number
        )))
    }
}
# fn main() {}
```

The derive supplies the ID `cancel-order` and label **Cancel order**. `Input = ()` needs no fields. `definition` configures the trigger and confirmation, `authorize` checks the user and record, and `handle` performs the write.

Keep access decisions in `authorize`, even when `visible_with` also hides closed orders. A direct request reaches the same checks. A policy returning `bool` converts to `Access`; an `Access` denial can carry a message.

## List it on the resource

Return the resource's row action list with cancellation registered:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
# use halogen::{Action, ActionDefinition, ActionResult};
# use laravel::auth::Access;
# use crate::models::{Order, User};
# #[derive(Action)]
# pub struct CancelOrder;
# impl Action<OrderResource> for CancelOrder {
#     type Input = ();
#     fn definition(definition: ActionDefinition<Order, ()>) -> ActionDefinition<Order, ()> {
#         definition
#     }
#     async fn authorize(_user: &User, _order: &Order) -> laravel::Result<Access> {
#         Ok(Access::allow())
#     }
#     async fn handle(_order: &mut Order, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
#         Ok(ActionResult::none())
#     }
# }
use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction};

use crate::admin::actions::MarkAsShipped;
use crate::admin::resources::OrderResource;

fn record_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
    actions.add::<MarkAsShipped>().group(
        ActionGroup::new()
            .add::<CancelOrder>() // [!code ++]
            .add::<EditAction>()
            .add::<DeleteAction>(),
    )
}
# fn main() {}
```

Inside the resource impl, the signature uses `Actions<Self>`. Declaring `record_actions` replaces its defaults, so include Edit and Delete when the team needs them. The compiler checks each action's resource type. Other placements use the lists in [Place actions on pages](placing-actions.md).

## Check what a run accepts [#what-a-run-checks]

The endpoint resolves the record within scope, checks authorization, visibility and disabled state, then requires any password confirmation and applies the action's rate limit. Invalid modal input returns `422`; an inaccessible key returns `404`; a refused operation returns `403`.

With panel write transactions enabled, the record is reloaded and locked before authorization repeats and the handler runs. Propagate application failures with `?` so the transaction can roll back. Successful record actions dispatch `ActionRan` for changes to the resource's form columns.

## Serve several resources of one model

A generic implementation can serve several order resources with the same user type:

```rust,standalone_crate {title="src/admin/actions/cancel_order.rs"}
# use app::*;
use halogen::{Action, ActionDefinition, ActionResult, ModelResource};
use laravel::auth::Access;

use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[derive(Action)]
pub struct CancelOrder;

impl<R: ModelResource<Model = Order, User = User>> Action<R> for CancelOrder {
    type Input = ();

    fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition.visible_with(|order: &Order| order.status.is_open())
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(OrderPolicy::update(user, order).into())
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        order.update().status(OrderStatus::Cancelled).await?;
        Ok(ActionResult::success("Order cancelled."))
    }
}
# fn main() {}
```

Each resource still registers the action. Tests select the resource implementation explicitly.

## Test it

This endpoint test exercises Shop's shipping action with the order's route key:

```rust,no_run,test_harness {title="tests/mark_as_shipped_action.rs"}
use app::admin::actions::MarkAsShipped;
use app::admin::resources::OrderResource;
use app::models::{Order, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn staff_ship_an_open_order(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = Order::factory().create().await?;

    app.halogen()
        .call_action::<OrderResource, MarkAsShipped>(&order.number, ())
        .acting_as(&staff)
        .from(&app.halogen().index_url::<OrderResource>())
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(
            Status::Success,
            &format!("Order #{} shipped.", order.number),
        );
    Ok(())
}
```

Test refusals and invalid input as well as successful work. [Test actions](../testing/actions.md) gives assertions for modals, downloads, queues and Undo.

## See also

- How-to: [Ask for input in a modal](modals.md)
- How-to: [Return an action's result](results.md)
- Reference: [Action definitions and results](reference.md)
