---
title: "Asset modules, manifests and loading"
description: ES module registration, declared component manifests, shared imports, Vite builds, stylesheets, and which pages load each module at its content hash.
type: reference
related:
  - extending/custom-components
  - panels/pages
  - shared/renderer-contract
  - shared/element-contract
---

An asset module registers application or plugin components as it executes. Its declared manifest tells the server which names it provides without executing browser code at boot, and which pages need a plugin's module. The Vite manifest beside a built module tells the server which chunks the module loads.

## Module format

The entry is an ES module. Register lazy loaders with default exports for renderer components and pages. An element loader instead defines its tag.

```ts {title="resources/js/halogen-extensions.ts"}
import {
    registerHalogenComponent,
    registerHalogenPage,
} from '@halogenhq/core/registry';

registerHalogenComponent('StockLevel',
    () => import('./halogen/components/stock-level'));
registerHalogenPage('StockReport',
    () => import('./halogen/pages/stock-report'));
```

Register the entry with the panel as your language's [asset-module guide](../extending/asset-modules.md) shows. That declaration supplies its target, component names, page names, stylesheets and optional schema version.

## Declared manifests

| Manifest data | Meaning |
|---|---|
| Components | Registry names of fields, columns, entries, widgets and hook content |
| Pages | Registry names of custom pages |
| Target | Renderer ID or the custom-elements target |
| Schema | Contract version the module implements |
| Stylesheets | CSS loaded with the module, after the panel's main stylesheet |

These lists are server declarations, separate from Vite's `manifest.json`. They must agree with the JavaScript registrations. A listed name with no registration passes the declaration check but fails in the browser.

Application declarations can use compatible modules anywhere on their panel. A plugin's components must be covered by its own modules. Plugin modules declare their schema version. An application module may omit it; a supplied version must match the panel.

## Targets and paths

The panel chooses an application's module for a renderer on that renderer, and its custom-element modules on every one. An application module that targets another renderer prevents boot.

A plugin can carry a module for each renderer it supports and custom elements for the others. The panel chooses the plugin's modules for its own renderer. Only when the plugin has none does it choose the plugin's [custom elements](element-contract.md#a-plugins-custom-elements). Both can then register one name without the page loading it twice.

A public entry uses an absolute public path without a query or fragment, such as `/build/halogen-extensions/extensions.js`. Embedded plugin entries are served from their namespace under `/vendor/`. Relative imports resolve beside the entry. The entry and declared local stylesheets must exist, and so must every chunk that the module imports.

Namespaces are nonempty, don't begin with a dot and use ASCII letters, digits, dashes, underscores or dots. `halogen` and the `halogen-` prefix are reserved.

## Shared imports

Leave the [import-map specifiers](renderer-contract.md#the-import-map) external. This shares the panel's core, registry, Inertia client, TipTap core and renderer runtime. Bundling another registry makes registrations invisible to the panel; bundling another framework runtime can break hooks, and another TipTap core keeps an editor's extensions from running.

For React, compose primitives exported by `@halogenhq/react`. `@ui-sdk/*` has no browser import-map entry and can't be imported directly from an application module.

## Vite builds

The renderer's `extensions.vite.config` template builds the module in Vite's library mode into a directory of its own, emptied on each build, and writes the build's manifest beside the module:

```ts {title="vite.halogen.config.ts"}
export default defineConfig({
    plugins: [react()],
    publicDir: false,
    build: {
        outDir: 'public/build/halogen-extensions',
        emptyOutDir: true,
        manifest: 'manifest.json',
        lib: {
            entry: 'resources/js/halogen-extensions.ts',
            formats: ['es'],
            fileName: () => 'extensions.js',
        },
        rolldownOptions: {
            external: ['@halogenhq/core', '@halogenhq/core/registry', '@inertiajs/core', '@tiptap/core', 'react', /^@ui-sdk\//],
        },
    },
});
```

| File | Role |
|---|---|
| `extensions.js` | The entry, at the stable name the server declares |
| `manifest.json` | Vite's manifest, `manifest.json` in the directory that holds the entry |
| `<name>-<hash>.js` | Each chunk, named by Vite's library default after its content's hash |

The manifest goes in the module's own directory, not at the root of `public/build`. An application's own Vite build writes its manifest there, where laravel-vite-plugin puts it, and the two builds would overwrite each other's. A file name starting with a dot, such as Vite's default `.vite/manifest.json`, is left out of an embedded bundle, so `manifest.json` serves both public and embedded modules.

The server finds the manifest's entry whose `file` is the module's file name. From it, it reads the chunks that the entry imports, statically and with `import()`, and those chunks' imports in turn, each once. The other entries of the manifest aren't the module's.

A module without a manifest beside it is one file, as a hand-written custom-element module is: it needs no Node and no build.

## Loading and versions

`panel.assetModules` holds an `AssetModule` object for each module that the panel chooses:

| Property | Value |
|---|---|
| `url` | The entry's URL, at its content hash. Always present. |
| `components` | The components that the module registers, which a page shows as a custom component or in a render hook |
| `pages` | The custom pages that it registers |
| `stylesheets` | The URLs of its stylesheets, which load with it |

A plugin's module that lists components or pages carries those lists and its stylesheets, and loads with the pages that need it. An application's module, and a plugin's module that lists neither, carries `url` alone and loads with every page of the panel's layout, since it may register icons and editor extensions that no list names. An empty list is absent.

A page needs a module that lists one of these:

| What the page shows | Where the renderer reads it |
|---|---|
| Its page component, for a custom page | The page's `component` |
| A custom field, column, entry, filter, layout or widget | An object of the props, outside the shared `panel`, with a string `component` |
| A render hook's component | Each item of `panel.renderHooks` whose `pages`, when it has any, hold the page's component, and whose `resources`, when it has any, hold `props.resource.slug` |

A plugin's module that lists components or pages brings its icons and editor extensions to those pages alone. Register a plugin's icons and editor extensions in a module of their own that lists no components or pages, which loads with every page.

The root document of the first page writes the modules' part of `<head>` in this order:

1. The import map, which maps the chunks of every embedded module, since any module may load with a later page.
2. A `<link rel="modulepreload">` for each module that the page needs, and for each chunk that it imports statically.
3. The stylesheets of those modules, after the panel's main stylesheet and the theme presets.
4. `<meta name="halogen-module-stylesheets" content="">`, when any module loads on demand.
5. The panel's own stylesheets, so that the application's rules win over the plugins'.

The renderer resolves every page with `loadAssetModules(modulesOf(page))`. Each module imports once, its stylesheets link before the meta, or at the end of `<head>` without one, and the page renders once both settle, so a plugin's component paints with its page. A component that the page's props don't name, such as one that a partial reload or a deferred prop brings, waits for its module through `moduleLoading` behind its placeholder. Individual component loaders start when needed.

| Module | Entry URL | Its chunks |
|---|---|---|
| Public, built with Vite | `?id=` the entry's content hash | Plain URLs, whose names change with their content |
| Embedded, built with Vite | `?id=` the entry's content hash | The import map maps each plain URL to the vendor URL at its own hash |
| Without a manifest | `?id=` the entry's content hash | Plain URLs |

The panel serves a public module's entry, its built chunks and its stylesheets itself, as it does an embedded module's files. Each arrives compressed, with `Vary: Accept-Encoding`, and the browser keeps it for good at the URL in the table. A URL with another `?id=`, or without one, answers with `no-cache` and an ETag.

A change to a chunk renames it, and every chunk that imports it, since a chunk's hash covers the names it imports. The renamed chunks change the manifest. A hash of each chosen module's entry and manifest joins Inertia's asset version, whichever pages load the module, and a version mismatch during an Inertia visit triggers a full reload.

A module without a manifest counts by its entry alone. A file that it imports loads at its plain URL: the vendor route revalidates an embedded one with its ETag, and the application's server answers for a public one. A change to that file alone leaves the open pages as they are, so build a module whose imports change on their own with Vite.

Local CSS is content-versioned. External stylesheets keep their URLs and need their origin in the panel's CSP.

## Boot checks

The boot reads each entry and the manifest beside it. It fails, naming the module, when the entry is missing, when the manifest isn't a Vite manifest, and when the manifest has no entry whose file is the module's, as when another build's manifest shares the directory. Rebuild the module with the renderer's template, into its own directory.

## Failure behavior

| Failure | Visible result |
|---|---|
| Entry cannot load | Notice identifying the component and failed module |
| Entry loads but omits a registration | Notice identifying the missing name and loaded modules |
| Component chunk cannot load | Component-code failure notice |
| Custom page cannot load | Error inside the persistent panel layout |
| A module's stylesheet cannot load | The page renders without it |

Failures are logged and don't block unrelated modules. `describeMissing` supplies translated explanations. Check both deployment paths and exact registry-name spelling before rebuilding unrelated code.

## See also

- How-to: [Build custom components](../extending/custom-components.md#draw)
- Reference: [Renderer requirements](renderer-contract.md)
- Reference: [Core JavaScript exports](javascript-core.md)
- Testing: [Frontend conformance](frontend-conformance.md)
