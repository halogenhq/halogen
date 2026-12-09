---
title: Command palette and keyboard shortcuts
description: What the command palette lists and finds, how to change its shortcut and search, the keyboard shortcut sheet, and turning single-key shortcuts off.
type: how-to
related:
  - resources/global-search
  - actions/key-bindings
  - reference/keyboard-shortcuts
  - panels/navigation
  - panels/accessibility
prerequisites:
  - panels
filament: Global search
---

Let users reach every page, record and action of the panel from the keyboard, through the command palette and the shortcut sheet.

Before you start: the palette finds records in the resources that opt in to global search, as [Make records findable from global search](../resources/global-search.md) describes.

Every panel has the palette and the sheet, with no code of yours. Both load the first time a user opens them, so a page where neither opens never downloads them.

## Open the palette

`Cmd+K` on a Mac, and `Ctrl+K` everywhere else, opens the command palette from any page of the panel, even while a field has the focus. The search field in the bar above the page opens it too, and shows the shortcut's hint. Typing narrows the list, and `Enter` or a click runs the highlighted item. The palette lists, in order:

- **Recent records**: the last 5 records whose edit or View page the user opened, the newest first, each with its model's label. The browser keeps only their titles and keys, for the user who opened them and the tenant they were under, and forgets them at logout.
- **Actions**: **Create** for each resource whose policy lets the user create, as **Create order** and **Create customer**, from any page, and the page's shortcuts: the header actions that declare [key bindings](../actions/key-bindings.md) and a form's save. Each shows its keys, and is disabled while it can't run.
- **Pages**: the home dashboard and the navigation's items, under their groups' labels. The server has already left out what the user may not open, so the palette never offers a list the user can't see. An item that opens in another tab does so from the palette too.
- **Records**: what global search finds in the resources that opt in, a group for each resource under its plural label, each record with its title, its details and its actions.
- **Help**: the keyboard shortcuts, which opens [the sheet](#see-every-shortcut-on-the-page).

The filter scores each item's label and keywords loosely, on the typed letters in order rather than whole words, so "ord" finds both **Orders** and a recent order. An action run from the palette opens its modal, if it has one, once the palette has closed, and the focus moves into the modal.

## Find records

Once the user stops typing for 500 ms, the palette asks the server for records, under the current tenant in a panel with [tenants](tenancy.md), and a status line says how many it found, which screen readers hear. The server searches only the resources whose policy lets the user list their records, under each resource's query scope and the tenant's, and returns only the records the user may view or edit. The palette shows nothing that the lists and the record pages wouldn't.

The palette searches for logged-in users alone, so a guest's palette lists pages and no records, and so does a page outside any tenant. Shop's resources don't opt in, so its palette lists pages and actions; one `globally_searchable_attributes` on a resource adds its records.

## Change the shortcut and the search

Three options shape the palette's search:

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

| Method | Takes | Does |
|---|---|---|
| `global_search_key_bindings` | `KeyBinding`s | The shortcuts that open the palette, `[KeyBinding::primary(Key::K)]` unless set. The search field in the top bar shows the first. |
| `global_search_debounce` | `Duration` | How long the palette waits for the typing to stop before it searches, 500 ms unless set, at most 5 seconds |
| `without_global_search` | | Leaves the records out of the palette, whichever resources opt in, and keeps its pages and actions |

`KeyBinding::primary(key)` holds `Cmd` on a Mac and `Ctrl` elsewhere, `KeyBinding::new(key)` is the key alone, and `alt()` and `shift()` add a modifier. A `Key` is a letter, a digit, `Enter`, `Backspace`, `Delete`, `Comma`, `Period` or `Slash`: the keys whose press means the same on every keyboard layout.

The panel fails to boot with "the global search needs a key binding that opens the palette" when the list is empty, since the palette is how the keyboard reaches the panel's pages, and with "the global search can't wait more than 5 seconds for the typing to stop" over 5 seconds. Both options apply to a panel whose resources offer global search. In a panel without one, `Cmd+K` or `Ctrl+K` opens the palette.

## See every shortcut on the page

`?` opens the keyboard shortcut sheet. It lists, section by section, the shortcuts that can run at that moment, each with its keys as the user's platform writes them, as `⌥⇧P` on a Mac and `Alt+Shift+P` elsewhere, and spelled out in full for screen readers:

- **Panel**: the palette's keys, and the sheet's own.
- **This page**: the header actions that declare key bindings and, on create and edit pages, `Cmd+S` or `Ctrl+S`, which saves the form. A row's actions run on the row that has the focus, so when a row has it as the sheet opens, the sheet lists those too.
- **Rows of the table**: on a page with a table, the keys that move from row to row, open the focused row's record and select it.

A shortcut with `Cmd`, `Ctrl` or `Alt` runs even while a field has the focus. A single-key shortcut, a character key without those modifiers, doesn't run while the user types in a field. The page's shortcuts wait while a dialog is open, and a key that the focused control handles itself, such as `Escape` or an arrow key in an open menu, stays with that control.

[Bind keys to actions](../actions/key-bindings.md) gives an action its shortcut, and [Keyboard shortcuts](../reference/keyboard-shortcuts.md) lists every key the panel binds.

## Turn single-key shortcuts off

The sheet has a switch, **Single-key shortcuts**, that turns them off altogether, for users who dictate to the browser or press keys by accident (WCAG 2.1.4). `?` is a single-key shortcut itself, so while they are off, the palette's **Help** opens the sheet. An action bound to a single key and to a combination keeps the combination. The keys of a table's rows stay on, since they act only while a row has the focus.

The browser remembers the choice from one login to the next, since it belongs to whoever sits at the keyboard rather than to an account.

## What the boot check rejects

The panel checks every key binding as it boots, and fails, naming the actions, on:

- two actions of one page with the same binding: "OrderResource's actions `mark-as-shipped` and `refund` both bind `s` on one page: give each its own";
- an action that takes the palette's `Cmd+K`, the sheet's `?`, or `Cmd+S` on a create or edit page;
- `Enter` without `Cmd`, `Ctrl` or `Alt`, which also presses the focused button;
- a binding that the browser can't match on every keyboard;
- a bulk action with key bindings, which no shortcut runs, since a bulk action runs on the selected records.

## See also

- How-to: [Make records findable from global search](../resources/global-search.md)
- How-to: [Bind keys to actions](../actions/key-bindings.md)
- Reference: [Keyboard shortcuts](../reference/keyboard-shortcuts.md)
- Concept: [Accessibility](accessibility.md)
