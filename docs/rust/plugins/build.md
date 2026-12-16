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

Show admins how many active products need reordering and let them download the list as CSV. Each panel places the notice in its own sidebar. The deployment sets the stock threshold. Start with the [panel extension points](../extending/index.md) and Shop's product policy.

## Generate the plugin

Create Stock Alerts in the application. Choose `--element` so the notice can run on any renderer.

```shell
laravel make:halogen-plugin StockAlerts --element
```

The generator writes the plugin, config section, notice, asset directory and conformance test. It adds the plugin to the panel when it finds the builder. Otherwise it prints the registration to add. Use `--crate` for a [separate library](publish.md) under `packages/`.

Read the generated `StockAlerts` implementation first. It implements `Plugin<User>` for the default panel ID. `register` places `StockAlertsNotice` at `SidebarNavEnd` with empty props and registers its JavaScript entry.

::include[../../../rust/examples/shop/docs/plugins/src/build.rs#plugins/build/2]{meta='title="src/admin/plugins/stock_alerts.rs"'}

`BUNDLE` embeds the module and its imports under the `stock-alerts` namespace. `SCHEMA` and the module's `schema(1)` identify the format the assets understand. This number is independent of the crate release.

## Add stock alerts and a download

Replace the generated file with the stock check and download handler. `StockAlertsConfig` reads `STOCK_ALERTS_THRESHOLD` with a default of ten. `low_on_stock` returns a `Builder<Product>` that selects active products with fewer units than that threshold.

::include[../../../rust/examples/shop/docs/plugins/src/build.rs#plugins/build/3]{meta='title="src/admin/plugins/stock_alerts.rs"'}

The notice and the CSV use the same query. When the browser asks for the notice, `props_with` counts matching products and resolves the URL of `download`. The count covers Shop's whole catalog, so the closure doesn't need the current [`HookPage`](../extending/render-hooks.md#read-the-pages-record).

`visible_for` shows the link to users who pass `ProductPolicy::create`. The authenticated route checks that ability again before loading products. Its response lists the lowest stock first. `field` quotes names and SKUs containing commas, quotes or line breaks.

For tenant-specific inventory, scope both queries to the tenant and serve the download through a route with tenant context.

## Let each panel place the notice

`StockAlerts::render_hook` records a location on the plugin value. `register` reads it from `self`. To show the notice above the links, import `StockAlerts` from `crate::admin::plugins` and pass a value with `SidebarNavStart` to `plugin_with`.

::include[../../../rust/examples/shop/docs/plugins/src/build.rs#plugins/build/4]{meta='title="src/admin/mod.rs"'}

A choice that weakens the panel's security stays with the host. The boot check refuses a plugin whose `register` calls `guest_access`, `allow_public_files_disk`, `without_history_encryption`, `without_session_lock` or `content_security_policy_report_only`. Ask for the [setting](reference.md#settings-that-only-the-host-sets) in your README instead.

`.plugin::<StockAlerts>()` uses the default location at the end of navigation. A page or handler can [read the serving panel's value](reference.md#reading-the-plugin) with `halogen::plugin::<StockAlerts>().await?`.

## Refuse what the plugin can't run with

The async `boot` method receives `&AnyPanel<User>` and the resolved section after the panel passes its own checks. A threshold below one returns an error and stops startup. Use the [panel getters](reference.md#boot) to check requirements such as another plugin or a particular tenancy setup.

## Describe the notice's props

Write a JSON Schema that matches the serialized `StockAlertsNoticeProps`. Require the count, threshold and download URL. The count can be zero.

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

Generate the frontend declaration from the schema.

```shell
npx json2ts -i 'resources/js/halogen/*.schema.json' -o resources/js/halogen
```

With `contract-checks`, plugin conformance checks fixed props against matching schemas under `resources/js/halogen/`. It reads the crate named by `MANIFEST_DIR` or the crate running the tests. A component without a schema skips this check.

This notice computes its props during a request. In a feature test, find its `propsKey` in the hook registration. Request `renderHookProps` in a partial reload and check the data under that key.

## Draw the notice in the browser

Register `StockAlertsNotice` in `stock-alerts.js`. Follow the [custom element guide](../../shared/custom-elements.md) to render the count and **Download the list** link. At zero, leave the notice empty. Put the entry, `stock-alerts-notice.js` and `stock-alerts.css` in the embedded `dist/` directory.

Compile [plugin styles](../extending/asset-modules.md#styling-a-plugin) from `@halogenhq/core/plugin.css`. Utilities such as `bg-inset` and `p-section` read the panel's colors and spacing. Panel and theme utilities take priority.

## Add it to the panel

Export `StockAlerts` and `StockAlertsConfig` from `crate::admin::plugins`. Check that each panel that needs the notice registers the plugin once. To customize an existing registration, replace its default call with `plugin_with`.

Shop discovers the section in its own crate. An independently packaged plugin [discovers its section](reference.md#installation) and registers migrations and listeners through the panel provider.

## Test the plugin

`stock_alerts_conforms` passes the plugin's value to `assert_plugin_conforms`, which checks it on a React panel and round-trips its schemas. Pass a value with a setter to check another placement. The download test creates products with three and forty units. A guest goes to the login page and staff get a 403. An admin gets the CSV of the active products under ten units: the three-unit product and the seed's studio headphones. The notice test reads the notice's props on the dashboard against their schema.

::include[../../../rust/examples/shop/tests/stock_alerts_plugin.rs#plugins/build/7]{meta='title="tests/stock_alerts_plugin.rs"'}

Run the application boot test to cover the plugin's async `boot` method too.

## Build React components into the plugin

For [React components](../../shared/custom-components.md), use Vite's library mode to build into `dist/`. Import the renderer's public primitives. Keep core, its registry, Inertia and the shared runtime imports in the [asset module contract](../../shared/asset-module-contract.md) external.

Declare each module's target and schema version. Name the renderer by its ID, as `RendererId("react")`, and keep `halogen-react` a development dependency for the tests. An application on another renderer then never compiles it. A React component and a custom element can both provide `StockAlertsNotice`. The panel loads the renderer's modules when the plugin supplies them and falls back to custom elements otherwise. Two loaded modules claiming the same name fail the boot check. See [Targets](../extending/asset-modules.md#targets).

## See also

- How-to: [Package and publish a plugin](publish.md)
- Reference: [Plugin registration and lifecycle](reference.md)
- Reference: [Register and serve asset modules](../extending/asset-modules.md)
- Testing: [Test server extensions](../testing/extensions.md)
