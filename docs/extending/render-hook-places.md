---
title: Render hook places
description: Every RenderHook place of the panel's layout, the pages it appears on, who sees it, and how to narrow it to resources and pages.
type: reference
related:
  - extending/render-hooks
  - extending/asset-modules
  - extending/plugin-reference
prerequisites:
  - extending/render-hooks
filament: PanelsRenderHook
---

`RenderHook` identifies a layout position that hosts components implementing `HookComponent`.

## Places

Hooks render registrations in insertion order. Their JSON names are camelCase, such as `sidebarNavEnd`.

### The document

Document hooks appear on authenticated and guest pages.

| Place | Where |
|---|---|
| `HeadEnd` | In the document's `<head>`: the `<meta>`, `<link>` and `<title>` that the component renders |
| `BodyEnd` | At the end of the document's body, such as a support chat |

### The guest pages' forms

Each pair surrounds the form on its named page.

| Place | Where | Page |
|---|---|---|
| `LoginFormBefore` | Above the login form | `AuthLogin` |
| `LoginFormAfter` | Below the login form, such as a link to single sign-on | `AuthLogin` |
| `RequestPasswordResetFormBefore` | Above the form that asks for a password reset link | `AuthRequestPasswordReset` |
| `RequestPasswordResetFormAfter` | Below that form | `AuthRequestPasswordReset` |
| `ResetPasswordFormBefore` | Above the form that sets the replacement password | `AuthResetPassword` |
| `ResetPasswordFormAfter` | Below that form | `AuthResetPassword` |

### The layout

These places require the surrounding layout part: sidebar hooks need a sidebar, top-bar hooks need a top bar, and tenant-menu hooks need a tenant menu.

| Place | Where |
|---|---|
| `SidebarNavStart` | At the start of the sidebar's navigation |
| `SidebarNavEnd` | At the end of the sidebar's navigation |
| `UserMenuBefore` | Above the user menu, at the foot of the sidebar |
| `UserMenuAfter` | Below the user menu |
| `TenantMenuBefore` | Before the tenant menu, at the top of the sidebar of a panel with [tenants](../panels/tenancy.md) |
| `TenantMenuAfter` | After the tenant menu |
| `TopbarStart` | At the start of the bar above each page, before its breadcrumbs |
| `TopbarEnd` | At the end of that bar, after its search and its bell |
| `GlobalSearchBefore` | Before the top bar's [global search](../resources/global-search.md) |
| `GlobalSearchAfter` | After the global search |
| `ContentBefore` | Above each page's heading |
| `ContentAfter` | Below each page's content |

### A page's header

Pages with headers include resource lists and record pages, schema pages, custom pages and dashboards.

| Place | Where |
|---|---|
| `PageHeaderHeadingBefore` | Inside the header, after the breadcrumbs and above the heading |
| `PageHeaderHeadingAfter` | Below the heading and its description, such as a banner about the record |
| `PageHeaderActionsBefore` | Before the header's actions |
| `PageHeaderActionsAfter` | After the header's actions |

### Widgets

Widget hooks surround the page's widget regions even when those regions contain no widgets.

| Place | Where | Pages |
|---|---|---|
| `PageHeaderWidgetsBefore` | Above the widgets at the top of a page | Lists, edit and View pages, schema pages |
| `PageHeaderWidgetsAfter` | Below those widgets | The same |
| `PageFooterWidgetsBefore` | Above the widgets at the foot of a page | The same |
| `PageFooterWidgetsAfter` | Below those widgets | The same |

### Lists and records

| Place | Where | Pages |
|---|---|---|
| `ListRecordsTabsStart` | At the start of a list's [tabs](../tables/tabs.md) | `ResourcesIndex`, `ActivityIndex` |
| `ListRecordsTabsEnd` | At the end of a list's tabs | The same |
| `ListRecordsTableBefore` | Above a list's table | `ResourcesIndex` |
| `ListRecordsTableAfter` | Below a list's table | `ResourcesIndex` |
| `RelationManagerBefore` | Above the [relation managers](../resources/relation-managers.md) of a record's page | `ResourcesEdit`, `ResourcesView` |
| `RelationManagerAfter` | Below the relation managers | The same |
| `SubNavigationBefore` | Before the sub-navigation of a record's or a cluster's pages | Pages with a [sub-navigation](../panels/navigation.md) |
| `SubNavigationAfter` | After the sub-navigation | The same |

## Registering a component

For example, mount a support component at the end of the body:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# mod components {
#     #[derive(serde::Serialize, halogen::TS)]
#     #[ts(crate = "halogen::ts_rs")]
#     pub struct SupportChatProps {
#         pub team: String,
#     }
#     pub struct SupportChat;
#     impl halogen::HookComponent for SupportChat {
#         const COMPONENT: &'static str = "SupportChat";
#         type Props = SupportChatProps;
#     }
# }
use halogen::{AssetModule, CustomElements, Panel, RenderHook};
use halogen_react::React;

use crate::components::{SupportChat, SupportChatProps};
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .render_hook::<SupportChat>(
            RenderHook::BodyEnd,
            SupportChatProps {
                team: "shop".into(),
            },
        )
        .asset_module(
            AssetModule::new::<CustomElements>("/halogen/elements.js")
                .components(["SupportChat"]),
        )
}
# fn main() {}
```

The name in the module's manifest must match the component's `COMPONENT`. [Insert content with render hooks](render-hooks.md) covers its implementation.

## Who sees a place

| A component | Renders for |
|---|---|
| In the document or a guest page's form, with `props` set once | Guests and the panel's users |
| Anywhere else | The panel's users |
| With `props_using` | The logged-in users, never guests |
| With `visible(ability)` | The users whom the ability allows, never guests |

Fixed props sent to guests are public page data. A visibility ability checks access before either the component or its computed props are included.

## Narrowing a place

`render_hook_using::<C>` configures a `HookRegistration`:

| Method | Takes | Does |
|---|---|---|
| `props` | `C::Props` | Sets the props once, for every page and user |
| `props_using` | `Fn(User) -> impl Future<Output = laravel::Result<C::Props>>` | Computes props when the renderer requests the optional shared prop `renderHookProps` |
| `visible` | a policy method without a record, such as `OrderPolicy::view_any` | Shows the component only to the users it allows |
| `resource::<R>()` | a resource type | Renders only on `R`'s pages: its list, create, edit and View pages and its related pages. Call again to add a resource |
| `pages` | `PageComponent`s | Renders only on those pages |

`render_hook::<C>(place, props)` is the fixed-props shorthand. Repeated resource scopes form a set of allowed resources; page scopes form a set of allowed page components. When both sets are populated, a page must match both.

Resource scopes resolve to slugs from the panel's registered resources. If none resolves, the serialized filter is empty and the renderer treats it as unrestricted. Register each scoped resource on the panel; builder order doesn't affect resolution.

Use `visible` for access control. Resource and page scopes filter rendering in the browser. When a visible computed hook requests `renderHookProps`, the server computes every hook allowed by its visibility check, regardless of those rendering filters.

## Page components

The `pages` filter accepts `halogen::schema::PageComponent`:

| Variant | Page |
|---|---|
| `AuthLogin` | The login form |
| `AuthRequestPasswordReset` | The form that asks for a password reset link |
| `AuthResetPassword` | The form that sets the replacement password |
| `AuthRegister` | The sign-up form |
| `AuthEmailVerificationPrompt` | The prompt to verify an email address |
| `AuthMultiFactorChallenge` | The second step of a login |
| `AuthSetUpRequiredMultiFactorAuthentication` | The page where a user sets up a required second factor |
| `AuthConfirmPassword` | The page where a user confirms it's them |
| `Dashboard` | The home page and other dashboards |
| `Error` | The page of a visit that failed |
| `PagesShow` | A schema page |
| `ResourcesIndex` | A resource's list |
| `ResourcesCreate` | A resource's create page |
| `ResourcesEdit` | A record's edit page |
| `ResourcesView` | A record's View page |
| `ResourcesRelated` | A record's page of related records |
| `ActivityIndex` | The panel's activity log |
| `OAuthAuthorize` | The MCP client consent page |

## What the boot checks

A registration fails the panel's checks if `COMPONENT` is empty, fixed props fail JSON serialization, or neither `props` nor `props_using` supplies data. The empty-name error is:

```text
the render hook `sidebarNavEnd`'s `COMPONENT` is empty: give it the name that the asset module registers
```

A missing props registration reports:

```text
the render hook `sidebarNavEnd`'s `StockAlertsNotice` has no props: give them with `props(..)` or `props_using(..)`
```

The component also needs a manifest entry in a module for the panel's renderer or custom elements. An application's hook can use any compatible panel module; a plugin's hook needs one of that plugin's modules.

## See also

- How-to: [Insert content with render hooks](render-hooks.md)
- Reference: [Asset modules](asset-modules.md)
- Reference: [`Plugin`](plugin-reference.md)
- Reference: [docs.rs: `RenderHook`](https://docs.rs/halogen/latest/halogen/enum.RenderHook.html)
