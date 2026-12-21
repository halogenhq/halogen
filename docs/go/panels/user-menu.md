---
title: Customize the user menu
description: Group links and actions, offer languages and choose how the signed-in team member appears.
type: how-to
related:
  - panels/languages
  - panels/layout
  - users-and-access/policies
  - testing/authorization
prerequisites:
  - panels
filament: User menu
---

Give users links and actions they can reach from any [panel](index.md) page. Your groups appear above the theme choice, language choices and **Log out**.

## Add links and actions

Add **Storefront** and **Help center** together, then give **Cancel unpaid orders** its own group. Each call to `UserMenuItems` adds one group. The action asks for confirmation, and its update cancels only the orders still pending payment after seven days, so an order paid while the confirmation is open stays in the queue.

::include[../../../go/examples/shop/docs/panels/user-menu/admin/panel.go#panels/user-menu/1]{meta='title="admin/panel.go"'}

Wrap the command with `action.NewPanelAction` and pass it to `navigation.NewActionMenuItem`. Its `Authorize` decides whether the item shows when the menu is built, and again when the user posts to `{panel}/user-menu/actions/cancel-unpaid-orders`. A denial returns `403` before `Handle` runs. A repeated action name stops the panel's registration.

A link of `navigation.NewMenuItem` needs a `URL` or a `URLFunc` at boot. Use `Icon`, `Color`, `OpenURLInNewTab` and `VisibleFor` to control presentation and visibility.

A menu action has no record. Its modal can't use relationship fields, uploads or uniqueness checks, which need a resource. In a [tenant panel](../../users-and-access/tenancy.md), scope the query yourself before changing orders: a model query alone runs across every store.

## Offer the panel's languages

Register the messages before you offer a second language, then list the languages through [`Locales`](languages.md#offer-a-choice-of-languages).

::include[../../../go/examples/shop/docs/panels/user-menu/admin/languages.go#panels/user-menu/2]{meta='title="admin/languages.go"'}

With several locales, **Language** lists each language in its own words and marks the active choice. Each item's `lang` attribute helps screen readers pronounce the name. A single locale hides the group.

A choice sends `PUT {panel}/locale`. The page changes language while keeping the scroll position and unsaved input. The browser remembers the choice in the panel's `halogen_locale` cookie. Use `OnLocaleChanged` to save it with the user's settings, and `LocaleFunc` to read it back.

## Choose the displayed identity

`UserNameFunc` adds the role beside the user's name, and `UserAvatarFunc` points to a PNG named after the user's ID. An avatar function that returns nil shows the user's initials.

::include[../../../go/examples/shop/docs/panels/user-menu/admin/identity.go#panels/user-menu/3]{meta='title="admin/identity.go"'}

By default, the menu reads `name` and `avatar_url` and falls back to the login and initials. Allow the image's origin in the panel's [Content Security Policy](../deployment/csp.md).

## Place the account controls

Users open the menu from the avatar at the end of the top bar. Move it to the sidebar's footer with `UserMenuPosition(schema.UserMenuPositionSidebar)`. Removing the top bar also moves it there. Top navigation keeps it in the bar.

A registered [profile](../../users-and-access/profile.md) comes first in the menu. If you call `WithoutUserMenu`, supply another way to log out. The theme and language controls disappear with the menu.

## Retain the right browser state

Logout ends the session and clears the panel's storage under `halogen:`, including recent records and remembered table layouts. Saved views stay with the account in the database. The browser keeps the language and single-key shortcut preferences.

## See also

- How-to: [Translate a panel](languages.md)
- How-to: [Provide a profile and account page](../../users-and-access/profile.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test account flows](../testing/accounts.md)
