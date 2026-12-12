---
title: Bind keys to actions
description: Bind typed keyboard shortcuts to actions and resolve shared, reserved and Enter-only bindings that the boot check refuses.
type: how-to
related:
  - panels/command-palette
  - shared/keyboard-shortcuts
  - forms/field-basics
  - actions/reference
prerequisites:
  - actions
filament: Action
---

Give a page or a focused record a shortcut for an action. Start from an action you've [written](write-an-action.md): the page that shows it decides which other bindings it can clash with.

## Bind a key

Pass typed keys to the definition's `KeyBindings`:

::include[../../../go/examples/shop/docs/actions/key-bindings/admin/mark_as_shipped.go#actions/key-bindings/1]{meta='title="admin/mark_as_shipped.go"'}

**S** runs the shipping action on the focused row of the orders list. A shortcut does what the action's trigger does, so it opens the confirmation or the modal when the action has one. It skips none of the action's checks: the run still calls `Authorize`, as a click does.

## Write a binding

| Declaration | Combination |
|---|---|
| `action.NewKeyBinding(action.KeyS)` | A single key |
| `action.NewKeyBinding(action.KeyP).Primary()` | `Cmd+P` or `Ctrl+P` |
| `.Alt()`, `.Shift()` | Another modifier |

A binding writes `mod`, `alt`, `shift` and the key in that order, so `mod+shift+p` names one combination. `KeyBindings` takes several bindings for one action, and writes them sorted, each once. Shift with Slash is `?`, and adding Alt gives `alt+shift+/`. The keys are the constants of [package action](https://pkg.go.dev/halogenhq.dev/halogen/action#Key): the letters, the digits, Enter, Backspace, Delete, Comma, Period and Slash.

## Match keys across layouts [#how-the-browser-matches-keys]

The browser matches the physical key, except for `?`, which it matches by the typed character. A single-key shortcut doesn't run while the user types in a field, and the user can turn those shortcuts off in the shortcut sheet without losing the bindings that hold a modifier. [Keyboard shortcuts](../../shared/keyboard-shortcuts.md) describes how the browser matches them and the panel's own controls.

## Keep the panel's shortcuts available [#keys-the-panel-keeps]

The panel keeps `?` for the shortcut sheet and `Cmd+K` / `Ctrl+K` for the command palette, and a create or edit page keeps `Cmd+S` / `Ctrl+S` for saving its form. Give your actions other combinations.

## Resolve boot errors [#what-the-boot-check-refuses]

The boot check compares the actions that can share a page: the list's record actions, its header's and its table's header actions; each record page's header; and the header of each custom page, schema page and dashboard. `laravel.New` returns every problem it finds, joined, with the panel's and the resource's names in front.

### Two actions share a binding

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its list's actions mark-as-shipped and ship-now both bind s: give each its own
```

Give each named action a binding of its own.

### An action takes a panel's shortcut

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its edit page's mark-as-shipped action binds mod+s, which saves the form: give it another key
```

Drop the kept combination or choose another. `mod+k` and `?` fail the same way on every page, with what the panel does with them.

### Enter without a modifier

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its list's mark-as-shipped action binds enter, which also presses the focused button: hold mod or alt with it, as in action.NewKeyBinding(action.KeyEnter).Primary()
```

Hold the primary modifier or Alt with Enter, so the binding can't also press the focused button.

### A bulk action with a binding

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its toolbar's mark-selected-as-shipped action has key bindings, which no shortcut runs: an action of the toolbar runs on the selected records, so remove them
```

A bulk action runs from the selection's toolbar, so it takes no shortcut. A form action refuses bindings as the form binds it, with the problem that it "has no key bindings: only a page's and a table's actions have".

## See also

- How-to: [Write an action](write-an-action.md)
- Reference: [Keyboard shortcuts](../../shared/keyboard-shortcuts.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
