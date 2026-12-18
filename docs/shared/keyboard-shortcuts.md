---
title: "Keyboard shortcuts"
description: Panel, form, table and reordering keys, shortcut contexts and the preference controlling character shortcuts.
type: reference
related:
  - panels/command-palette
  - actions/key-bindings
  - shared/accessibility
---

Keyboard shortcuts invoke the same authorized controls as pointer interactions. Hints use the user's platform notation: `mod` means `Cmd` on Apple devices and `Ctrl` elsewhere.

## Panel keys

| Keys | Result |
|---|---|
| `Cmd+K` / `Ctrl+K` | Opens the command palette |
| `?` | Opens the available-shortcuts sheet |
| `Cmd+B` / `Ctrl+B` | Toggles the sidebar |
| `Cmd+J` / `Ctrl+J` | Opens or closes the assistant, for a user whom it admits, unless the panel binds other keys |
| First `Tab` | Reaches **Skip to content** |

The palette lists permitted pages and actions, recent records and global search. A panel can configure its palette bindings. The shortcut sheet lists controls available in the present context rather than promising actions the user can't run.

## Forms and controls

| Context | Keys | Result |
|---|---|---|
| Resource Create or Edit | `Cmd+S` / `Ctrl+S` | Saves when saving is available |
| Date input | `Enter` | Parses entered localized or ISO date text |
| Time input | Up / Down | Steps the focused time part |
| Slider | Arrow keys | Moves one step |
| Slider | Page Up / Page Down | Moves ten steps |
| Slider | Home / End | Moves to a bound |

A locked form offers neither Save nor its shortcut. Inputs, editors and open popups retain the keys they handle. Page shortcuts pause while a dialog is active.

## Assistant

| Keys | Result |
|---|---|
| `Enter` | Sends the message, unless an input method is composing |
| `Shift+Enter` | Starts a new line |
| `Escape` | Leaves the composer for the page's content, with the conversation left open |

The panel's `panel.assistant.keyBindings` name the keys that open the assistant, `mod+j` unless the host sets others.

## Reordering

Focus the handle of a repeater item, builder block, list upload or reorderable tag.

| Keys | Result |
|---|---|
| Space / Enter | Picks up or drops the item |
| Arrow keys | Moves the picked item |
| Home / End | Moves to the start or end |
| Escape | Cancels and restores its position |

The control announces pickup, movement, drop and cancellation. Dragging has this keyboard alternative and must not be the only way to reorder.

## Table rows

Rows share a tab stop at the last focused row. Links and buttons retain their own tab stops.

| Keys | Result |
|---|---|
| Up / Down | Previous or next row |
| Home / End | First or last row |
| Enter | Opens the record |
| Space | Toggles selection |
| `x` | Toggles the row selection, including when a row button has focus |

Fields and open popups keep their own keys. Row action bindings operate on the focused row when that row offers the action. Selection remains subject to per-record bulk-action permissions.

## User preferences

**Single-key shortcuts** disables character bindings such as `?` and `a`. The palette's **Help** entry still opens the sheet. Modifier combinations and focused row-navigation keys remain available. The browser retains the preference across logins.

Character shortcuts pause while typing in a field. Bindings using primary or Alt modifiers can run in fields when another control hasn't handled the key.

## Declared action bindings

Wire bindings use `mod`, `alt`, `shift`, then the key, for example `mod+shift+p`. Letters and digits match physical keys; punctuation and `?` match characters.

Boot checks reject duplicate page bindings, reserved palette, help, assistant and sidebar bindings, a Create/Edit save binding, unmodified Enter, unreliable punctuation combinations and bulk-action bindings. [Bind action keys](../rust/actions/key-bindings.md) documents the declarations and diagnostics. A browser implementation must not turn a refused or hidden action into an active shortcut.

## See also

- How-to: [Configure the palette](../rust/panels/command-palette.md)
- How-to: [Bind action keys](../rust/actions/key-bindings.md)
- Explanation: [Accessibility responsibilities](accessibility.md)
- Testing: [Frontend conformance](frontend-conformance.md)
