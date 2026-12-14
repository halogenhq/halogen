---
title: Register and serve asset modules
description: Register components with ES modules, their targets and which of a plugin's modules load, manifests, content versions, stylesheets on Halogen's utilities and boot checks.
type: reference
related:
  - extending/custom-components
  - extending/custom-elements
  - plugins/build
  - extending/renderer-integration
prerequisites:
  - concepts/schema-and-renderers
---

Register an `AssetModule` on the panel to load a browser entry and check the names it supplies. The [asset module contract](../../shared/asset-module-contract.md) describes how the browser runs the entry and resolves each loader.

## Constructors and options

| Method | Takes | Does |
|---|---|---|
| [`AssetModule::new::<T>`](#new) | Path under `public` | Load an application entry for target `T`. |
| [`AssetModule::embedded::<T>`](#embedded) | Namespace, `Embedded` files and entry path | Serve files packaged with a crate. |
| [`components`](#components) | Component names | Declare the module's non-page registrations. |
| [`pages`](#pages) | Page names | Declare custom page registrations. |
| [`schema`](#schema) | `u32` | Identify the schema the module implements. |
| [`stylesheets`](#stylesheets) | Paths or URLs | Link CSS when the module loads. |

## Public files [#new]

This `panel` function returns a `Panel<User>` guarded by `AdminPolicy::view_panel`. The React entry supplies three stock components and the **Restock** page. A separate custom element entry supplies `LoginHelp`.

::include[../../../rust/examples/shop/docs/extending/src/asset_modules.rs#extending/asset-modules/1]{meta='title="src/admin/mod.rs"'}

Start each entry path with `/` and omit query strings and fragments. The boot check looks for the entry under `public`. Deploy its imported chunks alongside it. An unreadable import contributes nothing to the version and fails when the browser requests it.

## Embedded files [#embedded]

Package the Stock Alerts files with `laravel::embed!`. The `module` function returns an `AssetModule` that serves `StockAlertsNotice` and its CSS under `/vendor/stock-alerts/`.

::include[../../../rust/examples/shop/docs/extending/src/asset_modules.rs#extending/asset-modules/2]{meta='title="src/admin/plugins/stock_alerts.rs"'}

Keep imports relative to the entry. Include both `stock-alerts.js` and `stock-alerts.css` in the embedded directory. Choose a plain namespace. Halogen reserves `halogen` and names beginning with `halogen-`.

## Component manifest [#components]

List fields, columns, entries, filters, layouts, widgets and render hooks under `components`. Match each Rust declaration's `COMPONENT` to the name the JavaScript entry registers. The boot check compares names without executing the entry.

## Page manifest [#pages]

Put each `CustomPage::COMPONENT` in `pages`, even if the same entry also registers fields. In the public example, `Restock` belongs here and `StockStepper` belongs in `components`.

## Schema version [#schema]

`schema` identifies the wire format independently of the package release. An application can omit it. If present, it must match `halogen::schema::VERSION`. Every plugin module must declare the version and match both Halogen and `Plugin::SCHEMA`.

## Stylesheets

Use paths within the embedded directory for an embedded module. A public module accepts public paths or external URLs. Halogen checks local files and versions them by content. External URLs stay intact and need an origin allowed by `style-src`.

The page links the panel's base stylesheet first, then the loaded modules' CSS, then files from `Panel::stylesheet`. Each URL appears once. Cascade layers and specificity still apply.

## Styling a plugin

Use `@halogenhq/core/plugin.css` to compile the utilities your plugin uses. It supplies variants and patterns such as `section-card` without duplicating preflight or setting theme variables. Classes such as `bg-inset` and `p-section` read the panel's colors and spacing.

Point `@source` at the JavaScript files that contain the notice's class names.

```css {title="src/admin/plugins/stock_alerts/css/stock-alerts.css"}
@import '@halogenhq/core/plugin.css';
@source '../dist/*.js';
```

Add `tailwindcss`, `@tailwindcss/cli` and `@halogenhq/core` as development dependencies. Compile into the directory that `module` embeds.

```shell
npx @tailwindcss/cli -i src/admin/plugins/stock_alerts/css/stock-alerts.css -o src/admin/plugins/stock_alerts/dist/stock-alerts.css --minify
```

List the output in `stylesheets` and ship it with the crate. The application can load it without a CSS build. Plugin utilities live in the `components` layer, below the panel and theme's `utilities` layer.

## Targets

An application can register modules for its renderer and for `CustomElements` together. A module for another renderer fails the boot check.

Halogen selects modules separately for each plugin. If the plugin supports the panel's renderer, the panel loads that target's modules. Otherwise it uses the plugin's custom elements.

For this variant of `StockAlerts`, build a second entry at `dist/react/stock-alerts.js` before embedding the directory. `Plugin<User>::register` adds both targets for the same notice.

::include[../../../rust/examples/shop/docs/extending/src/asset_modules.rs#extending/asset-modules/5]{meta='title="src/admin/plugins/stock_alerts.rs"'}

A React panel loads only `react/stock-alerts.js`. Other renderers load `stock-alerts.js` with its stylesheet. The selected modules must cover every component the plugin uses. Halogen won't fill a missing name from the other target or from the application's modules.

## Manifests

If a resource uses an unlisted component, the boot error identifies the resource and the missing name.

```text
the panel at `/admin` can't boot:
- ProductResource renders the component `StockStepper`, which none of the panel's asset modules lists: register it in one, and list it, as in `AssetModule::new::<R>(url).components(["StockStepper"])`
```

If two loaded modules claim one name, the error identifies both entries.

```text
the panel at `/admin` can't boot:
- the asset module `/build/halogen-extensions.js` and the asset module `/halogen/elements.js` both list `LoginHelp`, which the page loads and would register twice: list it in one of them
```

Keep a single registration for each name the page loads. When renaming a component, change the declaration, manifest and browser registration together.

## Loading and versions

The public entry's version covers its readable relative imports. An embedded entry uses its own content hash. Its import graph also contributes to the Inertia asset version. The import map versions shared files individually.

Only selected modules affect the page and its version. Production reads the files once. With `APP_DEBUG`, Halogen rereads public files on each request. A version change causes a full reload on the next Inertia visit. The renderer registers modules before resolving the page.

## Building a module

Use the generated library build for renderer components.

```shell
npm run build:halogen
```

Keep shared import map specifiers external and deploy the entire output. Plain JavaScript custom elements can run directly from `public`.

## Testing

Boot your panel to check targets, manifests, versions and local files. Run `assert_plugin_conforms::<User, P, R>()` for each renderer a plugin supports. Check props against their JSON Schema and exercise the loaders with [frontend conformance](../../shared/frontend-conformance.md).

## See also

- How-to: [Integrate custom components](custom-components.md)
- How-to: [Integrate custom elements](custom-elements.md)
- How-to: [Build a plugin](../plugins/build.md)
- Reference: [Plugin registration and lifecycle](../plugins/reference.md)
- Explanation: [Declarations and the renderer](../concepts/schema-and-renderers.md)
