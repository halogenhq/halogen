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

Let a clerk start an order from the customer list or find a product without leaving the keyboard. To include records, enable [global search](../../resources/global-search.md) on the resources users should find.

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

**Create order** opens the order form directly. The palette lists resources in panel order and checks each resource's `create` policy. Cluster members and resources hidden from navigation can still appear.

For a [simple resource](../../resources/pages.md#simple-resources), the command visits the list with its create modal open. If you're already on that list, opening the modal preserves the search, sort and page.

[Nested resources](../../resources/relation-managers.md#nested-resources) need a parent first. The palette also skips resources with `without_create_page`, registrations that disable creation and [record stores](../../resources/record-stores.md) without create support. A tenant panel offers no Create commands outside a selected tenant.

The browser reuses the commands with the sidebar through an Inertia `once` prop. A change to the user's attributes, tenant or locale refreshes both. The create page checks the policy again.

## Configure the search

Keep the primary K binding and add `/` as a second shortcut. This `panel()` uses `Duration::from_millis(300)` to reduce the wait after typing from 500 to 300 milliseconds. Add both calls to your panel alongside its renderer and searchable resources.

::include[../../../rust/examples/shop/docs/panels/src/command_palette.rs#panels/command-palette/1]{meta='title="src/admin/mod.rs"'}

`KeyBinding::primary` uses Cmd on macOS and Ctrl elsewhere. A bare binding takes a key alone. Add modifiers with `alt()` or `shift()`. An empty list or a delay over five seconds fails boot.

The panel sends those settings only when a resource supports search or you register a [search provider](../../resources/global-search.md#search-your-own-sources). Otherwise the default shortcut still opens the palette. `without_global_search()` removes record search and keeps pages and actions available.

## Keep results within access

Set searchable columns and result limits per resource. Halogen checks list access, applies tenant and resource scopes and checks access to each destination. Guests and users outside a selected tenant get no record search. Each provider controls access to its own results. The palette announces the count when the search finishes.

## Inspect shortcuts

Press `?` or choose **Help** to see panel, page, form and focused-row shortcuts with the platform's modifier names.

Character shortcuts pause while users type. Page bindings pause while a dialog is open. Focused controls keep their own keys. Turning off **Single-key shortcuts** also disables `?`. Users can still open **Help** and use modified keys. The browser keeps the preference across logins.

The [binding checks](../actions/key-bindings.md#what-the-boot-check-refuses) reject duplicate page shortcuts, reserved keys, conflicting save keys, bare `Enter`, unsupported combinations and bulk-action bindings.

## See also

- **Reference** [Keyboard shortcuts](../../shared/keyboard-shortcuts.md)
- **How-to** [Bind keys to actions](../actions/key-bindings.md)
- **How-to** [Authorize a resource](../resources/authorization.md)
- **Testing** [Browser tests](../testing/browser-tests.md)
