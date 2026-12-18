---
title: Build a plugin
description: Build stock alerts for Shop with a sidebar notice that each panel places, an authorized CSV download, each product's reorder point and tests.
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

Stock alerts tells Shop's admins in the sidebar how many active products run low, and lets them download that list as CSV. Each panel places the notice in code, and the deployment sets the stock threshold. A product's own reorder point, which the plugin keeps in a table of its own, overrides the threshold. The plugin builds on the [panel's extension points](../extending/index.md) and on Shop's product policy.

## Generate the plugin

```shell
laravel make:halogen-plugin StockAlerts --element
```

`--element` draws the notice as a custom element, which every renderer hosts. The command writes:

- `src/admin/plugins/stock_alerts.rs`: the plugin, its config section and its notice.
- `src/admin/plugins/stock_alerts/dist/`: the asset module `stock-alerts.js` and the element `stock-alerts-notice.js`, which the plugin embeds.
- `resources/js/halogen/stock-alerts-notice.schema.json`: the notice's props schema.
- `tests/stock_alerts_plugin.rs`: the conformance test.

It exports the plugin from `src/admin/plugins/mod.rs` and adds `.plugin::<plugins::StockAlerts>()` to the panel in `src/admin/mod.rs`. When it can't place the call, it prints it for you to add. `--crate` writes a [repository of its own](publish.md) under `packages/` instead.

The generated plugin implements `Plugin<User>` for the default panel ID. `register` renders `StockAlertsNotice` at `SidebarNavEnd` with empty props and loads the module:

::include[../../../rust/examples/shop/docs/plugins/src/build.rs#plugins/build/2]{meta='title="src/admin/plugins/stock_alerts.rs"'}

`BUNDLE` embeds the module and the files it imports, and the panel serves them at `/vendor/stock-alerts/`. `SCHEMA` and the module's `schema(1)` name the schema version that the browser files were built for. That number has nothing to do with the plugin's own releases.

## Add stock alerts and a download

Replace the generated file with the stock check and its download:

::include[../../../rust/examples/shop/docs/plugins/src/build.rs#plugins/build/3]{meta='title="src/admin/plugins/stock_alerts.rs"'}

`StockAlertsConfig` reads `STOCK_ALERTS_THRESHOLD`, 10 units by default. `low_on_stock` returns a `Builder<Product>` of the active products with fewer units than the threshold, and the notice and the CSV share it.

On each visit, `props_with` counts those products and resolves the URL of `download`. The count covers Shop's whole catalog, so the closure ignores the [`HookPage`](../extending/render-hooks.md#read-the-pages-record) that names the page's resource and record.

`visible_for(ProductPolicy::create)` shows the notice to admins alone. Hiding it protects no endpoint, so `download` checks the same ability before it reads a product. It sits in `authenticated_routes`, behind the panel's login and access rule, at `GET /admin/stock-alerts/low-stock`. It lists the lowest stock first, and `field` quotes a name or a SKU that holds a comma, a quote or a line break.

A plugin for a catalog with tenants scopes both queries to the tenant. [Keep a product's reorder point](#keep-a-products-reorder-point) refines `low_on_stock` with each product's own point.

## Let each panel place the notice

The plugin's fields hold what the application decides in code. `StockAlerts::render_hook` records a location, and `register` reads it from `self`. To show the notice above the links, pass such a value to `plugin_with`:

::include[../../../rust/examples/shop/docs/plugins/src/build.rs#plugins/build/4]{meta='title="src/admin/mod.rs"'}

`.plugin::<StockAlerts>()` alone shows the notice at the end of the sidebar's navigation. A page or a handler reads the value of the request's panel with `halogen::plugin::<StockAlerts>().await?`, as [the reference](reference.md#reading-the-plugin) shows.

A choice that weakens the panel's security stays with the application. The boot refuses a plugin whose `register` calls `guest_access`, `allow_public_files_disk`, `without_history_encryption`, `without_session_lock` or `content_security_policy_report_only`. If your plugin needs one of these [settings](reference.md#settings-that-only-the-host-sets), ask for it in your README.

## Refuse what the plugin can't run with

The async `boot` method receives `&AnyPanel<User>` and the resolved section once the panel passes its own checks. Stock alerts returns an error for a threshold below one unit, since no product could run below it, and the error stops the application's start. Use the [panel's getters](reference.md#boot) to require something else, such as another plugin or a tenancy setup.

## Describe the notice's props

Commit a JSON Schema of the serialized `StockAlertsNoticeProps`. The count may be zero:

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

Generate the browser's type from it:

```shell
npx json2ts -i 'resources/js/halogen/*.schema.json' -o resources/js/halogen
```

With the `contract-checks` feature, `assert_plugin_conforms` validates the props that the plugin sets once against the matching `<name>.schema.json` under `resources/js/halogen/`. It reads them from the crate that `MANIFEST_DIR` names, or else from the crate that runs the test. A component without a schema skips the check.

The notice computes its props on each visit, so no boot sees them. `assert_render_hook_props` asks the page for `renderHookProps` in a partial reload, at the `propsKey` of the notice's registration, and checks them against the schema.

## Draw the notice in the browser

Register `StockAlertsNotice` in `stock-alerts.js`, and render the count and a **Download the list** link as the [custom element guide](../../shared/custom-elements.md) shows. At zero, leave the notice empty. Keep the module, `stock-alerts-notice.js` and `stock-alerts.css` in the embedded `dist/` directory.

Compile the stylesheet from `@halogenhq/core/plugin.css`, as [Styling a plugin](../extending/asset-modules.md#styling-a-plugin) shows. Its utilities, such as `bg-inset` and `p-section`, read the panel's tokens, and the panel's and the theme's utilities take priority over them.

To draw the renderer's own controls, write [custom components](../../shared/custom-components.md) instead, and build them as [the last section](#build-react-components-into-the-plugin) describes.

## Give the elements words in each locale

An element that shows words of its own, such as the notice's link, takes them from a catalog that the plugin ships, so they read in each request's locale:

- Derive [`halogen::i18n::Catalog`](../panels/languages.md#label-your-own-fields-from-a-catalog) on an enum of the plugin's, with the JSON messages of `en` and of each other locale that it ships in `#[catalog(..)]`. Register it from `register` with `panel.catalog::<StockAlertsText>()`.
- The boot refuses a plugin's catalog that lacks `en` or one of its keys there, and a message whose key the catalog doesn't declare. In a locale of the panel that the plugin doesn't ship, and for a key that a locale leaves out, its words read in `en`. List the plugin's locales in its README.
- Put the keys in the props as `Label`s, and describe each as a `string` in the component's schema. A custom field's, column's, entry's, filter's or layout's props serialize as each request's schema is built, and a render hook's `props_with` runs in the request, so their labels read in its locale. A render hook's fixed `props` serialize once, in `en`.
- Leave a message's `:name` placeholders, as in `:count products run low`, for the element to fill with what it shows.

[Give the component words](../extending/custom-components.md#give-the-component-words) covers the props' side.

## Add it to the panel

Export `StockAlerts` and `StockAlertsConfig` from `crate::admin::plugins`, and check that each panel that needs the notice registers the plugin once. To configure a registration, replace `.plugin::<StockAlerts>()` with `plugin_with` and a value.

Shop discovers the section in its own crate. A plugin in a crate of its own [discovers its section](reference.md#installation) and adds its migrations and listeners from its service provider. [Install and configure a plugin](install.md) covers the application's side.

## Keep a product's reorder point

A product that sells fast needs reordering above ten units, and a slow one below it. Give each product a reorder point of its own, and keep it in a table of the plugin's, so that Shop's `products` table needs no column for it. A field on the product form edits the point as a [related value](../extending/custom-components.md#keep-a-related-value-in-your-own-tables), and the notice and the CSV read it.

### Create the plugin's table

::include[../../../rust/examples/shop/database/migrations/2026_12_17_100000_create_stock_alert_reorder_points_table.rs#plugins/build/reorder-points-table]{meta='title="database/migrations/2026_12_17_100000_create_stock_alert_reorder_points_table.rs"'}

A product has at most one row, keyed by its ID, and deleting the product deletes its row. Shop keeps the migration among its own. A plugin crate adds its migrations from its [service provider](reference.md#installation).

### Load and save the point

::include[../../../rust/examples/shop/src/admin/plugins/stock_alerts.rs#plugins/build/reorder-points]{meta='title="src/admin/plugins/stock_alerts.rs"'}

`ReorderPoint` names the field's component and its `i32` value. `ReorderPoints` implements `RelatedValue<Product>` over `Option<i32>`, where `None` leaves the product to the deployment's threshold. `load` reads the points of a page's products in one query and returns them in the products' order. `save` writes the point, or deletes the row for `None`. It returns a `Change` for the activity log, or `None` when the point stays the same.

The component is a custom element of the plugin's module. Register `StockAlertsReorderPoint` in `stock-alerts.js` beside the notice, in `stock-alerts-reorder-point.js`, and list `ReorderPoint::COMPONENT` in the asset module's `components`. The element draws a number input of whole units and writes `null` when it's empty. The panel draws the field's label, helper text and error around it.

### Count the products below their point

::include[../../../rust/examples/shop/src/admin/plugins/stock_alerts.rs#plugins/build/reorder-low-on-stock]{meta='title="src/admin/plugins/stock_alerts.rs"'}

This `low_on_stock` replaces the one in [Add stock alerts and a download](#add-stock-alerts-and-a-download). A product runs low below its own point, or below the threshold when it has none. The notice and the CSV call it as before, and the notice's `threshold` prop stays the deployment's.

### Add the field to the product form

::include[../../../rust/examples/shop/src/admin/resources/products.rs#plugins/build/reorder-point-field]{meta='title="src/admin/resources/products.rs"'}

`ReorderPoint::related` takes the field's name, the component's props and the related value. The name, `reorder_below`, is the point's key in the form's state, the input and the record's attributes. The setters decide as they do on a column's field: `rule(Rule::min_value(1))` refuses a point below one unit, `visible_for(ProductPolicy::create)` shows the field to admins, and `disabled_when` locks it on an archived product.

The list and the View page show the point too. `TextColumn::related("reorder_below", ReorderPoints)` fills a page's cells with one `load` once the rows show, since the column is [lazy](../tables/relationship-columns.md#lazy). `TextEntry::related::<ReorderPoints>("reorder_below")` shows the point that the View page loads through the field. Shop gives both `visible_for(ProductPolicy::create)`, since the column loads the points apart from the field.

### What the server does with the point

The field's rules, its visibility, `editable_for`, `hidden_on` and its conditions decide what reaches `save`, as they do for a column's field. A save leaves an archived product's point as it was.

- A user who doesn't see the field reads no point on any page, through the [HTTP API](../integrations/http-api.md) or through the [MCP server](../integrations/mcp-server.md).
- `save` runs after the product's row, inside the save's transaction, on create and edit, in a relation manager's modals and through the HTTP API and MCP. An error rolls the whole save back.
- The Edit page's [version](../resources/stale-saves.md) covers the point. A save from a version that another save overtook writes nothing, and the conflict flash holds the stored point in `theirs`.
- The [activity log](../resources/activity-log.md) records the `Change` that `save` returns.
- The boot refuses an [import](../resources/imports.md) column of the field, and a field named like a column or a relation of `Product`. It reports what the related value's `problems` returns.

## Test the plugin

`stock_alerts_conforms` passes the plugin's value to `assert_plugin_conforms`, which boots it in a React panel and round-trips its resources' and render hooks' schemas. Pass a value with a setter to check another placement. The download test creates products with 3 and 40 units. A guest goes to the login page, and staff get a `403`. An admin gets the CSV of the active products under ten units: the 3-unit product and the seed's studio headphones. The notice test reads the notice's props on the dashboard against their schema.

::include[../../../rust/examples/shop/tests/stock_alerts_plugin.rs#plugins/build/7]{meta='title="tests/stock_alerts_plugin.rs"'}

`assert_plugin_conforms` runs neither the service providers nor the async `boot`. Each `#[laravel::test]` starts Shop's application, whose start runs `boot`, so the panel's boot test covers it.

Both Shops answer [`related-value.json`](https://github.com/halogenhq/halogen/blob/main/conformance/http/samples/related-value.json) for the reorder point. An admin creates a product with a point, is refused a point of zero, and edits it. A save from an overtaken version merges, and an archived product keeps its point. Staff read no point on the View page. An MCP client reads the point with the product's version and saves another, and its second save from that version is stale.

## Build React components into the plugin

A plugin that targets React builds its [components](../../shared/custom-components.md) with Vite's library mode into `dist/`. Without `--element`, the generator writes an empty module for the panel's renderer, and with `--crate` the Vite configuration that builds it.

Import the renderer's public primitives. Keep core, its registry, Inertia and the renderer's runtime external, under the specifiers that the [asset module contract](../../shared/asset-module-contract.md) lists, and bundle no runtime of the plugin's own.

Each module declares its target and its schema version. A module for one renderer names it by ID, as `RendererId("react")`, and `halogen-react` stays a development dependency of the tests, so an application on another renderer never compiles it. A plugin carries a module for each renderer that it supports, and custom elements for the rest. A panel loads the plugin's modules for its renderer, and the custom elements only when the plugin has none for it.

The notice can then ship as a React component and as a custom element under one name, as [Targets](../extending/asset-modules.md#targets) shows. If two modules that a page loads list the same name, the boot fails.

## See also

- How-to: [Package and publish a plugin](publish.md)
- Reference: [Plugin registration and lifecycle](reference.md)
- How-to: [Keep a related value in your own tables](../extending/custom-components.md#keep-a-related-value-in-your-own-tables)
- Reference: [Register and serve asset modules](../extending/asset-modules.md)
- Testing: [Test server extensions](../testing/extensions.md)
