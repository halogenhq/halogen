---
title: Command palette and shortcuts
description: Search records, open pages and run authorized actions from the keyboard.
type: how-to
related:
  - resources/global-search
  - panels/navigation
  - actions/placing-actions
  - shared/renderer-contract
filament: Global search
api:
  rust: halogen::Panel
  go: halogenhq.dev/halogen.Panel
---

Press `Cmd+K` or `Ctrl+K` to find a record, open a page or start an order from anywhere in the panel.

::include[../../rust/examples/shop/docs/panels/src/command_palette.rs#panels/command-palette/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/command-palette/admin/panel.go#panels/command-palette/1]{meta='title="admin/panel.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Open palette | `global_search_key_bindings` | `GlobalSearchKeyBindings` | Replaces the default shortcut. Supply at least one. |
| Delay | `global_search_debounce` | `GlobalSearchDebounce` | Waits after typing, 500 ms by default and at most five seconds. |
| Other sources | `global_search_provider` | `GlobalSearchProviders` | Adds results after resources. |
| Disable search | `without_global_search` | `WithoutGlobalSearch` | Keeps pages and actions available. |

:::go
Use `WithoutSplitGlobalSearchTerms` to search for the complete phrase. Palette keys take strings such as `mod+k` and `/`.
:::

## Find a destination

Enable [global search](../rust/resources/global-search.md) on at least one resource or register a provider to use the search settings. Choose resource columns with :rust[`globally_searchable_attributes`]:go[`GloballySearchableAttributes`] and cap results with :rust[`global_search_results_limit`]:go[`GlobalSearchResultsLimit`]. Type a page label or group name. Press `Enter` to open the selection. The browser remembers up to five recent records per user and tenant. Choose one to return to View or Edit. The help group opens the shortcut sheet.

**Create** checks the resource policy even for resources hidden from navigation. Nested resources need a parent first. Use :rust[`without_create_page`]:go[`WithoutCreatePage`] to omit creation. A simple resource opens its modal and keeps the current list filters when you're already there.

## Key bindings

Bind `S` to the shipping action on the focused row. The shortcut uses the button's confirmation, input and authorization.

::include[../../rust/examples/shop/docs/panels/src/command_palette.rs#panels/command-palette/key-bindings-1]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/panels/command-palette/key-bindings/admin/mark_as_shipped.go#panels/command-palette/key-bindings-1]{meta='title="admin/mark_as_shipped.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Alternatives | `key_bindings` | `KeyBindings` | Gives one action several shortcuts. |
| Key | `KeyBinding::new` | `action.NewKeyBinding` | Binds one key. |
| Primary modifier | `KeyBinding::primary` | `Primary` | Requires Command on Apple devices or Control elsewhere. |
| Other modifiers | `alt`, `shift` | `Alt`, `Shift` | Requires the selected modifiers together. |

Give each action on a page a distinct binding. Boot checks list headers and rows together, then Create, Edit and View separately. Leave `?` and the primary combinations with `K`, `J`, `B` and `S` free. An action of a View or Edit page also leaves bare `J` and `K` to record navigation, unless its resource turns that off.

## Keyboard shortcuts

Press `?` to inspect bindings or disable single-character shortcuts. Bare keys pause while typing. Letters and digits follow physical keys. `?` follows the typed character.

| Context | Keys | Result |
|---|---|---|
| Panel | First `Tab` | Focuses **Skip to content**. |
| Sidebar | `Cmd+B` or `Ctrl+B` | Toggles the sidebar. |
| Assistant | `Cmd+J` or `Ctrl+J` | Opens, focuses or closes the composer. |
| Composer | `Enter`, `Shift+Enter`, `Escape` | Sends, inserts a line break or returns to the page. |
| Create or Edit | `Cmd+S` or `Ctrl+S` | Saves the form. |
| Edit or View | `J`, `K` | Opens the next or the previous record of the list that the page was opened from. A resource that turns off [record navigation](../rust/resources/view-page.md#move-through-the-list) leaves the keys to its actions. |
| Table | Up, Down, Home, End | Moves between rows or to either end. |
| Row | `Enter`, Space, `x` | Opens the record or toggles selection. Use `x` from a row button. |
| Reordering | Space or `Enter`, arrows, Home, End, `Escape` | Picks up or drops, moves, jumps to an end or cancels. |
| Date or time | `Enter` on a date, Up or Down on a time | Parses the date or steps the focused part. |
| Slider | Arrows, Shift with arrows or Page Up and Down, Home or End | Moves one step, ten steps or to a bound. |
