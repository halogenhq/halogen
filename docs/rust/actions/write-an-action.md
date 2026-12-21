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
  - users-and-access/authorization
filament: Action
---

Put **Cancel order** on open orders. Ask the user to confirm, check the [order policy](../../users-and-access/authorization.md#policies-and-scopes) and show the order number after the write. Start with a registered `OrderResource`.

## Generate the action

Generate a record action for the orders resource.

```shell
laravel make:halogen-action CancelOrder --resource OrderResource
```

The [generator](../reference/commands.md) writes a module and a test and prints the registration. Use `--input` for a modal with fields, `--bulk` for a selection or `--page PageType` for a page action.

## Write what it does

Derive `Action` on `CancelOrder` to get the ID `cancel-order` and the label **Cancel order**. Implement `Action<OrderResource>` to tie the handler to this resource's user and model.

::include[../../../rust/examples/shop/docs/actions/src/write_an_action.rs#actions/write-an-action/2]{meta='title="src/admin/actions/cancel_order.rs" preview="A Cancel order confirmation for order 10265 with a warning icon, a line on what cancelling does, and a red Cancel order button beside Cancel."'}

`Input = ()` leaves the confirmation free of fields. `definition` explains what cancellation means and limits the trigger to open orders. `authorize` converts the Boolean result of `OrderPolicy::update` to `Access`. A policy that returns `Access` directly can supply a denial reason.

`handle` receives a mutable order. It propagates a failed update with `?` and returns a success toast only after the update succeeds.

## List it on the resource

Export `CancelOrder` from `crate::admin::actions` and bring it into scope beside `MarkAsShipped`. This function spells out `Actions<OrderResource>` on both sides so you can see which resource owns the menu.

::include[../../../rust/examples/shop/docs/actions/src/write_an_action.rs#actions/write-an-action/3]{meta='title="src/admin/resources/orders.rs"'}

Put the function in the resource implementation, where you can use `Actions<Self>` and omit the import of `OrderResource` itself. Declaring `record_actions` replaces the defaults. The group keeps **Edit** and **Delete** alongside cancellation. Shipping stays outside the menu.

## Check what a run accepts [#what-a-run-checks]

A run outside the resource scope returns `404`. The server checks authorization, visibility and disabled state even on a direct request. A refusal returns `403`. Password confirmation and rate limiting precede input validation. Invalid fields return `422`.

With write transactions enabled, Halogen reloads and locks the order, then checks access again before calling the handler. Propagate failures so the transaction can roll back. Changes to resource form columns on a successful record action produce `ActionRan`.

## Call a service outside the transaction [#call-a-service]

A handler that calls a payment gateway, a mail server or another remote API shouldn't hold a transaction open. The order's row stays locked for the length of the call, the connection serves nobody else, and a rollback can't take the call back. Add `without_database_transactions()` to the definition. The handler then runs without one, right after the same checks. Open a transaction with `laravel::db::transaction` around the writes that belong together, after the service answered.

The setting also serves a handler that queries the database from a task or a thread of its own, which can't join the transaction. When the user needs no answer from the service, [queue the action](queued-actions.md) instead.

Registration refuses the setting on an `atomic` bulk action, on a built-in action, and on an action that runs in no transaction, such as a resource's on no record.

## Serve several resources of one model

To share the implementation, bind `R` to `ModelResource<Model = Order, User = User>`. This variant keeps the open-order check and returns a fixed message. Add `requires_confirmation` to its definition if you want the same review step.

::include[../../../rust/examples/shop/docs/actions/src/write_an_action.rs#actions/write-an-action/4]{meta='title="src/admin/actions/cancel_order.rs"'}

Register the action on each resource where it belongs. The resource type in a test picks the endpoint to exercise.

## Test it

Shop's test calls `MarkAsShipped` as staff. It passes the order number as the route key, follows the redirect to the list and checks the exact success title.

::include[../../../rust/examples/shop/docs/actions/tests/samples/write_an_action.rs#actions/write-an-action/5]{meta='title="tests/mark_as_shipped_action.rs"'}

For cancellation, use `call_action::<OrderResource, CancelOrder>` and expect the cancellation title. Also try a closed order and verify the status stays unchanged. [Test actions](../testing/actions.md) covers refusal and modal errors.

## See also

- How-to: [Ask for input in a modal](modals.md)
- How-to: [Return an action's result](results.md)
- Reference: [Action definitions and results](reference.md)
