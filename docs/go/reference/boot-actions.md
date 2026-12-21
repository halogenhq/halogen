---
title: Action and key-binding boot errors
description: Match an action registration error to its placement, shortcut, form or panel setting.
type: reference
related:
  - actions
  - panels/command-palette
  - forms/field-basics
  - getting-started/how-it-works
prerequisites:
  - getting-started/how-it-works
---

Find the panel and resource in the [registration error](../../getting-started/how-it-works.md#type-safety), then match the message below. The examples use Shop's names. Halogen reports the action's registered name, such as `mark-as-shipped`.

## Actions and key bindings

### An action in a place that can't run it

```text
its list's header actions hold the mark-as-shipped action, which runs on a record, and the page has none: show it in RecordActions, EditHeaderActions or ViewHeaderActions
```

Move the action to the row, Edit page or View page so the handler receives an order. For a selection, register a [bulk action](../../actions/bulk-actions.md) in `ToolbarActions`.

```text
its record actions hold the sync-orders action, which runs on no record: show it in a page's header actions or in ToolbarActions
```

Put a resource action such as synchronizing all orders in the list header or toolbar.

### Two actions bind one key

```text
its list's actions mark-as-shipped and cancel-order both bind alt+shift+s: give each its own
```

Check all [key bindings](../../panels/command-palette.md#key-bindings) on the named page. Assign a different combination to one of the actions.

### An action takes one of the panel's keys

```text
its list's mark-as-shipped action binds mod+k, which opens the command palette: give it another key
```

Leave `mod+k` for the command palette and `?` for the shortcut sheet. On Create and Edit, leave `mod+s` for saving the form.

### Enter alone

```text
its list's mark-as-shipped action binds enter, which also presses the focused button: hold mod or alt with it, as in action.NewKeyBinding(action.KeyEnter).Primary()
```

Use `Primary()` or `Alt()` with Enter so keyboard users can still activate a focused button.

### A bulk action with key bindings

```text
its toolbar's mark-selected-as-shipped action has key bindings, which no shortcut runs: an action of the toolbar runs on the selected records, so remove them
```

Remove the bindings from the toolbar action. Bind the single-order action if the shortcut should ship the focused row.

### Form actions outside a form that runs them

```text
its read-only form can't run the form actions generate-sku: only a resource's create and edit forms and the form of a schema page that submits run them
```

Move [Generate SKU](../../forms/field-basics.md) to the product's Create or Edit form. On a schema page, give the form a submit handler before registering server actions. A record page's form runs none, with a `SubmitFunc` or without, and its message starts with `its form`.

### Impersonation without the panel's support

```text
halogen: the admin panel's users resource offers ImpersonateAction: enable Impersonation on the panel
```

Enable `Impersonation()` on the panel that owns the user resource or remove `accounts.NewImpersonateAction()`. The panel user must implement [accounts.HasImpersonation](https://pkg.go.dev/halogenhq.dev/halogen/accounts#HasImpersonation).

## See also

- Explanation: [Actions](../../actions/index.md)
- How-to: [Bind keys to actions](../../panels/command-palette.md#key-bindings)
- How-to: [Test authorization](../testing/authorization.md)
