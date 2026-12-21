---
title: "Configure the command palette"
description: Configure record search and palette keys, see what Create offers from any page, and let users inspect or turn off character shortcuts.
type: how-to
related:
  - resources/global-search
  - actions/key-bindings
  - shared/keyboard-shortcuts
  - panels/navigation
  - resources/authorization
prerequisites:
  - panels
filament: Global search
---

Let a clerk start an order from the customer list or find a product without leaving the keyboard. To include records, enable [global search](../../resources/global-search.md) on the resources users should find, with each resource's `GloballySearchableAttributes`.

## Open the palette

Press `Cmd+K` / `Ctrl+K` or use the top bar's search control. The palette loads on first use. Type part of a label or a page's group name to narrow the choices. Press `Enter` to select one.

| Group | Choices |
|---|---|
| Recent records | Up to five recent Edit or View pages |
| Actions | Create commands, then page actions with key bindings, including a form's **Save** or **Create** |
| Pages | The dashboard and sidebar links |
| Records | Global search results by resource, followed by search provider results |
| Help | The keyboard shortcut sheet |

The browser keeps recent records separate by user and tenant and clears them at logout. Disabled commands stay disabled. If a command opens a modal, the palette closes and restores focus first.

## Create from any page

**Create order** opens the order form directly. The palette lists resources in panel order and checks each resource's `Create` policy. Cluster members and resources hidden from navigation can still appear.

For a [simple resource](../../resources/pages.md#simple-resources), the command visits the list with its create modal open. If you're already on that list, opening the modal preserves the search, sort and page.

[Nested resources](../../resources/relation-managers.md#nested-resources) need a parent first, so the palette skips them. It skips a resource declared `WithoutCreatePage` too, as a [record store](../../resources/record-stores.md) that creates nothing is.

The browser reuses the commands with the sidebar through an Inertia `once` prop. A change to the user's attributes, tenant or locale refreshes both. The create page checks the policy again.

## Configure the search

Keep `mod+k` and add `/` as a second shortcut. This panel waits 300 milliseconds after typing, in place of the default 500.

::include[../../../go/examples/shop/docs/panels/command-palette/admin/panel.go#panels/command-palette/1]{meta='title="admin/panel.go"'}

Each binding is one string: `mod+k` means Cmd on macOS and Ctrl elsewhere, `/` is a bare key, and `alt+` and `shift+` add modifiers. The boot refuses an empty list and a delay over five seconds:

```text
halogen: the admin panel's global search needs a key binding that opens the palette: give GlobalSearchKeyBindings one, such as mod+k
halogen: the admin panel: GlobalSearchDebounce must be between zero and five seconds
```

The panel sends those settings only when a resource supports search or you register a [search provider](../../resources/global-search.md#search-your-own-sources) with `GlobalSearchProviders`. Otherwise the default shortcut still opens the palette. `WithoutGlobalSearch` removes record search and keeps pages and actions available. `WithoutSplitGlobalSearchTerms` matches the whole phrase in place of each word.

## Keep results within access

Set searchable columns and result limits per resource, with `GloballySearchableAttributes` and `GlobalSearchResultsLimit`. Halogen checks list access, applies tenant and resource scopes and checks access to each destination. Guests and users outside a selected tenant get no record search. Each provider controls access to its own results. The palette announces the count when the search finishes.

## Inspect shortcuts

Press `?` or choose **Help** to see panel, page, form and focused-row shortcuts with the platform's modifier names.

Character shortcuts pause while users type. Page bindings pause while a dialog is open. Focused controls keep their own keys. Turning off **Single-key shortcuts** also disables `?`. Users can still open **Help** and use modified keys. The browser keeps the preference across logins.

The [binding checks](../actions/key-bindings.md#what-the-boot-check-refuses) reject duplicate page shortcuts, the panel's own keys, bare `Enter` and bulk-action bindings.

## See also

- Reference: [Keyboard shortcuts](../../shared/keyboard-shortcuts.md)
- How-to: [Bind keys to actions](../actions/key-bindings.md)
- How-to: [Authorize a resource](../resources/authorization.md)
- Testing: [Test in a browser](../testing/browser-tests.md)
