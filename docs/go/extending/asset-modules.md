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

A `halogen.AssetModule` binds a browser entry and the components it registers to the panel that serves it. The shared [asset-module contract](../../shared/asset-module-contract.md) defines the registry's loaders and what the browser runs.

## Constructors and options

| Function or setter | Takes | Does |
|---|---|---|
| `halogen.NewAssetModule` | A target and a path of the public directory | An application's module for the target |
| `halogen.NewEmbeddedAssetModule` | A target, a namespace, an `fs.FS` and the entry's path in it | A module that a Go module embeds |
| `Components` | Component names | Lists the fields, columns, entries, widgets and hooks it registers |
| `Pages` | Page names | Lists the custom pages it registers |
| `Schema` | `int` | States the schema version that its files were built for |
| `Stylesheets` | Paths | Links its CSS after the panel's stylesheet |

The panel's `AssetModules` registers them.

## Public files [#new]

Register an application's entries on the panel:

::include[../../../go/examples/shop/docs/extending/asset-modules/admin/panel.go#extending/asset-modules/1]{meta='title="admin/panel.go"'}

A public entry's path starts with `/` and has no query or fragment, and the panel's start checks that the file exists. Deploy the chunks it imports with it: the panel versions the module by the files that it imports by relative paths, and the browser fails when it requests a file that isn't there.

## Embedded files [#embedded]

A Go module embeds its module's files with `//go:embed`:

::include[../../../go/examples/shop/docs/extending/asset-modules/embedded/module.go#extending/asset-modules/2]{meta='title="admin/plugins/stock_alerts.go"'}

The panel serves the bundle under `/vendor/stock-alerts/`, as a Laravel for Go package's assets, and relative imports resolve beside it. The namespace is a plain name of its own, which neither is `halogen` nor starts with `halogen-`, the renderers' namespaces. The entry and each listed stylesheet must be in the embedded files.

## Component manifest [#components]

`Components` names every component but a page that the module registers, and `Pages` names its custom pages. The names match the server's declarations and the browser's registrations. The boot compares the manifests with the names that the panel renders; it runs no JavaScript.

## Page manifest [#pages]

List each custom page's `Component` under `Pages`. A module keeps its component and page manifests apart, even when one entry holds both loaders. A plugin's components come from that plugin's modules.

## Schema version [#schema]

An application's module may leave out `Schema`; when it states one, it equals this Halogen's `schema.VersionNumber`. A plugin's module states it, equal to the plugin's `Schema` and to this Halogen's. The version is apart from any release number.

## Stylesheets

An embedded module's stylesheets are paths in its files; a public module's are paths of the public directory. Each is checked as the panel starts and versioned by its content. The panel's own `Stylesheet` links a local file or a URL on another origin, which the policy's `style-src` must allow.

The page links the stylesheets of the modules it loads after the panel's stylesheet, then the panel's own `Stylesheet`s, each URL once, however many modules list it. Cascade layers and specificity decide between their rules.

## Styling a plugin

A plugin styles its elements with the panel's utilities, compiled into a stylesheet of its own. `@halogenhq/core/plugin.css` is the entry: it gives the plugin's markup Halogen's utilities, such as `bg-inset`, `text-muted-foreground`, `p-section` and `rounded-lg`, its variants and its patterns, such as `section-card`. It adds no preflight, no token values and no theme variables, which the panel's stylesheet and your theme set, so each utility reads the page's variable and follows the panel's light and dark modes, density, colors and theme.

Write the plugin's stylesheet beside its elements, with the files whose classes it compiles:

```css {title="admin/plugins/stock_alerts/css/stock-alerts.css"}
@import '@halogenhq/core/plugin.css';
@source '../dist/*.js';
```

Compile it with the Tailwind CLI into the embedded directory, and list it in the module's `Stylesheets`:

```shell
npx @tailwindcss/cli -i admin/plugins/stock_alerts/css/stock-alerts.css -o admin/plugins/stock_alerts/dist/stock-alerts.css --minify
```

The output holds only the utilities that the plugin's files name. They sit in the `components` cascade layer, which the panel's stylesheet declares below `utilities`, so a utility of the panel or of your theme wins over a plugin's, whatever order the page links them in. The plugin's frontend lists `tailwindcss`, `@tailwindcss/cli` and `@halogenhq/core` among its development dependencies; the Go module embeds the compiled file, so the application builds nothing.

## Targets

A renderer's value, such as `react.New()`, or its `halogen.RendererID`, targets its framework's components, and `halogen.CustomElements{}` works on any renderer. A panel loads your application's modules for its renderer and its custom-element modules; an application's module for another renderer fails the boot.

A plugin carries a module for each renderer it supports, and custom elements for the others. It names a renderer by its ID, so it imports no renderer's package. A panel loads the plugin's modules for its renderer, and the plugin's custom-element modules only when the plugin has no module for that renderer. One component can then ship both ways:

::include[../../../go/examples/shop/docs/extending/asset-modules/targets/stock_alerts.go#extending/asset-modules/5]{meta='title="admin/plugins/stock_alerts.go"'}

A React panel loads `react/stock-alerts.js` alone, and the browser registers `StockAlertsNotice` once. A panel of another renderer loads `stock-alerts.js` and its stylesheet. Once a plugin has a module for the panel's renderer, its components come from those modules: a component that they don't list fails the boot, even when its custom-element module lists it.

## Manifests

A component that no loaded module lists fails the boot, naming its owner:

```text
halogen: the admin panel's products resource renders the component StockStepper, which none of the panel's asset modules lists: register it in one, and list it, as in NewAssetModule(renderer, url).Components("StockStepper")
```

Two modules that the page loads and that list one name fail the boot too, since the browser would register the name twice:

```text
halogen: the admin panel's asset module /halogen/elements.js and asset module /build/more.js both list LoginHelp, which the page loads and would register twice: list it in one of them
```

Keep the names in step when you rename a declaration or a loader. An application's module never stands in for a component that a plugin's modules miss.

## Loading and versions

The panel loads a module, and each file that it imports by a relative path and those import in turn, at its content hash, and folds the hashes into its Inertia version, so a deploy that changes any of them reloads the pages that browsers have open. The import map versions each shared file on its own. Only the modules that the panel loads join its version and its page.

The panel reads the files as it starts. A changed asset version makes Inertia reload the page on the next visit. The renderer loads the modules' registrations before it resolves the page.

## Building a module

Build a renderer's components with the library build that the generators add to `package.json`:

```shell
npm run build:halogen
```

Plain JavaScript custom elements are served as they are. Keep the import map's shared specifiers external and deploy the whole output. Shared's contract owns the registry's functions, loading errors and runtime dependencies.

## Testing

`halogentest.AssertPanelBoots` checks the configured panel's targets, the modules it loads, manifests and schema versions; `halogentest.AssertPluginConforms` runs the same checks for a plugin on the panel that the test builds, so run it with each renderer the plugin has a module for. Start the application to check the public files. Validate a component's props against its JSON Schema with `halogentest.AssertCustomProps`, and run the browser's loaders through the frontend's conformance suite. A manifest alone doesn't prove what the component does.

## See also

- How-to: [Integrate custom elements](custom-elements.md)
- How-to: [Build a plugin](../plugins/build.md)
- Reference: [Plugin registration and lifecycle](../plugins/reference.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
