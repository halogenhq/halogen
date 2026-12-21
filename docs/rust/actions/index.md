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
  - users-and-access/authorization
filament: Action
---

Actions let the team perform a named task, such as shipping an order, with an access check and a result. Choose the action's target before choosing its placement.

## Targets and handlers

| Target | Declaration | Typical placement |
|---|---|---|
| One order | `Action<R>` | Row or record header |
| Each selected order | `BulkAction<R>` | Selection bar |
| A selection together | `BulkCollectionAction<R>` | Selection bar |
| A resource without a record | `ResourceAction<R>` | List header or toolbar |
| A page | `PageAction<P>` | Page header |
| The signed-in user | `PanelAction<U>` | User menu |
| Unsaved input | `FormAction<M>` | Field or form section |

A URL action follows a link. A client action changes browser form state. Neither has a server handler; their eventual destinations and saves enforce their own access rules.

## Authorization and results

A server action declares typed input, presentation, `authorize` and `handle`. The page checks whether to offer it, and the endpoint repeats authorization before executing it. Record lookup uses the resource's scoped query. Input validation and configured transactions surround the handler.

Return `ActionResult` to report success, navigation, a file or partial work. Use the [action test helpers](../testing/actions.md) to exercise the endpoint as a particular user.

## Why it works this way [#why-actions-are-types]

Filament's named actions describe the same application tasks. Halogen registers Rust types so the compiler checks the resource and input of each caller. A renamed action exposes Rust callers at compilation; an explicit ID preserves its public URL.

Read [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes) before defining access rules.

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

## See also

- How-to: [Run actions from forms](../../forms/field-basics.md#form-actions)
- Explanation: [The life of a write](../concepts/writes.md)
- Reference: [Notification options](../../panels/notifications.md#options)
