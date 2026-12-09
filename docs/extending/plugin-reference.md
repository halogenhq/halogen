---
title: Plugin
description: The Plugin trait, configuration, registration, startup hooks, routes, assets, tenancy and conformance checks.
type: reference
related:
  - extending/build-a-plugin
  - extending/publish-a-plugin
  - extending/asset-modules
  - testing/extensions
  - reference/boot-errors
prerequisites:
  - extending/index
filament: Plugin
---

`Plugin` groups panel registrations under an ID and schema version, with configuration and an optional startup hook.

## The trait

`Plugin<U, P = Admin>` applies to user type `U` and panel ID `P`.

| Item | Kind | What it is |
|---|---|---|
| [`ID`](#id) | `&'static str` | The plugin's ID, unique among the panel's plugins |
| [`SCHEMA`](#schema) | `u32` | The schema version that the plugin's bundle was built for |
| [`Config`](#config) | type | The plugin's config section |
| [`register`](#register) | `fn(&self, Panel<U, P>, &Config) -> Panel<U, P>` | Adds to the panel |
| [`boot`](#boot) | `async fn(&self, &Panel<U, P>, &Config) -> laravel::Result<()>` | Runs once the application boots; does nothing unless you write it |

The trait requires `Send + Sync + 'static`; `Config` requires `Default + Send + Sync + 'static`. `Panel::plugin` additionally requires `Default` to construct the plugin.

Here a plugin reads a storefront URL and adds a navigation link:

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

### `ID`

The ID identifies the plugin within a panel. Adding one plugin twice or giving two plugins the same ID fails boot. A descriptive ID such as `stock-alerts` also works as the embedded asset namespace and custom-element tag prefix.

### `SCHEMA`

Declare the schema version implemented by the plugin's prebuilt assets, such as `1`. Each module must declare the same number through [`AssetModule::schema`](asset-modules.md#schema). Boot rejects a mismatch with `halogen::schema::VERSION`, a conflicting module version or a missing module version. Plugins without modules still declare `SCHEMA`.

### `Config`

Use a config section for deployment settings:

```rust,standalone_crate {title="src/admin/plugins/stock_alerts.rs"}
use laravel::config::Section;

#[derive(Clone, Section)]
pub struct StockAlertsConfig {
    #[env("STOCK_ALERTS_THRESHOLD", default = 10)]
    pub threshold: i32,
}
# fn main() {}
```

Application config discovery finds sections in the application's crate. A plugin library discovers its sections through its service provider; [Discover the plugin's settings](publish-a-plugin.md#discover-the-plugins-settings) shows the implementation. Use `type Config = ()` when no settings are needed.

`register` and `boot` receive the configured section. Handlers can extract `Section<StockAlertsConfig>`, and other application code can read `laravel::config().section::<StockAlertsConfig>()`. A missing required section fails startup. See [Configuration](../reference/configuration.md) for section handling.

### `register`

Return the panel with the plugin's additions. The same builder supports resources, pages, navigation, hooks, routes, stylesheets, modules and other plugins.

Registration runs after application configuration is finalized, in plugin insertion order. Plugins added during registration join the registration queue. Their resources participate in the panel's [clusters](../panels/clusters.md), [global search](../resources/global-search.md) and ordinary checks.

### `boot`

Validate runtime settings or initialize data after the panel's checks pass:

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

An error stops startup. This hook receives the completed panel and plugin config. `Panel::boot_using` runs the application's startup callback after plugin boot hooks.

## Adding a plugin

Call `Panel::plugin::<P>()` after selecting the panel ID with `.id::<W>()`. Plugins bind to the ID present when they are added. Selecting an ID afterward fails boot:

```text
`.id::<Write>()` comes right after `Panel::new`, but its plugins came before it, bound to the panel `admin`: call `.id` first
```

Each panel constructs and registers its own plugin instance.

## Routes

| Method | Mounts the routes for |
|---|---|
| `Panel::routes(\|route\| ..)` | Guests and users alike |
| `Panel::authenticated_routes(\|route\| ..)` | The panel's logged-in users, behind its access rule as its pages are: a guest goes to the login page, and a user whom the panel refuses gets a `403` |

Both builders mount under the panel path with its session, locale, Inertia, CSRF and Content Security Policy middleware. For example:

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

Fixed plugin routes precede resource slug routes. In a [tenant panel](../panels/tenancy.md), these routes stay outside the tenant group and identify no tenant. Use a page under the tenant for tenant-owned records. Handlers must authorize any operation beyond panel access themselves.

## Stylesheets

| Method | Links |
|---|---|
| `AssetModule::stylesheets([..])` | Stylesheets with a module: paths in the bundle for an embedded module, such as `stock-alerts.css`, or public paths and external URLs for an application's module |
| `Panel::stylesheet(url)` | A stylesheet on every page: a path of the public directory, such as `/build/print.css`, or a URL on another origin, such as a web font's |

Stylesheets follow the main panel stylesheet, subject to CSS layers and specificity. Local public and embedded files load at content hashes that contribute to Inertia's version. External URLs retain their URLs and don't contribute a content hash.

Startup checks reject missing local files and external origins absent from `style-src` in the [Content Security Policy](../production/csp.md).

## A plugin of any panel

Implement `Plugin<User, Write>` for a specific panel, or parameterize the implementation for every panel and user type:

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

A plugin can distinguish panel types with its type parameter or read the request's panel through `halogen::is_panel::<Write>()`. [Multiple panels](../panels/multiple-panels.md) covers panel identity.

## Tenants

Resources added to a [tenant panel](../panels/tenancy.md) must declare ownership through `tenant` and `tenant_ownership_relationship`, or sharing through `without_tenant_scope`. An undeclared resource fails boot:

```text
the `low-stock` resource doesn't say whose its records are, in a panel whose tenants are `Store`: own them with `tenant = Store, tenant_ownership_relationship = ..`, or share them between every tenant with `without_tenant_scope`
```

A generic plugin can share records explicitly, or use a [record store](../resources/record-stores.md) that handles the request's tenant. The consuming application's panel supplies the tenant configuration for owned resources.

## Write events

Plugins can listen to [write events](../core-concepts/writes.md). An `at_dispatch` listener runs inside the save transaction, so its writes commit or roll back with the record. Read the request's tenant with `halogen::tenancy::key` when needed.

## What the boot checks

| Check | The problem begins |
|---|---|
| Its `SCHEMA` isn't this Halogen's schema version | ``the `stock-alerts` plugin (StockAlerts) was built for schema version 2, but this Halogen's is version 1`` |
| One of its modules lists another schema version | ``the `stock-alerts` plugin says its bundle was built for schema version 1, but its asset module `stock-alerts/stock-alerts.js` lists version 2`` |
| One of its modules lists no schema version | ``the `stock-alerts` plugin's asset module `stock-alerts/stock-alerts.js` doesn't say which schema version its bundle was built for`` |
| Another plugin has its ID | ``the plugins StockAlerts and LowStock share the ID `stock-alerts` `` |
| The panel adds it twice | ``the `stock-alerts` plugin (StockAlerts) is added twice`` |
| Its config section isn't set | ``the `stock-alerts` plugin: its config section `StockAlertsConfig` isn't set`` |
| The panel's `.id::<W>()` follows it | `` `.id::<Write>()` comes right after `Panel::new`, but its plugins came before it `` |
| An embedded module's namespace is taken or isn't a plain name, or its bundle lacks the module or a stylesheet | ``the `stock-alerts` plugin: the embedded asset module's namespace `halogen-alerts` isn't a plain name of its own`` |
| A slug of its resources or pages is another's | ``ProductResource and LowStockResource of the `stock-alerts` plugin share the slug `products` `` |
| It renders a component that none of its modules lists for the panel's renderer or as a custom element | ``the `stock-alerts` plugin's render hook `sidebarNavEnd` renders the component `StockAlertsNotice`, which none of the plugin's asset modules …`` |
| One of its resources says nothing of whose its records are, in a panel with tenants | ``the `low-stock` resource doesn't say whose its records are`` |
| Something it adds fails its own check | ``the `stock-alerts` plugin: `` followed by that check's problem |

The panel collects problems into one report, identifying the panel path and plugin where applicable. [Boot checks and errors](../reference/boot-errors.md) gives the full messages and fixes. Plugin `boot` hooks run after structural and deployment checks pass.

## Testing

`assert_plugin_conforms::<User, StockAlerts, React>()` creates a standalone admin panel without tenants, using the plugin's default config. It runs `Panel::check` and verifies resource and hook schema round trips.

The helper doesn't execute async `boot` or check public files on disk. Check those through application startup. A different panel ID or tenant-owned resources also need the application's configured panel. [Test plugins, stores and renderers](../testing/extensions.md) shows both approaches.

## See also

- How-to: [Build a plugin](build-a-plugin.md)
- How-to: [Publish a plugin](publish-a-plugin.md)
- Reference: [Asset modules](asset-modules.md)
- Reference: [docs.rs: `Plugin`](https://docs.rs/halogen/latest/halogen/trait.Plugin.html)
