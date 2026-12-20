---
title: "Keyboard shortcuts"
description: Panel, record, form, assistant, table and reordering keys, shortcut contexts and the preference controlling character shortcuts.
type: reference
related:
  - panels/command-palette
  - actions/key-bindings
  - shared/accessibility
  - shared/assistant-protocol
---

Keyboard shortcuts run the same authorized controls as the pointer does. Hints use the user's platform notation: `mod` means `Cmd` on Apple devices and `Ctrl` elsewhere, and a hint shows `⌘K` on a Mac and `Ctrl+K` elsewhere.

## Panel keys

| Keys | Result |
|---|---|
| `Cmd+K` / `Ctrl+K` | Opens the command palette, unless the panel binds other keys |
| `?` | Opens the keyboard shortcuts sheet |
| `Cmd+B` / `Ctrl+B` | Collapses or expands the sidebar |
| `Cmd+J` / `Ctrl+J` | Opens the assistant, gives its composer the focus when the focus is elsewhere, and closes it when the focus is in it. It works for a user whom the assistant admits, unless the panel binds other keys |
| First `Tab` | Reaches **Skip to content** |

The palette lists the pages that the user may open, **Create** where they may create, the page's actions that have key bindings, the records that they opened last and the global search. In a panel with an assistant, it offers **Ask the assistant** too, which opens the assistant or gives its composer the focus. The panel's `globalSearch.keyBindings` name the keys that open the palette, `mod+k` unless the panel sets others. The shortcut sheet lists the shortcuts that can run at that moment, so it never promises an action that the user can't run.

## Record pages

A View or Edit page that was opened from a list leads to the records beside its own.

| Keys | Result |
|---|---|
| `J` | Opens the next record of the list, on the same page of it |
| `K` | Opens the previous record |

A resource can [leave them out](../rust/resources/view-page.md#move-through-the-list), which frees the keys for its actions.

## Forms and controls

| Context | Keys | Result |
|---|---|---|
| Resource Create or Edit | `Cmd+S` / `Ctrl+S` | Saves, as **Save** does |
| Date input | `Enter`, or leaving the field | Reads the typed date in the user's locale, or as an ISO date |
| Time input | Up / Down | Steps the focused part of the time |
| Slider | Arrow keys | Moves one step |
| Slider | Page Up / Page Down, or `Shift` with an arrow key | Moves ten steps |
| Slider | Home / End | Moves to a bound |

A locked form offers neither **Save** nor its shortcut. Inputs, editors and open popups keep the keys that they handle. The page's shortcuts pause while a dialog is open.

## Assistant

| Keys | Result |
|---|---|
| `Enter` | Sends the message, unless an input method is composing |
| `Shift+Enter` | Starts a new line |
| `Escape` | Beside the page, moves the focus from the composer to the page's content and leaves the conversation open. Over the page, on a tablet or a phone, closes the assistant and gives the focus back to the control that opened it |

The shared `panel.assistant.keyBindings` name the keys that reach the assistant, `mod+j` unless the host sets others. [Assistant protocol](assistant-protocol.md) describes the prop.

## Reordering

Focus the handle of a repeater item, a builder block, a list upload or a reorderable tag.

| Keys | Result |
|---|---|
| Space / Enter | Picks up or drops the item |
| Arrow keys | Moves the picked item |
| Home / End | Moves it to the start or the end |
| Escape | Cancels, and puts the item back |

The control announces each pickup, move, drop and cancellation. Dragging has this keyboard alternative, so it's never the only way to reorder.

## Table rows

The rows share one tab stop, at the row that last held the focus. Links and buttons in a row keep their own tab stops.

| Keys | Result |
|---|---|
| Up / Down | Moves to the previous or next row |
| Home / End | Moves to the first or last row, from the row itself |
| Enter | Opens the row's record |
| Space | Selects or deselects the focused row |
| `x` | Selects or deselects the row, also while one of its buttons has the focus |

Fields and open popups keep their own keys. An action's key binding runs on the focused row when that row offers the action. A selection stays subject to each record's bulk-action permissions.

## User preferences

**Single-key shortcuts**, in the shortcuts sheet, turns off the bindings of a character key without `mod` or `Alt`, such as `?`, `j` and `a`. The palette's **Help** entry still opens the sheet. Modifier combinations and the row keys stay. The browser keeps the preference across logins.

A character shortcut doesn't run while the user types in a field. A binding that holds `mod` or `Alt` runs in a field when the focused control hasn't handled the key.

## Declared action bindings

Bindings on the wire write `mod`, `alt` and `shift`, then the key, as `mod+shift+p`, and several bindings sit in one string apart by spaces. Letters and digits match physical keys, and punctuation and `?` match characters.

The boot checks refuse two actions of one page that share a binding, an action that takes the palette's `mod+k`, the sheet's `?`, the assistant's `mod+j` or the sidebar's `mod+b`, an action of a Create or Edit page that takes `mod+s`, an action of a record page that takes its `j` or `k`, an unmodified `Enter`, punctuation combinations that keyboards type differently, and a bulk action's bindings. [Bind action keys](../rust/actions/key-bindings.md) documents the declarations and the messages. A renderer never turns a refused or hidden action into a shortcut that runs.

## See also

- How-to: [Configure the palette](../rust/panels/command-palette.md)
- How-to: [Bind action keys](../rust/actions/key-bindings.md)
- Reference: [Assistant protocol](assistant-protocol.md)
- Explanation: [Accessibility responsibilities](accessibility.md)
- Testing: [Frontend conformance](frontend-conformance.md)
