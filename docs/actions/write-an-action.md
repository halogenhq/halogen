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
  - core-concepts/authorization
filament: Action
---

Give the team a **Cancel order** button that checks the order policy, asks for confirmation and reports the result.

Before you start: read [Actions](index.md) for the action kinds and their placements.

## Generate the action

```shell
laravel make:halogen-action CancelOrder --resource OrderResource
```

The generator writes the action in `src/admin/actions/cancel_order.rs`, registers its module and creates `tests/cancel_order_action.rs`. Its `authorize` calls the resource policy's `update`. The command prints the resource registration line for you to add.

| Flag | Generates |
|---|---|
| `--resource OrderResource` | A record action |
| `--resource OrderResource --bulk` | A [bulk action](bulk-actions.md) |
| `--page PageType` | A [page action](placing-actions.md#on-a-page-or-a-dashboard) authorized through that page |
| `--input` | An input struct with one field for a [modal](modals.md) |

See [Console commands](../reference/commands.md) for the generators.

## Write what it does

Cancel an open order through the model's update builder:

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
            .visible_using(|order: &Order| order.status.is_open())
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

The implementation declares `type Input` and three functions:

| Item | Responsibility |
|---|---|
| `Input` | The modal's typed values, or `()` when there are no fields |
| `definition` | The trigger, modal and record conditions; see the [definition reference](reference.md#actiondefinition) |
| `authorize` | Whether this user may run the action on this order |
| `handle` | The write and the [result](results.md) shown afterward |

A policy's `bool` converts to `Access` with `.into()`. Returning `Access` directly also carries a denial message. Model writes run the model's hooks and events.

The type supplies the label **Cancel order**. A record modal adds its title, such as **Cancel order “10263”**. Set `label` to choose different wording, or [add an input](modals.md) when the action needs fields.

## List it on the resource

Place the action in the row menu beside Edit and Delete:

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

In `#[halogen::resource] impl OrderResource`, this function takes and returns `Actions<Self>`. Declaring `record_actions` replaces the default list, so include each built-in action you want to retain. The compiler rejects actions belonging to another resource. [Place actions on pages](placing-actions.md) covers other placements.

## Check what a run accepts [#what-a-run-checks]

A click posts to `/admin/orders/10263/actions/cancel-order`. The endpoint checks the request in this order:

1. Find the record inside the resource's [query scope](../resources/scoping.md); an unavailable key returns `404`.
2. Require `authorize`, `visible` and `disabled` to permit the action; a refusal returns `403` and carries the policy's message when supplied.
3. Require [password confirmation](confirmation.md#ask-for-the-password-first), then apply the [rate limit](rate-limits.md).
4. Validate modal fields; invalid values return `422` with field errors.
5. Decode the input and call `handle`.

With panel write transactions enabled, the run reloads and locks the record inside its transaction and authorizes it again. An error from `handle` rolls back that transaction. A client error such as `laravel::abort_with(409, "..")` becomes a danger toast. Successful runs dispatch `halogen::events::ActionRan` with changes to the form's columns; [The life of a write](../core-concepts/writes.md) explains these events.

The page applies the action's access checks when displaying it. Denied actions are hidden unless configured to [show the denial](confirmation.md#show-what-a-denied-user-may-not-do).

## Serve several resources of one model

Implement the action generically when several resources use `Order` and the same user type:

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
        definition.visible_using(|order: &Order| order.status.is_open())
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

Each resource registers the action separately. Tests select the implementation with `call_action::<OrderResource, CancelOrder>(..)`. [Run several panels](../panels/multiple-panels.md) shows how placements can differ between panels.

## Test it

Run an action through its endpoint and assert on the resulting page. This test ships an order with Shop's `MarkAsShipped`:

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

Use the model's route key: an order's number. [Test actions](../testing/actions.md) covers denials, modal validation, halts and other results.

## See also

- How-to: [Ask for input in a modal](modals.md)
- How-to: [Show the result](results.md)
- Reference: [`Action` and `ActionDefinition`](reference.md)
- Concept: [Authorization](../core-concepts/authorization.md)
