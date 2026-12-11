---
title: Actions
description: Declare typed operations for records, selections, pages and forms, with authorization and results shared across their placements.
type: explanation
related:
  - actions/write-an-action
  - actions/placing-actions
  - actions/built-in-actions
  - actions/reference
prerequisites:
  - concepts/authorization
filament: Action
---

Actions give the team buttons for application work: shipping an order, restocking a product or contacting customers. A server action is a Rust type with authorization, input and a handler. Its result tells the panel what to show after the work finishes.

```mermaid
flowchart LR
    Trigger --> Authorization
    Authorization --> Handler
    Handler --> Result
```

## An action is a type

Shop's **Mark as shipped** changes an order's status and shipment time. Its row shows the status immediately while the server processes the request:

```rust,standalone_crate {title="src/admin/actions/mark_as_shipped.rs"}
# use app::*;
use halogen::{Action, ActionDefinition, ActionResult, Icon, RowPatch};
use laravel::auth::Access;

use crate::admin::resources::OrderResource;
use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[derive(Action)]
pub struct MarkAsShipped;

impl Action<OrderResource> for MarkAsShipped {
    type Input = ();

    fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition.icon(Icon::Truck).optimistic_with(|_order: &Order| {
            RowPatch::new().set(Order::status, OrderStatus::Shipped)
        })
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(OrderPolicy::ship(user, order))
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        order
            .update()
            .status(OrderStatus::Shipped)
            .shipped_at(laravel::now())
            .await?;
        Ok(ActionResult::success(format!(
            "Order #{} shipped.",
            order.number
        )))
    }
}
# fn main() {}
```

`#[derive(Action)]` supplies the wire name `mark-as-shipped`. The default label reads **Mark as shipped**. `Action<OrderResource>` ties the implementation to orders; the resource places it with `actions.add::<MarkAsShipped>()`.

## Kinds of action

| Kind | Runs on | Placement |
|---|---|---|
| `Action<R>` | One record | Rows, record headers, entries and toasts |
| `BulkAction<R>` | Each selected record | A list's selection bar |
| `BulkCollectionAction<R>` | The allowed selection together | A list's selection bar |
| `ResourceAction<R>` | No record | Resource headers and the list toolbar |
| `PageAction<P>` | No record | Schema page, custom page or dashboard headers |
| `UserMenuAction<U>` | The signed-in user | The user menu |
| `FormAction<M>` | Unsaved form state | Fields, form rows and sections |
| `UrlAction<M>` | A record's link | Rows, record headers and entries |
| `ClientAction<M>` | Form state in the browser | Fields, form rows and repeater items |

## One authorization path

The page checks a server action's `authorize` before offering it. The endpoint checks again before calling `handle`, including the record's scope, visibility and disabled state. A request sent by hand meets the same checks.

The handler writes through models, preserving their hooks and events. Record writes use the panel's transaction when configured. `ActionResult` supplies a toast, navigation, a download or a report of partial work.

URL and client actions have no server handler. A URL action's destination enforces access when visited. [URL action visibility](url-actions.md#show-it-only-to-users-who-may-follow-it) controls who sees the link.

## Why it works this way [#why-actions-are-types]

The compiler checks an action wherever code lists or calls it. Tests use `call_action::<OrderResource, MarkAsShipped>(..)`, and notification buttons use `run::<OrderResource, MarkAsShipped>(..)`. Renaming the type exposes callers that need attention. An input struct deriving [`halogen::Input`](../forms/extra-inputs.md) gives modal fields typed keys and gives the handler decoded values.

## Guides

- [Write an action](write-an-action.md)
- [Place actions on pages](placing-actions.md)
- [Ask for input in a modal](modals.md)
- [Confirm before running](confirmation.md)
- [Show the result](results.md)
- [Show the outcome at once](optimistic.md)
- [Act on many records](bulk-actions.md)
- [Run long actions in the background](queued-actions.md)
- [Let users undo](undo.md)
- [Link out with an action](url-actions.md)
- [Open an action from a link](../resources/linking.md)
- [Limit how often an action runs](rate-limits.md)
- [Bind keys to actions](key-bindings.md)

## Reference

- [Built-in actions](built-in-actions.md)
- [`Action` and `ActionDefinition`](reference.md)
- [Form actions](../forms/form-actions.md)
- [Test actions](../testing/actions.md)
