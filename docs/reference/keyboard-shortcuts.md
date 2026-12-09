---
title: Keyboard shortcuts
description: Panel, form, table and control shortcuts, with the rules for bindings you assign to actions.
type: reference
related:
  - panels/command-palette
  - actions/key-bindings
  - panels/accessibility
  - tables/layout
---

The panel answers these keys in every browser. A key with a modifier shows the way the user's platform writes it: `⌘K` on a Mac, `Ctrl+K` elsewhere, and spelled out in full for screen readers. `mod` in a binding stands for `⌘` on Apple devices and `Ctrl` on the others.

## On every page

| Keys | Does |
|---|---|
| `⌘K`, `Ctrl+K` | Opens the [command palette](../panels/command-palette.md): its pages, the page's actions that have key bindings, **Create** where the user may create, the records the user opened last, and the global search. `Panel::global_search_key_bindings` sets other keys. |
| `?` | Opens the keyboard shortcut sheet, which lists the shortcuts that can run at that moment |
| `⌘B`, `Ctrl+B` | Collapses or expands the sidebar |
| `Tab` on a page's first stop | Reaches the **Skip to content** link, which moves the focus past the navigation |

## On a form

| Keys | Does |
|---|---|
| `⌘S`, `Ctrl+S` | Saves the form on a resource's create and edit pages, as **Save** does |
| `Enter` in a date input | Reads the date typed in the user's language, or as an ISO date |
| `↑`, `↓` in a time input | Steps the part of the time that has the focus |
| `←`, `→`, `↑`, `↓` on a slider | Moves the thumb a step |
| `Page Up`, `Page Down` on a slider | Moves the thumb ten steps |
| `Home`, `End` on a slider | Moves the thumb to the lowest or highest value |

## On an item's handle

The handle of a [repeater](../forms/repeater.md)'s or a [builder](../forms/builder.md)'s item, of a list `FileUpload`'s file and of a reorderable `TagsInput`'s tag is a button, so the keyboard moves the item as a drag does:

| Keys | Does |
|---|---|
| `Space`, `Enter` | Picks the item up, or drops it |
| `↑`, `↓`, `←`, `→` | Moves the picked item |
| `Home`, `End` | Takes it to the start or the end |
| `Escape` | Puts it back where it was |

Screen readers hear each step, such as "Dropped Wireless charger at position 1 of 3."

## In a table's rows

A table's rows share one stop in the page's tab order, which lands on the row that had the focus last. Buttons and links inside rows have their own stops. These keys work while a row has the focus:

| Keys | Does |
|---|---|
| `↑`, `↓` | Moves to the previous or the next row |
| `Home`, `End` | Moves to the first or the last row |
| `Enter` | Opens the row's record, as a click does |
| `Space` | Selects the row, or clears its selection |
| `x` | Selects the row, or clears it, from anywhere inside it, its buttons included. Fields and open popups keep their own keys. |

A row action with a key binding runs on the row that has the focus: given `alt+shift+s`, Shop's `MarkAsShipped` would ship the focused order.

## The shortcut sheet

`?` opens a sheet of what can run at that moment, in sections:

| Section | Lists |
|---|---|
| Panel | The command palette's keys and the sheet's own |
| This page | The page's header actions that have key bindings, and `⌘S` on a create or edit page. With a row focused, that row's actions too, marked as the row's. |
| Rows of the table | The row keys above, on a page with a table |

The sheet has a **Single-key shortcuts** switch, which turns off every shortcut of one key, such as `?` or `a`, for users who dictate or press keys by accident (WCAG 2.1.4). While they're off, the palette's **Help** item opens the sheet. An action bound both to a single key and to a combination keeps the combination. The row keys stay on, since they act only while a row has the focus. The browser remembers the choice from one login to the next.

## Keys for your actions

An [action](../actions/key-bindings.md) runs on its key binding wherever its trigger shows, in a page's header or on the focused row:

| Builder | Means | Written |
|---|---|---|
| `KeyBinding::new(Key::A)` | The key alone, a single-key shortcut | `a` |
| `KeyBinding::primary(Key::P)` | With `⌘` or `Ctrl` | `mod+p` |
| `.alt()` | With `Alt`, `⌥` on a Mac | `alt+…` |
| `.shift()` | With `Shift` | `shift+…`; `shift+/` is written `?` |

A `Key` is a letter `A` to `Z`, a digit `Digit0` to `Digit9`, `Enter`, `Backspace`, `Delete`, `Comma`, `Period` or `Slash`. The schema and the boot's messages write a binding with its modifiers in the order `mod`, `alt`, `shift`, then its key, joined by `+`, as `mod+shift+p`. `KeyBinding` writes that form through `Display` and reads it through `FromStr`.

The browser matches each kind of key its own way:

- **Letters and digits** match by their physical key, so `alt+shift+s` works on other alphabets' keyboards and on a Mac, where `⌥` changes the character a key types.
- **`?`** matches whichever keys the layout uses to type it.
- **`,`, `.` and `/`** match by the character they type, which Alt and Shift change, so the boot refuses them with Alt, and `,` or `.` with Shift.

A single-key shortcut never runs while the focus is in a field. A binding with `⌘`, `Ctrl` or `Alt` runs inside a field too. Page shortcuts wait while a dialog is open, and a key the focused control handles itself, such as `Escape` in an open menu, stays with that control.

## What the boot refuses

The panel checks every page's bindings as it boots and names the actions at fault (see [Boot checks and errors](boot-errors.md#actions-and-key-bindings)):

- two actions of one page with the same binding: a list page holds its rows' and its header's actions, every other page its header's;
- a binding the panel keeps: `mod+k`, `?`, and `mod+s` on a create or edit page;
- `Enter` without `mod` or `alt`, which also presses the focused button;
- `,`, `.` or `/` with Alt, or `,` or `.` with Shift;
- a bulk action with any binding, since it runs on a selection.

## See also

- How-to: [Bind keys to actions](../actions/key-bindings.md)
- How-to: [Command palette and keyboard shortcuts](../panels/command-palette.md)
- Concept: [Accessibility](../panels/accessibility.md)
- Reference: [Boot checks and errors](boot-errors.md)
