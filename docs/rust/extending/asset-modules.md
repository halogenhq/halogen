---
title: Register and serve asset modules
description: Register components with ES modules, their targets and which of a plugin's modules load, manifests, Vite builds and versions, stylesheets on Halogen's utilities and boot checks.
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

::include[../../../rust/examples/shop/src/docs/extending/asset_modules.rs#extending/asset-modules/1]{meta='title="src/admin/mod.rs"'}

Start each entry path with `/` and omit query strings and fragments. The React entry is the output of [the module's Vite build](#building-a-module), `public/build/halogen-extensions/extensions.js`, with its chunks and the Vite `manifest.json` beside it. The custom element entry is a plain ES module with no build and no manifest.

The boot check looks for each entry under `public`, and reads the manifest beside a built one. Deploy the whole build directory: a chunk that the manifest lists and the server lacks fails when the browser requests it.

## Embedded files [#embedded]

Package the Stock Alerts files with `laravel::embed!`. The `module` function returns an `AssetModule` that serves `StockAlertsNotice` and its CSS under `/vendor/stock-alerts/`.

::include[../../../rust/examples/shop/src/docs/extending/asset_modules.rs#extending/asset-modules/2]{meta='title="src/admin/plugins/stock_alerts.rs"'}

Keep imports relative to the entry. Include both `stock-alerts.js` and `stock-alerts.css` in the embedded directory. A module that Vite builds keeps its `manifest.json` in the same directory: `embed!` leaves out every file whose name starts with a dot, so Vite's default `.vite/manifest.json` wouldn't reach the crate. Choose a plain namespace. Halogen reserves `halogen` and names beginning with `halogen-`.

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

List the output in `stylesheets` and ship it with the crate. The application can load it without a CSS build. Plugin utilities live in the `components` layer, below the panel and theme's `utilities` layer. When Vite builds the plugin's module into the same directory, compile the stylesheet after it: the build empties its directory, and the stylesheet's `@source` reads the files it writes.

## Targets

An application can register modules for its renderer and for `CustomElements` together. A module for another renderer fails the boot check.

Halogen selects modules separately for each plugin. If the plugin supports the panel's renderer, the panel loads that target's modules. Otherwise it uses the plugin's custom elements.

For this variant of `StockAlerts`, build a second entry at `dist/react/stock-alerts.js` before embedding the directory. `Plugin<User>::register` adds both targets for the same notice.

::include[../../../rust/examples/shop/src/docs/extending/asset_modules.rs#extending/asset-modules/5]{meta='title="src/admin/plugins/stock_alerts.rs"'}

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
- the asset module `/build/halogen-extensions/extensions.js` and the asset module `/halogen/elements.js` both list `LoginHelp`, which the page loads and would register twice: list it in one of them
```

Keep a single registration for each name the page loads. When renaming a component, change the declaration, manifest and browser registration together.

A Vite manifest beside an entry must hold that entry. A manifest of another build in the same directory, such as an application's own, fails the boot check:

```text
the panel at `/admin` can't boot:
- the asset module `/build/halogen-extensions/extensions.js` has a `manifest.json` beside it with no entry whose file is `extensions.js`: build it with the renderer's `extensions.vite.config`, which writes the module's own manifest beside it
```

## Loading and versions

A module with a Vite manifest beside it loads at a version that hashes its entry and that manifest. Its chunks are named by their content's hash, and a change to a chunk renames it and every chunk that imports it, so the manifest and the version change with any of them. The page preloads the chunks that the entry imports statically, and the chunks that it loads with `import()` load on first use.

| Module | Entry | Chunks |
|---|---|---|
| Public, built | `/build/halogen-extensions/extensions.js?id=<version>` | Their plain URLs, `/build/halogen-extensions/<name>-<hash>.js` |
| Embedded, built | Its vendor URL at the version | The import map maps each to its vendor URL at its own hash, which Halogen serves as immutable |
| Without a manifest | Its URL at its own content hash | Their plain URLs, unversioned |

A module without a manifest is one file to the panel. The hand-written Stock Alerts entry loads `stock-alerts-notice.js` with `import()`, at the notice's plain URL, which the vendor route revalidates by its ETag. A change to the notice alone leaves the module's version, and the pages that browsers have open, as they are, while the next load fetches the new file. Build a module with Vite to version every file it loads.

Only selected modules affect the page and its version, which joins the Inertia asset version. Production reads the files once. With `APP_DEBUG`, Halogen rereads public files on each request. A version change causes a full reload on the next Inertia visit. The renderer registers modules before resolving the page.

## Building a module

Use the generated library build for renderer components. `make:halogen-component` writes `vite.halogen.config.ts` from the renderer's `extensions.vite.config` template, with `build:halogen` and `watch:halogen` scripts.

```shell
npm run build:halogen
```

The build writes `public/build/halogen-extensions/`, a directory of its own that it empties first, with `extensions.js`, the hashed chunks and `manifest.json`. The directory keeps the module's manifest apart from the one an application's own Vite build writes at the root of `public/build`. Keep shared import map specifiers external and deploy the entire output. Plain JavaScript custom elements can run directly from `public`.

## Testing

Boot your panel to check targets, manifests, Vite manifests and local files. Run `assert_plugin_conforms::<User, P, R>()` for each renderer a plugin supports. Check props against their JSON Schema and exercise the loaders with [frontend conformance](../../shared/frontend-conformance.md).

## See also

- How-to: [Integrate custom components](custom-components.md)
- How-to: [Integrate custom elements](custom-elements.md)
- How-to: [Build a plugin](../plugins/build.md)
- Reference: [Plugin registration and lifecycle](../plugins/reference.md)
- Explanation: [Declarations and the renderer](../concepts/schema-and-renderers.md)
