---
title: Plugin
description: The Plugin trait, its configuration section, routes, stylesheets and boot hook, plugins of any panel, and every check the panel's boot runs on a plugin.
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

`halogen::Plugin` is a type that adds resources, pages, navigation items, render hooks, routes and asset modules to a panel under one ID, checked when the panel boots.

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

[Build a plugin](build-a-plugin.md) builds a whole one for Shop.

## The trait

`Plugin<U, P = Admin>` is a plugin of the panels `P` whose users are `U`. `Plugin<User>` is a plugin of the admin panel.

| Item | Kind | What it is |
|---|---|---|
| [`ID`](#id) | `&'static str` | The plugin's ID, unique among the panel's plugins |
| [`SCHEMA`](#schema) | `u32` | The schema version that the plugin's bundle was built for |
| [`Config`](#config) | type | The plugin's config section |
| [`register`](#register) | `fn(&self, Panel<U, P>, &Config) -> Panel<U, P>` | Adds to the panel |
| [`boot`](#boot) | `async fn(&self, &Panel<U, P>, &Config) -> laravel::Result<()>` | Runs once the application boots; does nothing unless you write it |

`Panel::plugin` also requires `Default`, which the panel builds the plugin with. The trait requires `Send + Sync + 'static`, and `Config` requires `Default + Send + Sync + 'static`. The panel constructs the plugin with `Default`; pass deploy settings through its config section.

### `ID`

A plain name such as `stock-alerts`. Two plugins of a panel with the same ID fail its boot, and so does one plugin added twice. Use it as the namespace of the plugin's embedded asset module and as the prefix of its custom elements' tags.

### `SCHEMA`

The version of the schema that the plugin's prebuilt bundle was built for, as a literal such as `1`: the version of the `@halogenhq/core` that built it. Each of the plugin's asset modules lists the same version with [`AssetModule::schema`](asset-modules.md#schema). The boot refuses the plugin when its `SCHEMA` isn't this Halogen's `halogen::schema::VERSION`, and when a module lists another version or none, so a bundle built before a schema change never draws a page. A plugin without asset modules still declares it.

### `Config`

The plugin's settings, a struct that derives `laravel::config::Section`, with each field reading an environment variable:

```rust,standalone_crate {title="src/admin/plugins/stock_alerts.rs"}
use laravel::config::Section;

#[derive(Clone, Section)]
pub struct StockAlertsConfig {
    #[env("STOCK_ALERTS_THRESHOLD", default = 10)]
    pub threshold: i32,
}
# fn main() {}
```

- A plugin in the application's crate has its section discovered with the application's own sections.
- A plugin crate discovers its section in its service provider's `config`, with `config.discover(env!("CARGO_CRATE_NAME"), env)`, and the application adds that provider. [Publish a plugin](publish-a-plugin.md#discover-the-plugins-settings) shows it.
- A plugin without settings sets `type Config = ()` and needs no section.

`register` and `boot` receive the section. A handler of the plugin's takes it as a `Section<StockAlertsConfig>` argument, and other code reads it with `laravel::config().section::<StockAlertsConfig>()`. A plugin whose section isn't set fails the boot; [Configuration](../reference/configuration.md) covers sections in general.

### `register`

Adds what the plugin brings to the panel, with the panel's own builder methods, and returns the panel. Anything a panel takes, a plugin may add: resources, schema and custom pages, navigation items and groups, render hooks, routes, asset modules, stylesheets, and other plugins.

Once the application's configuration is final, the panel registers its plugins in the order they were added, handing each its section. A plugin may add another plugin, which registers after it. What a plugin adds is the panel's like anything else: its resources and pages may join one of the application's [clusters](../panels/clusters.md), and its resources take part in [global search](../resources/global-search.md) and the boot's checks.

### `boot`

Runs once the application boots, after the panel's boot check passed, with the panel as its plugins made it and the plugin's section. Check a setting that no type can, or warm a cache that the plugin's pages read. An error stops the application's startup.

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

`Panel::boot_using(|panel| ..)` does the same for the application, after the plugins booted.

## Adding a plugin

`Panel::plugin::<P>()` adds the plugin. The panel builds it with `Default`.

A plugin is bound to the panel it is added to, so in a panel with its own ID, `.plugin` comes after `.id::<W>()`. The other order fails the boot:

```text
`.id::<Write>()` comes right after `Panel::new`, but its plugins came before it, bound to the panel `admin`: call `.id` first
```

## Routes

A plugin's endpoints mount under the panel's path, behind its middleware stack: the session, the locale, Inertia, the CSRF check and the Content Security Policy.

| Method | Mounts the routes for |
|---|---|
| `Panel::routes(\|route\| ..)` | Guests and users alike |
| `Panel::authenticated_routes(\|route\| ..)` | The panel's logged-in users, behind its access rule as its pages are: a guest goes to the login page, and a user whom the panel refuses gets a `403` |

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

A route answers ahead of the resources' `/{resource}`, so its fixed path wins over a resource's slug. In a panel with [tenants](../panels/tenancy.md), both kinds stay at the panel's own path, outside every tenant: no tenant is identified there, and a tenant-owned resource reaches none of its records. A page of the panel, which answers under the tenant, is what reads a tenant's records.

## Stylesheets

| Method | Links |
|---|---|
| `AssetModule::stylesheets([..])` | Stylesheets with a module: paths in the bundle for an embedded module, such as `stock-alerts.css`, or public paths and external URLs for an application's module |
| `Panel::stylesheet(url)` | A stylesheet on every page: a path of the public directory, such as `/build/print.css`, or a URL on another origin, such as a web font's |

Both link after Halogen's own stylesheet. Cascade layers and specificity still decide which rule wins. Public and embedded files load at their content hashes, which join the panel's Inertia version. Stylesheets on another origin keep their supplied URLs; their contents aren't hashed or included in that version. The panel fails to boot when a file is missing, or when the panel's [Content Security Policy](../production/csp.md) doesn't allow another origin in `style-src`.

## A plugin of any panel

`Plugin<User>` installs in the admin panel alone. A plugin of another panel implements `Plugin<User, Write>`, and a plugin of any panel implements it for every `P: PanelId`, and for every user type when it ships as a crate:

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

Each panel that adds the plugin registers it on its own, with its section, its routes and its boot. A plugin that differs by panel reads which one it registers in from its type parameter, or from the request with `halogen::is_panel::<Write>()` (see [Multiple panels](../panels/multiple-panels.md)).

## Tenants

In a panel with [tenants](../panels/tenancy.md), each resource that a plugin adds says whose its records are, as the application's own resources do: `tenant = ..` with its ownership relationship for the records of one tenant, or `without_tenant_scope` for records that every tenant shares. A resource that declares neither fails the boot, naming it:

```text
the `low-stock` resource doesn't say whose its records are, in a panel whose tenants are `Store`: own them with `tenant = Store, tenant_ownership_relationship = ..`, or share them between every tenant with `without_tenant_scope`
```

A plugin crate can't know an application's tenants, so it shares its records with `without_tenant_scope`, or keeps them in a [record store](../resources/record-stores.md) that reads the request's tenant itself.

## Write events

Beyond the panel's builder, a plugin may listen to the panel's [write events](../core-concepts/writes.md), which every resource's writes dispatch. An `at_dispatch` listener runs inside the transaction of the save, so what it writes commits or rolls back with the record, and in a panel with tenants it reads the request's tenant with `halogen::tenancy::key`.

## What the boot checks

A plugin is code that the application didn't write, so the panel checks it while booting, and refuses to start with a problem that names the plugin when:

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

Each message goes on to say how to fix it, and the panel reports every problem at once, under the panel's path. [Boot checks and errors](../reference/boot-errors.md) lists them in full. A plugin with no components of its own, built from resources, schema pages, navigation items and render hooks of the schema, passes on every renderer. Its `boot` runs after these checks pass.

## Testing

`halogen::testing::assert_plugin_conforms::<User, StockAlerts, React>()` registers the plugin on a panel of its own, without tenants, drawn by the renderer that it names, with the plugin's default config section. It runs `Panel::check`; it doesn't call the plugin's async `boot` or check public files on disk. It also checks that the schema of each of the plugin's resources and render hooks reads back as the types that the renderer is generated from. A plugin of another panel, or one whose resources a tenant owns, is checked by the boot of the application's own panel, which the `panel_boots` test runs. [Test plugins, stores and renderers](../testing/extensions.md) has both.

## See also

- How-to: [Build a plugin](build-a-plugin.md)
- How-to: [Publish a plugin](publish-a-plugin.md)
- Reference: [Asset modules](asset-modules.md)
- Reference: [docs.rs: `Plugin`](https://docs.rs/halogen/latest/halogen/trait.Plugin.html)
