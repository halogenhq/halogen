---
title: Command Palette
description: Let your team search records, open pages and run actions from the keyboard.
---

## Introduction

The command palette is a search box over the whole panel. Your team opens it with `Ctrl+K`, or `Cmd+K` on a Mac. From there they may open any page of the menu, find a record or create one, without touching the mouse.

Every panel has it, so there is nothing to turn on. To find records too, a resource must [allow global search](../resources/global-search.md).

If a resource does, or if you add a [provider](#searching-somewhere-else), you may change the keys that open the palette and how fast it searches:

::include[../../rust/examples/shop/docs/panels/src/command_palette.rs#panels/command-palette/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/command-palette/admin/panel.go#panels/command-palette/1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/CommandPalette/Snippets.php#panels/command-palette/1]{meta='title="app/Providers/AdminPanelProvider.php"'}

## Using the palette

Type the name of a page or of its group in the sidebar, and press `Enter` to open it. To open a page or a record in another tab, hold `Ctrl`, or `Cmd` on a Mac, and click it. The palette also offers:

- **Records** that match, from each resource that allows global search. The closest match comes first. If there are more than the palette shows, a link opens [all of them in the list](../resources/global-search.md#opening-every-match-in-the-list).
- **Saved views**, once the user types: the [views](../tables/tabs-and-saved-views.md#saved-views) that they saved, and those that the team shares. The palette finds a view by its name or by the name of its list, and opens the list as the view keeps it.
- **Recent records**, the last five that the user opened in this panel and tenant. The browser remembers them, and choosing one opens it again. A panel [without a dashboard](../widgets/dashboards.md#the-page-you-get-without-a-dashboard) also lists them on its first page, if their resources are in the menu.
- **Create**, for each resource where the user may create a record. This includes resources that aren't in the sidebar. A resource that [creates in a modal](../resources/listing-records.md#simple-resources) needs the user to be able to open its list too.
- **The actions of the page**: those in its [header](../actions/index.md#adding-actions-to-a-header), such as Import on a list or Delete on a record's page. Each does what its button does, so an action that asks for a confirmation or has a form opens its dialog first.
- **The user menu**: your links and actions, light or dark, the language and logging out. The palette finds these once the user types, such as "dark" or "log out".
- **The tenant menu**, also once the user types: the user's other tenants, your links and actions, and the tenant's profile and billing.
- **Help**, which opens the [list of keyboard shortcuts](#keyboard-shortcuts).

If a resource creates its records in a dialog, **Create** opens that dialog. If the user is on its list already, their search and filters stay.

Two kinds of resource aren't under **Create**: one without a create page, which you remove with :rust[`without_create_page`]:go[`WithoutCreatePage`]:php[`hasCreatePage`], and one nested under another, since its records need a parent first.

## Changing the keys

By default, `Ctrl+K` or `Cmd+K` opens the palette. You may replace this with one or more other keys using the :rust[`global_search_key_bindings`]:go[`GlobalSearchKeyBindings`]:php[`globalSearchKeyBindings`] method, as in the example above. The top bar shows the first one.

:::rust
You write a key as a `KeyBinding`, which is explained [below](#key-bindings). You need at least one, or the application doesn't start.
:::

:::go
You write a key as text, such as `/`, or `mod+k` for `Ctrl` or `Cmd` with `K`. You need at least one, or the application doesn't start.
:::

:::php
You write a key as a `KeyBinding`, which is explained [below](#key-bindings).
:::

## Changing the search

### Waiting before a search

By default, the palette searches once the user has stopped typing for half a second. If your search is fast, you may shorten that using :rust[`global_search_debounce`]:go[`GlobalSearchDebounce`]:php[`globalSearchDebounce`, in milliseconds]. You may wait five seconds at most.

### Choosing what is found

Each resource decides which columns to search with :rust[`globally_searchable_attributes`]:go[`GloballySearchableAttributes`]:php[`globalSearch`], and how many records to show with :rust[`global_search_results_limit`]:go[`GlobalSearchResultsLimit`]:php[`limit`]. The [global search page](../resources/global-search.md) explains both.

If a user types two words, a record matches when it has both, in any order. To search for the exact phrase in every resource, use :rust[`without_split_global_search_terms`]:go[`WithoutSplitGlobalSearchTerms`]:php[`withoutSplitGlobalSearchTerms`] on the panel.

### Searching somewhere else

The palette may also search things that aren't records, such as your team's handbook. You write a provider that returns the results, and add it with :rust[`global_search_provider`]:go[`GlobalSearchProviders`]:php[`globalSearchProviders`]:

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/10]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/admin/panel.go#resources/global-search/10]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/GlobalSearch/Snippets.php#resources/global-search/10]{meta='title="app/Providers/AdminPanelProvider.php"'}

Its results come after the records, under a heading of their own. All searches together have two seconds, and the palette leaves out :rust[a provider that takes longer]:go[a provider that takes longer]:php[those that didn't get their turn]. The [global search page](../resources/global-search.md) shows how to write one.

### Turning off the search

If you only want the palette for pages and actions, you may turn off the search for records using :rust[`without_global_search`]:go[`WithoutGlobalSearch`]:php[`withoutGlobalSearch`]:

::include[../../rust/examples/shop/docs/panels/src/command_palette.rs#panels/command-palette/without-search]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/command-palette/options/panel.go#panels/command-palette/without-search]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/CommandPalette/Snippets.php#panels/command-palette/without-search]{meta='title="app/Providers/AdminPanelProvider.php"'}

The palette then opens with its default keys. A panel without the search can't have providers either.

## Giving an action a shortcut [#key-bindings]

If your team runs an action all day, you may give it a key using :rust[`key_bindings`]:go[`KeyBindings`]:php[`keyBindings`]. In this example, `S` ships the order on the row that has the focus:

::include[../../rust/examples/shop/docs/panels/src/command_palette.rs#panels/command-palette/key-bindings-1]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/panels/command-palette/key-bindings/admin/mark_as_shipped.go#panels/command-palette/key-bindings-1]{meta='title="admin/mark_as_shipped.go"'}

::include[../../php/examples/shop/docs/app/CommandPalette/MarkAsShipped.php#panels/command-palette/key-bindings-1]{meta='title="app/Admin/Actions/MarkAsShipped.php"'}

The key does the same as the button. If the action asks for a confirmation or has a form, the dialog opens first. If the user may not run it, nothing happens.

You may combine a key with others, and give an action more than one shortcut:

::include[../../rust/examples/shop/docs/panels/src/command_palette.rs#panels/command-palette/key-bindings-modifiers]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/panels/command-palette/key-bindings/admin/modifiers.go#panels/command-palette/key-bindings-modifiers]{meta='title="admin/mark_as_shipped.go"'}

::include[../../php/examples/shop/docs/app/CommandPalette/Several/MarkAsShipped.php#panels/command-palette/key-bindings-modifiers]{meta='title="app/Admin/Actions/MarkAsShipped.php"'}

- :rust[`KeyBinding::primary`]:go[`Primary`]:php[`primary`] adds `Cmd` on a Mac and `Ctrl` elsewhere.
- :rust[`alt`]:go[`Alt`]:php[`alt`] adds `Alt`, and :rust[`shift`]:go[`Shift`]:php[`shift`] adds `Shift`.

A shortcut without `Ctrl`, `Cmd` or `Alt` doesn't run while someone types in a field.

### Avoiding conflicts

Two actions on the same page can't share a shortcut. :rust[Halogen checks this when your application starts, and tells you which two to change.]:go[Halogen checks this when your application starts, and tells you which two to change.]:php[Halogen checks this while `APP_DEBUG` is on and in `assertPanelBoots`, and tells you which two to change.] It also refuses the keys that the panel uses itself:

- `?`, and `Ctrl` or `Cmd` with `K`, `J` or `B`.
- `Ctrl+S` or `Cmd+S` on a create or edit page.
- `Enter` alone or with `Shift`, because it also presses the selected button.

On an edit or view page, `J` and `K` open the next and the previous record. Halogen refuses them there too, unless the resource turns off [record navigation](../resources/record-pages.md).

An action on [several selected records](../actions/bulk-actions.md) can't have a shortcut.

## Keyboard shortcuts

Your team may press `?` anywhere to see the shortcuts of the page. There they may also turn off the ones that are a single key, which helps people who press keys by accident or control the computer with their voice.

These come with every panel. On a Mac, use `Cmd` in place of `Ctrl`:

| Where | Keys | What happens |
|---|---|---|
| Anywhere | `Tab`, right after a page opens | Shows a link that skips the menu. |
| Anywhere | `Ctrl+B` | Opens or collapses the sidebar. |
| Assistant | `Ctrl+J` | Opens, selects or closes the [assistant](../ai-and-api/assistant.md). |
| Message to the assistant | `Enter`, `Shift+Enter`, `Escape` | Sends it, starts another line or returns to the page. |
| Create or edit page | `Ctrl+S` | Saves the form. |
| Edit or view page | `J`, `K` | Opens the next or the previous record of the list. |
| Table | Up, Down, `Home`, `End` | Moves between rows, or to the first or last one. |
| Table row | `Enter` | Opens the record. |
| Table row | Space, `X` | Selects the row. When a button in the row is selected, only `X` does. |
| Input in a table's row | `Enter`, `Shift+Enter` | Saves it, and goes to the one in the row below or above. |
| Board | Arrows | Moves between cards. Left and Right go to the next column. |
| Board | `Home`, `End` | Moves to the first or last card of the column. |
| Card on a board | `Enter` | Opens the record. |
| Card on a board | Space, `X` | Selects the card. When a button in the card is selected, only `X` does. |
| Reordering rows | Space or `Enter`, arrows, `Home`, `End`, `Escape` | Picks a row up or drops it, moves it, or cancels. |
| Date field | `Enter` | Reads the date that was typed. |
| Time field | Up, Down | Changes the selected part. |
| Slider | Arrows | Moves one step. |
| Slider | `Shift` with arrows, `Page Up`, `Page Down` | Moves ten steps. |
| Slider | `Home`, `End` | Moves to the lowest or highest value. |

Letters and digits follow their place on the keyboard, so they work the same on every layout. The `?` follows the character that is typed.

## Available methods

These methods change the palette and give actions a shortcut.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Keys | `global_search_key_bindings` | `GlobalSearchKeyBindings` | `globalSearchKeyBindings` | Choose what opens the palette. |
| Delay | `global_search_debounce` | `GlobalSearchDebounce` | `globalSearchDebounce` | Wait before a search, half a second by default. |
| Providers | `global_search_provider` | `GlobalSearchProviders` | `globalSearchProviders` | Search somewhere else too. |
| Phrases | `without_split_global_search_terms` | `WithoutSplitGlobalSearchTerms` | `withoutSplitGlobalSearchTerms` | Search for the exact phrase. |
| No search | `without_global_search` | `WithoutGlobalSearch` | `withoutGlobalSearch` | Keep only pages and actions. |
| Action shortcuts | `key_bindings` | `KeyBindings` | `keyBindings` | Give an action one or more shortcuts. |
| A shortcut | `KeyBinding::new`, `KeyBinding::primary`, `alt`, `shift` | `NewKeyBinding`, `Primary`, `Alt`, `Shift` | `KeyBinding::make`, `primary`, `alt`, `shift` | Choose a key and the ones held with it. |
