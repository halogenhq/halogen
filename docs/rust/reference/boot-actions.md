---
title: Action and key-binding boot errors
description: Find exact diagnostics, their causes and configuration fixes for this declaration area.
type: reference
related:
  - reference/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Find the message reported by your declaration, then correct the named configuration. Examples use Shop names; your report substitutes application types, columns and paths. [Types and boot checks](../concepts/type-safety.md) explains when these checks run.

## Actions and key bindings

### An action in a place that can't run it

```text
OrderResource's `index_header_actions` shows `mark-as-shipped`, which runs on a record, and the page has none: show it in `record_actions`, `edit_header_actions` or `view_header_actions`
```

```text
OrderResource's `record_actions` shows `sync-orders`, which runs on no record: show it in a page's header actions or in `toolbar_actions`
```

Move the action to a placement that runs its action kind.

### Two actions bind one key

```text
OrderResource's actions `mark-as-shipped` and `cancel-order` both bind `alt+shift+s` on one page: give each its own
```

Assign distinct key bindings to actions available in the same scope.

### An action takes one of the panel's keys

```text
OrderResource's action `mark-as-shipped` binds `mod+k`, which opens the command palette: give it another key
```

Choose an unreserved binding; the palette, shortcut sheet and form save retain their panel keys.

### Enter alone

```text
OrderResource's action `mark-as-shipped` binds `enter`, which also presses the focused button: hold `mod` or `alt` with it, as in `KeyBinding::primary(Key::Enter)`
```

Modify Enter with the primary modifier or Alt, for example `KeyBinding::primary(Key::Enter)`.

### A bulk action with key bindings

```text
OrderResource's bulk action `mark-selected-as-shipped` has key bindings, which no shortcut runs: a bulk action runs on the selected records, so remove them
```

Remove key bindings from bulk actions because shortcuts have no selection target.

### Form actions outside a form that runs them

```text
StockReportPage's read-only form can't run the form actions `generate-sku`: only a resource's create and edit forms and the form of a schema page that submits run them
```

Move server form actions to resource Create/Edit or a submitting schema page.

### Impersonation without the panel's support

```text
the `users` resource's `ImpersonateAction` acts as another user, which the panel's impersonation does: add `impersonation()` to the panel
```

Enable the panel’s `impersonation()` routes before offering `ImpersonateAction`.

## See also

- Reference: [Diagnose a failed boot](boot-errors.md)
- Testing: [Smoke-test every resource](../../test-and-deploy/set-up-tests.md#smoke-tests)
- How-to: [Check a release with halogen:doctor](../../test-and-deploy/doctor.md)
