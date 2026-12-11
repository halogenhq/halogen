---
title: Run several panels
description: Serve several audiences with typed panels, separate paths and domains, and shared resources, pages and actions.
type: how-to
related:
  - tenancy
  - actions/placing-actions
  - pages/custom-pages
  - testing/pages-and-widgets
  - users-and-access/panel-access
prerequisites:
  - panels
filament: Panel
---

Serve another audience through a panel with its own identity, routes and configuration over shared resources.

Before you start: read [Panels](index.md) and register the application's first panel.

## Add a panel

Declare a `PanelId` type and select it immediately after `Panel::new`:

```rust,standalone_crate {title="src/warehouse/mod.rs"}
# use app::*;
use halogen::{Panel, PanelId, ResourcePage};
use halogen_react::React;
use laravel::auth::policy;

use crate::admin::resources::{CustomerResource, OrderResource};
use crate::models::User;

/// The warehouse's panel, where the team packs and ships the orders.
pub struct Warehouse;

impl PanelId for Warehouse {
    const ID: &'static str = "warehouse";
}

/// Who may open the warehouse's panel.
pub struct WarehousePolicy;

#[policy]
impl WarehousePolicy {
    /// The whole team packs orders, admins and staff alike.
    pub fn view_panel(_user: &User) -> bool {
        true
    }
}

pub fn panel() -> Panel<User, Warehouse> {
    Panel::new(WarehousePolicy::view_panel)
        .id::<Warehouse>()
        .path("/warehouse")
        .renderer::<React>()
        .top_navigation()
        .home_url_with(|_user: &User| {
            OrderResource::url_in::<Warehouse>(ResourcePage::Index)
        })
        .resource::<OrderResource>()
        .resource::<CustomerResource>()
}
# fn main() {}
```

The warehouse mounts at `/warehouse` and reuses the orders and customers [resources](../resources/index.md), including their policies, forms, tables and queries. Register both panels in `src/app.rs` through `providers.add(admin::panel())` and `providers.add(warehouse::panel())`.

`Panel::new` starts with `halogen::Admin`, whose ID is `admin`. Calling `.id::<Warehouse>()` produces `Panel<User, Warehouse>`. Pages, login pages, plugins and boot callbacks bind to the identity active when added. Calling `id` after those registrations fails boot:

```text
`.id::<Warehouse>()` comes right after `Panel::new`, but its plugins came before it, bound to the panel `admin`: call `.id` first
```

The example's [top navigation](navigation.md) suits the smaller panel. `home_url_with` sends its root and brand link to Orders. Reusing the resource doesn't narrow the list to open orders; express that requirement in its query. Registering Customers makes its scoped, authorized records available to the order form.

## Generate a panel

```shell
laravel make:halogen-panel Warehouse
```

The generator writes the identity and panel in `src/warehouse/mod.rs`, declares the module and registers its provider. It selects the renderer configured by `HalogenServiceProvider`, starts with `AdminPolicy::view_panel` and registers no resources.

Generate pages for it with `laravel make:halogen-page PackingSlip --panel Warehouse`. They go in `src/warehouse/pages/`; see [Build a page from fields, tables and widgets](../pages/schema-pages.md).

## Link between panels

Name the destination identity with `url_in::<Warehouse>`:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# mod warehouse {
#     pub struct Warehouse;
#     impl halogen::PanelId for Warehouse {
#         const ID: &'static str = "warehouse";
#     }
# }
use halogen::{Icon, NavigationItem, Panel, ResourcePage};
use halogen_react::React;

use crate::admin::Department;
use crate::admin::resources::OrderResource;
use crate::models::User;
use crate::policies::AdminPolicy;
use crate::warehouse::Warehouse;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .navigation_item(
            NavigationItem::new("Packing table")
                .url_with(|_user: &User| {
                    OrderResource::url_in::<Warehouse>(ResourcePage::Index)
                })
                .icon(Icon::Package)
                .group(Department::Sales),
        )
}
# fn main() {}
```

`OrderResource::url(page)` targets `Admin`; `OrderResource::url_in::<Warehouse>(page)` targets Warehouse. Page and handler URLs offer the same choice. Misspelled identity types fail compilation, but type checking doesn't prove the panel or destination is registered.

The container stores each `Panel<User, P>` separately. Inject the required type, such as `Inject<Panel<User, Warehouse>>`. Each panel routes separate handler instantiations, keeping built-in save and delete redirects within the serving panel.

## Mount a panel on a domain

Set a host and path:

```rust,standalone_crate {title="src/warehouse/mod.rs"}
# use app::*;
# use halogen::{Panel, PanelId};
# use halogen_react::React;
# use crate::models::User;
# use crate::policies::AdminPolicy as WarehousePolicy;
# pub struct Warehouse;
# impl PanelId for Warehouse {
#     const ID: &'static str = "warehouse";
# }
# pub fn panel() -> Panel<User, Warehouse> {
Panel::new(WarehousePolicy::view_panel)
    .id::<Warehouse>()
    .domain("warehouse.example.com")
    .path("/")
#     .renderer::<React>()
# }
# fn main() {}
```

Routes answer only on that host, and generated URLs include it. Panels on separate hosts can share `/`. [Laravel for Rust domain routing](https://laravel.com/rust/docs/0.x/routing) supplies the route behavior.

Production hosts outside `APP_URL` and its subdomains must join the application's [trusted hosts](https://laravel.com/rust/docs/0.x/middleware#trusting-hosts). Invalid hosts fail boot:

```text
its domain `https://warehouse.example.com` isn't a host, such as `write.example.com`
```

[Serve tenants on their own domains](../tenancy/domains.md) covers tenant hosts within one panel.

## Show one page in several panels

Register the same schema or [custom page](../pages/custom-pages.md) type in each panel. `page_with` and `custom_page_with` accept `PageOptions` overrides:

| Method | Takes | Purpose |
|---|---|---|
| `slug` | `impl Into<String>` | Path segment within this panel and any cluster |
| `navigation_label` | `&'static str` | Panel-specific item label |
| `navigation_group` | `&'static (dyn HasLabel + Sync)` | Assign a group |
| `without_navigation_group` | No argument | Clear the page's group |
| `navigation_sort` | `i32` | Item order |
| `navigation_badge_with` | `for<'a> Fn(&'a User) -> BoxFuture<'a, Option<Badge>>` | Replace the badge resolver |

Here `BoxFuture` is `halogen::resource::BoxFuture`, whose output includes `laravel::Result`. Badge closures return `Ok(Some(badge))` or `Ok(None)`.

Register Shipping Rates under a shorter warehouse label and slug:

```rust,standalone_crate {title="src/warehouse/mod.rs"}
# use app::*;
# use halogen::form::Form;
# use halogen::entries::TextEntry;
# use halogen::{Input, Panel, PanelId};
# use halogen_react::React;
# use serde::{Deserialize, Serialize};
# use crate::models::User;
# use crate::policies::AdminPolicy as WarehousePolicy;
# pub struct Warehouse;
# impl PanelId for Warehouse {
#     const ID: &'static str = "warehouse";
# }
# #[derive(Input, Serialize, Deserialize)]
# pub struct ShippingRates {
#     pub domestic: String,
# }
# #[halogen::page(policy = WarehousePolicy::view_panel)]
# impl ShippingRatesPage {
#     fn components(form: Form<ShippingRates>) -> Form<ShippingRates> {
#         form.components((TextEntry::new(ShippingRates::domestic),))
#     }
#     async fn mount(_user: &User) -> laravel::Result<ShippingRates> {
#         Ok(ShippingRates { domestic: "$4.90".to_owned() })
#     }
# }
# pub fn panel() -> Panel<User, Warehouse> {
Panel::new(WarehousePolicy::view_panel)
    .id::<Warehouse>()
    .page_with::<ShippingRatesPage>(|page| {
        page.slug("rates").navigation_label("Rates").without_navigation_group()
    })
#     .renderer::<React>()
# }
# fn main() {}
```

The page's policy applies in every panel. Its actions and handlers receive routes under each registration. Use `ShippingRatesPage::url_in::<Warehouse>()` or the custom handler's `url_in::<Warehouse>()` to select one.

## Show an action in one panel

Declare a shared action once, then place it where needed. `in_panel::<Warehouse>(|actions| ..)` adds actions only for Warehouse; `add_with` overrides label, icon, color or visibility at that placement. A request for an action absent from the serving panel returns `404`. [Place actions on pages](../actions/placing-actions.md) covers these builders.

## Tell panels apart in shared code

Ask `halogen::is_panel::<Warehouse>()` when shared behavior depends on the serving panel:

```rust,standalone_crate {title="src/admin/actions/mark_as_shipped.rs"}
# use app::*;
use halogen::{PanelId, is_panel};

use crate::models::Order;

/// The warehouse's panel.
pub struct Warehouse;

impl PanelId for Warehouse {
    const ID: &'static str = "warehouse";
}

/// The packer reads where the parcel goes; the office reads who it's for.
pub fn shipped_message(order: &Order) -> String {
    let number = &order.number;
    match is_panel::<Warehouse>() {
        true => format!("Order #{number} is on its way to {}.", order.shipping_country),
        false => format!("Order #{number} shipped."),
    }
}
# fn main() {}
```

The identity follows dispatched work, so the same check works in queued handlers. Widgets use `context.is_panel::<Warehouse>()`. Outside a panel request or work it dispatched, the check returns `false`.

## What the boot checks

Duplicate IDs for one user type fail boot. Duplicate domain-and-path pairs fail regardless of user type because their routes would collide. [halogen:doctor](../deployment/doctor.md) reports each panel separately; `halogen:prune` processes each panel's files and logs.

Tests target Admin with `app.halogen()` and another identity with `app.halogen().panel::<Warehouse>()`; see [Test pages, dashboards and widgets](../testing/pages-and-widgets.md).

:::note[Coming from Filament]
Use panel identity types in links and shared behavior: `url_in::<Warehouse>()` and `is_panel::<Warehouse>()`. There is no current-panel string ID to set.
:::

## See also

- How-to: [Multi-tenancy](../tenancy/index.md)
- How-to: [Decide who may use a panel](../users-and-access/panel-access.md)
- Reference: [Routes and query strings](../reference/routes.md)
