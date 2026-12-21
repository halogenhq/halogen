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

A `halogen.AssetModule` binds a browser entry, and the [custom components](custom-components.md) it registers, to the panel that serves it. The boot compares the components it lists with what the panel renders, and a plugin's module that lists them loads with the pages that show them. The shared [asset-module contract](../../shared/element-contract.md#asset-module-contract) defines the registry's loaders and what the browser runs.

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

A public entry's path starts with `/` and has no query or fragment. The React entry is the output of [the module's Vite build](#building-a-module), `public/build/halogen-extensions/extensions.js`, with its chunks and the Vite `manifest.json` beside it. The custom element entry is a plain ES module with no build and no manifest.

As the panel starts, it checks that each entry exists and reads the manifest beside a built one. Every chunk that the entry loads, statically or with `import()`, must have a key in that manifest and a file beside the entry. A build copied in part fails the start, naming the missing key or file, rather than failing in the browser when a page first loads the chunk. Deploy the whole build directory.

## Embedded files [#embedded]

A Go module embeds its module's files with `//go:embed`:

::include[../../../go/examples/shop/docs/extending/asset-modules/embedded/module.go#extending/asset-modules/2]{meta='title="admin/plugins/stock_alerts.go"'}

The panel serves the bundle under `/vendor/stock-alerts/`, as a Laravel Go package's assets, and relative imports resolve beside it. The namespace is a plain name of its own, which is neither `halogen` nor starts with `halogen-`, the renderers' namespaces. The entry and each listed stylesheet must be in the embedded files. A module that Vite builds keeps its `manifest.json` beside the entry, which a `//go:embed` pattern takes along like any file whose name doesn't start with a dot, and every chunk that the manifest lists must be embedded too.

## Component manifest [#components]

`Components` names every component but a page that the module registers, and `Pages` names its custom pages. The names match the server's declarations and the browser's registrations. The boot compares the manifests with the names that the panel renders, and runs no JavaScript.

## Page manifest [#pages]

List each custom page's `Component` under `Pages`. A module keeps its component and page manifests apart, even when one entry holds both loaders. A plugin's components come from that plugin's modules.

## Schema version [#schema]

An application's module may leave out `Schema`, and when it states one, it equals this Halogen's `schema.VersionNumber`. A plugin's module states it, equal to the plugin's `Schema` and to this Halogen's. The version is apart from any release number.

## Stylesheets

An embedded module's stylesheets are paths in its files, and a public module's are paths of the public directory. The panel checks each as it starts and versions it by its content. The panel's own `Stylesheet` links a local file or a URL on another origin, which the policy's `style-src` must allow.

A module's stylesheets load with it, on the pages that [load the module](#loading-and-versions). The page links the stylesheets of the modules that it loads after the panel's stylesheet and the theme presets, then the panel's own `Stylesheet`s, each URL once, however many modules list it. The renderer links the stylesheets of a module that a later page loads after the other modules', before the panel's own, so the application's rules still come last. Cascade layers and specificity decide between their rules.

## Styling a plugin

A plugin styles its elements with the panel's utilities, compiled into a stylesheet of its own. `@halogenhq/core/plugin.css` is the entry. It gives the plugin's markup Halogen's utilities, such as `bg-inset`, `text-muted-foreground`, `p-section` and `rounded-lg`, with their variants and Halogen's patterns, such as `section-card`. It adds no preflight, no token values and no theme variables, which the panel's stylesheet and your theme set, so each utility reads the page's variable and follows the panel's light and dark modes, density, colors and theme.

Write the plugin's stylesheet beside its elements, with the files whose classes it compiles:

```css {title="admin/plugins/stock_alerts/css/stock-alerts.css"}
@import '@halogenhq/core/plugin.css';
@source '../dist/*.js';
```

Compile it with the Tailwind CLI into the embedded directory, and list it in the module's `Stylesheets`:

```shell
npx @tailwindcss/cli -i admin/plugins/stock_alerts/css/stock-alerts.css -o admin/plugins/stock_alerts/dist/stock-alerts.css --minify
```

The output holds only the utilities that the plugin's files name. They sit in the `components` cascade layer, which the panel's stylesheet declares below `utilities`, so a utility of the panel or of your theme wins over a plugin's in whatever order the page links them. The plugin's frontend lists `tailwindcss`, `@tailwindcss/cli` and `@halogenhq/core` among its development dependencies, and the Go module embeds the compiled file, so the application builds nothing. When Vite builds the plugin's module into the same directory, compile the stylesheet after it: the build empties its directory, and the stylesheet's `@source` reads the files that the build writes.

## Targets

A renderer's value, such as `react.New()`, or its `halogen.RendererID`, targets its framework's components, and `halogen.CustomElements{}` works on any renderer. A panel takes your application's modules for its renderer and its custom-element modules, and an application's module for another renderer fails the boot.

A plugin carries a module for each renderer it supports, and custom elements for the others. It names a renderer by its ID, so it imports no renderer's package. A panel takes the plugin's modules for its renderer, and the plugin's custom-element modules only when the plugin has no module for that renderer. One component can then ship both ways:

::include[../../../go/examples/shop/docs/extending/asset-modules/targets/stock_alerts.go#extending/asset-modules/5]{meta='title="admin/plugins/stock_alerts.go"'}

A React panel loads `react/stock-alerts.js` alone, with the pages that show `StockAlertsNotice`, and the browser registers the notice once. A panel of another renderer loads `stock-alerts.js` and its stylesheet with those pages. Once a plugin has a module for the panel's renderer, its components come from those modules: a component that they don't list fails the boot, even when its custom-element module lists it.

## Manifests

A component that none of the panel's modules lists fails the boot, naming its owner:

```text
halogen: the admin panel's products resource renders the component StockStepper, which none of the panel's asset modules lists: register it in one, and list it, as in NewAssetModule(renderer, url).Components("StockStepper")
```

Two of the panel's modules that list one name fail the boot too, since a page that loads both would register the name twice:

```text
halogen: the admin panel's asset module /halogen/elements.js and asset module /build/more.js both list LoginHelp, which the page loads and would register twice: list it in one of them
```

Keep the names in step when you rename a declaration or a loader. An application's module never stands in for a component that a plugin's modules miss.

A Vite manifest beside an entry must hold that entry. A manifest of another build in the same directory, such as an application's own, fails the panel's start:

```text
halogen: the admin panel: the asset module /build/halogen-extensions/extensions.js has a manifest.json beside it with no entry whose file is extensions.js: build it with the renderer's extensions.vite.config, which writes the module's own manifest beside it
```

The entry's manifest must also hold every chunk key that the entry reaches, and the build directory every file those keys name. A missing key or file fails the start with the same advice, naming the key or the file's path. An embedded module's manifest and chunks are checked as `AssetModules` runs, so `Panel.Check` and `halogentest.AssertPanelBoots` report them too.

## Loading and versions

The panel chooses its modules by their [targets](#targets), and each page loads the ones that it needs:

| Module | Loads with |
|---|---|
| The application's | Every page of the panel's layout |
| A plugin's that lists `Components` or `Pages` | A page that shows one of them: its custom page, a custom field, column, entry, filter, layout or widget of its props, or the component of a render hook that it shows |
| A plugin's that lists neither | Every page of the panel's layout |

A plugin's module that lists components or pages brings its icons and editor extensions to those pages alone. Register a plugin's icons and editor extensions in a module of their own, with no `Components` and no `Pages`, which loads with every page.

The first page preloads the modules that it needs and links their stylesheets. Its import map maps the chunks of every embedded module, since a later page may load any of them. The renderer loads each page's modules before it shows the page, so a plugin's component paints with it. A component that a partial reload or a deferred prop brings waits for its module behind its placeholder.

The page loads a module at its content hash and preloads the chunks that its entry imports statically. The chunks that it loads with `import()` load on first use. Vite names each chunk by its content's hash, and a change to a chunk renames it and every chunk that imports it.

| Module | Entry | Chunks |
|---|---|---|
| Public, built | `/build/halogen-extensions/extensions.js?id=<hash>` | Their plain URLs, `/build/halogen-extensions/<name>-<hash>.js` |
| Embedded, built | Its vendor URL at its hash | The import map maps each to its vendor URL at its own hash, which Laravel Go serves as immutable |
| Without a manifest | Its URL at its hash | Their plain URLs, unversioned |

The panel serves the files of a public module itself: the entry, the chunks that its manifest lists and its stylesheets. It compresses each with gzip once, and the browser keeps it for good at the URL in the table. Let the chunks keep the hash that Vite's defaults put in their names, since a browser never asks again for a chunk that it has. The panel leaves any other file of the public directory to the framework.

A module without a manifest is one file to the panel. The hand-written Stock Alerts entry loads `stock-alerts-notice.js` with `import()`, at the notice's plain URL, which the vendor route revalidates by its ETag. A change to the notice alone leaves the module's version, and the pages that browsers have open, as they were, while the next load fetches the new file. Build a module with Vite to version every file it loads.

Every module that the panel chooses joins the Inertia asset version, whichever pages load it. A hash of each one's entry and manifest joins it, so a deploy that changes any chunk makes Inertia reload the page on the next visit. The panel reads the files as it starts. With `APP_DEBUG`, it reads a public module's entry and stylesheets again for each page, so reload the page to see a rebuilt one, and restart the application after a build that renames its chunks.

## Building a module

Build a renderer's components with the library build that the generators add to `package.json`, from the renderer's `extensions.vite.config` template:

```shell
npm run build:halogen
```

The build empties `public/build/halogen-extensions/`, a directory of its own, and writes `extensions.js`, the hashed chunks and `manifest.json` there. That directory keeps the module's manifest apart from the one an application's own Vite build writes at the root of `public/build`. Keep the import map's shared specifiers external, and deploy the whole output. Plain JavaScript custom elements are served as they are. Shared's contract owns the registry's functions, loading errors and runtime dependencies.

## Testing

`halogentest.AssertPanelBoots` checks the configured panel's targets, the modules it chooses, their manifests, chunks and schema versions. `halogentest.AssertPluginConforms` runs the same checks for a plugin on the panel that the test builds, so run it with each renderer the plugin has a module for. Start the application to check the public files and their Vite manifests. Validate a component's props against its JSON Schema with `halogentest.AssertCustomProps`, and run the browser's loaders through the frontend's conformance suite. A manifest alone doesn't prove what the component does.

## See also

- How-to: [Integrate custom fields, columns and entries](custom-components.md)
- How-to: [Integrate custom elements](custom-elements.md)
- How-to: [Build a plugin](../plugins/build.md)
- Reference: [Plugin registration and lifecycle](../plugins/reference.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
