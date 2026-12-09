---
title: Write an action
description: Generate a typed action that runs on one record, give it a policy check, a confirmation and a toast, and list it in a resource's rows.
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

Give the team a button that does one piece of work on one record, such as cancelling an order that hasn't shipped, behind a policy check and with a toast that confirms it.

Before you start: [Actions](index.md) explains the kinds of action and where each one runs.

## Generate the action

```shell
laravel make:halogen-action CancelOrder --resource OrderResource
```

The command writes `src/admin/actions/cancel_order.rs` and adds it to `src/admin/actions/mod.rs`, then writes `tests/cancel_order_action.rs`, a test that runs the action on an order. It prints the line that lists the action on the resource, which you add yourself. Its generated `authorize` asks the resource's policy for `update`.

| Flag | Writes |
|---|---|
| `--resource OrderResource` | A record action of the resource, for its rows |
| `--resource OrderResource --bulk` | A [bulk action](bulk-actions.md), for the list's selection |
| `--page` with the page's type | A [page action](placing-actions.md#on-a-page-or-a-dashboard), for a schema page's or a custom page's header, whose `authorize` asks the page's own authorization |
| `--input` | An input struct with one field, for the action's [modal](modals.md) to collect |

The [console commands](../reference/commands.md) page lists every generator.

## Write what it does

An order that hasn't left the warehouse can be called off. The action shows on open orders alone, asks the user to confirm, and writes the new status through the model:

```rust,standalone_crate {title="src/admin/actions/cancel_order.rs"}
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
            .visible(|order: &Order| order.status.is_open())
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

`Action<OrderResource>` asks for one type and three functions:

- `type Input` is what the action's modal collects: a struct that derives `halogen::Input`, or `()` for an action that asks for nothing, as here. [Ask for input in a modal](modals.md) adds one.
- `definition` receives the action's definition and returns it with its options set, as a resource's `form` builds on its form. Its closures read the typed record: in `visible`, `order` is an `Order`. Every option is in the [reference](reference.md#actiondefinition).
- `authorize` decides whether the user may run the action on a record, usually through a policy method. A policy method that returns `bool` converts into an `Access` with `.into()`; one that returns `Access` carries the message a denied user reads.
- `handle` does the work and returns the [result](results.md) the user sees. It writes through the model, so the model's hooks and events run.

The label comes from the type's name, **Cancel order**, and so does the modal's heading, which adds the record's title: **Cancel order “10263”**. `label("..")` sets another.

## List it on the resource

The resource lists its rows' actions in `record_actions`. Shop's orders show **Mark as shipped** inline and keep the rest in the row's menu, so **Cancel order** joins Edit and Delete there:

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

Inside `#[halogen::resource] impl OrderResource`, the function takes and returns `Actions<Self>`. A resource that declares `record_actions` replaces the default Edit and Delete whole, so it lists them when it keeps them. An action of another resource doesn't compile there. [Place actions on pages](placing-actions.md) covers the headers, the toolbar and the other places.

## What a run checks

A click posts to `/admin/orders/10263/actions/cancel-order`. The run takes these steps, in order, and stops at the first that fails:

1. It finds the record within the resource's [query scope](../resources/scoping.md), and answers `404` for a key outside it.
2. It checks that the record offers the action to this user: `authorize` allows it, `visible` doesn't hide it and `disabled` doesn't disable it. Otherwise it answers `403`, with the denial's message when `authorize` gives one.
3. It asks for a [password confirmation](confirmation.md#ask-for-the-password-first) when the action requires one, then counts the run against the action's [rate limit](rate-limits.md).
4. It validates the modal's input and answers `422` on each invalid field.
5. It decodes the input and calls `handle`.

On a panel that wraps its writes in transactions, the run reads the record again inside its transaction, locks it and authorizes it a second time, so the action works on the record as every earlier run left it. An error from `handle` rolls the transaction back, and a client error such as `laravel::abort_with(409, "..")` reaches the user as a danger toast with its message. A run that succeeds dispatches `halogen::events::ActionRan` with the changes it made to the form's columns. [The life of a write](../core-concepts/writes.md) covers the transaction and the events.

The page shows the action only where step 2 would pass, so these refusals meet requests that the page never sends. A user whom the policy refuses doesn't see the action at all, unless the action [shows the denial](confirmation.md#show-what-a-denied-user-may-not-do).

## Serve several resources of one model

An action can serve every resource of its model, such as the orders list of the panel and the orders of a customer in another panel. Implement it for any resource whose model is `Order`:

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
        definition.visible(|order: &Order| order.status.is_open())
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

Each resource still lists the action where its pages need it, and a test names the resource it runs through: `call_action::<OrderResource, CancelOrder>(..)`. [Run several panels](../panels/multiple-panels.md) shows one action listed differently in each panel.

## Test it

The generated test runs the action through the panel's endpoint, as the page would, and reads the toast. For Shop's `MarkAsShipped`:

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

The key is the record's route key, the number for an order. [Test actions](../testing/actions.md) covers denials, modals, halts and every other kind of action.

## See also

- How-to: [Ask for input in a modal](modals.md)
- How-to: [Show the result](results.md)
- Reference: [`Action` and `ActionDefinition`](reference.md)
- Concept: [Authorization](../core-concepts/authorization.md)
