---
title: "Customize the user menu"
description: Add account-wide links and authorized actions to the user menu, offer the panel's languages, and choose its name, avatar and placement.
type: how-to
related:
  - users-and-access/profile
  - panels/languages
  - panels/navigation
  - actions/placing-actions
  - panels/branding
prerequisites:
  - panels
filament: User menu
---

Give users links and actions they can reach from any [panel](index.md) page. Your groups appear above the theme choice, language choices and **Log out**.

## Add links and actions

Add **Storefront** and **Help center** together, then give **Cancel unpaid orders** its own group. Keep your panel's renderer alongside these `user_menu_items` calls.

The same module defines `CancelUnpaidOrders` and implements `PanelAction<User>`. It takes no input. Its definition asks for confirmation before the handler cancels pending orders placed more than seven days ago.

::include[../../../rust/examples/shop/docs/panels/src/user_menu.rs#panels/user-menu/1]{meta='title="src/admin/mod.rs"'}

The handler returns the count in a success message. `authorize` checks for an admin when building the menu and again on submission. A denial returns `403` before `handle` runs. The action posts to `{panel}/user-menu/actions/cancel-unpaid-orders`. Duplicate action IDs fail boot.

Links require a URL at boot. Use `icon`, `color`, `open_url_in_new_tab` and `visible_for` to control presentation and visibility.

A menu action has no record. Its modal can't use resource-dependent relationship fields, uploads or uniqueness checks. In a tenant panel, scope the query yourself before changing orders. The `Order::query()` in this example runs across the store.

## Offer the panel's languages

Register a Spanish translation for `resources.created` and offer English and Spanish through [`Panel::locales`](languages.md#offer-a-choice-of-languages).

::include[../../../rust/examples/shop/docs/panels/src/user_menu.rs#panels/user-menu/2]{meta='title="src/admin/mod.rs"'}

With multiple locales, **Language** lists each language in its own words and marks the active choice. Each item's `lang` attribute helps screen readers pronounce the name. A single locale hides the group.

A choice sends `PUT {panel}/locale`. The page changes language while keeping the scroll position and unsaved input. The browser remembers the choice. Use `on_locale_changed` to save it with the user's settings.

## Choose the displayed identity

Import `HasLabel` to include the role label beside the user's name. Both callbacks take `&User`. The first returns a `String`. The second returns an `Option<String>` pointing to a PNG named after the user ID.

::include[../../../rust/examples/shop/docs/panels/src/user_menu.rs#panels/user-menu/3]{meta='title="src/admin/mod.rs"'}

By default, the menu reads `name` and `avatar_url` and falls back to the login and initials. Allow the image origin in the panel's [Content Security Policy](../deployment/csp.md).

## Place the account controls

Users open the menu from the avatar at the end of the top bar. Move it to the sidebar footer with `user_menu_position(UserMenuPosition::Sidebar)`. Removing the top bar also moves it there. Top navigation keeps it in the bar.

A registered profile appears when the page context permits it. If you call `without_user_menu()`, supply another way to log out. The theme and language controls disappear with the menu.

## Retain the right browser state

Logout ends the session and clears panel storage under `halogen:`, including recent records and remembered table layouts. Saved views stay with the account in the database. The browser retains the language and single-key shortcut preferences.

## See also

- **How-to** [Translate a panel](languages.md)
- **How-to** [Provide a profile and account page](../../users-and-access/profile.md)
- **Explanation** [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- **Testing** [Test account flows](../testing/accounts.md)
