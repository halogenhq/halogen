---
title: Plugin registration and lifecycle
description: The Plugin trait, its versions, its value per panel, its config section and installation, registration, boot and the panel it reads, routes, stylesheets and checks.
type: reference
related:
  - plugins/build
  - plugins/install
  - extending/asset-modules
  - testing/extensions
  - reference/boot-errors
prerequisites:
  - plugins
filament: Plugin
---

`Plugin<U, P>` groups a panel's registrations under an ID, a config section and a schema version, and installs what the plugin brings to the application. Use [Build a plugin](build.md) for a complete store feature, and the [trait's API](https://docs.rs/halogen/latest/halogen/trait.Plugin.html) for its exact bounds.

## The trait

| Item | Type or role |
|---|---|
| `ID` | `&'static str`, unique among a panel's plugins |
| `SCHEMA` | `u32`, the schema version that the plugin's assets were built for |
| `VERSION` | `Option<&'static str>`, the plugin crate's version; `None` by default |
| `Config` | The config section, `Default + Send + Sync + 'static` |
| `config` | `fn(&self, &mut Config, &Env)`, which discovers the plugin's sections; nothing by default |
| `services` | `fn(&self, &mut Registrar)`, which adds its migrations, listeners and commands; nothing by default |
| `register` | `fn(&self, Panel<U, P>, &Config) -> Panel<U, P>` |
| `boot` | `async fn(&self, &AnyPanel<U>, &Config) -> laravel::Result<()>`; nothing by default |

The plugin type is `Send + Sync + 'static`, and its value holds what the application sets in code. `P` is the panel's ID type, `Admin` by default.

A plugin that adds a configured link files it under the group that the panel gives it:

```rust,standalone_crate {title="src/admin/plugins/catalog_links.rs"}
# use app::*;
use halogen::{HasLabel, Icon, NavigationItem, Panel, Plugin};
use halogen_react::React;
use laravel::config::Section;

use crate::admin::Department;
use crate::models::User;
use crate::policies::AdminPolicy;

/// Where the shop's storefront lives, which the deploy sets.
#[derive(Clone, Section)]
pub struct CatalogLinksConfig {
    #[env("STOREFRONT_URL", default = "https://shop.example")]
    pub storefront: String,
}

/// Links the panel to the shop's storefront.
#[derive(Default)]
pub struct CatalogLinks {
    group: Option<&'static (dyn HasLabel + Sync)>,
}

impl CatalogLinks {
    /// Files the Storefront link under the panel's sidebar `group`.
    pub fn navigation_group(mut self, group: &'static (dyn HasLabel + Sync)) -> Self {
        self.group = Some(group);
        self
    }
}

impl Plugin<User> for CatalogLinks {
    const ID: &'static str = "catalog-links";
    const SCHEMA: u32 = 1;
    type Config = CatalogLinksConfig;

    fn register(&self, panel: Panel<User>, config: &CatalogLinksConfig) -> Panel<User> {
        let storefront = NavigationItem::new("Storefront")
            .url(config.storefront.clone())
            .icon(Icon::Store)
            .open_url_in_new_tab();
        panel.navigation_item(match self.group {
            Some(group) => storefront.group(group),
            None => storefront,
        })
    }
}

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .plugin_with(CatalogLinks::default().navigation_group(&Department::Catalog))
}
# fn main() {}
```

## Identity [#id]

A panel refuses two plugins with one ID, and the same plugin added twice. Keep the ID stable across a plugin's releases and in both editions; it also namespaces the plugin's embedded files and custom elements. A plugin crate's ID is its crate's name without `halogen-`, as [Package and publish a plugin](publish.md#name-the-crate) sets out.

## Schema version [#schema]

`SCHEMA` states the contract that the plugin's assets implement, and each of its asset modules states the same literal with `schema(n)`. The boot refuses a module without a version, a module whose version differs from the plugin's, and a plugin whose version differs from this Halogen's. A plugin without browser modules still states its version.

## Crate version [#version]

`VERSION` names the release of the crate that the plugin ships in, which `halogen:doctor` reports beside its ID and schema version, and which a plugin's bug report asks for first. A plugin crate sets it from its manifest, `Some(env!("CARGO_PKG_VERSION"))`, as `make:halogen-plugin --crate` writes it. A plugin of your application leaves it at `None`, since it releases with the application. Nothing checks it: the schema version alone decides whether the plugin's assets match this Halogen.

## The plugin's value [#value]

`.plugin_with(value)` adds the plugin as its own setters built it, as Filament's `$panel->plugin(Plugin::make()->...)` does; `.plugin::<P>()` adds `P::default()`. The value is the panel's: two panels add the same plugin with two values, and `register` and `boot` receive each panel's through `&self`. A setter takes what the application decides in code, such as a sidebar group, a render hook or a collection, and is named by what it takes, as the panel's own are. A setting that the deployment decides belongs in the config section instead.

A plugin's resources and pages take the application's settings through the panel's registrations: `page_with::<P>(|page| page.navigation_group(group))` and `custom_page_with` set a page's group, slug, label and sort in this panel, and `configured_resource` registers a resource's configured value.

## Reading the plugin [#reading-the-plugin]

A plugin's page, handler, render hook or job reads the value that the request's panel added with `halogen::plugin::<P>()`, as Filament's `Plugin::get()` does. Outside a panel's request, it reads the value of the first panel that booted with the plugin:

```rust,standalone_crate {title="src/admin/plugins/catalog_links.rs"}
# use app::*;
use halogen::{HasLabel, Panel, Plugin};

use crate::models::User;

#[derive(Default)]
pub struct CatalogLinks {
    group: Option<&'static (dyn HasLabel + Sync)>,
}

impl Plugin<User> for CatalogLinks {
    const ID: &'static str = "catalog-links";
    const SCHEMA: u32 = 1;
    type Config = ();

    fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
        panel.authenticated_routes(|route| {
            route.get("/catalog-links/group", group);
        })
    }
}

/// `GET /admin/catalog-links/group`: the sidebar group of this panel's Storefront link.
async fn group() -> laravel::Result<String> {
    let links = halogen::plugin::<CatalogLinks>().await?;
    Ok(links.group.map(|group| group.label()).unwrap_or_default())
}
# fn main() {}
```

It fails when the panel of the request, or without one every panel, lacks the plugin:

```text
the panel `halogen::Admin@app::models::User` has no plugin `CatalogLinks`
```

## Configuration [#config]

A config section holds the deployment's settings:

```rust,standalone_crate {title="src/admin/plugins/stock_alerts.rs"}
use laravel::config::Section;

#[derive(Clone, Section)]
pub struct StockAlertsConfig {
    #[env("STOCK_ALERTS_THRESHOLD", default = 10)]
    pub threshold: i32,
}
# fn main() {}
```

`register` and `boot` receive the section, and a handler extracts it as `Section<StockAlertsConfig>`. A plugin without settings uses `()`, which needs no section. The application discovers the sections of its own crate; a plugin crate discovers its own in `config`. A section that the application doesn't set fails the boot; the conformance check uses the section's default.

## Installation [#installation]

A plugin installs what it brings to the application through the panel that adds it, with no service provider of its own. As the application starts, the panel's provider calls the plugin's `config`, before the application's config files, and its `services`, once the configuration is final. Each runs once for the plugin's ID, whichever panels add it, with the value of the first panel that does:

```rust,standalone_crate {title="packages/halogen-maintenance-banner/src/lib.rs"}
use halogen::{Panel, PanelId, PanelUser, Plugin};
use laravel::config::{Config, Env, Section};
use laravel::container::Registrar;

laravel::db::migrations!(fn migrations = "database/migrations");

/// The banner's message, which the deploy sets.
#[derive(Clone, Section)]
pub struct MaintenanceBannerConfig {
    #[env("MAINTENANCE_BANNER_MESSAGE", default = "")]
    pub message: String,
}

#[derive(Default)]
pub struct MaintenanceBanner;

impl<U: PanelUser, P: PanelId> Plugin<U, P> for MaintenanceBanner {
    const ID: &'static str = "maintenance-banner";
    const SCHEMA: u32 = 1;
    type Config = MaintenanceBannerConfig;

    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn services(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
        app.discover(env!("CARGO_CRATE_NAME"));
    }

    fn register(&self, panel: Panel<U, P>, _config: &MaintenanceBannerConfig) -> Panel<U, P> {
        panel
    }
}
# fn main() {}
```

`app.discover` registers the crate's `#[listener]` functions, `#[command]` functions and services; `app.events().listen(..)` and `listen_at_dispatch(..)` register a listener by hand. The application's `migrate` runs the plugin's migrations among its own, in file-name order. Laravel for Rust's [packages guide](https://laravel.com/rust/docs/0.x/packages) documents what the `Registrar` offers.

## Registration [#register]

`register` returns the panel with the plugin's resources, pages, render hooks, routes, navigation items, stylesheets and asset modules added. The panel registers its plugins once the configuration is final, in the order they were added; a plugin that adds another registers it after itself. What a plugin adds goes through the panel's checks as the application's own does.

## Startup hook [#boot]

`boot` runs once the panel's boot check has passed, with the panel as its plugins made it, and refuses what the plugin can't run with:

```rust,standalone_crate {title="src/admin/plugins/stock_alerts.rs"}
# use app::*;
# use app::admin::plugins::StockAlertsConfig;
use halogen::{AnyPanel, Panel, Plugin};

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
        panel: &AnyPanel<User>,
        config: &StockAlertsConfig,
    ) -> laravel::Result<()> {
        if panel.has_tenancy() {
            return Err(laravel::Error::msg(format!(
                "the panel `{}` has tenants, and Stock alerts counts every store's products",
                panel.id()
            )));
        }
        match config.threshold > 0 {
            true => Ok(()),
            false => Err(laravel::Error::msg("STOCK_ALERTS_THRESHOLD is under 1 unit")),
        }
    }
}
# fn main() {}
```

An error stops the startup. The panel's own `on_boot` callbacks run after its plugins' boots and read the same `AnyPanel`. Load per-request data in the request's callbacks, never at boot.

`AnyPanel` reads what a plugin checks at boot:

| Getter | Returns |
|---|---|
| `id` | The panel's ID, such as `admin` |
| `path` | Its path, such as `/admin` |
| `domain` | The host it answers on alone, if any |
| `renderer` | Its renderer's ID, such as `react`, if any |
| `locale`, `locales` | Its default locale, and the locales it has messages for |
| `has_tenancy`, `tenant_model` | Whether its users work inside tenants, and the tenants' model's `TypeId` |
| `resources`, `has_resource::<R>()` | Its resources, its plugins' among them, and whether it registered `R` |
| `plugin_ids`, `has_plugin::<P>()` | Its plugins' IDs, and whether it added `P` |

## Adding a plugin

Choose the panel's ID right after `Panel::new`, before you add plugins. The other order fails the boot:

```text
`.id::<Write>()` comes right after `Panel::new`, but its plugins came before it, bound to the panel `admin`: call `.id` first
```

## Routes

`Panel::routes` mounts routes for guests and users alike; `authenticated_routes` admits signed-in users whom the panel lets in. Both run the panel's own session, locale, CSRF, Inertia and Content Security Policy middleware:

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

A fixed route answers before a resource's slug. A plugin's routes sit outside the tenant group and identify no tenant: use a tenant's page for records that a tenant owns. Each handler authorizes its own operation beyond the panel's admission.

## Stylesheets

`AssetModule::stylesheets` links a module's CSS after the panel's stylesheet, and `Panel::stylesheet` links CSS of its own after the modules'. The page links each stylesheet's URL once, however many modules list it. A plugin compiles its stylesheet on `@halogenhq/core/plugin.css` with the Tailwind CLI, as [Styling a plugin](../extending/asset-modules.md#styling-a-plugin) shows. Local files are checked and versioned by their content; a URL on another origin must be allowed by the policy's `style-src`.

## A plugin of any panel

A generic implementation serves every user type and panel ID. `PanelUser` names the bound that a panel's users meet:

```rust,standalone_crate {title="src/lib.rs"}
use halogen::{Icon, NavigationItem, Panel, PanelId, PanelUser, Plugin};

/// Links each panel that installs it to the shop's status page.
#[derive(Default)]
pub struct StatusLink;

impl<U: PanelUser, P: PanelId> Plugin<U, P> for StatusLink {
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

A concrete implementation binds `Plugin<User, Write>` instead. Calling `id` after adding the plugin doesn't move it to another panel ID.

## Tenants

A resource that a plugin adds to a panel with tenants says whose its records are, or the boot fails:

```text
the `low-stock` resource doesn't say whose its records are, in a panel whose tenants are `Store`: own them with `tenant = Store, tenant_ownership_relationship = ..`, or share them between every tenant with `without_tenant_scope`
```

A plugin's route identifies no tenant by itself, and a plugin that can't serve a panel with tenants refuses it at boot with `has_tenancy`.

## Write events

A plugin listens to the resources' write events, registered from `services`. An `at_dispatch` listener runs inside the write's transaction, so its own writes commit or roll back with the record. The request's tenant is `halogen::tenancy::key`. An event names its resource by slug, so a plugin that follows one of the application's resources compares the event's `resource` with that resource's slug.

## What the boot checks

| Check | The report names |
|---|---|
| A plugin added twice, or two with one ID | The plugins and the ID |
| An unset config section | The plugin and the section |
| An incompatible schema version | The plugin, its bundle's version and this Halogen's |
| A slug that a page or resource shares | Both owners and the slug |
| A component that no module of the plugin lists | The plugin, the component and the target |
| A module's embedded file or namespace | The module and the path |
| A resource without tenant ownership | The resource and the tenant type |
| A problem of what the plugin adds | The plugin, then the problem |

An unset section reads:

```text
- the `stock-alerts` plugin: its config section `StockAlertsConfig` isn't set: derive `laravel::config::Section` for it, and discover it from the plugin's `config`
```

The panel reports every problem at once, and the plugins' boots run only once the check passes. [Boot checks](../reference/boot-errors.md) lists the diagnostics.

## Testing

`assert_plugin_conforms::<User, P, R>()` boots the plugin's default value on an admin panel of its own, without tenants, and round-trips its resources' and hooks' schemas; `assert_plugin_conforms_in` runs the same checks in a panel that the test builds, of another ID or with a tenant. Neither runs `boot` or `services`, nor reads a public file. Test a configured value, its branches and its startup on your panel, and a plugin crate's feature tests on `plugin_app`; [Test server extensions](../testing/extensions.md) describes those tests.

## See also

- How-to: [Build a plugin](build.md)
- How-to: [Package and publish a plugin](publish.md)
- How-to: [Install and configure a plugin](install.md)
- Reference: [Register and serve asset modules](../extending/asset-modules.md)
- Testing: [Test server extensions](../testing/extensions.md)
