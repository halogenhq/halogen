---
title: Plugin registration and lifecycle
description: The Plugin trait, configuration, registration, startup hooks, routes, assets, tenancy and conformance checks.
type: reference
related:
  - plugins/build
  - plugins/publish
  - extending/asset-modules
  - testing/extensions
  - reference/boot-errors
prerequisites:
  - plugins
filament: Plugin
---

`Plugin<U, P>` groups panel registrations under an ID, configuration type and schema version. Use [Build a plugin](build.md) for a complete store feature and the [trait API](https://docs.rs/halogen/latest/halogen/trait.Plugin.html) for exact bounds.

## The trait

| Item | Type or role |
|---|---|
| `ID` | Unique `&'static str` identity within a panel |
| `SCHEMA` | `u32` implemented by the embedded assets |
| `Config` | `Default + Send + Sync + 'static` configuration |
| `register` | `fn(&self, Panel<U, P>, &Config) -> Panel<U, P>` |
| `boot` | Async hook returning `laravel::Result<()>` |

The plugin is `Send + Sync + 'static`. `Panel::plugin` additionally requires `Default` to construct it. The default panel identity is `Admin`.

A plugin can add a configured navigation link:

```rust,standalone_crate {title="src/admin/plugins/catalog_links.rs"}
# use app::*;
use halogen::{Icon, NavigationItem, Panel, Plugin};
use halogen_react::React;
use laravel::config::Section;

use crate::models::User;

/// Where the shop's storefront lives.
#[derive(Clone, Section)]
pub struct CatalogLinksConfig {
    #[env("STOREFRONT_URL", default = "https://shop.example")]
    pub storefront: String,
}

#[derive(Default)]
pub struct CatalogLinks;

impl Plugin<User> for CatalogLinks {
    const ID: &'static str = "catalog-links";
    const SCHEMA: u32 = 1;
    type Config = CatalogLinksConfig;

    fn register(&self, panel: Panel<User>, config: &CatalogLinksConfig) -> Panel<User> {
        panel.navigation_item(
            NavigationItem::new("Storefront")
                .url(config.storefront.clone())
                .icon(Icon::Store)
                .open_url_in_new_tab(),
        )
    }
}

pub fn panel() -> Panel<User> {
    Panel::new(crate::policies::AdminPolicy::view_panel)
        .renderer::<React>()
        .plugin::<CatalogLinks>()
}
# fn main() {}
```

## Identity [#id]

A panel rejects duplicate plugin IDs and repeated registration of the same plugin. Keep the ID stable across package releases and backend editions. A suitable ID can also namespace embedded files and custom-element tags.

## Schema version [#schema]

`SCHEMA` states which contract the assets implement. Each plugin module must declare the same literal version through `schema(n)`. Boot rejects missing module versions, module/plugin disagreement and disagreement with the server contract. A plugin without browser modules still declares its schema version.

## Configuration [#config]

A framework section supplies deployment settings:

```rust,standalone_crate {title="src/admin/plugins/stock_alerts.rs"}
use laravel::config::Section;

#[derive(Clone, Section)]
pub struct StockAlertsConfig {
    #[env("STOCK_ALERTS_THRESHOLD", default = 10)]
    pub threshold: i32,
}
# fn main() {}
```

The application discovers local sections; library plugins discover them through their provider. `register` and `boot` receive that section. Handlers can extract `Section<Config>`. Use `()` for a plugin without settings. Missing nonempty sections fail application boot; the conformance helper uses defaults without application configuration.

## Registration [#register]

Return the panel with resources, pages, hooks, routes, navigation, stylesheets or asset modules added. Registration follows application configuration, in insertion order. Plugins added by another plugin join the registration queue. Their additions participate in ordinary panel checks.

## Startup hook [#boot]

Validate runtime settings after structural and deployment checks:

```rust,standalone_crate {title="src/admin/plugins/stock_alerts.rs"}
# use app::*;
# use app::admin::plugins::StockAlertsConfig;
use halogen::{Panel, Plugin};

use crate::models::User;

#[derive(Default)]
pub struct StockAlerts;

impl Plugin<User> for StockAlerts {
    const ID: &'static str = "stock-alerts";
    const SCHEMA: u32 = 1;
    type Config = StockAlertsConfig;

    fn register(&self, panel: Panel<User>, _config: &StockAlertsConfig) -> Panel<User> {
        panel
    }

    async fn boot(
        &self,
        _panel: &Panel<User>,
        config: &StockAlertsConfig,
    ) -> laravel::Result<()> {
        match config.threshold > 0 {
            true => Ok(()),
            false => Err(laravel::Error::msg("STOCK_ALERTS_THRESHOLD is under 1 unit")),
        }
    }
}
# fn main() {}
```

An error stops startup. The application panel's `on_boot` callbacks run after plugin hooks. Keep per-request data loading in request callbacks rather than the startup hook.

## Adding a plugin

Choose the panel identity before registering plugins. Reversing that order produces:

```text
`.id::<Write>()` comes right after `Panel::new`, but its plugins came before it, bound to the panel `admin`: call `.id` first
```

Each panel constructs its own plugin instance and applies its own configuration and access rule.

## Routes

`Panel::routes` mounts routes for guests and users. `authenticated_routes` additionally requires sign-in and panel admission. Both use the panel's existing session, locale, CSRF, Inertia and Content Security Policy stack:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;

use crate::models::User;
use crate::policies::AdminPolicy;

async fn status() -> &'static str {
    "ok"
}

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).routes(|route| {
        route.get("/stock-alerts/status", status);
    })
}
# fn main() {}
```

Fixed routes precede resource-slug routes. Plugin routes remain outside the tenant group and identify no tenant. Use a tenant page for tenant-owned records. Every handler must authorize its own record operation beyond panel admission.

## Stylesheets

`AssetModule::stylesheets` associates CSS with a module. `Panel::stylesheet` adds independent CSS after the renderer's main stylesheet. Local files are checked and content-versioned; external URLs must satisfy `style-src` and retain their supplied versioning.

## A plugin of any panel

A generic implementation can support compatible user and panel types:

```rust,standalone_crate {title="src/lib.rs"}
use halogen::{Icon, NavigationItem, Panel, PanelId, Plugin};
use laravel::auth::Authenticatable;
use serde::Serialize;

/// Links each panel that installs it to the shop's status page.
#[derive(Default)]
pub struct StatusLink;

impl<U: Authenticatable + Serialize, P: PanelId> Plugin<U, P> for StatusLink {
    const ID: &'static str = "status-link";
    const SCHEMA: u32 = 1;
    type Config = ();

    fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
        panel.navigation_item(
            NavigationItem::new("Status")
                .url("https://status.shop.example")
                .icon(Icon::Activity)
                .open_url_in_new_tab(),
        )
    }
}
# fn main() {}
```

A concrete implementation can instead bind `Plugin<User, PanelIdType>`. Calling `id` after plugin registration doesn't convert that implementation to another panel identity.

## Tenants

Resource additions must declare tenant ownership or explicit sharing. Missing declarations fail boot:

```text
the `low-stock` resource doesn't say whose its records are, in a panel whose tenants are `Store`: own them with `tenant = Store, tenant_ownership_relationship = ..`, or share them between every tenant with `without_tenant_scope`
```

A record store can implement tenant-aware access itself, but its configuration must still meet the panel's capabilities and scope checks. Generic plugin routes do not imply tenant scoping.

## Write events

Plugins can register listeners for resource write events. An `at_dispatch` listener runs inside the write transaction, allowing its database writes to commit or roll back with the record. Request tenant context is available through `halogen::tenancy::key`.

## What the boot checks

| Check | Refusal identifies |
|---|---|
| Duplicate plugin or ID | Conflicting plugin types and ID |
| Required configuration absent | Plugin and section |
| Incompatible schema | Plugin, bundle and server versions |
| Duplicate page or resource slug | Owners and slug |
| Missing compatible component manifest | Plugin, component and target |
| Invalid embedded files or namespace | Module and path |
| Missing tenant ownership | Resource and tenant type |
| Failure in an added feature | Plugin followed by that feature's problem |

The panel collects problems in one report. Plugin boot hooks run only after checks pass. [Boot checks](../reference/boot-errors.md) gives the diagnostic catalogue.

## Testing

`assert_plugin_conforms::<User, P, R>()` checks a standalone default admin panel without tenants and round-trips resource and hook schemas. It doesn't run async `boot` or inspect application public files. Test configured panels, active feature branches and startup separately. [Test server extensions](../testing/extensions.md) describes those boundaries.

## See also

- How-to: [Install and configure a plugin](install.md)
- How-to: [Package and publish a plugin](publish.md)
- Reference: [Asset modules](../extending/asset-modules.md)
- Explanation: [Plugins](index.md)
