---
title: Write an action
description: Build a record action with a policy check, confirmation, model write and result, then list and test it.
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

Add a **Cancel order** action that asks the user to confirm, checks the [order policy](../../users-and-access/authorization.md#policies-and-scopes), changes the status and reports success. Start with a registered orders resource and the [policy functions](https://laravel.com/go/docs/0.x/authorization#writing-policies) that it names.

## Generate the action

```shell
laravel make:halogen-action CancelOrder --model Order
```

The [generator](../reference/commands.md#makehalogen-action) writes `admin/cancel_order.go`, a record action over `models.Order` that asks the user to confirm and that `policies.UpdateOrder` authorizes. It also writes `admin/cancel_order_test.go`, which runs the action on an order from `factories.Order`, and prints the line that lists the action: `.RecordActions(action.NewRecordAction(CancelOrder{}))` on the resource.

| Flag | Writes |
|---|---|
| `--bulk` | An action on the table's selected records, listed with `ToolbarActions` |
| `--input` | An input type that the action's [modal](modals.md) fills |
| `--page Reports` | An action in the header of the Reports page, on no record, without `--model` or `--bulk` |
| `--dir` | The action in another package directory than `admin` |

## Write what it does

An action is a Go type whose three methods declare it. `CancelOrder` runs on a `models.Order` for a `models.User`, with `struct{}` as its input, since its modal asks for nothing:

::include[../../../go/examples/shop/docs/actions/write-an-action/admin/cancel_order.go#actions/write-an-action/2]{meta='title="admin/cancel_order.go"'}

The type's name gives the action its ID, `cancel-order`, by Halogen's naming rule, and its label, **Cancel order**. `Name` and `Label` on the definition set others.

- `Definition` configures the trigger and the confirmation, and shows the action on open orders alone.
- `Authorize` checks the user and the record. It returns `nil` to allow, or the policy's denial: `auth.Deny` carries a message, which the user reads.
- `Handle` performs the write and returns the result, here a success toast that names the order.

Keep access decisions in `Authorize`, even when `VisibleFunc` also hides closed orders. A direct request reaches the same checks. [Action definitions and results](reference.md) lists every setter of the definition.

## List it on the resource

Pass the action to the resource's `RecordActions`, beside Shop's shipping action, with cancellation in the row's menu:

::include[../../../go/examples/shop/docs/actions/write-an-action/admin/orders.go#actions/write-an-action/3]{meta='title="admin/orders.go"'}

`RecordActions` replaces the row's defaults, a menu of Edit and Delete, so list Edit and Delete when the team needs them. `EditHeaderActions` and `ViewHeaderActions` list record actions in the headers of a record's pages, and `ToolbarActions` lists the bulk actions of the table's selection. [Place actions on pages](placing-actions.md) covers the other places.

`RecordActions` takes any action, and the panel checks at boot that each one runs on the resource's model and takes the panel's user. An action over another model stops the application before it serves a request.

<details>
<summary>Boot error</summary>

`laravel.New` returns, for Shop with `CancelOrder` listed on the customers:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: its record action 1: the cancel-order action runs on the records of models.Order, not the resource's models.Customer
```

</details>

## Check what a run accepts [#what-a-run-checks]

A run is a `POST` to the record's URL with `/actions/cancel-order` after it. The panel checks it in this order:

1. It finds the record by its route key within the resource's scope. A key outside the scope returns `404`, as an unknown action does.
2. It checks the action's `VisibleFunc`, `DisabledFunc` and `Authorize`. A hidden or disabled action and a denial return `403`.
3. It validates the modal's input, with `422` for invalid input.
4. A `RateLimit` on the definition refuses a run over the limit with `429`, and a toast that tells when to try again.

The panel then reads the record again with its row locked and repeats the second check on it, since another run may have come first. The handler receives that record. When the panel sets `DatabaseTransactions` and the resource doesn't opt out with `WithoutDatabaseTransactions`, all of it runs in one transaction, which holds the lock until it commits, so two runs on one record take turns.

An action whose definition sets `RequiresVersion` always runs in a transaction. When the request sends the version that the page showed, the panel compares it with the locked row's. A record that changed since returns `409`, with a toast that says so.

Return an error from `Handle` and the transaction rolls back. An error with a client status of your own, such as `web.Errorf(http.StatusConflict, …)`, shows as a danger toast on the page the run came from. A `403`, `404`, `422`, `429` or `423` keeps its status, and any other error is a server error.

Each successful run dispatches `halogen.ActionRan` inside the transaction, so a run that rolls back dispatches none. The event carries the panel, the resource, the record's key, the action, the acting user's ID and the changes to the form's fields.

## Call a service outside the transaction [#call-a-service]

A handler that calls a payment gateway, a mail server or another remote API shouldn't hold a transaction open. The order's row stays locked for the length of the call, the connection serves nobody else, and a rollback can't take the call back. Add `WithoutDatabaseTransactions` to the definition. The handler then runs without one, right after the same checks. Open a transaction with `db.Transaction` around the writes that belong together, after the service answered.

On PostgreSQL the setting also keeps a query that fails on purpose, such as a probe, from failing every query after it. When the user needs no answer from the service, [queue the action](queued-actions.md) instead.

The boot refuses the setting on an `Atomic` bulk action, and on an action that runs in no transaction, such as a resource's on no record.

## Serve several resources of one model

An action names its model and its user, never a resource, so every resource of `models.Order` for `models.User` lists the same type:

::include[../../../go/examples/shop/docs/actions/write-an-action/several/cancel_order.go#actions/write-an-action/4]{meta='title="admin/cancel_order.go"'}

Each resource still lists the action, and the panel checks the model and the user of each listing at boot. A test runs the action through one resource's record URL.

## Test it

This test runs Shop's shipping action as one of the staff, on a pending order that Shop's [factories](https://laravel.com/go/docs/0.x/factories) make, through the order's route key, its number:

::include[../../../go/examples/shop/docs/actions/write-an-action/tests/mark_as_shipped_test.go#actions/write-an-action/5]{meta='title="tests/mark_as_shipped_test.go"'}

`halogentest.CallAction` posts the run as the browser that the row's trigger runs it from, and `AssertFlash` reads the toast that the run flashes. Test refusals and invalid input as well as successful work: a run that the policy denies returns `403` with the denial's message, which `AssertForbidden` checks.

| To check | Use |
|---|---|
| A run that sends the version the page showed | `halogentest.CallActionAsShown` |
| A run over a selection, and the toast that names the records it left | `halogentest.CallBulkAction`, `AssertNotification` |
| A row's trigger, by the record's route key and the action's name | `halogentest.ReadList(t, page).AssertRecordActionVisible` |
| A trigger in the header of a record's page, by the action's name | `halogentest.AssertRecordActionVisible` |
| The run's event | `halogentest.AssertActionEvent` |

[Test actions](../testing/actions.md) uses each of them, and [package halogentest](https://pkg.go.dev/halogenhq.dev/halogen/halogentest) lists their arguments.

## See also

- How-to: [Ask for input in a modal](modals.md)
- How-to: [Return an action's result](results.md)
- Reference: [Action definitions and results](reference.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Test actions](../testing/actions.md)
