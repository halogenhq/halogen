---
title: "Panels"
description: Choose a panel’s access rule, renderer, routes and navigation, then configure the area your team uses.
type: explanation
related:
  - panels/navigation
  - panels/branding
  - pages/schema-pages
  - panels/multiple-panels
  - concepts/request-lifecycle
prerequisites:
  - concepts
filament: Panel configuration
---

A panel gives a team one application area with its own entry rule, pages and navigation. It registers as a Laravel for Rust service provider, so application boot checks the panel before serving its routes.

Choose the audience first: one panel can serve a whole store, while separate panels can give catalog staff and packers different entry points. A tenant-aware panel additionally selects the store within that area.

## The panel declaration

Shop registers its resources, dashboard and appearance through one builder:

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

Add the returned provider with `providers.add(admin::panel())` in `src/app.rs`. `Panel<User>` uses the `Admin` identity and `/admin` path. The renderer supplies the page components; resource and page declarations supply their data.

## Why it works this way

Like Filament, Halogen groups access, navigation and appearance in a panel. A Rust panel also carries its user and identity types. Resources can be reused across panels while each panel registers its own handlers and policies still govern each destination.

An item missing from navigation doesn't revoke access. The request checks panel admission, then the destination's authorization. Read [How a panel handles a request](../concepts/request-lifecycle.md) before adding middleware.

## Guides

- [Add panel middleware](middleware.md)
- [Run several panels](multiple-panels.md)
- [Organize the navigation](navigation.md)
- [Group resources in a cluster](clusters.md)
- [Customize the user menu](user-menu.md)
- [Brand a panel](branding.md)
- [Set content widths and navigation layout](layout.md)
- [Configure the command palette](command-palette.md)
- [Customize failed-request feedback](errors.md)
- [Configure breadcrumbs](breadcrumbs.md)
- [Translate a panel](languages.md)
- [Configure time zones and formatting](time-zones.md)

## Reference

- [Panel configuration](configuration.md)
- [Colors](colors.md)
- [Icons](icons.md)


## See also

- Explanation: [Page kinds](../pages/index.md)
- How-to: [Decide who may use a panel](../users-and-access/panel-access.md)
- Testing: [Smoke tests](../testing/smoke-tests.md)
