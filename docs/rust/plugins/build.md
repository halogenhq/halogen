---
title: Build a plugin
description: Add a stock alert to Shop, protect its download, store reorder points and build a plugin crate with an embedded asset module.
type: how-to
related:
  - plugins/reference
  - plugins/publish
  - extending/render-hooks
  - extending/asset-modules
  - testing/extensions
prerequisites:
  - extending
filament: Plugins
---

Give Shop's admins a sidebar count of active products running low and a CSV they can use to reorder them. Start with Shop's product resource and policy. Keep the threshold in the deployment, the notice's position on the panel and each product's reorder point in the plugin's table.

## Generate the plugin

From the application root, generate a plugin with a [custom element](../../shared/custom-elements.md).

```shell
laravel make:halogen-plugin StockAlerts --element
```

Check the command's output against these files.

| File | What to look for |
|---|---|
| `src/admin/plugins/stock_alerts.rs` | The plugin, config section and notice |
| `src/admin/plugins/stock_alerts/dist/` | The embedded module `stock-alerts.js` and `stock-alerts-notice.js` |
| `resources/js/halogen/stock-alerts-notice.schema.json` | The notice's props |
| `tests/stock_alerts_plugin.rs` | The plugin conformance test |

The generator exports the plugin from `src/admin/plugins/mod.rs` and adds `.plugin::<plugins::StockAlerts>()` in `src/admin/mod.rs`. If it can't insert the call, add the line it prints.

::include[../../../rust/examples/shop/docs/plugins/src/build.rs#plugins/build/2]{meta='title="src/admin/plugins/stock_alerts.rs"'}

`register` places the notice at `SidebarNavEnd`. The panel serves the embedded files under `/vendor/stock-alerts/`. Keep `Plugin::SCHEMA` and the module's `schema(1)` in sync with the schema the browser code expects. The crate version tracks releases separately.

## Add stock alerts and a download

Replace the generated plugin with this implementation. Both the notice and the download call `low_on_stock` so the CSV lists the products the count includes.

::include[../../../rust/examples/shop/docs/plugins/src/build.rs#plugins/build/3]{meta='title="src/admin/plugins/stock_alerts.rs"'}

`StockAlertsConfig` reads `STOCK_ALERTS_THRESHOLD`, ten units by default. On each visit, `props_with` counts active products below that threshold and resolves the download URL. The count spans the catalog, so it ignores the [current page and record](../extending/render-hooks.md#read-the-pages-record). In a tenant catalog, scope both queries to the tenant.

`visible_for(ProductPolicy::create)` hides the notice from staff. A user can still request `GET /admin/stock-alerts/low-stock` directly. Put the route under `authenticated_routes` and check the ability again before reading products. Sort by stock, lowest first, and quote CSV fields containing commas, quotes or line breaks.

## Let each panel place the notice

For a notice above the navigation links, set `StockAlerts::render_hook` and pass the configured value to `plugin_with`.

::include[../../../rust/examples/shop/docs/plugins/src/build.rs#plugins/build/4]{meta='title="src/admin/mod.rs"'}

The default registration puts the notice below the links. A handler can [read the current panel's value](reference.md#reading-the-plugin) with `halogen::plugin::<StockAlerts>().await?`.

Keep [security choices](reference.md#settings-that-only-the-host-sets) with the application. A plugin that calls `guest_access`, `allow_public_files_disk`, `without_history_encryption`, `without_session_lock` or `content_security_policy_report_only` in `register` stops boot.

## Refuse what the plugin can't run with

Once the panel passes its checks, Halogen calls `boot` with `&AnyPanel<User>` and the resolved settings. Refuse a threshold below one unit here. Returning an error stops startup before the team sees a misleading count. Use the [panel's getters](reference.md#boot) to check other dependencies.

## Describe the notice's props

Match the JSON Schema to the serialized `StockAlertsNoticeProps`. A count of zero means the catalog needs no orders.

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
            "description": "How many active products run low.",
            "maximum": 9007199254740991
        },
        "threshold": {
            "type": "integer",
            "minimum": -2147483648,
            "maximum": 2147483647,
            "description": "The number of units that they have fewer of."
        },
        "url": {
            "type": "string",
            "description": "Where their list downloads, as a CSV file."
        }
    },
    "required": [
        "count",
        "threshold",
        "url"
    ],
    "additionalProperties": false
}
```

Generate the browser type from the schema.

```shell
npx json2ts -i 'resources/js/halogen/*.schema.json' -o resources/js/halogen
```

With `contract-checks`, `assert_plugin_conforms` checks fixed props against matching schemas under `resources/js/halogen/`. It uses `MANIFEST_DIR` or the test crate's directory and skips components without schemas. For per-visit props, use `assert_render_hook_props`. It requests `renderHookProps` in a partial reload and checks the value under the notice's `propsKey`.

## Draw the notice in the browser

Register `StockAlertsNotice` in `stock-alerts.js`. In `stock-alerts-notice.js`, show the count and **Download the list** when the count is positive. Leave the element empty at zero.

[Compile the stylesheet](../extending/asset-modules.md#styling-a-plugin) from `@halogenhq/core/plugin.css` into `stock-alerts.css` beside the module. Utilities such as `bg-inset` use panel tokens. Panel and theme utilities take precedence.

## Give the elements words in each locale

Derive [`Catalog`](../../panels/languages.md#label-your-own-fields-from-a-catalog) on the plugin's message enum and export it. Supply `en` and the other JSON catalogs in `#[catalog(..)]` and call `panel.catalog::<StockAlertsText>()` in `register`. An absent English catalog, a missing key in a supplied locale or an undeclared key stops boot. Other panel locales fall back to English. List the plugin's locales in your README. An application adds another, or rewords a message, with the panel's [`catalog_translations`](../../panels/languages.md#translate-a-plugins-catalog).

Pass [labels as props](../extending/custom-components.md#give-the-component-words) and declare them as strings. Use `props_with` for the request's locale. Fixed hook props serialize once in English. Let the element fill placeholders such as `:count`.

## Add it to the panel

Export `StockAlerts` and `StockAlertsConfig` from `crate::admin::plugins`. Register one value per panel. Shop discovers the section in its application crate. A [separate crate](#build-react-components-into-the-plugin) supplies a service provider to discover its own section.

## Keep a product's reorder point

A fast seller may need restocking before it reaches ten units. Add a [related value](../extending/custom-components.md#keep-a-related-value-in-your-own-tables) so an admin can override the threshold per product.

### Create the plugin's table

::include[../../../rust/examples/shop/database/migrations/2026_12_17_100000_create_stock_alert_reorder_points_table.rs#plugins/build/reorder-points-table]{meta='title="database/migrations/2026_12_17_100000_create_stock_alert_reorder_points_table.rs"'}

Key each row by product ID and delete it with the product. Shop runs this migration with its own. A standalone plugin registers migrations through its [provider](reference.md#installation).

### Load and save the point

::include[../../../rust/examples/shop/src/admin/plugins/stock_alerts.rs#plugins/build/reorder-points]{meta='title="src/admin/plugins/stock_alerts.rs"'}

`ReorderPoints` loads a page's points in one query and returns them in product order. Saving `None` removes the override. Return a `Change` for the activity log only when the value changes.

Register `StockAlertsReorderPoint` beside the notice, list `ReorderPoint::COMPONENT` in `components` and draw a whole-number input in `stock-alerts-reorder-point.js`. Send `null` when cleared.

### Count the products below their point

Replace the original query so the notice and CSV use the product's override when present.

::include[../../../rust/examples/shop/src/admin/plugins/stock_alerts.rs#plugins/build/reorder-low-on-stock]{meta='title="src/admin/plugins/stock_alerts.rs"'}

### Add the field to the product form

::include[../../../rust/examples/shop/src/admin/resources/products.rs#plugins/build/reorder-point-field]{meta='title="src/admin/resources/products.rs"'}

`ReorderPoint::related` binds `reorder_below` to the form. The minimum is one unit. Only admins see the field, and archived products keep their value.

Use `TextColumn::related("reorder_below", ReorderPoints)` for the [lazy column](../../tables/relationship-columns.md#lazy) and `TextEntry::related::<ReorderPoints>("reorder_below")` on View. Apply `visible_for(ProductPolicy::create)` to both. The column loads independently.

### What the server does with the point

Field access, conditions and validation apply before `save`. Hidden values stay out of pages, the [HTTP API](../integrations/http-api.md) and [MCP](../integrations/mcp-server.md). The related write follows the product write in the same transaction. Failure rolls both back.

The [edit version](../../resources/lifecycle-hooks.md#stale-saves) covers the point. A stale save writes nothing and returns the stored point in `theirs`. The [activity log](../../resources/activity-log.md) records changes. Boot rejects a name shared with a column or relation, an import column for this field and problems the related value reports.

## Test the plugin

::include[../../../rust/examples/shop/tests/stock_alerts_plugin.rs#plugins/build/7]{meta='title="tests/stock_alerts_plugin.rs"'}

`assert_plugin_conforms` checks registration and the schemas. Use the application tests for providers, async `boot` and requests. A guest should reach login and staff should receive `403`. An admin should download the three-unit product and the seeded studio headphones, without the forty-unit product.

Both Shops run [the reorder point case](https://github.com/halogenhq/halogen/blob/main/conformance/http/samples/related-value.json) for create, validation, stale saves, archived products, staff visibility and MCP writes.

## Build React components into the plugin

For a reusable [React component](../../shared/custom-components.md), generate a separate crate without `--element`. Use a distinct name so you can try it alongside Stock alerts.

```shell
laravel make:halogen-plugin MaintenanceBanner --crate
```

The generator writes `packages/halogen-maintenance-banner/`. It prints the install, build and registration commands for you to apply.

1. In `ui/src/maintenance-banner.ts`, register components with `registerHalogenComponent` from `@halogenhq/core/registry`. List the same names in the Rust asset module's `components`.
2. In `ui/`, run the printed `npm install --save-dev` command for the renderer and build dependencies, then `npm run build`. The generated `vite.config.ts` uses library mode and keeps the [panel's imports](../../shared/asset-module-contract.md) external.
3. Check `rust/dist/` for `maintenance-banner.js`, `manifest.json` and any imported chunks. The build copies them from `ui/dist/`. Rebuild before compiling the crate after each UI change. Cargo embeds the directory with `laravel::embed!("dist")`.
4. From the application root, run `cargo add --path packages/halogen-maintenance-banner/rust`. Add `.plugin::<halogen_maintenance_banner::MaintenanceBanner>()` to the panel in `src/admin/mod.rs`.
5. Keep the generated `Plugin::providers` method. It adds `MaintenanceBannerServiceProvider`, which discovers the crate's config section. The panel brings that provider into the application once. Registering it again in the host would duplicate the setup.

For the custom element path, see The Forge's [Redirects plugin](https://github.com/halogenhq/halogen/blob/main/rust/examples/demo/plugins/redirects/src/lib.rs) and its [embedded module](https://github.com/halogenhq/halogen/blob/main/rust/examples/demo/plugins/redirects/dist/redirects.js). It registers two elements by hand. A panel prefers modules for its renderer and uses the plugin's custom elements as a [fallback](../extending/asset-modules.md#targets). Two loaded modules claiming one component name fail boot.

## See also

- [Package and publish a plugin](publish.md) covers crate tests and releases.
- [Plugin registration and lifecycle](reference.md) lists boot checks.
- [Test server extensions](../testing/extensions.md) covers plugin conformance.
