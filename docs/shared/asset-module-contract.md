---
title: "Asset modules, manifests and loading"
description: ES module registration, declared component manifests, shared imports, stylesheets and content-versioned loading.
type: reference
related:
  - shared/custom-components
  - shared/custom-pages
  - shared/renderer-contract
  - shared/element-contract
---

An asset module registers application or plugin components as it executes. Its declared manifest tells the server which names it provides without executing browser code at boot.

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

Renderer components load only for their target renderer. Custom-element modules load for every renderer. An application module targeting a different renderer prevents boot; plugins can offer several targets and the panel selects compatible ones.

A public entry uses an absolute public path without a query or fragment. Embedded plugin entries are served from their namespace under `/vendor/`. Relative imports resolve beside the entry. The entry and declared local stylesheets must exist; deploy every imported chunk as well.

Namespaces are nonempty, don't begin with a dot and use ASCII letters, digits, dashes, underscores or dots. `halogen` and the `halogen-` prefix are reserved.

## Shared imports

Leave the [import-map specifiers](renderer-contract.md#the-import-map) external. This shares the panel's core, registry, Inertia client and renderer runtime. Bundling another registry makes registrations invisible to the panel; bundling another framework runtime can break hooks.

For React, compose primitives exported by `@halogenhq/react`. `@ui-sdk/*` has no browser import-map entry and can't be imported directly from an application module.

## Loading and versions

The root document preloads asset entries. The renderer awaits `loadAssetModules(panel.assetModules)` before resolving its first page. Each URL imports once; individual component loaders start when needed.

Public entry URLs carry a hash of the readable relative-import graph. Embedded entry URLs carry their entry hash. Full readable graphs contribute to Inertia's asset version, while import-map entries version their imported files individually. Missing relative imports can escape hashing and fail on request, so the entry's existence doesn't prove deployment completeness.

A version mismatch during an Inertia visit triggers a full reload. Local CSS is content-versioned; external stylesheets retain their URLs and require the origin in the panel's CSP.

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
- Reference: [Core JavaScript exports](javascript-core.md)
- Testing: [Frontend conformance](frontend-conformance.md)
