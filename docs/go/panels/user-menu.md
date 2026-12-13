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

Use the account menu for work a team member can start from any page. Shop puts the storefront and help links together and gives admins a separate command to cancel unpaid orders.

## Add links and actions

Each call to `UserMenuItems` adds a group above the theme and language choices. This panel manages one store. The action checks for pending payment and the seven-day cutoff in the update, so an order paid while the confirmation is open stays in the queue.

::include[../../../go/examples/shop/docs/panels/user-menu/admin/panel.go#panels/user-menu/1]{meta='title="admin/panel.go"'}

Set a link's `URL` or `URLFunc`. Add an icon, color, `OpenURLInNewTab` or a `VisibleFor` ability as needed. A missing URL or a repeated action name stops panel registration.

Wrap the command with `action.NewUserMenuAction` and pass it to `navigation.NewActionMenuItem`. Halogen checks `Authorize` to build the menu and again when the user posts to `/admin/user-menu/actions/cancel-unpaid-orders`. A denied request returns `403` before `Handle` runs.

A menu action has no record or resource table for relationship fields, uploads or model uniqueness checks. In a [tenant panel](../tenancy/index.md), restrict any direct query to the selected store. A model query alone sees all stores.

## Offer the panel's languages

Register the messages before offering a second language. The menu lists languages in the order you give, each in its own language, and marks the selected one.

::include[../../../go/examples/shop/docs/panels/user-menu/admin/languages.go#panels/user-menu/2]{meta='title="admin/languages.go"'}

Selecting **Español** sends `PUT /admin/locale`. The browser keeps the choice in the panel's `halogen_locale` cookie and redraws the page with its scroll position and unsaved input. Use `OnLocaleChanged` to save a member's preference and `LocaleFunc` to read it back. With fewer than two locales the menu omits the choice.

## Choose the displayed identity

Use `UserNameFunc` and `UserAvatarFunc` to show a role and a portrait. Return nil for a member without a portrait.

::include[../../../go/examples/shop/docs/panels/user-menu/admin/identity.go#panels/user-menu/3]{meta='title="admin/identity.go"'}

By default Halogen reads `name` and `avatar_url`. The login identifies a user without a name, and initials stand in for a missing image. Check the [content security policy](../deployment/csp.md) if the browser refuses an avatar.

## Place the account controls

The avatar opens the menu at the end of the top bar. Use `UserMenuPosition(schema.UserMenuPositionSidebar)` for the foot of the sidebar. A panel without a top bar uses the sidebar. Top navigation keeps the avatar in the bar.

A registered profile can appear first in the menu. `WithoutUserMenu()` removes the account controls, including the theme, language and logout choices. Provide another way to log out if you remove it.

## Retain the right browser state

Logout ends the session and clears the panel's remembered records and table layouts in browser storage. Saved views stay with the account in the database. The language cookie and the keyboard user's single-key shortcut preference survive logout.

## See also

- How-to: [Configure time zones and formatting](time-zones.md)
- Reference: [Policy methods](../users-and-access/policies.md)
- Testing: [Test authorization](../testing/authorization.md)
