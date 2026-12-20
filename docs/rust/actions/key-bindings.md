---
title: Bind keys to actions
description: Give an action keyboard shortcuts with typed keys, and fix the shared, reserved and bare Enter bindings that the boot check refuses.
type: how-to
related:
  - panels/command-palette
  - shared/keyboard-shortcuts
  - actions/placing-actions
  - actions/reference
prerequisites:
  - actions
filament: Action
---

Give a header action or the focused row's action a keyboard shortcut. Choose the [placement](placing-actions.md) first so you know which actions share the same keys.

## Bind a key

Import `Key` and `KeyBinding` from `halogen`. Pass a list of bindings to `ActionDefinition::key_bindings`. This version of `MarkAsShipped` binds `S` and predicts a shipped status.

::include[../../../rust/examples/shop/docs/actions/src/key_bindings.rs#actions/key-bindings/1]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

On a focused order row, `S` activates the same trigger as a button press. The example permits the run and returns `ActionResult::none()` without saving the status. Use the [shipping implementation](optimistic.md#patch-the-row-at-once) for the policy and write.

A shortcut opens any confirmation or input modal the action requires. Hidden or unavailable actions don't run. Press `?` to see the binding under the action label. The [command palette](../panels/command-palette.md) also lists keys for header actions.

## Write a binding

| Binding | Keys to press |
|---|---|
| `KeyBinding::new(Key::S)` | `S` |
| `KeyBinding::primary(Key::P)` | `Cmd+P` on macOS or `Ctrl+P` elsewhere |
| `.alt()` | Include `Alt`. |
| `.shift()` | Include `Shift`. |

Each binding in the list activates the same action. The schema puts modifiers in `mod`, `alt`, `shift` order and separates alternatives with spaces, as in `p mod+shift+p`. Shift with `Key::Slash` gives `?`. Adding Alt gives `alt+shift+/`.

## Match keys across layouts [#how-the-browser-matches-keys]

The browser matches letters and digits by physical key and `?` by the character typed. Single-key shortcuts pause while a field has focus. A user can turn them off in the shortcut sheet and keep bindings with modifiers. See [Keyboard shortcuts](../../shared/keyboard-shortcuts.md).

## Keep the panel's shortcuts available [#keys-the-panel-keeps]

Leave these combinations free. Taking one for an action fails the boot check.

| Keys | Panel command |
|---|---|
| `?` | Show the shortcuts. |
| `Cmd+K` / `Ctrl+K` | Open the command palette. |
| `Cmd+J` / `Ctrl+J` | Open the [assistant](../integrations/assistant.md). |
| `Cmd+B` / `Ctrl+B` | Show or hide the sidebar. |
| `Cmd+S` / `Ctrl+S` | Save a Create or Edit form. |
| `J` and `K` | Open the [next and the previous record](../resources/view-page.md#move-through-the-list) from an Edit or View page. A resource `without_record_navigation` leaves them to its actions. |

## Resolve boot errors [#what-the-boot-check-refuses]

Halogen checks list headers together with row actions. It checks the Create, Edit and View headers separately. The boot report includes every conflict it finds.

### Two actions share a binding

```text
OrderResource's actions `mark-as-shipped` and `ship-now` both bind `s` on one page: give each its own
```

Change one binding. A row action can clash with a header even when their buttons sit far apart.

### An action takes a panel's shortcut

```text
OrderResource's edit page's action `mark-as-shipped` binds `mod+s`, which saves the form: give it another key
```

Choose a combination outside the [reserved keys](#keys-the-panel-keeps). On Edit, the primary modifier with `S` already saves the form.

### Enter without a modifier

```text
OrderResource's action `mark-as-shipped` binds `enter`, which also presses the focused button: hold `mod` or `alt` with it, as in `KeyBinding::primary(Key::Enter)`
```

Use `KeyBinding::primary(Key::Enter)` or include Alt. Enter alone or with Shift also activates the focused button.

### A bulk action with a binding

```text
OrderResource's bulk action `mark-selected-as-shipped` has key bindings, which no shortcut runs: a bulk action runs on the selected records, so remove them
```

Remove the binding and use the selection bar. Form actions also reject bindings when the form is built.

## See also

- How-to: [Configure the command palette](../panels/command-palette.md)
- How-to: [Place actions on pages](placing-actions.md)
- Reference: [Action definitions and results](reference.md)
- Shared: [Keyboard shortcuts](../../shared/keyboard-shortcuts.md)
- Testing: [Test actions](../testing/actions.md)
