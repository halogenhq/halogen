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

Let users reach pages, records and Create from the keyboard on any page. Opt resources into [global search](../resources/global-search.md) before configuring its behaviour.

## Open the palette

`Cmd+K` / `Ctrl+K` opens the palette, and so does the top bar's search control. Type to narrow the choices and press `Enter` to select one. The palette's code loads on first use.

| Group | Contents |
|---|---|
| Recent records | Up to five recently opened Edit or View pages |
| Actions | Create for each resource the user may create, then the page's actions that declare key bindings, a form's **Save** or **Create** among them |
| Pages | The dashboard and the sidebar's links |
| Records | Authorized global search results, by resource, then each search provider's results |
| Help | The keyboard shortcut sheet |

Typing matches each command's label, and a page's group name, by a fuzzy score. Recent records are scoped to the user and tenant and cleared at logout. Disabled commands stay disabled. A command that opens a modal opens it after the palette closes and has returned the focus.

## Create from any page

The Actions group offers **Create product**, **Create order** and the like for every resource whose policy's `create` allows the user, in the panel's order, whatever page the palette opens on. An order clerk on the customers list starts an order without going through the sidebar. The command opens the resource's create page. A [simple resource](../resources/simple-resources.md) creates in a modal over its list: from another page the command visits the list with the modal open, and on the list itself it opens the modal over the rows, keeping their search, sort and page.

A resource gets no Create command when it can't create on its own: a [nested resource](../resources/nested-resources.md), whose records start under a parent record, a resource declared `without_create_page`, a registration whose configuration creates no records, and a [record store](../resources/record-stores.md) that doesn't create. A member of a cluster and a resource without a sidebar item still get one, since the policy decides. Pages outside a selected tenant offer none.

The panel works the list out with the sidebar, as a `once` prop under the same key: the browser keeps it from page to page, and a change of the user's attributes, such as their role, of the tenant or of the locale sends it again. The list never offers a resource that the create page would refuse, since the page checks the same policy.

## Configure the search

The default debounce is 500 milliseconds. Override it and the opening bindings:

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

`KeyBinding::primary` means Cmd on macOS and Ctrl elsewhere. `new` uses a bare key; `alt()` and `shift()` add modifiers. `without_global_search()` removes record search while the palette's pages, Create commands and actions stay.

The boot check rejects an empty binding list and a debounce over five seconds. The panel sends its search configuration when a resource is globally searchable or a [search provider](../resources/global-search.md#search-your-own-sources) is registered; without either, the palette keeps its default opening shortcut and searches nothing.

## Keep results within access

Search needs list access, applies tenant and resource scopes, and checks access to each result's destination. Guests and pages outside a selected tenant get no record search. A search provider decides on its own what each user may find. The palette announces the number of results once a search completes.

Set result limits and searchable columns on each resource. The palette never shows a record that the user's authorized list leaves out.

## Inspect shortcuts

Press `?`, or select **Help**, to open the shortcut sheet. It lists panel, page, form and focused-row keys with the platform's modifier names.

Single-character bindings pause while the user types, and page shortcuts while a dialog is open. Focused controls keep their own keys. Turning off **Single-key shortcuts** in the sheet turns off character shortcuts, `?` among them; **Help** still opens the sheet. Modified keys and focused row controls stay available. The preference persists across logins.

The boot check rejects duplicate page bindings, reserved palette or sheet bindings, conflicting save keys, bare `Enter`, unsupported combinations and bulk-action bindings, as [Bind keys to actions](../actions/key-bindings.md#what-the-boot-check-refuses) lists.

## See also

- Reference: [Keyboard shortcuts](../../shared/keyboard-shortcuts.md)
- How-to: [Bind keys to actions](../actions/key-bindings.md)
- How-to: [Authorize a resource](../resources/authorization.md)
- Testing: [Browser tests](../testing/browser-tests.md)
