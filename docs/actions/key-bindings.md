---
title: Bind keys to actions
description: Run an action from the keyboard with typed key bindings, on the focused table row or from a page's header, checked for clashes when the panel boots.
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

Let the team ship the focused order with one key and cancel it with a combination, from the keyboard alone, while the panel makes sure no two actions on a page share a key.

Before you start: [Place actions on pages](placing-actions.md) shows the rows and headers whose actions take bindings.

## Bind a key

`key_bindings` lets the keyboard run an action wherever its trigger shows: in a page's header, or on the table row that has the focus. Pressing the key does what clicking the trigger does, so an action with a modal opens its modal:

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

The arrow keys move the focus down the orders list, and `S` ships the focused order. Cancelling takes a combination, so a stray key can't start it: `KeyBinding::primary(Key::Backspace)`, which is ⌘ Backspace on a Mac and Ctrl+Backspace elsewhere.

## Write a binding

| Binding | Presses |
|---|---|
| `KeyBinding::new(Key::S)` | A key on its own |
| `KeyBinding::primary(Key::P)` | The key with the platform's primary modifier, ⌘ on Apple devices and Ctrl elsewhere |
| `.alt()`, `.shift()` | Adds Alt or Shift, as in `KeyBinding::new(Key::P).alt().shift()` |

A `Key` is a letter, a digit, `Enter`, `Backspace`, `Delete`, `Comma`, `Period` or `Slash`. `Key` and `KeyBinding` are in `halogen`. An action may have several bindings, and any of them runs it.

The schema and the boot's reports write a binding in one form: its modifiers in the order `mod`, `alt`, `shift`, then its key, joined by `+`, as in `mod+shift+p`. Spaces separate an action's bindings, as in `s mod+shift+s`, and Shift with `/` is written `?`, the character it types. `KeyBinding` writes this form through `Display` and reads it through `FromStr`.

## How the browser matches keys

- A letter or a digit matches by its physical key, so `alt+shift+p` works on keyboards for other alphabets, and on a Mac, where ⌥ changes the character P types.
- `?` matches whichever keys the layout uses to type it.
- `,`, `.` and `/` match only by the character they type, which Alt and Shift change, so the boot refuses those keys with Alt, and `,` or `.` with Shift.

A character key without ⌘, Ctrl or Alt, with or without Shift, is a single-key shortcut, which doesn't run while the focus is in a field. Each user can turn single-key shortcuts off in the shortcut sheet, for speech input or against stray presses, and the browser keeps that choice. An action bound to a single key and to a combination keeps the combination while single keys are off. A binding with ⌘, Ctrl or Alt runs inside a field as well.

## Keys the panel keeps

- `?` opens the keyboard shortcut sheet, which lists the panel's shortcuts, the page's, and those of the row that had the focus.
- ⌘K or Ctrl+K opens the [command palette](../panels/command-palette.md), which lists, among the rest, the page's header actions that have bindings.
- ⌘S or Ctrl+S saves the form on the create and edit pages.

## What the boot check refuses

When the application starts, the panel checks every page's bindings and refuses to boot with a report for each problem. A list page holds its rows' actions and its header's, while every other page holds its header's.

### Two actions share a binding

```text
OrderResource's actions `mark-as-shipped` and `ship-now` both bind `s` on one page: give each its own
```

### An action takes a panel's shortcut

```text
OrderResource's edit page's action `mark-as-shipped` binds `mod+s`, which saves the form: give it another key
```

The same report names `mod+k`, which "opens the command palette", and `?`, which "opens the keyboard shortcuts sheet".

### Enter without a modifier

```text
OrderResource's action `mark-as-shipped` binds `enter`, which also presses the focused button: hold `mod` or `alt` with it, as in `KeyBinding::primary(Key::Enter)`
```

### A punctuation key the browser can't match

A binding of Alt with `,`, `.` or `/`, or of Shift with `,` or `.`, is refused with a report that links the browser library's issue, [vercel-labs/ui#1974](https://github.com/vercel-labs/ui/issues/1974). Give the action another key.

### A bulk action with a binding

```text
OrderResource's bulk action `mark-selected-as-shipped` has key bindings, which no shortcut runs: a bulk action runs on the selected records, so remove them
```

A form action's definition refuses bindings while the form is built.

## See also

- How-to: [Command palette and keyboard shortcuts](../panels/command-palette.md)
- Reference: [Keyboard shortcuts](../reference/keyboard-shortcuts.md)
- Reference: [`key_bindings`](reference.md#triggers)
- Concept: [Accessibility](../panels/accessibility.md)
