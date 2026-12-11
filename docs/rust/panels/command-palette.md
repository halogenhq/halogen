---
title: "Configure the command palette"
description: Configure record search and palette keys, and let users inspect or disable character shortcuts.
type: how-to
related:
  - resources/global-search
  - actions/key-bindings
  - shared/keyboard-shortcuts
  - panels/navigation
  - forms/field-basics
prerequisites:
  - panels
filament: Global search
---

Let users reach pages, actions and authorized records from the keyboard. Opt resources into [global search](../resources/global-search.md) before configuring its behavior.

## Open the palette

`Cmd+K` / `Ctrl+K` opens the palette, and so does the top bar's search control. Type to narrow the choices and press `Enter` to select one. The palette loads on first use.

| Group | Contents |
|---|---|
| Recent records | Up to five recently opened Edit or View pages |
| Actions | Available create, page and save commands |
| Pages | Dashboard and top-level navigation links |
| Records | Authorized global search results, by resource, then each search provider's results |
| Help | The keyboard shortcut sheet |

Recent records are scoped to the user and tenant and cleared at logout. Disabled commands stay disabled. A command that opens a modal opens it after the palette closes.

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

`KeyBinding::primary` means Cmd on macOS and Ctrl elsewhere. `new` uses a bare key; `alt()` and `shift()` add modifiers. `without_global_search()` removes record search while the palette's pages and actions stay.

Boot rejects an empty binding list and a debounce over five seconds. The panel sends its search configuration when a resource is globally searchable or a [search provider](../resources/global-search.md#search-your-own-sources) is registered; without either, the palette keeps its default opening shortcut and searches nothing.

## Keep results within access

Search needs list access, applies tenant and resource scopes, and checks access to each result's destination. Guests and pages outside a selected tenant get no record search. A search provider decides on its own what each user may find. The palette announces the number of results once a search completes.

Set result limits and searchable columns on each resource. The palette never shows a record that the user's authorized list leaves out.

## Inspect shortcuts

Press `?`, or select **Help**, to open the shortcut sheet. It lists panel, page, form and focused-row keys with the platform's modifier names.

Single-character bindings pause while the user types, and page shortcuts while a dialog is open. Focused controls keep their own keys. Turning off **Single-key shortcuts** in the sheet disables character shortcuts, `?` among them; **Help** still opens the sheet. Modified keys and focused row controls stay available. The preference persists across logins.

Boot rejects duplicate page bindings, reserved palette or sheet bindings, conflicting save keys, bare `Enter`, unsupported combinations and bulk-action bindings.

## See also

- Reference: [Keyboard shortcuts](../../shared/keyboard-shortcuts.md)
- How-to: [Bind keys to actions](../actions/key-bindings.md)
- Testing: [Browser tests](../testing/browser-tests.md)
