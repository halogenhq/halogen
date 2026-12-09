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

`halogen::RenderHook` names each fixed place of the panel's layout where a component of yours renders, with the props that its `HookComponent` types.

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

[Insert content with render hooks](render-hooks.md) walks through writing the component and its module.

## Places

Each place renders its components in the order the panel added them, after any that the place renders already. The schema names each place in camelCase, as `sidebarNavEnd`.

### The document

These render on every page, the guest pages included.

| Place | Where |
|---|---|
| `HeadEnd` | In the document's `<head>`: the `<meta>`, `<link>` and `<title>` that the component renders |
| `BodyEnd` | At the end of the document's body, such as a support chat |

### The guest pages' forms

These render for guests, on their page alone.

| Place | Where | Page |
|---|---|---|
| `LoginFormBefore` | Above the login form | `AuthLogin` |
| `LoginFormAfter` | Below the login form, such as a link to single sign-on | `AuthLogin` |
| `RequestPasswordResetFormBefore` | Above the form that asks for a password reset link | `AuthRequestPasswordReset` |
| `RequestPasswordResetFormAfter` | Below that form | `AuthRequestPasswordReset` |
| `ResetPasswordFormBefore` | Above the form that sets the replacement password | `AuthResetPassword` |
| `ResetPasswordFormAfter` | Below that form | `AuthResetPassword` |

### The layout

These render in the panel's layout, for users whom the panel lets in. A place appears only while its surrounding part is present: sidebar hooks need a sidebar, top bar hooks need a top bar, and tenant menu hooks need a tenant menu.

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

These render on every page of the layout that has a header: lists, create, edit and View pages, schema pages, custom pages and dashboards.

| Place | Where |
|---|---|
| `PageHeaderHeadingBefore` | Inside the header, after the breadcrumbs and above the heading |
| `PageHeaderHeadingAfter` | Below the heading and its description, such as a banner about the record |
| `PageHeaderActionsBefore` | Before the header's actions |
| `PageHeaderActionsAfter` | After the header's actions |

### Widgets

| Place | Where | Pages |
|---|---|---|
| `PageHeaderWidgetsBefore` | Above the widgets at the top of a page | Lists, edit and View pages, schema pages |
| `PageHeaderWidgetsAfter` | Below those widgets | The same |
| `PageFooterWidgetsBefore` | Above the widgets at the foot of a page | The same |
| `PageFooterWidgetsAfter` | Below those widgets | The same |

They render whether or not the page has widgets, so a component there stands between the header and the page's content.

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

## Who sees a place

| A component | Renders for |
|---|---|
| In the document or a guest page's form, with `props` set once | Guests and the panel's users |
| Anywhere else | The panel's users |
| With `props_using` | The logged-in users, never guests |
| With `visible(ability)` | The users whom the ability allows, never guests |

The props of a component that guests see are public, since every guest's page carries them.

## Narrowing a place

`Panel::render_hook_using::<C>(hook, |hook| ..)` takes a `HookRegistration`:

| Method | Takes | Does |
|---|---|---|
| `props` | `C::Props` | Sets the props once, for every page and user |
| `props_using` | `Fn(User) -> impl Future<Output = laravel::Result<C::Props>>` | Computes props when the renderer requests the optional shared prop `renderHookProps` |
| `visible` | a policy method without a record, such as `OrderPolicy::view_any` | Shows the component only to the users it allows |
| `resource::<R>()` | a resource type | Renders only on `R`'s pages: its list, create, edit and View pages and its related pages. Call again to add a resource |
| `pages` | `PageComponent`s | Renders only on those pages |

`Panel::render_hook::<C>(hook, props)` is `render_hook_using` with `props` alone. `resource` and `pages` together narrow to the pages that both allow.

Resource scopes resolve to the slugs of resources registered on the panel. If none of the named resource types is registered, the list is empty. The renderer treats that as unrestricted. Register every resource you name as a scope; its position in the builder chain doesn't matter.

Use `visible` to control access to the component and its props. Resource and page filters only control where it renders.

A visible hook with computed props requests `renderHookProps` through `WhenVisible`. The server then computes all hooks' `props_using` allowed by `visible`, even those excluded by the page or resource filters.

## Page components

`pages([..])` takes `halogen::schema::PageComponent`, the name of each page that the panel renders:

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

## What the boot checks

The panel fails to boot when a hook's component:

- has an empty `COMPONENT`: "the render hook `sidebarNavEnd`'s `COMPONENT` is empty: give it the name that the asset module registers";
- has no props: "the render hook `sidebarNavEnd`'s `StockAlertsNotice` has no props: give them with `props(..)` or `props_using(..)`";
- has props that don't serialize to JSON;
- has no matching asset module: the panel's modules must list an application's hook, and a plugin's own modules must list its hooks, for the panel's renderer or as custom elements.

## See also

- How-to: [Insert content with render hooks](render-hooks.md)
- Reference: [Asset modules](asset-modules.md)
- Reference: [`Plugin`](plugin-reference.md)
- Reference: [docs.rs: `RenderHook`](https://docs.rs/halogen/latest/halogen/enum.RenderHook.html)
