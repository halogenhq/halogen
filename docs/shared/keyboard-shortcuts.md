---
title: Keyboard shortcuts
description: Navigation, form, table and action shortcuts, including binding restrictions and user preferences.
type: reference
related:
  - panels/command-palette
  - actions/key-bindings
  - forms/field-basics
  - tables/layout
---

The panel provides keyboard shortcuts for navigation, forms, tables and actions, displayed in the user's platform notation.

`mod` means `Cmd` on Apple devices and `Ctrl` elsewhere. Visual hints show symbols such as `⌘K` on a Mac; screen readers receive the full key names.

## On every page

| Keys | Does |
|---|---|
| `⌘K`, `Ctrl+K` | Opens the [command palette](../rust/panels/command-palette.md): its pages, the page's actions that have key bindings, **Create** where the user may create, the records the user opened last, and the global search. `Panel::global_search_key_bindings` sets other keys. |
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

Use an item's handle to reorder a [repeater](../rust/forms/repeater.md), [builder](../rust/forms/builder.md), list `FileUpload` or reorderable `TagsInput`:

| Keys | Does |
|---|---|
| `Space`, `Enter` | Picks the item up, or drops it |
| `↑`, `↓`, `←`, `→` | Moves the picked item |
| `Home`, `End` | Takes it to the start or the end |
| `Escape` | Puts it back where it was |

The control announces position changes, including pickup, movement, drop and cancellation.

## In a table's rows

Rows share a tab stop at the last focused row. Links and buttons inside each row retain their own stops.

| Keys | Does |
|---|---|
| `↑`, `↓` | Moves to the previous or the next row |
| `Home`, `End` | Moves to the first or the last row |
| `Enter` | Opens the row's record, as a click does |
| `Space` | Selects the row, or clears its selection |
| `x` | Selects the row, or clears it, from anywhere inside it, its buttons included. Fields and open popups keep their own keys. |

Arrow keys also move between rows while a button inside one has focus. Inputs and open popups retain their keys. An action binding such as `alt+shift+s` runs `MarkAsShipped` on the focused order when that row offers the action.

## The shortcut sheet

Press `?` to list shortcuts available in the current context:

| Section | Lists |
|---|---|
| Panel | The command palette's keys and the sheet's own |
| This page | The page's header actions that have key bindings, and `⌘S` on a create or edit page. With a row focused, that row's actions too, marked as the row's. |
| Rows of the table | The row keys above, on a page with a table |

The **Single-key shortcuts** switch disables character shortcuts such as `?` and `a`. The palette's **Help** item opens the sheet while these are disabled. Bindings with modifiers remain available, including an action's combination binding when its single-key binding is disabled. Row-navigation keys remain active within focused rows. The browser retains this preference across logins.

## Keys for your actions

Bind [actions](../rust/actions/key-bindings.md) with `KeyBinding`:

| Builder | Means | Written |
|---|---|---|
| `KeyBinding::new(Key::A)` | The key alone, a single-key shortcut | `a` |
| `KeyBinding::primary(Key::P)` | With `⌘` or `Ctrl` | `mod+p` |
| `.alt()` | With `Alt`, `⌥` on a Mac | `alt+…` |
| `.shift()` | With `Shift` | `shift+…`; `shift+/` is written `?` |

`Key` supports letters `A`–`Z`, digits `Digit0`–`Digit9`, `Enter`, `Backspace`, `Delete`, `Comma`, `Period` and `Slash`. `Display` writes modifiers in `mod`, `alt`, `shift` order, followed by the key; `FromStr` reads the same form. For example, `mod+shift+p` combines the primary modifier, Shift and P.

Letters and digits match physical keys, including on other alphabets' keyboards. `?` matches the character produced by the user's layout. Comma, period and slash also match characters, which restricts modifier combinations.

Single-key shortcuts wait while a field has focus. Combinations with `Cmd`, `Ctrl` or `Alt` can run in fields. Dialogs suspend page shortcuts, and a control that handles a key retains it.

## What the boot refuses

[Boot checks and errors](../rust/reference/boot-errors.md) quotes the [binding diagnostics](../rust/reference/boot-errors.md#actions-and-key-bindings). The check rejects:

| Binding | Reason |
|---|---|
| Two actions sharing a page binding | One key must identify one action. A list combines header and row actions; other resource pages check their header actions. |
| `mod+k` or `?` | Reserved for the palette and shortcut sheet |
| `mod+s` on create or edit | Reserved for saving the form |
| `Enter` without `mod` or `alt` | Also activates the focused button |
| Comma, period or slash with Alt; comma or period with Shift | The modified character cannot be matched reliably |
| Any bulk-action binding | Bulk actions require a selection |

[Bind keys to actions](../rust/actions/key-bindings.md) covers declarations. [Command palette and keyboard shortcuts](../rust/panels/command-palette.md), [Accessibility](../rust/forms/field-basics.md) and [Table layout](../rust/tables/layout.md) cover the controls these keys operate.
