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

Build a stock-alert plugin for Shop's admins, with a count in the sidebar, a CSV download and a reorder threshold that each deployment sets.

Before you start: read [Extending Halogen](../extending/index.md). This guide combines a [render hook](../extending/render-hooks.md), a [custom element](../extending/custom-elements.md) and an authenticated route. Shop keeps the finished Rust implementation in [`src/admin/plugins/stock_alerts.rs`](https://github.com/halogenhq/halogen/blob/main/rust/examples/shop/src/admin/plugins/stock_alerts.rs).

## Generate the plugin

```shell
laravel make:halogen-plugin StockAlerts --element
```

| File | What it is |
|---|---|
| `src/admin/plugins/stock_alerts.rs` | The plugin, its config section and a notice for the end of the sidebar |
| `src/admin/plugins/stock_alerts/dist/stock-alerts.js` | The plugin's asset module, which registers the notice's element |
| `src/admin/plugins/stock_alerts/dist/stock-alerts-notice.js` | The notice, a custom element |
| `resources/js/halogen/stock-alerts-notice.schema.json` | The JSON Schema of the notice's props, from which its TypeScript types are generated |
| `tests/stock_alerts_plugin.rs` | The test that the plugin conforms to the panel's contract |

The command exports `StockAlerts` from `src/admin/plugins/mod.rs` and adds `.plugin::<plugins::StockAlerts>()` to the panel. `--element` supplies a notice that works with every renderer. Without the flag, the plugin starts with an empty module for the panel's renderer.

The generated Rust declaration connects the notice to its embedded module:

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

The panel constructs the plugin with `Default`. Its config section carries the deployment's settings, and `register` returns the panel with the plugin's additions. The plugin and its module both declare the schema version that their assets implement.

:::note[Coming from Filament]
Configure a Halogen plugin through its config section and environment variables. The panel constructs it with `Default` instead of receiving an instance configured through fluent setters.
:::

## Write the plugin

Replace the generated implementation with the stock query, the download handler and the threshold check:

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

`StockAlertsConfig` reads `STOCK_ALERTS_THRESHOLD`, which defaults to 10. The application's config discovery finds this section, and `register`, `boot` and the route handler receive its configured value.

The hook counts the active products below the threshold. `visible_for(ProductPolicy::create)` limits both the notice and its props to the users whose policy allows that ability, Shop's admins. The renderer requests the computed count through `renderHookProps` once the hook comes into view; [Compute the props for each user](../extending/render-hooks.md#compute-the-props-for-each-user) explains that request.

The download route runs behind the panel's authentication, and the handler then authorizes `ProductPolicy::create`. Staff receive `403`; admins receive the active products ordered by stock. The CSV helper quotes fields that contain commas, quotes or line breaks.

`boot` rejects a threshold of zero or less once the panel's checks pass, and its error stops the application from starting.

## Describe the notice's props

The props that the Rust struct serializes are described for the browser by `resources/js/halogen/stock-alerts-notice.schema.json`, which the generator wrote with no properties. Give it one property per field, under the names that serde writes:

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

Generate its TypeScript with json-schema-to-typescript's `json2ts`, which writes `stock-alerts-notice.schema.d.ts` beside it:

```shell
npx json2ts -i 'resources/js/halogen/*.schema.json' -o resources/js/halogen
```

Run it again whenever the props change, so the element's types follow the struct.

## Write the notice

The element receives `count`, `threshold` and `url` as hook props, and leaves its content empty when no product runs low:

```js {title="src/admin/plugins/stock_alerts/dist/stock-alerts-notice.js"}
/** @typedef {import('@halogenhq/core').HalogenHookElement<import('../../../../../resources/js/halogen/stock-alerts-notice.schema').StockAlertsNoticeProps>} Notice */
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

The JSDoc type imports `StockAlertsNoticeProps` from the generated `stock-alerts-notice.schema.d.ts`. Register the element under the same name as `StockAlertsNotice::COMPONENT`:

```js {title="src/admin/plugins/stock_alerts/dist/stock-alerts.js"}
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('StockAlertsNotice', 'stock-alerts-notice', () => import('./stock-alerts-notice.js'));
```

The embedded module is served from `/vendor/stock-alerts/`, and relative imports keep its files together.

## Style the notice

Add the stylesheet that the module lists:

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

The element uses the light DOM, so the stylesheet reaches its content, and the inherited tokens follow the panel's mode and colors. The plugin carries this CSS with its assets, so the application's [theme](../extending/themes.md) needs no extra source.

## Set it per deploy

```shell
STOCK_ALERTS_THRESHOLD=25
```

Set the variable in `.env` or in the deployment's environment. A value of zero or less fails the plugin's boot check.

## Test the plugin

Keep the generated conformance test, and check the download's authorization and contents:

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

`assert_plugin_conforms` registers the plugin with its default config on a standalone panel and checks its [registrations, schema versions](reference.md#what-the-boot-checks) and schema round trips. It doesn't run the async `boot` or inspect public files, so test the deployed configuration through the application's startup as well; [Test plugins, stores and renderers](../testing/extensions.md) covers the difference.

## Build React components into the plugin

For a plugin that serves React panels only, generate the module for the renderer:

```shell
laravel make:halogen-plugin StockAlerts
```

Write its components beside the plugin and build them into `dist` with Vite's library mode:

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

The externals match the panel's shared import-map entries. Register each component in the source module and list it in the Rust module's manifest:

```ts {title="src/admin/plugins/stock_alerts/resources/stock-alerts.ts"}
import { registerHalogenComponent } from '@halogenhq/core/registry';

registerHalogenComponent('StockAlertsNotice', () => import('./stock-alerts-notice'));
```

The components type their props from the same generated `.schema.d.ts` files as the element does. Commit `dist`, which the crate embeds at compile time. A plugin that supports several renderers can ship a module for each, and the panel loads the modules for its renderer along with every custom-element module. [Publish a plugin](publish.md) covers distributing the crate.

## Troubleshooting

### The panel fails to boot: none of the plugin's asset modules lists the component

```text
the `stock-alerts` plugin's render hook `sidebarNavEnd` renders the component `StockAlertsNotice`, which none of the plugin's asset modules for the renderer `react` or for custom elements lists: register it in one, and list it, as in `AssetModule::new::<React>(url).components(["StockAlertsNotice"])` or `AssetModule::new::<CustomElements>(url).components(["StockAlertsNotice"])`
```

List the component in one of the plugin's own modules, for the panel's renderer or for custom elements.

### The panel fails to boot: the module doesn't say its schema version

```text
the `stock-alerts` plugin's asset module `stock-alerts/stock-alerts.js` doesn't say which schema version its bundle was built for: list it, as in `.schema(1)`
```

Set the module's `schema` to the version its assets implement, matching the plugin's `SCHEMA`.

### The application doesn't start: the threshold

Set `STOCK_ALERTS_THRESHOLD` to a positive number. The plugin rejects a value of zero or less.

## See also

- Reference: [`Plugin`](reference.md)
- How-to: [Publish a plugin](publish.md)
- Reference: [Render hook places](../extending/render-hooks.md)
- Testing: [Test plugins, stores and renderers](../testing/extensions.md)
