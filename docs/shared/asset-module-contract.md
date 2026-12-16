---
title: "Asset modules, manifests and loading"
description: ES module registration, declared component manifests, shared imports, Vite builds, stylesheets and content-versioned loading.
type: reference
related:
  - shared/custom-components
  - shared/custom-pages
  - shared/renderer-contract
  - shared/element-contract
---

An asset module registers application or plugin components as it executes. Its declared manifest tells the server which names it provides without executing browser code at boot, and the Vite manifest beside a built module tells it which chunks the module loads.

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

Register the entry with the panel using the [edition asset-module guide](../rust/extending/asset-modules.md). That declaration supplies its target, component names, page names, stylesheets and optional schema version.

## Declared manifests

| Manifest data | Meaning |
|---|---|
| Components | Registry names of fields, columns, entries, widgets and hook content |
| Pages | Registry names of custom pages |
| Target | Renderer ID or the custom-elements target |
| Schema | Contract version the module implements |
| Stylesheets | CSS loaded after the panel's main stylesheet |

These lists are server declarations, separate from Vite's `manifest.json`. They must agree with the JavaScript registrations. A listed name with no registration passes the declaration check but fails in the browser.

Application declarations can use compatible modules anywhere on their panel. A plugin's components must be covered by its own modules. Plugin modules declare their schema version. An application module may omit it; a supplied version must match the panel.

## Targets and paths

An application's module for a renderer loads on that renderer, and its custom-element modules load on every one. An application module that targets another renderer prevents boot.

A plugin can carry a module for each renderer it supports and custom elements for the others. The panel loads the plugin's modules for its own renderer. Only when the plugin has none does it load the plugin's [custom elements](element-contract.md#a-plugins-custom-elements). Both can then register one name without the page loading it twice.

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

The root document preloads asset entries, each with the chunks that it imports statically. The renderer awaits `loadAssetModules(panel.assetModules)` before resolving its first page. Each URL imports once; individual component loaders start when needed.

| Module | Entry URL | Its chunks |
|---|---|---|
| Public, built with Vite | `?id=` the entry's content hash | Plain URLs, whose names change with their content |
| Embedded, built with Vite | `?id=` the entry's content hash | The import map maps each plain URL to the vendor URL at its own hash |
| Without a manifest | `?id=` the entry's content hash | Plain URLs |

The panel serves a public module's entry, its built chunks and its stylesheets itself, as it does an embedded module's files. Each arrives compressed, with `Vary: Accept-Encoding`, and the browser keeps it for good at the URL in the table. A URL with another `?id=`, or without one, answers with `no-cache` and an ETag.

A change to a chunk renames it, and every chunk that imports it, since a chunk's hash covers the names it imports. The new names change the manifest. A hash of the entry and its manifest joins Inertia's asset version, and a version mismatch during an Inertia visit triggers a full reload.

A module without a manifest counts by its entry alone. A file that it imports loads at its plain URL: the vendor route revalidates an embedded one with its ETag, and the application's server answers for a public one. A change to that file alone leaves the open pages as they are, so build a module whose imports change on their own with Vite.

Local CSS is content-versioned; external stylesheets retain their URLs and require the origin in the panel's CSP.

## Boot checks

The boot reads each entry and the manifest beside it. It fails, naming the module, when the entry is missing, when the manifest isn't a Vite manifest, and when the manifest has no entry whose file is the module's, as when another build's manifest shares the directory. Rebuild the module with the renderer's template, into its own directory.

## Failure behavior

| Failure | Visible result |
|---|---|
| Entry cannot load | Notice identifying the component and failed module |
| Entry loads but omits a registration | Notice identifying the missing name and loaded modules |
| Component chunk cannot load | Component-code failure notice |
| Custom page cannot load | Error inside the persistent panel layout |

Failures are logged and don't block unrelated modules. `describeMissing` supplies translated explanations. Check both deployment paths and exact registry-name spelling before rebuilding unrelated code.

## See also

- How-to: [Build custom components](custom-components.md)
- Reference: [Renderer requirements](renderer-contract.md)
- Reference: [Core JavaScript exports](javascript-core.md)
- Testing: [Frontend conformance](frontend-conformance.md)
