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

An `AssetModule` loads a browser entry on the panel and lists the components it registers, which the boot check compares with what the panel renders. A plugin's module that lists them loads with the pages that show them. The [asset module contract](../../shared/element-contract.md#asset-module-contract) describes how the browser runs the entry and resolves each loader.

## Constructors and options

| Method | Takes | Does |
|---|---|---|
| [`AssetModule::new`](#new) | [Target](#targets) and path under `public` | Loads an application entry. |
| [`AssetModule::embedded`](#embedded) | [Target](#targets), namespace, `Embedded` files and entry path | Serves files packaged with a crate. |
| [`components`](#components) | Component names | Lists the module's registrations other than pages. |
| [`pages`](#pages) | Page names | Lists the custom pages it registers. |
| [`schema`](#schema) | `u32` | States the schema version that the module was built for. |
| [`stylesheets`](#stylesheets) | Paths or URLs | Links CSS when the module loads. |

## Public files [#new]

This `panel` function returns a `Panel<User>` guarded by `AdminPolicy::view_panel`. The React entry supplies three stock components and the **Restock** page, and a separate custom element entry supplies `LoginHelp`.

::include[../../../rust/examples/shop/docs/extending/src/asset_modules.rs#extending/asset-modules/1]{meta='title="src/admin/mod.rs"'}

An entry's path starts with `/` and has no query string or fragment. The React entry is the output of [the module's Vite build](#building-a-module), `public/build/halogen-extensions/extensions.js`, with its chunks and the Vite `manifest.json` beside it. The custom element entry is a plain ES module with no build and no manifest.

The boot check looks for each entry under `public` and reads the manifest beside a built one. Every chunk that the entry loads, statically or with `import()`, must have a key in that manifest and a file beside the entry. A build copied in part fails the boot, naming the missing key or file, rather than failing in the browser when a page first loads the chunk. Deploy the whole build directory.

## Embedded files [#embedded]

Package the Stock Alerts files with `laravel::embed!`. The `module` function returns an `AssetModule` that serves `StockAlertsNotice` and its CSS under `/vendor/stock-alerts/`.

::include[../../../rust/examples/shop/docs/extending/src/asset_modules.rs#extending/asset-modules/2]{meta='title="src/admin/plugins/stock_alerts.rs"'}

Imports stay relative to the entry, and the embedded directory holds both `stock-alerts.js` and `stock-alerts.css`. A module that Vite builds keeps its `manifest.json` in the same directory, since `embed!` leaves out every file whose name starts with a dot and Vite's default `.vite/manifest.json` wouldn't reach the crate. The boot checks the embedded files the same way it checks public ones: the manifest's chunks must all be there.

The namespace is a plain name of its own. Halogen reserves `halogen` and names beginning with `halogen-`, which its renderers' bundles take.

## Component manifest [#components]

List fields, columns, entries, filters, layouts, widgets and render hooks under `components`. Each name matches a Rust declaration's `COMPONENT` and the name that the JavaScript entry registers. The boot check compares the names without running the entry.

## Page manifest [#pages]

Put each `CustomPage::COMPONENT` under `pages`, even when the same entry registers fields too. In the public example, `Restock` belongs here and `StockStepper` under `components`.

## Schema version [#schema]

`schema` states the wire format that the module was built for, apart from any package release. An application's module may leave it out, and when it states one, it equals `halogen::schema::VERSION`. A plugin's module states it, equal to this Halogen's version and to `Plugin::SCHEMA`.

## Stylesheets

An embedded module lists paths inside its embedded directory. A public module lists paths of `public` or URLs on another origin. Halogen checks each local file at boot and versions it by its content. An external URL stays as written, and its origin needs a place in the policy's `style-src`.

A module's stylesheets load with it, on the pages that [load the module](#loading-and-versions). The page links the panel's base stylesheet and the theme presets first, then the CSS of the modules that it loads, each URL once, then the files of `Panel::stylesheet`. The renderer links the CSS of a module that a later page loads after the other modules', before the panel's own, so the application's rules still come last. Cascade layers and specificity decide between their rules.

## Styling a plugin

Compile the utilities that your plugin's markup uses with `@halogenhq/core/plugin.css`. It supplies Halogen's variants and patterns, such as `section-card`, without preflight or theme variables, so classes such as `bg-inset` and `p-section` read the panel's colors and spacing.

Point `@source` at the JavaScript files that hold the notice's class names:

```css {title="src/admin/plugins/stock_alerts/css/stock-alerts.css"}
@import '@halogenhq/core/plugin.css';
@source '../dist/*.js';
```

Add `tailwindcss`, `@tailwindcss/cli` and `@halogenhq/core` as development dependencies, and compile into the directory that `module` embeds:

```shell
npx @tailwindcss/cli -i src/admin/plugins/stock_alerts/css/stock-alerts.css -o src/admin/plugins/stock_alerts/dist/stock-alerts.css --minify
```

List the output under `stylesheets` and ship it with the crate, so the application loads it without a CSS build of its own. A plugin's utilities sit in the `components` layer, below the `utilities` layer of the panel and the theme. When Vite builds the plugin's module into the same directory, compile the stylesheet after it: the build empties its directory, and the stylesheet's `@source` reads the files that the build writes.

## Targets

A module's first argument says what its components are written for:

| Target | Loads on |
|---|---|
| A renderer's value, such as `React` | Panels that this renderer draws |
| `RendererId("react")` | The same panels, named by the renderer's `ID` without its crate |
| `CustomElements` | Panels of any renderer |

An application can register modules for its renderer and for `CustomElements` together. A module for another renderer fails the boot check.

A plugin names a renderer with `RendererId`, so it doesn't depend on `halogen-react`, and an application on another renderer never compiles that crate. The ID is a plain name, and the boot check refuses any other.

Halogen chooses each plugin's modules on their own. When the plugin has a module for the panel's renderer, the panel takes that target's modules. Otherwise it takes the plugin's custom elements.

For this variant of `StockAlerts`, build a second entry at `dist/react/stock-alerts.js` before embedding the directory. `Plugin<User>::register` adds both targets for the same notice.

::include[../../../rust/examples/shop/docs/extending/src/asset_modules.rs#extending/asset-modules/5]{meta='title="src/admin/plugins/stock_alerts.rs"'}

A React panel loads only `react/stock-alerts.js`, and other renderers load `stock-alerts.js` with its stylesheet, each with the pages that show `StockAlertsNotice`. The modules that the panel chooses must cover every component the plugin uses. Halogen doesn't fill a missing name from the other target or from the application's modules.

## Manifests

A resource that renders a component that none of the panel's modules lists fails the boot, and the error names the resource and the component:

```text
the panel at `/admin` can't boot:
- ProductResource renders the component `StockStepper`, which none of the panel's asset modules lists: register it in one, and list it, as in `AssetModule::new(R, url).components(["StockStepper"])`
```

Two of the panel's modules that list one name fail the boot too, and the error names both entries:

```text
the panel at `/admin` can't boot:
- the asset module `/build/halogen-extensions/extensions.js` and the asset module `/halogen/elements.js` both list `LoginHelp`, which the page loads and would register twice: list it in one of them
```

Keep one registration for each name the page loads. To rename a component, change its declaration, the manifest and the browser's registration together.

A Vite manifest beside an entry must hold that entry. A manifest of another build in the same directory, such as an application's own, fails the boot check:

```text
the panel at `/admin` can't boot:
- the asset module `/build/halogen-extensions/extensions.js` has a `manifest.json` beside it with no entry whose file is `extensions.js`: build it with the renderer's `extensions.vite.config`, which writes the module's own manifest beside it
```

The entry's manifest must also hold every chunk key that the entry reaches, and the build directory every file those keys name. A missing key or file fails the boot with the same advice, naming the key or the file's path.

## Loading and versions

The panel chooses its modules by their [targets](#targets), and each page loads the ones that it needs:

| Module | Loads with |
|---|---|
| The application's | Every page of the panel's layout |
| A plugin's that lists `components` or `pages` | A page that shows one of them: its custom page, a custom field, column, entry, filter, layout or widget of its props, or the component of a render hook that it shows |
| A plugin's that lists neither | Every page of the panel's layout |

A plugin's module that lists components or pages brings its icons and editor extensions to those pages alone. Register a plugin's icons and editor extensions in a module of their own, with no `components` and no `pages`, which loads with every page.

The first page preloads the modules that it needs and links their stylesheets. Its import map maps the chunks of every embedded module, since a later page may load any of them. The renderer loads each page's modules before it shows the page, so a plugin's component paints with it. A component that a partial reload or a deferred prop brings waits for its module behind its placeholder.

The page loads a module at its content hash and preloads the chunks that its entry imports statically. The chunks that it loads with `import()` load on first use. Vite names each chunk by its content's hash, and a change to a chunk renames it and every chunk that imports it.

| Module | Entry | Chunks |
|---|---|---|
| Public, built | `/build/halogen-extensions/extensions.js?id=<hash>` | Their plain URLs, `/build/halogen-extensions/<name>-<hash>.js` |
| Embedded, built | Its vendor URL at its hash | The import map maps each to its vendor URL at its own hash |
| Without a manifest | Its URL at its hash | Their plain URLs, unversioned |

The panel serves the files of a public module itself: the entry, the chunks that its manifest lists and its stylesheets. Each arrives compressed, and the browser keeps it for good at the URL in the table, as it does an embedded module's. Let the chunks keep the hash that Vite's defaults put in their names, since a browser never asks again for a chunk that it has. The panel leaves any other file of `public` to the application's server.

A module without a manifest is one file to the panel. The hand-written Stock Alerts entry loads `stock-alerts-notice.js` with `import()`, at the notice's plain URL, which the vendor route revalidates by its ETag. A change to the notice alone leaves the module's version, and the pages that browsers have open, as they were, while the next load fetches the new file. Build a module with Vite to version every file it loads.

Every module that the panel chooses joins the Inertia asset version, whichever pages load it. A hash of each one's entry and manifest joins it, so a change to any chunk makes the next Inertia visit reload the whole page. In production Halogen reads the files once. With `APP_DEBUG`, it rereads public files on each request.

## Building a module

Build renderer components with the generated library build. `make:halogen-component` writes `vite.halogen.config.ts` from the renderer's `extensions.vite.config` template, with `build:halogen` and `watch:halogen` scripts:

```shell
npm run build:halogen
```

The build empties `public/build/halogen-extensions/`, a directory of its own, and writes `extensions.js`, the hashed chunks and `manifest.json` there. That directory keeps the module's manifest apart from the one an application's own Vite build writes at the root of `public/build`. Keep the import map's shared specifiers external, and deploy the whole output. Plain JavaScript custom elements run from `public` as they are.

## Testing

Boot your panel to check targets, manifests, Vite manifests, chunks and local files. Run `assert_plugin_conforms::<User, R>(plugin)` for each renderer a plugin supports. Check props against their JSON Schema and run the loaders with [frontend conformance](../../shared/write-a-renderer.md#frontend-conformance).

## See also

- How-to: [Integrate custom components](custom-components.md)
- How-to: [Integrate custom elements](custom-elements.md)
- How-to: [Build a plugin](../plugins/build.md)
- Reference: [Plugin registration and lifecycle](../plugins/reference.md)
- Explanation: [Declarations and the renderer](../concepts/schema-and-renderers.md)
