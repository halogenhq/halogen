---
title: "Implement a renderer"
description: Implement the page map, schema drawing, registry, custom-element hosting and runtime bundle on the shared core.
type: how-to
related:
  - shared/renderer-contract
  - shared/frontend-conformance
  - shared/javascript-core
prerequisites:
  - shared/schema
---

A renderer turns Halogen's contract into an interactive panel. Build its browser package around core, then package the resulting assets for each backend edition.

Before starting, read the [schema](schema.md) and [renderer requirements](renderer-contract.md). Use the [edition integration guide](../rust/extending/renderer-integration.md) for the server package, renderer declaration and packaging assertions.

## Establish the package boundary

Put framework-free behavior in `@halogenhq/core`. The renderer binds that behavior to its framework's lifecycle and components. Schema types, expressions, form decoding, queries, translations and the registry must not acquire a framework dependency.

Keep framework-specific controls, page resolution and rendering in the renderer package. Use public package entries rather than importing another renderer's internal paths.

## Resolve every page

Create a typed map for every generated `PageComponent`. Each page takes its generated core props type. Honor Inertia's retained, deferred, optional and partial props as described in [Page components](pages.md).

Load `panel.assetModules` before the first page resolves. For application pages, consult `registeredPage` or the custom-element registration and retain the panel's persistent layout. Provide title, breadcrumbs, width and authorized header actions.

## Draw the schema

Render every built-in component and its states from the frozen corpus. Use container dimensions for responsive schema values, not viewport dimensions. Keep field labels, helper text and errors connected to their controls.

Use core's form state and expression semantics. Hidden or disabled exclusions must settle the same way on browser and server. Keep request serialization, version tokens, optimistic rollback and validation feedback aligned with the contract.

A missing custom component produces a visible explanation in its region. A missing custom page produces the layout's error page. Don't silently omit unsupported built-ins.

## Host extensions

Support custom fields, columns, entries, widgets, hooks and pages. Framework components get the core custom-props types. Custom elements get properties before connection, in-place updates, field change and blur handling, and page layout events.

Render every [hook place](render-hook-places.md), apply resource and page filters and request computed hook props. Supply the documented CSS attributes and support custom icons and editor-extension loaders.

## Build the shared runtime

Produce `app.js`, `app.css`, `fonts.css`, `manifest.json`, core's three runtime entries and your framework's shared entries. Use the standard bundler's multi-entry configuration and preserve entry exports. Entries and feature chunks must share implementation modules.

Serve-relative paths use `/vendor/halogen-{id}/`. External application modules resolve the runtime through the import map. Keep code splitting through dynamic imports so a chart, editor or extension doesn't make the shell load every feature.

Import core's preset, tokens and fonts. Preserve the request CSP nonce for runtime-created styles and scripts. Export the theme stylesheet from the npm package and provide the generator templates in the backend package.

## Supply the conformance adapter

The repository's private `@halogenhq/conformance` package accepts a mount function:

```ts {title="src/conformance.test.ts"}
import { runCorpus, runElements } from '@halogenhq/conformance';
import pkg from '../package.json' with { type: 'json' };
import { mount } from './conformance-mount';

runCorpus({ mount, lucide: pkg.dependencies['lucide-react'] });
runElements({ mount });
```

Use your renderer's actual icon dependency key. `mount(scene, container)` renders the supplied scene and returns an unmount function, synchronously or asynchronously. The adapter must draw through the real renderer rather than replacing controls with test markup.

## Verify the complete panel

Pass the package corpus and element suites, the backend packaging checks and The Forge's browser scenarios for your renderer. Keep renderer-specific screenshots under its project. Check loading, authorization denial, validation, stale saves, keyboard operation and both themes, not only static schema rendering.

The conformance package is private to the repository. Work from a checkout and use the [frontend testing guide](frontend-conformance.md) for suite configuration and failure interpretation.

## See also

- Reference: [Element hosting](element-contract.md)
- Reference: [Core exports](javascript-core.md)
- Reference: [Design tokens](design-tokens.md)
- Testing: [Frontend conformance](frontend-conformance.md)
