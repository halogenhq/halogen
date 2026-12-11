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

Give a page or focused record an action shortcut. Start with [action placement](placing-actions.md); the placement determines which other bindings can conflict with it.

## Bind a key

Pass typed keys to `ActionDefinition::key_bindings`:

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

`S` invokes the shipping action on the focused row. A shortcut follows the trigger's behavior, including opening confirmation or input. It doesn't bypass the action's access checks.

## Write a binding

| Declaration | Combination |
|---|---|
| `KeyBinding::new(Key::S)` | Single key |
| `KeyBinding::primary(Key::P)` | `Cmd+P` or `Ctrl+P` |
| `.alt()`, `.shift()` | Additional modifiers |

Bindings serialize with `mod`, `alt`, `shift` and the key in that order. For example, `mod+shift+p` identifies one combination. Multiple bindings can target the same action. Shift with Slash is `?`; adding Alt uses `alt+shift+/`.

## Match keys across layouts [#how-the-browser-matches-keys]

Matching uses physical keys, except `?`, which uses the typed character. Single-character shortcuts don't run while typing in fields. Users can disable those shortcuts in the shortcut sheet without disabling modified bindings. [Keyboard shortcuts](../../shared/keyboard-shortcuts.md) describes browser matching and the panel's built-in controls.

## Keep the panel's shortcuts available [#keys-the-panel-keeps]

The panel reserves `?` for the shortcut sheet, `Cmd+K` / `Ctrl+K` for the command palette and `Cmd+S` / `Ctrl+S` for saving forms. Choose another combination for application work.

## Resolve boot errors [#what-the-boot-check-refuses]

The boot check compares the actions that can share a page, including row and header actions on a list.

### Two actions share a binding

```text
OrderResource's actions `mark-as-shipped` and `ship-now` both bind `s` on one page: give each its own
```

Assign distinct bindings to the named actions.

### An action takes a panel's shortcut

```text
OrderResource's edit page's action `mark-as-shipped` binds `mod+s`, which saves the form: give it another key
```

Remove the reserved combination or choose an unreserved one.

### Enter without a modifier

```text
OrderResource's action `mark-as-shipped` binds `enter`, which also presses the focused button: hold `mod` or `alt` with it, as in `KeyBinding::primary(Key::Enter)`
```

Use the primary modifier or Alt with Enter so it cannot also submit the focused control.

### A bulk action with a binding

```text
OrderResource's bulk action `mark-selected-as-shipped` has key bindings, which no shortcut runs: a bulk action runs on the selected records, so remove them
```

Bulk actions run from the selection bar and reject shortcuts. Form-action definitions also reject bindings while the form is built.

## See also

- How-to: [Configure the command palette](../panels/command-palette.md)
- Reference: [Action definitions and results](reference.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Test actions](../testing/actions.md)
