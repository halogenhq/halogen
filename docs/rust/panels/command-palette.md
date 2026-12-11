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

`Cmd+K` / `Ctrl+K` opens the palette; the top-bar search control opens it too. Type to narrow choices and press `Enter` to select one. It loads on first use.

| Group | Contents |
|---|---|
| Recent records | Up to five recently opened Edit or View pages |
| Actions | Available create, page and save commands |
| Pages | Dashboard and top-level navigation links |
| Records | Authorized global-search results by resource |
| Help | The keyboard shortcut sheet |

Recent records are scoped to the user and tenant and cleared at logout. Disabled commands remain disabled. A modal command opens its modal after the palette closes.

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

`KeyBinding::primary` means Cmd on macOS and Ctrl elsewhere. `new` uses a bare key; `alt()` and `shift()` add modifiers. `without_global_search()` removes record search while the palette's pages and actions remain.

Boot rejects an empty binding list and a debounce over five seconds. Search configuration is sent when the panel has a globally searchable resource; without record search the palette uses its default opening shortcut.

## Keep results within access

Search requires list access, applies tenant and resource scopes, and checks access to each result's destination. Guests and pages outside a selected tenant get no record search. A result count is announced after a search completes.

Scope result limits and searchable columns on each resource. The palette doesn't grant access to records absent from an authorized list.

## Inspect shortcuts

Press `?`, or select **Help**, to open the shortcut sheet. It lists panel, page, form and focused-row keys using the platform's modifier names.

Single-character bindings pause while typing. Page shortcuts pause while a dialog is open. Focused controls retain their own keys. Turn off **Single-key shortcuts** in the sheet to disable character shortcuts, including `?`; **Help** still opens the sheet. Modified keys and focused row controls remain available. The preference persists across logins.

Boot rejects duplicate page bindings, reserved palette or sheet bindings, conflicting save keys, bare `Enter`, unsupported combinations and bulk-action bindings.


## See also

- Reference: [Keyboard shortcuts](../../shared/keyboard-shortcuts.md)
- How-to: [Bind keys to actions](../actions/key-bindings.md)
- Testing: [Browser tests](../testing/browser-tests.md)
