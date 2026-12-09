---
title: Bind keys to actions
description: Bind typed keyboard shortcuts to actions and resolve conflicts, reserved keys and unsupported combinations at boot.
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

Let users run actions from the keyboard, either in the page header or on the table row holding focus.

Before you start: [Place actions on pages](placing-actions.md) describes the placements that accept shortcuts.

## Bind a key

Set `ActionDefinition::key_bindings` with typed `KeyBinding` values. This shipping action uses `S`:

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
        .optimistic(|_order: &Order| {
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

Arrow keys move focus between rows, and `S` runs shipping on the focused order. A shortcut follows the trigger's behavior, including opening a modal. For a deliberate combination, use `KeyBinding::primary(Key::Backspace)`: `Cmd+Backspace` on Apple devices and `Ctrl+Backspace` elsewhere.

## Write a binding

| Builder | Keys |
|---|---|
| `KeyBinding::new(Key::S)` | `S` alone |
| `KeyBinding::primary(Key::P)` | `Cmd+P` or `Ctrl+P` |
| `.alt()`, `.shift()` | Add modifiers, such as `KeyBinding::new(Key::P).alt().shift()` |

`halogen::Key` includes letters, digits, Enter, Backspace, Delete, Comma, Period and Slash. An action can have several bindings.

`KeyBinding` formats and parses a canonical string through `Display` and `FromStr`: modifiers appear as `mod`, `alt`, `shift`, followed by the key, joined with `+`. Thus `mod+shift+p` is one binding, while `s mod+shift+s` is two. Shift with Slash is written `?`.

## Match keys across layouts [#how-the-browser-matches-keys]

Letters and digits match physical keys, including with Alt and Shift. This preserves combinations such as `alt+shift+p` across alphabets and Apple Option characters. `?` matches the character produced by the keyboard layout.

Comma, Period and Slash match their typed characters. Alt combinations with these punctuation keys are rejected, as are Shift combinations with Comma or Period, because the browser cannot match them reliably.

Single-character shortcuts without the primary modifier or Alt do not run inside fields. Users can disable them in the shortcut sheet; the browser remembers that preference. Other combinations on the same action keep working. Shortcuts with the primary modifier or Alt can run inside fields.

## Keep the panel's shortcuts available [#keys-the-panel-keeps]

| Shortcut | Panel behavior |
|---|---|
| `?` | Opens the shortcut sheet for the panel, page and focused row |
| `Cmd+K` / `Ctrl+K` | Opens the [command palette](../panels/command-palette.md), including bound header actions |
| `Cmd+S` / `Ctrl+S` | Saves create and edit forms |

## Resolve boot errors [#what-the-boot-check-refuses]

The boot check compares actions that share a page. On lists, this includes row and header actions; other resource pages include their header actions.

### Two actions share a binding

```text
OrderResource's actions `mark-as-shipped` and `ship-now` both bind `s` on one page: give each its own
```

Assign distinct bindings to the named actions.

### An action takes a panel's shortcut

```text
OrderResource's edit page's action `mark-as-shipped` binds `mod+s`, which saves the form: give it another key
```

Choose another key. Reports for `mod+k` identify the command palette, and reports for `?` identify the keyboard shortcuts sheet.

### Enter without a modifier

```text
OrderResource's action `mark-as-shipped` binds `enter`, which also presses the focused button: hold `mod` or `alt` with it, as in `KeyBinding::primary(Key::Enter)`
```

Use the primary modifier or Alt to avoid also pressing the focused button.

### A punctuation key the browser can't match

Replace combinations of Alt with Comma, Period or Slash, and combinations of Shift with Comma or Period, with another binding. The boot report links the browser library's [punctuation issue](https://github.com/vercel-labs/ui/issues/1974).

### A bulk action with a binding

```text
OrderResource's bulk action `mark-selected-as-shipped` has key bindings, which no shortcut runs: a bulk action runs on the selected records, so remove them
```

Remove the binding: bulk actions run from the selection bar. Form action definitions also reject bindings while the form is built.

## See also

- How-to: [Command palette and keyboard shortcuts](../panels/command-palette.md)
- Reference: [Keyboard shortcuts](../reference/keyboard-shortcuts.md)
- Reference: [`key_bindings`](reference.md#triggers)
- Concept: [Accessibility](../panels/accessibility.md)
