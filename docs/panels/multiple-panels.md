---
title: Run several panels
description: Serve several audiences with typed panels, separate paths and domains, and shared resources, pages and actions.
type: how-to
related:
  - panels/tenancy
  - actions/placing-actions
  - panels/custom-pages
  - testing/pages-and-widgets
  - users-and-access/panel-access
prerequisites:
  - panels
filament: Panel
---

Give a second audience a panel of its own, beside `/admin`, with its own path, navigation, language and pages over the same user model.

Before you start: read [Panels](index.md) for what a panel is and how the application registers it.

## Add a panel

Shop's team uses `/admin`. Give the packing staff a separate panel at `/warehouse`, reusing the orders and customers resources. Each panel has a type implementing `halogen::PanelId`:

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
        .home_url_using(|_user: &User| {
            OrderResource::url_in::<Warehouse>(ResourcePage::Index)
        })
        .resource::<OrderResource>()
        .resource::<CustomerResource>()
}
# fn main() {}
```

`Panel::new` makes the panel `halogen::Admin`, whose ID is `admin`, and `.id::<Warehouse>()` turns it into the panel `Warehouse`, as Filament's `id('warehouse')` does. `src/app.rs` registers every panel with the application's providers, as `providers.add(admin::panel())` and `providers.add(warehouse::panel())`.

Call `.id` right after `Panel::new`. Pages, login pages, plugins and boot callbacks are bound to the panel they are added to, so the panel fails to boot when `.id` follows one of them, and the report names each:

```text
`.id::<Warehouse>()` comes right after `Panel::new`, but its plugins came before it, bound to the panel `admin`: call `.id` first
```

The warehouse reuses [`OrderResource`](../resources/index.md), including its policy, form, table and query. It also registers `CustomerResource`, which scopes and authorizes the order form's customer options. Reusing it doesn't restrict the list to open orders; apply that restriction in the resource's query if needed. `top_navigation` places navigation in the bar above the page (see [Organize the navigation](navigation.md)). `home_url_using` sends visits to `/warehouse`, and the logo's link, to the orders list.

## Generate a panel

```shell
laravel make:halogen-panel Warehouse
```

The command writes `src/warehouse/mod.rs` with the ID type `Warehouse` and a panel at `/warehouse` that names it, drawn by the renderer that your `HalogenServiceProvider` names. It declares the module among the crate's other plain modules and registers the panel in `src/app.rs` after the application's other providers. The panel lets in the users of `AdminPolicy::view_panel` until you give it a rule of its own, and has no resources.

`laravel make:halogen-page PackingSlip --panel Warehouse` then writes a page into `src/warehouse/pages/` and registers it in that panel (see [Build a page from fields, tables and widgets](schema-pages.md)).

## Link between panels

The ID type keeps two panels apart wherever one is meant among several:

- **The container** holds each panel under its own type, `Panel<User, Admin>` and `Panel<User, Warehouse>`, and a handler or a service of yours injects the one it serves, as `Inject<Panel<User, Warehouse>>`.
- **The routes** of each panel are its own instantiations of Halogen's handlers, so a redirect, such as a delete's back to the list, and a save's next page stay in the panel that serves the request.
- **The URLs** name the panel by its type. `OrderResource::url(ResourcePage::Index)` links into `Admin`, and `OrderResource::url_in::<Warehouse>(ResourcePage::Index)` into the warehouse. A page's `url_in::<Warehouse>()` does the same.

A misspelled panel type fails to compile. The type check doesn't prove that the application registers that panel or the resource in it. An item of the admin panel's navigation that leads to the warehouse's orders reads:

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
                .url_using(|_user: &User| {
                    OrderResource::url_in::<Warehouse>(ResourcePage::Index)
                })
                .icon(Icon::Package)
                .group(Department::Sales),
        )
}
# fn main() {}
```

## Mount a panel on a domain

`domain("warehouse.example.com")` mounts a panel on that host, at its path. Its routes answer the requests for that host alone, and its URLs, links and redirects name it, as Laravel for Rust's [domain routing](https://laravel.com/rust/docs/0.x/routing.md) does. Two panels on two hosts may share a path, such as `/` on `admin.example.com` and on `warehouse.example.com`:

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

A host other than `APP_URL`'s and its subdomains must be one of the application's [trusted hosts](https://laravel.com/rust/docs/0.x/middleware.md#trusting-hosts), or the application refuses its requests in production. A domain that isn't a host, such as one with a scheme or a path, fails the boot:

```text
its domain `https://warehouse.example.com` isn't a host, such as `write.example.com`
```

A panel with tenants may also answer each tenant on a host of its own (see [Serve tenants on their own domains](tenant-domains.md)).

## Show one page in several panels

A page is a type, written once: its form, its actions, its handlers and its access check. `page_with` and `custom_page_with` register a schema or custom page in a panel as `page` and `custom_page` do, and say how that panel shows it with a `PageOptions`:

| Method | Takes | Does |
|---|---|---|
| `slug` | `impl Into<String>` | The page's path segment in this panel, under its cluster's when it joins one |
| `navigation_label` | `&'static str` | The label of its navigation item in this panel |
| `navigation_group` | `&'static (dyn HasLabel + Sync)` | The group its item joins in this panel |
| `without_navigation_group` | | Leaves the item out of the page's own group, among the items that lead the navigation |
| `navigation_sort` | `i32` | Its item's place among the others |
| `navigation_badge` | `for<'a> Fn(&'a User) -> BoxFuture<'a, Option<Badge>>` | Its item's badge in this panel, in place of the page's own |

`BoxFuture` is `halogen::resource::BoxFuture`; its output is a `laravel::Result`, so the badge closure returns `Ok(Some(badge))` or `Ok(None)`. Options override the page's defaults for that panel. For example, register `ShippingRatesPage` as **Rates** in the warehouse and remove its navigation group:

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

Each panel routes its own instantiation of the page's handlers. `ShippingRatesPage::url_in::<Warehouse>()` gives its URL in the warehouse, its policy runs in every panel that shows it, and its header actions run in each panel at that panel's path. A [custom page's](custom-pages.md) handlers are routed in each panel that registers the page, at `{panel}/{slug}/{handler}`, and a handler's `url_in::<Warehouse>()` gives its URL there.

## Show an action in one panel

An action is a type too, written once, with its input, handler, authorization, confirmation and outcomes. A resource that several panels register lists it where each panel needs it. `in_panel::<Warehouse>(|actions| ..)` adds actions that show and run in that panel alone, and `add_with` gives an action a label, an icon, a color or a visibility of its own there. A run posted to a panel that doesn't list the action answers `404`. [Place actions on pages](../actions/placing-actions.md) shows both.

## Tell panels apart in shared code

A definition that several panels share may differ by panel. `halogen::is_panel::<Warehouse>()` says whether the panel `Warehouse` serves the request, or served the request that queued the current work, so an action's handler, a page's `mount` or a resource's `query` decides by a type rather than a string:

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

A widget reads the same from its context, as `context.is_panel::<Warehouse>()`. Outside a panel's request, and outside the work that one queued, no panel is current, and `is_panel` answers `false`.

## What the boot checks

- Two panels of one user type with the same ID fail the boot.
- Two panels that share a domain and a path fail it too, whatever their user types, since their routes would answer for each other.
- [`halogen:doctor`](../production/doctor.md) checks every panel, under a heading for each, and `halogen:prune` cleans the files and logs of each.

In tests, `app.halogen()` reaches the panel `Admin` and `app.halogen().panel::<Warehouse>()` another, at the path it registered (see [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)).

:::note[Coming from Filament]
There is no current panel to set or read by its string ID. A shared definition asks `is_panel::<Warehouse>()`, and a link names its panel with `url_in::<Warehouse>()`, so a typo is a compile error rather than a wrong link.
:::

## See also

- How-to: [Multi-tenancy](tenancy.md)
- How-to: [Decide who may use a panel](../users-and-access/panel-access.md)
- Reference: [Routes and query strings](../reference/routes.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
