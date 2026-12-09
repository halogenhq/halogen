---
title: Actions
description: Actions are Rust types that run your application's work on a record, a selection or a page, each behind its own policy check.
type: concept
related:
  - actions/write-an-action
  - actions/placing-actions
  - actions/built-in-actions
  - actions/reference
prerequisites:
  - core-concepts/authorization
filament: Action
---

A panel's users do more than create, edit and delete records. In the shop, the team ships an order, cancels one, restocks a product or writes to a selection of customers. That work belongs to your application, and Halogen calls each such operation an action. Every action is a Rust type, with its own policy check, its own input and its own result, so the compiler knows where it may run and the panel offers it only to the users who may run it.

## An action is a type

`MarkAsShipped` is the action that Shop's team ships an order with. It hands an open order to the carrier, shows the row as shipped as soon as the user clicks, and confirms with a toast:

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
        definition.icon(Icon::Truck).optimistic(|_order: &Order| {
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

`#[derive(Action)]` names the action on the wire in kebab case, `mark-as-shipped`, and its label reads the type's name as a sentence, **Mark as shipped**. The trait it implements, `Action<OrderResource>`, ties it to the orders: the order resource lists it with `actions.add::<MarkAsShipped>()`, and a list of another resource refuses it at compile time.

No code names an action by a string. A resource lists one by its type, a test runs it with `call_action::<OrderResource, MarkAsShipped>(..)`, and a toast's button runs it with `run::<OrderResource, MarkAsShipped>(..)`.

## Kinds of action

| Kind | Declared as | Runs on | Shows in |
|---|---|---|---|
| Record action | `Action<R>` | One record | A table's rows, the headers of the edit and View pages, beside a View page's entries, a relation manager's rows, a toast |
| Bulk action | `BulkAction<R>`, `BulkCollectionAction<R>` | The selected records, one at a time or all in one call | The selection bar of a list or a relation manager |
| Resource action | `ResourceAction<R>` | No record | The header of any of the resource's pages, the list's toolbar, the empty list |
| Page action | `PageAction<P>` | No record | The header of a schema page, a custom page or a dashboard |
| User menu action | `UserMenuAction<U>` | The user who is logged in | The panel's user menu |
| Form action | `FormAction<M>` | A form's unsaved state | Beside a field, in a row of a form, in a section's header or footer |
| URL action | a `UrlAction<M>` value | Nothing: it opens a page | A table's rows, the headers of the edit and View pages, beside a View page's entries |
| Client action | a `ClientAction<M>` value | A form's state, in the browser | Beside a field, in a form's rows, on a repeater's items |

## One authorization path

Every kind that runs on the server has two functions it can't leave out. `authorize` decides who may run the action, so no action exists without its check, and `definition` shapes the trigger, the modal and the run. A record action's `authorize` sees the record, so the panel asks it for each row: the page shows the action only on the rows where the policy allows it, and the run asks again before `handle` touches anything. A request made by hand, or from a page that loaded before the user's role changed, meets the same check and gets a `403`.

`handle` writes through your models, so their hooks and events run, and inside the panel's write transaction when it has one. Its `ActionResult` is what the user sees next: a toast, a redirect, a download or a summary of partial work.

URL actions and client actions have no server-side `handle`. A URL action can use `visible_to` to show its link only to users whom a policy ability allows. The destination checks access again when it opens; [Link out with an action](url-actions.md#show-it-only-to-users-who-may-follow-it) covers the visibility rule.

## Why actions are types

Filament builds an action from a name and closures, and finds it again by that name on each request. Halogen makes the action a type, so the compiler checks every place that lists it, every test that runs it and every toast that offers it, and a rename shows up as a compile error rather than a dead button. The input is a struct that derives [`halogen::Input`](../forms/extra-inputs.md), so the modal's fields bind to typed keys and `handle` receives the decoded struct.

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
- [Open an action from a link](linking.md)
- [Limit how often an action runs](rate-limits.md)
- [Bind keys to actions](key-bindings.md)

## Reference

- [Built-in actions](built-in-actions.md)
- [`Action` and `ActionDefinition`](reference.md)
- [Form actions](../forms/form-actions.md)
- [Test actions](../testing/actions.md)
