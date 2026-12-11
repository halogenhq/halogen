---
title: Build a plugin
description: Build stock alerts for Shop with a sidebar notice that each panel places, an authorized CSV download, deployment settings and a conformance test.
type: how-to
related:
  - plugins/reference
  - plugins/publish
  - extending/render-hooks
  - extending/custom-elements
  - testing/extensions
prerequisites:
  - extending
filament: Plugins
---

Build Stock alerts as one plugin: admins read in the sidebar how many products run low on stock, and download their list to reorder them. Each panel decides in code where the notice shows, and the deployment decides the threshold. The plugin builds on [extension points](../extending/index.md) and Shop's product policy.

## Generate the plugin

```shell
laravel make:halogen-plugin StockAlerts --element
```

The generator writes the plugin with its config section and its notice, the embedded directory of its asset module and a conformance test, then prints the line that adds the plugin to the panel. `--element` draws the notice as a custom element, which every renderer hosts; `--crate` writes a library crate of its own under `packages/`.

The generated declaration gives the plugin its ID and its schema version:

```rust,standalone_crate {title="src/admin/plugins/stock_alerts.rs"}
# use app::*;
use halogen::{AssetModule, CustomElements, HookComponent, Panel, Plugin, RenderHook};
use laravel::config::Section;
use laravel::embed::Embedded;
use serde::Serialize;

use crate::models::User;

/// The settings of the Stock Alerts plugin: each field reads the environment variable
/// that its `#[env(..)]` names, such as `#[env("STOCK_ALERTS_ENABLED", default = true)]`.
#[derive(Clone, Section)]
pub struct StockAlertsConfig {}

/// The plugin's asset module and the files it imports, which the plugin embeds, so that
/// the application needs no copy of them in `public`. The panel serves them at
/// `/vendor/stock-alerts/`.
const BUNDLE: Embedded = laravel::embed!("src/admin/plugins/stock_alerts/dist");

#[derive(Default)]
pub struct StockAlerts;

impl Plugin<User> for StockAlerts {
    const ID: &'static str = "stock-alerts";
    // The schema version that the bundle in `dist` was built for, which its module lists.
    const SCHEMA: u32 = 1;
    type Config = StockAlertsConfig;

    fn register(&self, panel: Panel<User>, _config: &StockAlertsConfig) -> Panel<User> {
        panel
            .render_hook::<StockAlertsNotice>(
                RenderHook::SidebarNavEnd,
                StockAlertsNoticeProps {},
            )
            .asset_module(
                AssetModule::embedded::<CustomElements>(
                    "stock-alerts",
                    BUNDLE,
                    "stock-alerts.js",
                )
                .components([StockAlertsNotice::COMPONENT])
                .schema(1),
            )
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockAlertsNoticeProps {}

pub struct StockAlertsNotice;

impl HookComponent for StockAlertsNotice {
    const COMPONENT: &'static str = "StockAlertsNotice";
    type Props = StockAlertsNoticeProps;
}
# fn main() {}
```

`Plugin<User>` serves the panels of Shop's users under the default panel ID. `SCHEMA` is the schema version that the bundle was built for, which is apart from the crate's release number.

## Add stock alerts and a download

Replace the generated declaration with the store's feature:

```rust,standalone_crate {title="src/admin/plugins/stock_alerts.rs"}
# use app::*;
use halogen::{
    AnyPanel, AssetModule, CustomElements, HookComponent, HookPage, Panel, Plugin,
    RenderHook,
};
use laravel::auth::Authenticated;
use laravel::config::Section;
use laravel::db::Builder;
use laravel::embed::Embedded;
use laravel::http::{IntoResponse, Response, header};
use serde::Serialize;

use crate::models::{Product, ProductPolicy, ProductStatus, User};

/// The settings of the Stock alerts plugin, which the deploy sets.
#[derive(Clone, Section)]
pub struct StockAlertsConfig {
    /// An active product with fewer units in stock than this runs low.
    #[env("STOCK_ALERTS_THRESHOLD", default = 10)]
    pub threshold: i32,
}

const BUNDLE: Embedded = laravel::embed!("src/admin/plugins/stock_alerts/dist");

/// Counts the products that run low on stock, at the end of the sidebar unless the panel
/// places it elsewhere, for those who reorder them.
#[derive(Default)]
pub struct StockAlerts {
    place: Option<RenderHook>,
}

impl StockAlerts {
    /// Shows the notice at `hook` rather than at the end of the sidebar's navigation.
    pub fn render_hook(mut self, hook: RenderHook) -> Self {
        self.place = Some(hook);
        self
    }
}

impl Plugin<User> for StockAlerts {
    const ID: &'static str = "stock-alerts";
    const SCHEMA: u32 = 1;
    type Config = StockAlertsConfig;

    fn register(&self, panel: Panel<User>, config: &StockAlertsConfig) -> Panel<User> {
        let threshold = config.threshold;
        let place = self.place.unwrap_or(RenderHook::SidebarNavEnd);
        panel
            .render_hook_with::<StockAlertsNotice>(place, |hook| {
                hook.props_with(move |_admin: User, _page: HookPage| async move {
                    Ok(StockAlertsNoticeProps {
                        count: low_on_stock(threshold).count().await?,
                        threshold,
                        url: laravel::url::route(download, ())?,
                    })
                })
                .visible_for(ProductPolicy::create)
            })
            .authenticated_routes(|route| {
                route.get("/stock-alerts/low-stock", download);
            })
            .asset_module(
                AssetModule::embedded::<CustomElements>(
                    "stock-alerts",
                    BUNDLE,
                    "stock-alerts.js",
                )
                .components([StockAlertsNotice::COMPONENT])
                .stylesheets(["stock-alerts.css"])
                .schema(1),
            )
    }

    /// Refuses to start with a threshold that no product could run below.
    async fn boot(
        &self,
        _panel: &AnyPanel<User>,
        config: &StockAlertsConfig,
    ) -> laravel::Result<()> {
        match config.threshold > 0 {
            true => Ok(()),
            false => Err(laravel::Error::msg(format!(
                "STOCK_ALERTS_THRESHOLD is {}, but a product runs low below a number of \
                 units, such as 10",
                config.threshold
            ))),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockAlertsNoticeProps {
    /// How many active products run low.
    pub count: u64,
    /// The number of units that they have fewer of.
    pub threshold: i32,
    /// Where their list downloads, as a CSV file.
    pub url: String,
}

pub struct StockAlertsNotice;

impl HookComponent for StockAlertsNotice {
    const COMPONENT: &'static str = "StockAlertsNotice";
    type Props = StockAlertsNoticeProps;
}

/// `GET /admin/stock-alerts/low-stock`: the products that run low, fewest first, as CSV.
async fn download(
    Authenticated(user): Authenticated<User>,
    config: Section<StockAlertsConfig>,
) -> laravel::Result<Response> {
    ProductPolicy::create(&user).authorize()?;
    let products = low_on_stock(config.threshold)
        .order_by(Product::stock.asc())
        .get()
        .await?;
    let mut csv = String::from("sku,name,stock\n");
    for product in products {
        let (sku, name) = (field(&product.sku), field(&product.name));
        csv.push_str(&format!("{sku},{name},{}\n", product.stock));
    }
    Ok((
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
            (header::CONTENT_DISPOSITION, r#"attachment; filename="low-stock.csv""#),
        ],
        csv,
    )
        .into_response())
}

/// The active products with fewer than `threshold` units in stock.
fn low_on_stock(threshold: i32) -> Builder<Product> {
    Product::query()
        .filter(Product::status.eq(ProductStatus::Active))
        .filter(Product::stock.lt(threshold))
}

/// A CSV field: quoted, with its quotes doubled, when it holds a comma, a quote or a
/// line break.
fn field(text: &str) -> String {
    match text.contains([',', '"', '\n', '\r']) {
        true => format!("\"{}\"", text.replace('"', "\"\"")),
        false => text.to_owned(),
    }
}
# fn main() {}
```

The hook computes the count and the download's URL on each visit, for the users who may create products. Its closure also receives the [`HookPage`](../extending/render-hooks.md#read-the-pages-record) that names the page's resource and record; the notice counts the whole catalog on every page, so it leaves the page aside. The route checks the same ability again before it answers with the CSV, since a hidden notice protects no endpoint. The query reads Shop's whole catalog under its catalog policy; a plugin for a catalog with tenants scopes it to the tenant.

## Let each panel place the notice

The plugin's fields hold what the application decides in code, and its setters build them, as Filament's fluent plugin objects do. `render_hook` takes the notice's place, and `register` reads it from `self`. A panel that wants the notice before its resources adds the plugin with its value:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{Panel, RenderHook};
use halogen_react::React;

use crate::admin::plugins::StockAlerts;
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .plugin_with(StockAlerts::default().render_hook(RenderHook::SidebarNavStart))
}
# fn main() {}
```

`.plugin::<StockAlerts>()` adds the default value, which shows the notice at the end of the sidebar's navigation. A field holds no secret and nothing that the deployment decides: those belong in the config section. A plugin's page, handler, hook or job reads the value of the request's panel with `halogen::plugin::<StockAlerts>().await?`, as [the reference](reference.md#reading-the-plugin) shows.

## Refuse what the plugin can't run with

`register` adds the feature to the panel, and `boot` runs once the panel's boot check has passed, on the panel as its plugins made it. Stock alerts refuses a threshold below one unit, which no product could run below. A boot that depends on the panel reads it through `AnyPanel`'s getters, such as its path, its renderer, its tenancy or another plugin with `has_plugin`; the [reference](reference.md#boot) lists them. An error stops the application's startup with its message.

## Describe the notice's props

Commit a JSON Schema of the notice's props:

```json {title="resources/js/halogen/stock-alerts-notice.schema.json"}
{
    "$schema": "https://json-schema.org/draft/2020-12/schema",
    "title": "StockAlertsNoticeProps",
    "description": "What `StockAlertsNotice` receives as `props`.",
    "type": "object",
    "properties": {
        "count": {
            "type": "integer",
            "minimum": 0,
            "description": "How many active products run low."
        },
        "threshold": {
            "type": "integer",
            "description": "The number of units that they have fewer of."
        },
        "url": {
            "type": "string",
            "description": "Where their list downloads, as a CSV file."
        }
    },
    "required": ["count", "threshold", "url"],
    "additionalProperties": false
}
```

Generate the browser's type from it:

```shell
npx json2ts -i 'resources/js/halogen/*.schema.json' -o resources/js/halogen
```

The Rust struct and the schema describe the same JSON. With the `contract-checks` feature, the conformance check validates the props that the panel sets once with `props`, on each component of the plugin's asset modules, against the component's `resources/js/halogen/<name>.schema.json`. It reads the schemas in the plugin crate that the plugin's `MANIFEST_DIR` names, or else in the crate whose tests run, and leaves a component without a schema unchecked. The notice computes its props with `props_with` on each visit, so no boot sees them: a feature test reads them from the page's partial reload of `renderHookProps`, at the `propsKey` that the notice's registration carries.

## Draw the notice in the browser

The shared [custom-element guide](../../shared/custom-elements.md) covers the element's properties, events and rendering. The module registers `StockAlertsNotice`, the name that the plugin's manifest lists. Ship the module, the element and `stock-alerts.css` in the embedded `dist` directory.

Style the element with the panel's own utilities: a stylesheet that imports `@halogenhq/core/plugin.css` and compiles with the Tailwind CLI gives it `bg-inset`, `text-muted-foreground` or `p-section`, which read the panel's tokens, below the panel's and the theme's utilities. [Styling a plugin](../extending/asset-modules.md#styling-a-plugin) shows the files and the command.

Draw a renderer's own controls with [custom components](../../shared/custom-components.md) instead, and build them as the last section describes.

## Add it to the panel

Add `.plugin::<StockAlerts>()`, or `plugin_with` with a value, to the panel. Shop's section reads `STOCK_ALERTS_THRESHOLD`, 10 units by default, and the application discovers it as it discovers its own sections. A plugin in a crate of its own discovers its section, and adds its migrations and listeners, from the plugin itself, as the [reference](reference.md#installation) shows, so an application installs it with `cargo add` and one line on the panel. [Install and configure a plugin](install.md) covers the application's side.

## Test the plugin

The conformance check and an endpoint test cover different guarantees:

```rust,no_run,test_harness {title="tests/stock_alerts_plugin.rs"}
use app::admin::plugins::StockAlerts;
use app::models::{Product, User};
use halogen::testing::assert_plugin_conforms;
use halogen_react::React;
use laravel::model::create;
use laravel::testing::prelude::*;

#[test]
fn stock_alerts_conforms() {
    assert_plugin_conforms::<User, StockAlerts, React>();
}

#[laravel::test]
async fn admins_download_the_products_that_run_low(
    app: Application,
) -> laravel::Result<()> {
    let low = create!(Product::factory() { stock: 3 }).await?;
    create!(Product::factory() { stock: 40 }).await?;

    let staff = User::factory().staff().create().await?;
    app.get("/admin/stock-alerts/low-stock")
        .acting_as(&staff)
        .await
        .assert_forbidden();
    let admin = User::factory().create().await?;
    let download = app.get("/admin/stock-alerts/low-stock").acting_as(&admin).await;
    download.assert_ok();
    assert_eq!(download.text(), format!("sku,name,stock\n{},{},3\n", low.sku, low.name));
    Ok(())
}
```

Conformance boots the plugin's default value on a panel of its own, round-trips its schemas and, with `contract-checks`, validates the props it sets once against their schemas. The endpoint test checks that staff are refused and that an admin gets the CSV. The application's startup runs the async `boot`, which the conformance check doesn't.

## Build React components into the plugin

A plugin that targets React builds its components with Vite's library mode into the embedded `dist` directory. Keep core, its registry, Inertia and the renderer's runtime specifiers external, as the shared [asset-module contract](../../shared/asset-module-contract.md) lists them, and import the renderer's public primitives rather than bundling a runtime of the plugin's own.

Declare each module's target and schema version. A plugin carries a module for each renderer it supports and custom elements for the others: a panel loads the plugin's modules for its renderer, and its custom-element modules only when the plugin has no module for that renderer. The notice can then ship as a React component and as a custom element under one name, as [Targets](../extending/asset-modules.md#targets) shows. Two modules that a page loads and that list one name fail the boot.

## See also

- How-to: [Package and publish a plugin](publish.md)
- Reference: [Plugin registration and lifecycle](reference.md)
- Reference: [Register and serve asset modules](../extending/asset-modules.md)
- Testing: [Test server extensions](../testing/extensions.md)
