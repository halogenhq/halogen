---
title: "Run several panels"
description: Register separate typed panels, reuse resources and build URLs to the intended panel.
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

Give catalog staff and packers separate entry points while sharing the store's resource declarations. Configure the [first panel](index.md) before adding another.

## Declare the second panel

Choose an identity type and call `id` immediately after `Panel::new`:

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

Register both returned providers in `src/app.rs`. Each `Panel<User, P>` has its own container entry, path, access rule and handler instantiations. Reusing Orders does not narrow its query to orders awaiting packing; put that restriction in the resource query.

Pages, plugins, login pages and boot callbacks bind to the active identity. Changing identity after adding them fails boot:

```text
`.id::<Warehouse>()` comes right after `Panel::new`, but its plugins came before it, bound to the panel `admin`: call `.id` first
```

## Generate its module

```shell
laravel make:halogen-panel Warehouse
```

The generator creates the module, identity and provider registration. Add resources explicitly and use `--panel Warehouse` when generating its pages.

## Build links to the destination panel

Use a typed destination rather than joining path strings:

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

`url_in::<Warehouse>` checks the identity type at compilation. It doesn't prove the destination is registered. Resource `url` targets `Admin`; internal panel handlers retain the panel serving the request. Inject `Panel<User, Warehouse>` when a handler needs that configuration.

## Mount a panel on a domain

A panel may also select a host:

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

Pass a host, without a scheme or path. An invalid value fails boot:

```text
its domain `https://warehouse.example.com` isn't a host, such as `write.example.com`
```

Cross-origin links perform a full document visit. Configure trusted hosts and the session cookie domain when the same login must reach both hosts.

## Configure a shared page per panel

`page_with` and `custom_page_with` customize a registration without creating another page type:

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

A panel cannot combine a home dashboard with `home_url` or `home_url_with`. The latter selects a typed destination for each user and follows tenant context.

## Use the active panel in application code

An action can branch on `is_panel::<Warehouse>()`:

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

Prefer a shared policy for shared access rules. Identity-dependent presentation doesn't replace authorization. Page actions and custom handlers offer typed URLs to each registered panel as well.


## See also

- How-to: [Set up a tenant-aware panel](../tenancy/set-up.md)
- Reference: [Panel configuration](configuration.md)
- Testing: [Test pages and widgets](../testing/pages-and-widgets.md)
