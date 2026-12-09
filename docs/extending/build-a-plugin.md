---
title: Build a plugin
description: Build a working plugin for Shop with make:halogen-plugin, from its settings to a sidebar notice, a download route, a boot check and its conformance test.
type: how-to
related:
  - extending/plugin-reference
  - extending/publish-a-plugin
  - extending/render-hooks
  - extending/custom-elements
  - testing/extensions
prerequisites:
  - extending/index
filament: Plugins
---

Build a plugin that tells the shop's admins which products run low on stock: a count at the end of the sidebar, a link that downloads the list, and a setting for the reorder level.

Before you start: a plugin gathers what you'd otherwise add to the panel one by one, as [Extending Halogen](index.md) maps out. This guide uses a [render hook](render-hooks.md), a [custom element](custom-elements.md) and a route. The finished plugin is `examples/shop/src/admin/plugins/stock_alerts.rs`.

## Generate the plugin

```shell
laravel make:halogen-plugin StockAlerts --element
```

The command writes:

| File | What it is |
|---|---|
| `src/admin/plugins/stock_alerts.rs` | The plugin, its config section and a notice for the end of the sidebar |
| `src/admin/plugins/stock_alerts/dist/stock-alerts.js` | The plugin's asset module, which registers the notice's element |
| `src/admin/plugins/stock_alerts/dist/stock-alerts-notice.js` | The notice, a custom element |
| `tests/stock_alerts_plugin.rs` | The test that the plugin conforms to the panel's contract |

It exports the plugin from `src/admin/plugins/mod.rs` and adds `.plugin::<plugins::StockAlerts>()` to the panel in `src/admin/mod.rs`. `--element` writes the module as custom elements, so the plugin runs on whatever renderer draws the panel; without it, the module is for the panel's renderer and registers nothing yet.

The plugin it writes already runs:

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

#[derive(Serialize, halogen::TS)]
#[ts(
    crate = "halogen::ts_rs",
    export,
    export_to = "../resources/js/halogen/stock-alerts-notice.gen.ts"
)]
#[serde(rename_all = "camelCase")]
pub struct StockAlertsNoticeProps {}

pub struct StockAlertsNotice;

impl HookComponent for StockAlertsNotice {
    const COMPONENT: &'static str = "StockAlertsNotice";
    type Props = StockAlertsNoticeProps;
}
# fn main() {}
```

The panel creates the plugin with `Default` and hands `register` its config section. `register` adds to the panel with the panel's own builder methods, so anything you can add to a panel, a plugin can: resources, pages, navigation items, render hooks, routes, asset modules. `SCHEMA` and the module's `schema(1)` say which schema version the bundle was built for, and the boot refuses a plugin whose bundle predates the Halogen it runs on.

:::note[Coming from Filament]
A Halogen plugin has no fluent setters such as `->threshold(10)`: the panel builds it with `Default`, so every deploy sets it the same way, through its config section and the environment.
:::

## Write the plugin

The finished plugin fills in the setting, counts the low products for the notice, serves their list, links a stylesheet and checks its setting at boot:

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
            .render_hook_using::<StockAlertsNotice>(RenderHook::SidebarNavEnd, |hook| {
                hook.props_using(move |_admin: User| async move {
                    Ok(StockAlertsNoticeProps {
                        count: low_on_stock(threshold).count().await?,
                        threshold,
                        url: laravel::url::route(download, ())?,
                    })
                })
                .visible(ProductPolicy::create)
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

#[derive(Serialize, halogen::TS)]
#[ts(
    crate = "halogen::ts_rs",
    export,
    export_to = "../resources/js/halogen/stock-alerts-notice.gen.ts"
)]
#[serde(rename_all = "camelCase")]
pub struct StockAlertsNoticeProps {
    /// How many active products run low.
    #[ts(type = "number")]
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

What each part does:

- **The setting.** `StockAlertsConfig` derives `laravel::config::Section`, and its field reads `STOCK_ALERTS_THRESHOLD`, 10 units unless the deploy sets another. A plugin in the application's crate has its section discovered with the application's own. `register` and `boot` receive it, and a handler takes it as a `Section<StockAlertsConfig>` argument.
- **The notice.** `render_hook_using` puts `StockAlertsNotice` at the end of the sidebar's navigation. `props_using` counts the low products on each visit, when the renderer requests the optional `renderHookProps` after a hook enters view. The initial page response doesn't wait for the count. `visible(ProductPolicy::create)` shows it only to the admins, who keep the catalog. [Insert content with render hooks](render-hooks.md#compute-the-props-for-each-user) has the details.
- **The download.** `authenticated_routes` mounts `GET /admin/stock-alerts/low-stock` under the panel's path, behind its middleware and its access rule: a guest goes to the login page. The handler checks `ProductPolicy::create` itself, so a member of the staff gets a `403`. `laravel::url::route(download, ())` gives the notice the route's URL.
- **The module.** `AssetModule::embedded` serves the `dist` directory, which the binary carries, at `/vendor/stock-alerts/`. `components([..])` lists the notice, which the boot checks, and `stylesheets([..])` links the plugin's stylesheet after the panel's own.
- **The boot check.** `boot` runs once the application boots, after the panel's own checks pass. Its error stops the startup, so a threshold of 0, under which no product could run low, never reaches production.

## Write the notice

The notice is the custom element that the generator started. It receives its render hook's props as `props`, computed for each visit, and renders nothing while no product runs low:

```js {title="src/admin/plugins/stock_alerts/dist/stock-alerts-notice.js"}
/** @typedef {import('@halogenhq/core').HalogenHookElement<import('../../../../../resources/js/halogen/stock-alerts-notice.gen').StockAlertsNoticeProps>} Notice */
class StockAlertsNotice extends HTMLElement {
    /** @type {Notice['props'] | undefined} */
    #props;

    /** @param {Notice['props']} props */
    set props(props) {
        this.#props = props;
        this.#render();
    }

    connectedCallback() {
        this.#render();
    }

    #render() {
        if (!this.isConnected || !this.#props) return;
        this.replaceChildren();
        const { count, threshold, url } = this.#props;
        if (count === 0) return;
        const notice = this.appendChild(document.createElement('p'));
        notice.className = 'stock-alerts-notice';
        notice.append(`${count === 1 ? '1 product has' : `${count} products have`} fewer than ${threshold} units. `);
        const link = notice.appendChild(document.createElement('a'));
        link.href = url;
        link.download = 'low-stock.csv';
        link.textContent = 'Download the list';
    }
}

customElements.define('stock-alerts-notice', StockAlertsNotice);
```

The module registers it under the name that `StockAlertsNotice::COMPONENT` gives, with the plugin's ID as the tag's prefix:

```js {title="src/admin/plugins/stock_alerts/dist/stock-alerts.js"}
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('StockAlertsNotice', 'stock-alerts-notice', () => import('./stock-alerts-notice.js'));
```

`cargo test` exports `StockAlertsNoticeProps` to `resources/js/halogen/stock-alerts-notice.gen.ts`, which the JSDoc reads, so an editor checks the element's use of `count`, `threshold` and `url`.

## Style the notice

The element renders into its light DOM, so the plugin's stylesheet reaches it. It reads the panel's design tokens, which follow light and dark mode and the brand color:

```css {title="src/admin/plugins/stock_alerts/dist/stock-alerts.css"}
.stock-alerts-notice {
    padding: 0.5rem 1rem;
    font-size: 0.875rem;
    color: var(--muted-foreground);
}

.stock-alerts-notice a {
    color: var(--primary-text);
    text-decoration: underline;
    text-underline-offset: 4px;
}
```

A plugin's stylesheet travels with its module, so the application's [theme](themes.md) needs no change.

## Set it per deploy

```shell
STOCK_ALERTS_THRESHOLD=25
```

Set it in `.env` or the deploy's environment. With `STOCK_ALERTS_THRESHOLD=0`, the application refuses to start, with the error that `boot` returns.

## Test the plugin

The generator wrote the conformance test. The shop's adds a feature test of the download:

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

`assert_plugin_conforms` registers the plugin in a panel of its own, drawn by the renderer it names, with its default config section, and runs `Panel::check` (see [the checks](plugin-reference.md#what-the-boot-checks)): the schema version, the ID, the slugs, and a module behind every component it renders. It also checks that each of its resources and render hooks reads back as the schema types that the renderer is generated from. The helper doesn't run the plugin's async `boot` or check public files on disk. The application's startup runs those checks with its deployed configuration. [Test plugins, stores and renderers](../testing/extensions.md) covers both.

## Build React components into the plugin

A plugin's components may be React components instead of custom elements. They then run only on panels that React draws, and the plugin's module targets `React`:

```shell
laravel make:halogen-plugin StockAlerts
```

The module starts empty. Write the components in TypeScript beside the plugin, and build them into `dist` with Vite's library mode, leaving external every specifier that the panel's import map shares:

```ts {title="vite.stock-alerts.config.ts"}
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';

export default defineConfig({
    plugins: [react()],
    publicDir: false,
    build: {
        outDir: 'src/admin/plugins/stock_alerts/dist',
        emptyOutDir: false,
        lib: {
            entry: 'src/admin/plugins/stock_alerts/resources/stock-alerts.ts',
            formats: ['es'],
            fileName: () => 'stock-alerts.js',
        },
        rolldownOptions: {
            external: [
                '@halogenhq/core',
                '@halogenhq/core/registry',
                '@inertiajs/core',
                'react',
                'react/jsx-runtime',
                'react-dom',
                '@inertiajs/react',
                '@halogenhq/react',
                '@tiptap/core',
                /^@ui-sdk\//,
            ],
            output: { chunkFileNames: '[name].js' },
        },
    },
});
```

```shell
npx vite build --config vite.stock-alerts.config.ts
```

The module registers each component with `registerHalogenComponent`, and the plugin lists it in the module's `components([..])`:

```ts {title="src/admin/plugins/stock_alerts/resources/stock-alerts.ts"}
import { registerHalogenComponent } from '@halogenhq/core/registry';

registerHalogenComponent('StockAlertsNotice', () => import('./stock-alerts-notice'));
```

Commit `dist`: the binary embeds it at compile time, so a build without it fails, and the plugin needs no Node to run. A plugin that supports several renderers brings one module per renderer, each listing what it registers; the panel loads the one of its renderer, and the custom-element modules on any. [Publish a plugin](publish-a-plugin.md) covers a plugin for other applications.

## Troubleshooting

### The panel fails to boot: none of the plugin's asset modules lists the component

```text
the `stock-alerts` plugin's render hook `sidebarNavEnd` renders the component `StockAlertsNotice`, which none of the plugin's asset modules for the renderer `react` or for custom elements lists: register it in one, and list it, as in `AssetModule::new::<React>(url).components(["StockAlertsNotice"])` or `AssetModule::new::<CustomElements>(url).components(["StockAlertsNotice"])`
```

The module's `components([..])` leaves the name out, or the only module that lists it targets another renderer. List the name in the module that registers it.

### The panel fails to boot: the module doesn't say its schema version

```text
the `stock-alerts` plugin's asset module `stock-alerts/stock-alerts.js` doesn't say which schema version its bundle was built for: list it, as in `.schema(1)`
```

Every module of a plugin lists the version that its bundle was built for, the same as the plugin's `SCHEMA`.

### The application doesn't start: the threshold

The deploy set `STOCK_ALERTS_THRESHOLD` to 0 or below, and `boot` refused it. Set a positive number of units.

## See also

- Reference: [`Plugin`](plugin-reference.md)
- How-to: [Publish a plugin](publish-a-plugin.md)
- Reference: [Render hook places](render-hook-places.md)
- Testing: [Test plugins, stores and renderers](../testing/extensions.md)
