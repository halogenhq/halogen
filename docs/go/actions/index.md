---
title: Actions
description: Choose which records an action handles, where the team can run it and how to report the result.
type: explanation
related:
  - actions/write-an-action
  - actions/confirmation
  - actions/bulk-actions
  - reference/boot-actions
prerequisites:
  - concepts/writes
filament: Action
---

Shipping one order from its row and shipping a selection from the toolbar can share a policy and a write. The first decision is what the handler needs to receive.

## Targets and handlers

Choose an [action interface](https://pkg.go.dev/halogenhq.dev/halogen/action) for the target. In the table, `M` is the model, `U` the panel user and `I` the input.

| Target | Interface | Place to offer it |
|---|---|---|
| One order | `action.Record[M, U, I]` | Row or record header |
| Each selected order | `action.Bulk[M, U, I]` | Selection bar |
| All allowed orders together | `action.BulkCollection[M, U, I]` | Selection bar |
| The resource as a whole | `action.Resource[U, I]` | List header or toolbar |
| A page | `action.Page[U, I]` | Page header |
| The signed-in user | `action.UserMenu[U, I]` | User menu |
| Unsaved form values | `action.Form[M, U]` | Field or section |

A URL action follows a link. A client action updates form state in the browser. The destination checks access on arrival, and the form checks the submitted values on save.

## Authorization and results

For a [record action](write-an-action.md), `Definition` describes the trigger and input. Halogen calls `Authorize` to decide whether to offer the action. On submission, the server looks up the record in scope and checks access again. The handler receives validated input and runs under the panel's transaction settings.

Return an `*action.Result` to show a message, redirect the user or deliver a file. A [bulk action](bulk-actions.md) can report a separate outcome for each order. [Test authorization](../testing/authorization.md) with both the user who can ship and the user who can't.

## Why it works this way [#why-actions-are-types]

Go checks the signatures when you pass a value to `action.NewRecordAction`. At boot, Halogen checks that the resource has the right model and the placement supplies a record. These [checks](../concepts/type-safety.md) let you reuse an action on a row and a View page.

Halogen derives `mark-as-shipped` from `MarkAsShipped`. Give the definition a fixed `Name` when its public name should survive a rename of the Go type.

## Guides

- [Write an action](write-an-action.md)
- [Confirm before running](confirmation.md)
- [Act on many records](bulk-actions.md)
- [Run long actions in the background](queued-actions.md)
- [Limit how often an action runs](rate-limits.md)
- [Bind keys to actions](key-bindings.md)

## Reference

- [Action definitions and results](https://pkg.go.dev/halogenhq.dev/halogen/action)
- [Action and key-binding boot errors](../reference/boot-actions.md)

## See also

- How-to: [Run actions from forms](../forms/form-actions.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Reference: [Notification options](../notifications/reference.md)
