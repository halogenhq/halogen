---
title: Panels
description: A panel is a service provider that serves one admin app under one path, with its pages, navigation, brand, access rule and boot check.
type: concept
related:
  - panels/navigation
  - panels/branding
  - panels/schema-pages
  - panels/multiple-panels
  - core-concepts/request-lifecycle
prerequisites:
  - core-concepts
filament: Panel configuration
---

A panel is the admin app your team logs into. It is a Laravel for Rust service provider that registers resources, pages, account routes and assets under one path. Its builder selects the access rule, renderer, navigation and appearance.

## A panel in code

Shop's panel registers its catalog and sales resources, dashboard and brand:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::form::FormDefaults;
use halogen::{Colors, Icon, NavigationGroup, Panel};
use halogen_react::React;

use crate::admin::{dashboard, resources};
use crate::models::User;
use crate::policies::AdminPolicy;

/// A group of the sidebar, which each resource joins by value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::HasLabel)]
pub enum Department {
    Sales,
    Catalog,
}

/// The shop's panel at `/admin`, where the team ships the orders and keeps the catalog.
pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .brand_logo("/logo.svg")
        .dark_mode_brand_logo("/logo-dark.svg")
        .brand_logo_height("1.75rem")
        .favicon("/favicon.svg")
        .colors(Colors::new().primary("#3654d5"))
        .navigation_groups([
            NavigationGroup::new(Department::Sales).icon(Icon::ShoppingCart),
            NavigationGroup::new(Department::Catalog).icon(Icon::Store),
        ])
        // Orders are placed and shipped to the minute.
        .form_defaults(FormDefaults::new().without_seconds())
        .dashboard::<dashboard::ShopDashboard>()
        .resource::<resources::OrderResource>()
        .resource::<resources::CustomerResource>()
        .resource::<resources::ProductResource>()
        .resource::<resources::CategoryResource>()
}
# fn main() {}
```

Register it in `src/app.rs` with `providers.add(admin::panel())`. `halogen:install` writes that registration.

## How a panel works

```text
Request → panel middleware → panel access → page policy → props → renderer
```

`Panel<User>` identifies the user model and defaults to the `Admin` panel identity. Resources, dashboards and the renderer are registered by type. Typed resource URLs follow the configured path; [Resources](../resources/index.md) explains their pages.

The access rule runs on each request. Each destination then enforces its own authorization. [Decide who may use a panel](../users-and-access/panel-access.md) describes entry rules; [How a panel handles a request](../core-concepts/request-lifecycle.md) follows the middleware and response.

Resources provide record pages. [Dashboards and widgets](../dashboards-and-widgets/index.md) provide summaries, while schema and custom pages serve other tasks. The [profile](../users-and-access/profile.md) belongs to the user's account.

## The panel's options

Builder calls configure these areas on the same panel. The guides below cover page registration, navigation, appearance, request handling and tenancy. Other sections cover [accounts](../users-and-access/index.md), [notifications](../notifications/database.md), [realtime](../realtime-and-collaboration/index.md), [saved views](../tables/saved-views.md) and [activity logs](../realtime-and-collaboration/activity-log.md).

The panel also connects [discussions](../realtime-and-collaboration/discussions.md), an [MCP server](../ai-and-apis/mcp-server.md), an [HTTP API](../ai-and-apis/http-api.md) and the [assistant](../ai-and-apis/assistant.md). [Extensions](../extending/index.md) add modules, plugins and routes. [Deployment](../production/deployment.md) covers operational settings.

Boot checks validate registrations before requests are served. [Boot checks and errors](../reference/boot-errors.md) lists failures; [`Panel` on docs.rs](https://docs.rs/halogen/latest/halogen/struct.Panel.html) lists every method and signature.

## Guides

- [Build a page from fields, tables and widgets](schema-pages.md)
- [Build a page with your own components](custom-pages.md)
- [Organize the navigation](navigation.md)
- [Group resources in a cluster](clusters.md)
- [Customize the user menu](user-menu.md)
- [Brand a panel](branding.md)
- [Set the layout](layout.md)
- [Command palette and keyboard shortcuts](command-palette.md)
- [Error pages and breadcrumbs](errors-and-breadcrumbs.md)
- [Translate a panel](languages.md)
- [Time zones and formatting](time-zones.md)
- [Add middleware and change requests](middleware.md)
- [Run several panels](multiple-panels.md)
- [Multi-tenancy](tenancy.md)
- [Tenant switching, registration and profile](tenant-pages.md)
- [Serve tenants on their own domains](tenant-domains.md)
- [Require a subscription](tenant-billing.md)

## Reference

- [Colors](colors.md)
- [Icons](icons.md)
- [Accessibility](accessibility.md)
