---
title: Bind keys to actions
description: Bind typed keyboard shortcuts to actions and resolve shared, reserved and Enter-only bindings that the boot check refuses.
type: how-to
related:
  - panels/command-palette
  - reference/keyboard-shortcuts
  - panels/accessibility
  - actions/reference
prerequisites:
  - actions
filament: Action
---

Let users run an action from the keyboard, in the page header or on the table row that has the focus.

Before you start: [Place actions on pages](placing-actions.md) describes the placements that take shortcuts.

## Bind a key

Pass typed `KeyBinding` values to `ActionDefinition::key_bindings`. This shipping action runs on `S`:

```rust,standalone_crate {title="src/admin/actions/mark_as_shipped.rs"}
# use app::*;
# use halogen::{Action, ActionResult};
# use laravel::auth::Access;
# use crate::admin::resources::OrderResource;
# use crate::models::User;
use halogen::{ActionDefinition, Icon, Key, KeyBinding, RowPatch};

use crate::models::{Order, OrderStatus};

# #[derive(Action)]
# pub struct MarkAsShipped;
# impl Action<OrderResource> for MarkAsShipped {
#     type Input = ();
fn definition(definition: ActionDefinition<Order, ()>) -> ActionDefinition<Order, ()> {
    definition
        .icon(Icon::Truck)
        .optimistic_using(|_order: &Order| {
            RowPatch::new().set(Order::status, OrderStatus::Shipped)
        })
        .key_bindings([KeyBinding::new(Key::S)])
}
#     async fn authorize(_user: &User, _order: &Order) -> laravel::Result<Access> {
#         Ok(Access::allow())
#     }
#     async fn handle(_order: &mut Order, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
#         Ok(ActionResult::none())
#     }
# }
# fn main() {}
```

The arrow keys move the focus between rows, and `S` ships the focused order. A shortcut does what the action's trigger does, opening its modal when it has one. For a combination that's harder to press by accident, use `KeyBinding::primary(Key::Backspace)`: `Cmd+Backspace` on Apple devices and `Ctrl+Backspace` elsewhere.

## Write a binding

| Builder | Keys |
|---|---|
| `KeyBinding::new(Key::S)` | `S` alone |
| `KeyBinding::primary(Key::P)` | `Cmd+P` or `Ctrl+P` |
| `.alt()`, `.shift()` | Add a modifier, as in `KeyBinding::new(Key::P).alt().shift()` |

`halogen::Key` holds the letters, the digits, Enter, Backspace, Delete, Comma, Period and Slash. An action can take several bindings.

`KeyBinding` writes and reads a canonical string through `Display` and `FromStr`: the modifiers `mod`, `alt` and `shift` in that order, then the key, joined by `+`. `mod+shift+p` is one binding, and `s mod+shift+s` is two. Shift with Slash is written `?`, and with Alt held too it's `alt+shift+/`.

## Match keys across layouts [#how-the-browser-matches-keys]

The browser matches a binding by the physical key, whatever character Alt or Shift makes it type. `alt+shift+p` runs on a Russian layout, where the key types a Cyrillic letter, and `alt+,` runs on a Mac, where Option with Comma types `≤`. `shift+.` runs on a US layout, where it types `>`.

`?` is the exception: it matches the character, so it runs however the layout types it, such as Shift with 7 on a Russian layout. Alt changes that character on a Mac, so a binding of Alt, Shift and Slash is written `alt+shift+/` and matches the key.

A single-character shortcut, one without the primary modifier or Alt, doesn't run while the focus is in a field. Users can turn these shortcuts off in the shortcut sheet, and the browser remembers the choice. The action's other bindings keep working. Shortcuts with the primary modifier or Alt also run in fields.

## Keep the panel's shortcuts available [#keys-the-panel-keeps]

| Shortcut | What the panel does |
|---|---|
| `?` | Opens the shortcut sheet for the panel, the page and the focused row |
| `Cmd+K` / `Ctrl+K` | Opens the [command palette](../panels/command-palette.md), with the header's bound actions |
| `Cmd+S` / `Ctrl+S` | Saves the create and edit forms |

## Resolve boot errors [#what-the-boot-check-refuses]

The boot check compares the actions that share a page. On a list, those are its row and header actions; on the other resource pages, their header actions.

### Two actions share a binding

```text
OrderResource's actions `mark-as-shipped` and `ship-now` both bind `s` on one page: give each its own
```

Give each named action its own binding.

### An action takes a panel's shortcut

```text
OrderResource's edit page's action `mark-as-shipped` binds `mod+s`, which saves the form: give it another key
```

Choose another key. The report for `mod+k` names the command palette, and the one for `?` names the keyboard shortcuts sheet.

### Enter without a modifier

```text
OrderResource's action `mark-as-shipped` binds `enter`, which also presses the focused button: hold `mod` or `alt` with it, as in `KeyBinding::primary(Key::Enter)`
```

Hold the primary modifier or Alt with Enter, so the shortcut doesn't also press the focused button.

### A bulk action with a binding

```text
OrderResource's bulk action `mark-selected-as-shipped` has key bindings, which no shortcut runs: a bulk action runs on the selected records, so remove them
```

Remove the binding: a bulk action runs from the selection bar. A form action's definition refuses bindings as the form is built.

## See also

- How-to: [Command palette and keyboard shortcuts](../panels/command-palette.md)
- Reference: [Keyboard shortcuts](../reference/keyboard-shortcuts.md)
- Reference: [`key_bindings`](reference.md#triggers)
- Concept: [Accessibility](../panels/accessibility.md)
