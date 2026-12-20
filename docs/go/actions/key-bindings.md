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

Give a header action or the focused row's action a keyboard shortcut. Choose the action's [placement](placing-actions.md) first: the page that shows it decides which other bindings it can clash with.

## Bind a key

Pass typed keys to the definition's `KeyBindings`. This version of Shop's shipping action binds **S**:

::include[../../../go/examples/shop/docs/actions/key-bindings/admin/mark_as_shipped.go#actions/key-bindings/1]{meta='title="admin/mark_as_shipped.go"'}

**S** runs the shipping action on the focused row of the orders list. A shortcut does what the action's trigger does, so it opens the confirmation or the modal when the action has one. It skips none of the action's checks: a hidden or disabled action doesn't run, and the run calls `Authorize`, as a click does. Press **?** to see the binding beside the action's label.

## Write a binding

| Declaration | Combination |
|---|---|
| `action.NewKeyBinding(action.KeyS)` | `S` |
| `action.NewKeyBinding(action.KeyP).Primary()` | `Cmd+P` on macOS, `Ctrl+P` elsewhere |
| `.Alt()` | Adds `Alt` |
| `.Shift()` | Adds `Shift` |

- A binding writes `mod`, `alt`, `shift` and the key in that order, so `mod+shift+p` names one combination.
- `KeyBindings` takes several bindings for one action, and writes them sorted, each once.
- Shift with Slash is `?`, and Alt with it gives `alt+shift+/`.
- The keys are the [`action.Key`](https://pkg.go.dev/halogenhq.dev/halogen/action#Key) constants: the letters, the digits, Enter, Backspace, Delete, Comma, Period and Slash.

[Action definitions and results](reference.md#triggers) lists the definition's other trigger settings.

## Match keys across layouts [#how-the-browser-matches-keys]

The browser matches the physical key, except for `?`, which it matches by the typed character. A single-key shortcut doesn't run while the user types in a field. The user can turn those shortcuts off in the shortcut sheet and keep the bindings that hold a modifier. [Keyboard shortcuts](../../shared/keyboard-shortcuts.md) describes the matching and the panel's own controls.

## Keep the panel's shortcuts available [#keys-the-panel-keeps]

Leave these combinations free. An action that takes one fails the boot check.

| Keys | Panel command |
|---|---|
| `?` | Shows the shortcuts |
| `Cmd+K` / `Ctrl+K` | Opens the [command palette](../panels/command-palette.md) |
| `Cmd+J` / `Ctrl+J` | Opens the [assistant](../integrations/assistant.md) |
| `Cmd+B` / `Ctrl+B` | Shows or hides the sidebar |
| `Cmd+S` / `Ctrl+S` | Saves a create or edit form |
| `J` and `K` | Open the [next and the previous record](../resources/view-page.md#move-through-the-list) from an edit or View page. A resource `WithoutRecordNavigation` leaves them to its actions |

## Resolve boot errors [#what-the-boot-check-refuses]

The boot check compares the actions that share a page: the list's record actions with its header's and its table's header actions; each record page's header; and the header of each custom page, schema page and dashboard. `laravel.New` returns every problem it finds, joined, with the panel's and the resource's names in front.

### Two actions share a binding

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its list's actions mark-as-shipped and ship-now both bind s: give each its own
```

Change one binding. A row action clashes with a header action even when their buttons sit far apart.

### An action takes a panel's shortcut

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its edit page's mark-as-shipped action binds mod+s, which saves the form: give it another key
```

Choose a combination outside the [kept keys](#keys-the-panel-keeps). `mod+k`, `mod+j`, `mod+b` and `?` fail the same way on every page, with what the panel does with them.

### Enter without a modifier

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its list's mark-as-shipped action binds enter, which also presses the focused button: hold mod or alt with it, as in action.NewKeyBinding(action.KeyEnter).Primary()
```

Hold the primary modifier or Alt with Enter, so the binding can't also press the focused button. Enter alone or with Shift fails.

### A bulk action with a binding

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its toolbar's mark-selected-as-shipped action has key bindings, which no shortcut runs: an action of the toolbar runs on the selected records, so remove them
```

A bulk action runs from the selection's toolbar, so remove its binding. A form action refuses bindings as the form binds it, with the problem that it "has no key bindings: only a page's and a table's actions have".

## See also

- How-to: [Configure the command palette](../panels/command-palette.md)
- How-to: [Place actions on pages](placing-actions.md)
- Reference: [Action definitions and results](reference.md)
- Shared: [Keyboard shortcuts](../../shared/keyboard-shortcuts.md)
- Testing: [Test actions](../testing/actions.md)
