---
title: Plugin registration and lifecycle
description: The Plugin trait, its versions and value per panel, configuration, installation, registration, the settings and widgets it adds, boot, routes and checks.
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
| `MANIFEST_DIR` | `Option<&'static str>`, the plugin crate's directory, where the conformance check reads its components' schemas; `None` by default |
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

## Crate directory [#manifest-dir]

`MANIFEST_DIR` names the directory of the crate that the plugin ships in, `Some(env!("CARGO_MANIFEST_DIR"))`, as `make:halogen-plugin --crate` writes it. The conformance check reads each component's `resources/js/halogen/<name>.schema.json` there, so it checks a plugin crate's props in your application's tests as in the crate's own. A plugin of your application leaves it at `None`, and the check reads the schemas of the crate whose tests run.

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

A plugin may add another in `register`, as a suite adds its parts. The provider finds those plugins during `config`: it runs each plugin's `register` there once, on a copy of the panel, with the section that the plugins' `config` read from the environment, or else the section's default, and installs each plugin that it adds. A plugin that another adds only under a setting of your application's config files, which run after that, isn't found, and the boot fails, since neither its `config` nor its `services` ran:

```text
the panel at `/admin` can't boot:
- the plugin `stock-alerts` is added under a setting of the application's config files, which run after the plugins' `config`, so neither its `config` nor its `services` ran: add it under a setting that the environment sets, or always
```

## Registration [#register]

`register` returns the panel with the plugin's resources, pages, render hooks, routes, navigation items, widgets, stylesheets and asset modules added, through the panel's own builder methods. The panel registers its plugins once the configuration is final, after your panel's builder, in the order they were added; a plugin that adds another registers it after itself. Since the provider also runs `register` during `config` to find the plugins it adds, `register` builds the panel and does nothing else. What a plugin adds goes through the panel's checks as the application's own does, and the boot report names the plugin beside each problem it causes.

## The panel's settings [#settings]

A plugin sets the panel's settings with the setters your panel uses. Some setters add to what the panel holds, and the others hold one value, which your panel or one plugin sets.

### Settings that add up

| Setter | Adds |
|---|---|
| `navigation_group` | A sidebar group, after those added before. A group of a label added before keeps its place, its icon and its collapsing, and takes from the later group the settings it leaves unset |
| `navigation_groups` | Each of its groups, as `navigation_group` adds them |
| `multi_factor_authentication_provider` | A second factor after the panel's providers, or the panel's only one when it has none |
| `content_security_policy` | What its closure adds to the policy it receives, as the panel and the plugins before it left it |
| `widget`, `widget_with` | A widget of the home dashboard, after the dashboard's own, as [Dashboard widgets](#widgets) describes |
| `resources_with` | Actions and columns on every resource's list, the plugins' resources among them, as [Add actions and columns to every resource](../resources/list-page.md#add-actions-and-columns-to-every-resource) describes |
| `authorize_with` | A hook that answers the panel's policy checks ahead of the policies, after the hooks added before, as [Answer before the policies](../resources/authorization.md#answer-before-the-policies) describes |

A plugin that files its link under a group of the shop's adds that group, so the sidebar has it on a panel that doesn't declare it, and keeps the panel's own where it does:

```rust,standalone_crate {title="src/admin/plugins/supplier_catalog.rs"}
# use app::*;
use halogen::csp::Directive;
use halogen::{Icon, NavigationGroup, NavigationItem, Panel, Plugin};

use crate::admin::Department;
use crate::models::User;

/// Links the catalog to the supplier's, whose product photos the team pastes into
/// descriptions.
#[derive(Default)]
pub struct SupplierCatalog;

impl Plugin<User> for SupplierCatalog {
    const ID: &'static str = "supplier-catalog";
    const SCHEMA: u32 = 1;
    type Config = ();

    fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
        let catalog = NavigationGroup::new(Department::Catalog).icon(Icon::Package);
        panel
            .navigation_group(catalog)
            .navigation_item(
                NavigationItem::new("Supplier catalog")
                    .url("https://supplier.example/catalog")
                    .icon(Icon::Truck)
                    .group(Department::Catalog)
                    .open_url_in_new_tab(),
            )
            .content_security_policy(|csp| {
                csp.add(Directive::ImgSrc, ["https://images.supplier.example"])
            })
    }
}
# fn main() {}
```

On Shop's panel, which declares Catalog with the `Store` icon, the group keeps that icon and its place; on a panel that declares no Catalog, the plugin's group follows the panel's groups with the `Package` icon. The policy keeps the sources that the panel allowed, and allows the supplier's images too. A closure that builds a policy of its own, rather than adding to the one it receives, drops the sources before it and fails the boot, as does a plugin's change to where the reports go or whether the policy only reports, after the panel set it. Two second factors of one ID fail the boot too, whoever adds them; [Multi-factor authentication](../users-and-access/mfa.md#add-a-provider-of-your-own) describes a provider.

### Settings of one value

Every other setting holds one value: the brand and its logos, the touch icon and the manifest, `colors`, `theme`, the default theme mode and the theme switcher, `theme_color`, the fonts, `density`, the content widths, `form_defaults`, the panel's path, domain and renderer, its locale and time zone, the login, registration and password reset pages and their slugs, the profile, `multi_factor_authentication` as a whole, the tenants' settings, where the toasts and the bell sit, the files disk, the upload and login limits, and the navigation's builder. A later call of the panel's replaces its earlier one. A plugin that sets one of them after your panel did, or after another plugin did, fails the boot, which names the plugin and the setting:

```text
the panel at `/admin` can't boot:
- the `midnight-theme` plugin: it sets `colors`, which the panel sets as well: keep one, by dropping the panel's or by configuring the plugin without its own
```

Your panel settles it: drop its own call and leave the setting to the plugin, or configure the plugin without its own value, through a setter that the plugin offers. On a panel that leaves the colors unset, a theme plugin that sets them boots.

## Dashboard widgets [#widgets]

`Panel::widget::<W>()` adds a widget to the panel's home dashboard, after the widgets that the dashboard lists, as Filament's `$panel->widgets()` does. It is how a plugin brings a widget to your dashboard. `widget_with::<W>(|widget| ..)` sets the widget's options as a dashboard's `add_with` does, such as `eager()` or `visible_for`. The widget reads no dashboard's filters, so its `Filters` is `()`:

```rust,standalone_crate {title="src/admin/plugins/stock_alerts.rs"}
# use app::*;
use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};
use halogen::{Panel, Plugin};

use crate::models::{Product, ProductStatus, User};

/// The active products that sold out.
#[derive(Widget)]
pub struct OutOfStock;

impl Widget for OutOfStock {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let sold_out = context
            .scope::<Product>(Product::query())
            .filter(Product::status.eq(ProductStatus::Active))
            .filter(Product::stock.eq(0));
        Ok(StatsOverviewWidget::new([
            Stat::count::<Product>().query(sold_out).label("Out of stock").await?,
        ]))
    }
}

#[derive(Default)]
pub struct StockAlerts;

impl Plugin<User> for StockAlerts {
    const ID: &'static str = "stock-alerts";
    const SCHEMA: u32 = 1;
    type Config = ();

    fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
        panel.widget::<OutOfStock>()
    }
}
# fn main() {}
```

The home dashboard shows a widget that it lists itself in its own place, once. It leaves out a panel's widget that its `widgets` names with `without`:

```rust,standalone_crate {title="src/admin/dashboard.rs"}
# use app::*;
# use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};
# #[derive(Widget)]
# pub struct OutOfStock;
# impl Widget for OutOfStock {
#     type User = User;
#     type Filters = ();
#     type Content = StatsOverviewWidget;
#     async fn content(_context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
#         Ok(StatsOverviewWidget::new([Stat::new("Out of stock", 0)]))
#     }
# }
use halogen::widgets::Widgets;
use halogen::{Dashboard, PanelPage};

use crate::admin::widgets::{OrdersByStatus, RevenuePerWeek, ShopOverview};
use crate::models::User;

/// The panel's home page: how the shop did over the last month.
pub struct ShopDashboard;

impl PanelPage for ShopDashboard {
    type User = User;
    const SLUG: &'static str = "";
}

impl Dashboard for ShopDashboard {
    type Filters = ();

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets
            .add_with::<ShopOverview>(|widget| widget.eager())
            .add::<RevenuePerWeek>()
            .add::<OrdersByStatus>()
            .without::<OutOfStock>()
    }
}
# fn main() {}
```

A dashboard at a slug of its own shows none of the panel's widgets, and a panel without a home dashboard shows them nowhere. The boot refuses a widget that the panel adds twice, one placed on a resource's page with `on`, one whose name a widget of the home dashboard's own type shares, a `without` on a dashboard at a slug, and a `without` of a widget that the panel doesn't add:

```text
the panel at `/admin` can't boot:
- ShopDashboard leaves out the widget `out-of-stock`, which the panel doesn't add: drop the `without`
```

A custom widget's component goes through the same manifest check as the plugin's other components. [Build a dashboard](../widgets/dashboards.md) describes the home dashboard and its grid.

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

## Asset modules

A plugin's components come from its own asset modules, which it adds with `asset_module` in `register`. A plugin may carry a module for each renderer it supports and custom elements for the others: a panel loads the plugin's modules for its renderer, and the plugin's custom-element modules only when the plugin has no module for that renderer. So one component can ship as a React component and as a custom element without registering twice. Two modules that a page loads and that list one name fail the boot. [Targets](../extending/asset-modules.md#targets) shows a plugin with both kinds.

## Stylesheets

`AssetModule::stylesheets` links a module's CSS after the panel's stylesheet, and `Panel::stylesheet` links CSS of its own after the modules'. The page links each stylesheet's URL once, however many modules list it, and only the stylesheets of the modules that it loads. A plugin compiles its stylesheet on `@halogenhq/core/plugin.css` with the Tailwind CLI, as [Styling a plugin](../extending/asset-modules.md#styling-a-plugin) shows. Local files are checked and versioned by their content; a URL on another origin must be allowed by the policy's `style-src`.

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
| A plugin that another adds only under a setting of the application's config files | The plugin |
| An incompatible schema version | The plugin, its bundle's version and this Halogen's |
| A slug that a page or resource shares | Both owners and the slug |
| A setting of one value that the panel or another plugin sets as well | The plugin, the setting and who set it first |
| A policy that drops a source allowed before it | The plugin |
| Two second factors of one ID | The ID |
| A widget added twice, placed with `on`, or named as one of the home dashboard's | The widget's name |
| A dashboard's `without` that leaves out no widget of the panel | The dashboard and the widget's name |
| A component that the plugin's loaded modules don't list | The plugin, the component and the renderer |
| Two loaded modules that list one name | Both modules and the name |
| A module's embedded file or namespace | The module and the path |
| A resource without tenant ownership | The resource and the tenant type |
| A problem of what the plugin adds | The plugin, then the problem |

An unset section reads:

```text
- the `stock-alerts` plugin: its config section `StockAlertsConfig` isn't set: derive `laravel::config::Section` for it, and discover it from the plugin's `config`
```

The panel reports every problem at once, and the plugins' boots run only once the check passes. [Boot checks](../reference/boot-errors.md) lists the diagnostics.

## Testing

`assert_plugin_conforms::<User, P, R>()` boots the plugin's default value on an admin panel of its own, without tenants, and round-trips its resources' and hooks' schemas; with the `contract-checks` feature it also checks the props that the panel sets once on the plugin's components against their schemas in the crate that `MANIFEST_DIR` names. `assert_plugin_conforms_in` runs the same checks in a panel that the test builds, of another ID or with a tenant. Neither runs `boot` or `services`, nor reads a public file. Test a configured value, its branches and its startup on your panel: `assert_panel_boots` reports a setting that your panel and the plugin both set, and `assert_widget_visible::<W>()` finds a plugin's widget on your home dashboard. A plugin crate's feature tests run on `plugin_app`; [Test server extensions](../testing/extensions.md) describes those tests.

## See also

- How-to: [Build a plugin](build.md)
- How-to: [Install and configure a plugin](install.md)
- Reference: [Register and serve asset modules](../extending/asset-modules.md)
- How-to: [Build a dashboard](../widgets/dashboards.md)
- Testing: [Test server extensions](../testing/extensions.md)
