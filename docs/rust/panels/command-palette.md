---
title: Command palette and keyboard shortcuts
description: What the command palette lists and finds, how to change its shortcut and search, the keyboard shortcut sheet, and turning single-key shortcuts off.
type: how-to
related:
  - resources/global-search
  - actions/key-bindings
  - shared/keyboard-shortcuts
  - panels/navigation
  - forms/field-basics
prerequisites:
  - panels
filament: Global search
---

Let users find pages, run actions and search records from the keyboard.

Before you start: opt resources into record search with [Make records findable from global search](../resources/global-search.md).

## Open the palette

Press `Cmd+K` / `Ctrl+K` or use the top bar's search field. Type to filter the choices, then press `Enter` or select an item. The palette loads on first use and presents these groups in order:

| Group | Contents |
|---|---|
| Recent records | The last five edit or View pages opened, most recent first |
| Actions | The current resource's create command when available, page actions with key bindings and the form's save action |
| Pages | The home dashboard and top-level navigation links, with group labels beside them |
| Records | Global search matches grouped by resource, with details and actions |
| Help | A link to the keyboard shortcut sheet |

Filtering matches label and keyword letters in order. Navigation items preserve their tab behavior. Disabled actions stay disabled, and actions with modals open them after the palette closes.

The **Help** item opens [the shortcut sheet](#see-every-shortcut-on-the-page). Recent records keep titles and keys in browser storage scoped to user and tenant. Logout clears them.

## Find records

Record search waits 500 ms after typing stops. A status line reports its result count to sighted users and screen readers. It searches only resources the user may list, applying resource and tenant scopes and checking access to each result's edit or View page.

Guests and pages outside a tenant offer no record search. Shop's resources don't opt in; their palette offers pages and actions until you declare `globally_searchable_attributes`. [Multi-tenancy](../tenancy/index.md) describes the tenant scope.

## Change the shortcut and the search

Configure record search and its palette bindings on the panel:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use std::time::Duration;

use halogen::{Key, KeyBinding, Panel};

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .global_search_key_bindings([
            KeyBinding::primary(Key::K),
            KeyBinding::new(Key::Slash),
        ])
        .global_search_debounce(Duration::from_millis(300))
}
# fn main() {}
```

| Method | Takes | Default |
|---|---|---|
| `global_search_key_bindings` | An iterable of `KeyBinding` | `KeyBinding::primary(Key::K)` |
| `global_search_debounce` | A `Duration` up to five seconds | 500 ms |
| `without_global_search` | No argument; removes record search | Record search enabled |

`KeyBinding::primary` uses `Cmd` on macOS and `Ctrl` elsewhere. `KeyBinding::new` binds the key alone; `alt()` and `shift()` add modifiers. `Key` supports letters, digits, `Enter`, `Backspace`, `Delete`, `Comma`, `Period` and `Slash`.

The boot check rejects an empty binding list with "the global search needs a key binding that opens the palette". A delay over five seconds reports "the global search can't wait more than 5 seconds for the typing to stop".

These settings reach the renderer when the panel has a globally searchable resource. Without record search, the palette still offers pages and actions with its default `Cmd+K` / `Ctrl+K` binding.

## See every shortcut on the page

Press `?` to open the shortcut sheet, which also loads on first use. It lists panel shortcuts, page and focused-row actions, form save keys, and table row controls. It writes modifiers for the user's platform and supplies full names for screen readers.

Shortcuts using `Cmd`, `Ctrl` or `Alt` work while a field has focus. Single-key shortcuts pause during text entry. Page shortcuts pause while a dialog is open, and focused controls retain keys they handle, such as menu arrows and `Escape`.

[Bind keys to actions](../actions/key-bindings.md) describes action bindings. [Keyboard shortcuts](../../shared/keyboard-shortcuts.md) lists built-in keys.

## Turn single-key shortcuts off

Turn off **Single-key shortcuts** in the sheet to disable character shortcuts throughout the panel. This includes `?`; open the sheet through the palette's **Help** item instead. Modified bindings remain available. Table row controls also remain available because they require row focus.

The browser preserves this preference across logins for the person using the keyboard.

## What the boot check rejects

Boot checks reject duplicate bindings on one page, reserved palette and sheet bindings, and form save bindings used by other actions. They also reject bare `Enter`, unsupported combinations and bindings on bulk actions.

A duplicate reports both actions, for example: "OrderResource's actions `mark-as-shipped` and `refund` both bind `s` on one page: give each its own".

## See also

- Concept: [Accessibility](../forms/field-basics.md)
- How-to: [Organize the navigation](navigation.md)
- How-to: [Bind keys to actions](../actions/key-bindings.md)
