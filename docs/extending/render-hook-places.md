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

A render hook place is a position in the panel's layout where your components render. `RenderHook` names each place, and a component that implements `HookComponent` fills it.

## Places

A place renders its components in the order you register them. On the wire a place's name is camelCase, such as `sidebarNavEnd`.

### The document

The document's places appear on the panel's pages and on its guest pages.

| Place | Where |
|---|---|
| `HeadEnd` | In the document's `<head>`: the `<meta>`, `<link>` and `<title>` that the component renders |
| `BodyEnd` | At the end of the document's body, such as a support chat |

### The guest pages' forms

Each pair surrounds the form of the page it names.

| Place | Where | Page |
|---|---|---|
| `LoginFormBefore` | Above the login form | `AuthLogin` |
| `LoginFormAfter` | Below the login form, such as a link to single sign-on | `AuthLogin` |
| `RequestPasswordResetFormBefore` | Above the form that asks for a password reset link | `AuthRequestPasswordReset` |
| `RequestPasswordResetFormAfter` | Below that form | `AuthRequestPasswordReset` |
| `ResetPasswordFormBefore` | Above the form that sets the replacement password | `AuthResetPassword` |
| `ResetPasswordFormAfter` | Below that form | `AuthResetPassword` |

### The layout

A layout place shows where its part of the layout does: the sidebar's places need a sidebar, the top bar's a top bar and the tenant menu's a tenant menu.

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

Resource lists, record pages, schema pages, custom pages and dashboards have a header.

| Place | Where |
|---|---|
| `PageHeaderHeadingBefore` | Inside the header, after the breadcrumbs and above the heading |
| `PageHeaderHeadingAfter` | Below the heading and its description, such as a banner about the record |
| `PageHeaderActionsBefore` | Before the header's actions |
| `PageHeaderActionsAfter` | After the header's actions |

### Widgets

The widget places surround a page's widget regions, also when a region holds no widget.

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

For example, a support chat mounts at the end of the body:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# mod components {
#     #[derive(serde::Serialize)]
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

The name in the asset module's manifest is the component's `COMPONENT`. [Insert content with render hooks](render-hooks.md) shows how to write the component itself.

## Who sees a place

| A component | Renders for |
|---|---|
| In the document or a guest page's form, with `props` set once | Guests and the panel's users |
| Anywhere else | The panel's users |
| With `props_with` | The signed-in users, never guests |
| With `visible(ability)` | The users whom the ability allows, never guests |

Props that a guest page carries are public data of that page. A visibility ability is checked before the component or its computed props reach the page.

## Narrowing a place

`render_hook_with::<C>` configures a `HookRegistration`:

| Method | Takes | Does |
|---|---|---|
| `props` | `C::Props` | Sets the props once, for every page and user |
| `props_with` | `Fn(User) -> impl Future<Output = laravel::Result<C::Props>>` | Computes the props when the renderer asks for the optional shared prop `renderHookProps` |
| `visible` | a policy method without a record, such as `OrderPolicy::view_any` | Shows the component only to the users it allows |
| `resource::<R>()` | a resource type | Renders only on `R`'s pages: its list, create, edit and View pages and its related pages. Call it again to add a resource |
| `pages` | `PageComponent`s | Renders only on those pages |

`render_hook::<C>(place, props)` is the shorthand for fixed props. Resource scopes add up to a set of resources and page scopes to a set of pages; with both, a page renders the component when it belongs to both sets.

A resource scope resolves to the slug of a resource that the panel registers. When none resolves, the filter on the wire is empty and the renderer shows the component everywhere, so register each scoped resource on the panel. The order of the builder's calls doesn't matter.

Use `visible` for access. Resource and page scopes only filter what the browser draws: when a page asks for `renderHookProps`, the server computes the props of every component that its visibility allows, whatever those filters say.

## Page components

The `pages` filter takes `halogen::schema::PageComponent`, whose variants name the built-in pages:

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
| `OauthAuthorize` | The consent page of an MCP client |

## What the boot checks

A registration fails the panel's boot when its `COMPONENT` is empty, when its fixed props don't serialize to JSON, or when neither `props` nor `props_with` gives it props. An empty name reports:

```text
the render hook `sidebarNavEnd`'s `COMPONENT` is empty: give it the name that the asset module registers
```

Missing props report:

```text
the render hook `sidebarNavEnd`'s `StockAlertsNotice` has no props: give them with `props(..)` or `props_with(..)`
```

The component also needs an entry in the manifest of an asset module for the panel's renderer or for custom elements. An application's component may come from any of the panel's modules; a plugin's comes from one of that plugin's modules.

## See also

- How-to: [Insert content with render hooks](render-hooks.md)
- Reference: [Asset modules](asset-modules.md)
- Reference: [`Plugin`](plugin-reference.md)
- Reference: [docs.rs: `RenderHook`](https://docs.rs/halogen/latest/halogen/enum.RenderHook.html)
