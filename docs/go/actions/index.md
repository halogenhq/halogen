---
title: Actions
description: Choose which records an action handles, where the team can run it and how to report the result.
type: explanation
related:
  - actions/write-an-action
  - actions/placing-actions
  - actions/built-in-actions
  - actions/reference
prerequisites:
  - concepts/writes
filament: Action
---

An action lets the team perform a named task, such as shipping an order, with an access check and a result. Shipping one order from its row and shipping a selection from the toolbar share a policy and a write. Choose what the handler receives before you choose where the action shows.

## Targets and handlers

Choose an [action interface](https://pkg.go.dev/halogenhq.dev/halogen/action) for the target. In the table, `M` is the model, `U` the panel's user and `I` the input.

| Target | Interface | Place to offer it |
|---|---|---|
| One order | `action.Record[M, U, I]` | Row or record header |
| Each selected order | `action.Bulk[M, U, I]` | Selection bar |
| The allowed orders together | `action.BulkCollection[M, U, I]` | Selection bar |
| The resource as a whole | `action.Resource[U, I]` | List header or toolbar |
| A page | `action.Page[U, I]` | Page header |
| The signed-in user | `action.Panel[U, I]` | User menu |
| Unsaved form values | `action.Form[M, U]` | Field or section |

A URL action follows a link, and a client action changes form state in the browser. Neither has a server handler: the destination checks access on arrival, and the form checks the submitted values on save.

## Authorization and results

For a [record action](write-an-action.md), `Definition` describes the trigger and the input, which a [modal](modals.md) collects. Halogen calls `Authorize` to decide whether to offer the action. On submission, the server finds the record in the resource's scope and checks access again. The handler receives validated input and runs under the panel's transaction settings.

Return an `*action.Result` to show a message, redirect the user or deliver a file. A [bulk action](bulk-actions.md) reports a separate outcome for each order. [Test authorization](../testing/authorization.md) with a user who may ship and one who may not.

## Why it works this way [#why-actions-are-types]

Filament's named actions describe the same tasks. Halogen declares an action as a Go type, and Go checks its methods' signatures when you pass the value to `action.NewRecordAction`. At boot, the panel checks that the resource has the action's model and that the [placement](placing-actions.md) supplies a record. These [checks](../concepts/type-safety.md) let you reuse one action on a row and on a View page.

Halogen derives the name `mark-as-shipped` from `MarkAsShipped`. Give the definition a fixed `Name` when its public name must survive a rename of the Go type.

## Guides

- [Write an action](write-an-action.md)
- [Place actions on pages](placing-actions.md)
- [Ask for input in a modal](modals.md)
- [Confirm before running](confirmation.md)
- [Return an action's result](results.md)
- [Show the outcome at once](optimistic.md)
- [Act on many records](bulk-actions.md)
- [Run long actions in the background](queued-actions.md)
- [Let users undo](undo.md)
- [Link out with an action](url-actions.md)
- [Limit how often an action runs](rate-limits.md)
- [Bind keys to actions](../../panels/command-palette.md#key-bindings)

## Reference

- [Built-in actions](built-in-actions.md)
- [Action definitions and results](reference.md)
- [Action and key-binding boot errors](../reference/boot-actions.md)

## See also

- How-to: [Run actions from forms](../../forms/field-basics.md#form-actions)
- Explanation: [The life of a write](../concepts/writes.md)
- Reference: [Notification options](../../panels/notifications.md#options)
- Testing: [Test actions](../testing/actions.md)
