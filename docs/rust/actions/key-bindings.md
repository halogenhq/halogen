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

A key binding runs an action from the keyboard wherever the page shows the action: in the page's header, or on the table row that has the focus. Where you [place the action](placing-actions.md) decides which other actions share its page, and so which bindings can clash with it.

## Bind a key

Pass typed keys to `ActionDefinition::key_bindings` in the action's `definition`:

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
        .optimistic_with(|_order: &Order| {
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

On the orders list, `S` marks the focused order as shipped. The shortcut does what a press of the trigger does: it opens the action's confirmation or modal when it has one, and the server checks `authorize` as it does for every run. An action that the page hides from the user, or that the record refuses, offers no shortcut. The page's shortcut sheet, which `?` opens, lists the binding under the action's label, and the [command palette](../panels/command-palette.md) offers the header's actions with their keys.

## Write a binding

| Declaration | Keys |
|---|---|
| `KeyBinding::new(Key::S)` | `S` alone |
| `KeyBinding::primary(Key::P)` | `Cmd+P` on macOS, `Ctrl+P` elsewhere |
| `.alt()` | Adds `Alt` |
| `.shift()` | Adds `Shift` |

`key_bindings` takes any number of bindings, and each one runs the action. The schema writes them in UI SDK's shortcut syntax, the modifiers first in the order `mod`, `alt`, `shift`, then the key, as in `mod+shift+p`, and several apart by spaces, as in `p mod+shift+p`. Shift with `Key::Slash` is `?`, and with Alt it is `alt+shift+/`.

## Match keys across layouts [#how-the-browser-matches-keys]

The browser matches letters and digits by their physical key, so a binding works on any keyboard layout, and `?` by the character typed. A binding of one key alone doesn't run while the focus is in a field, and each user can turn those bindings off in the shortcut sheet, while the ones with a modifier keep running. [Keyboard shortcuts](../../shared/keyboard-shortcuts.md) describes the panel's own keys and how a renderer matches each binding.

## Keep the panel's shortcuts available [#keys-the-panel-keeps]

The panel keeps three bindings for itself:

| Keys | Does |
|---|---|
| `?` | Opens the shortcut sheet |
| `Cmd+K` / `Ctrl+K` | Opens the command palette |
| `Cmd+S` / `Ctrl+S` | Saves the form on the create and edit pages |

An action that takes one of them fails the boot check, so bind your actions to other keys.

## Resolve boot errors [#what-the-boot-check-refuses]

The boot check reads the actions that each page shows together: a list's row actions and header actions, and each create, edit and View page's header actions. The panel fails to boot with every problem it finds.

### Two actions share a binding

```text
OrderResource's actions `mark-as-shipped` and `ship-now` both bind `s` on one page: give each its own
```

Two actions on one page bind the same keys. Give one of them another binding.

### An action takes a panel's shortcut

```text
OrderResource's edit page's action `mark-as-shipped` binds `mod+s`, which saves the form: give it another key
```

The binding is one that the panel keeps. Choose keys outside the [panel's shortcuts](#keys-the-panel-keeps).

### Enter without a modifier

```text
OrderResource's action `mark-as-shipped` binds `enter`, which also presses the focused button: hold `mod` or `alt` with it, as in `KeyBinding::primary(Key::Enter)`
```

Enter alone, or with Shift, would also press the button that has the focus. Hold the primary modifier or Alt with it.

### A bulk action with a binding

```text
OrderResource's bulk action `mark-selected-as-shipped` has key bindings, which no shortcut runs: a bulk action runs on the selected records, so remove them
```

A bulk action runs from the selection bar on the selected records, and no shortcut runs it. Remove its bindings. A form action's definition refuses bindings the same way as the form is built.

## See also

- How-to: [Configure the command palette](../panels/command-palette.md)
- How-to: [Place actions on pages](placing-actions.md)
- Reference: [Action definitions and results](reference.md)
- Shared: [Keyboard shortcuts](../../shared/keyboard-shortcuts.md)
- Testing: [Test actions](../testing/actions.md)
