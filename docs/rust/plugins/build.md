---
title: Build a plugin
description: Build stock alerts for Shop with a sidebar notice, an authorized CSV download, deployment settings and a conformance test.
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

Build Stock alerts as one reusable panel registration: admins see low-stock counts and can download products to reorder. Start with [extension boundaries](../extending/index.md) and Shop's product policy.

## Generate the plugin

```shell
laravel make:halogen-plugin StockAlerts --element
```

The generator writes the application plugin, config and component declaration, embedded asset directory and conformance test. It prints the panel registration. `--element` selects a custom element; `--crate` creates a separate package.

The generated declaration establishes its identity and schema:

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

`Plugin<User>` targets the default panel ID and uses a default-constructible plugin instance. `SCHEMA` describes the bundle, rather than the crate's release number.

## Add stock alerts and a download

Replace the generated declaration with the store feature:

```rust,standalone_crate {title="src/admin/plugins/stock_alerts.rs"}
# use app::*;
use halogen::{AssetModule, CustomElements, HookComponent, Panel, Plugin, RenderHook};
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

#[derive(Default)]
pub struct StockAlerts;

impl Plugin<User> for StockAlerts {
    const ID: &'static str = "stock-alerts";
    const SCHEMA: u32 = 1;
    type Config = StockAlertsConfig;

    fn register(&self, panel: Panel<User>, config: &StockAlertsConfig) -> Panel<User> {
        let threshold = config.threshold;
        panel
            .render_hook_with::<StockAlertsNotice>(RenderHook::SidebarNavEnd, |hook| {
                hook.props_with(move |_admin: User| async move {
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
        _panel: &Panel<User>,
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

The hook loads the count and download URL for users permitted to create products. The authenticated route separately enforces that ability before returning CSV. Hidden content alone cannot protect the endpoint.

`register` adds the feature; `boot` rejects an invalid threshold after panel checks. The query deliberately reads Shop's catalog under its catalog policy. In a different application, use resource scope and tenant restrictions for restricted catalogs.

## Describe the component props

Commit a JSON Schema for the custom props:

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

Generate the browser declaration from that schema:

```shell
npx json2ts -i 'resources/js/halogen/*.schema.json' -o resources/js/halogen
```

Keep the Rust serialization and schema aligned. Use `assert_custom_props` for representative values, including the count, threshold and URL.

## Provide the browser implementation

The shared [custom-element guide](../../shared/custom-elements.md) owns the properties, events and rendering. The module registers `StockAlertsNotice`; the Rust manifest lists the same name. Ship the module, implementation and `stock-alerts.css` within the embedded `dist` directory.

Use [custom components](../../shared/custom-components.md) instead when building renderer-specific controls. Browser source belongs to that shared contract rather than a separate Rust-only interface.

## Register and configure the plugin

Add `.plugin::<StockAlerts>()` on the consuming panel. The local config section reads `STOCK_ALERTS_THRESHOLD`, defaulting to ten units. [Install and configure a plugin](install.md) covers package providers, panel identity and deployment checks.

## Test the feature

The conformance helper and focused endpoint test cover different guarantees:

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

Conformance checks the default registration and schema round trips. The endpoint test verifies staff refusal and the admin's CSV contents. Application startup also exercises async `boot`; the structural helper doesn't run it.

## Build React components into the plugin

When targeting React, use the standard Vite library build and write output to the embedded `dist` directory. Keep core, registry, Inertia and declared renderer runtime specifiers external according to the shared [asset-module contract](../../shared/asset-module-contract.md). Import the renderer's public primitives rather than bundling a separate runtime.

Declare each compatible module's target and schema. A plugin can supply several renderer targets; the panel loads its match and custom elements.

## See also

- How-to: [Package and publish a plugin](publish.md)
- Reference: [Plugin registration and lifecycle](reference.md)
- Reference: [Asset modules](../extending/asset-modules.md)
- Explanation: [Plugins](index.md)
