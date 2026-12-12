---
title: "Renderer requirements"
description: Required renderer assets, shared runtime entries, page resolution, component hosting and conformance guarantees.
type: reference
related:
  - shared/pages
  - shared/element-contract
  - shared/asset-module-contract
  - shared/frontend-conformance
---

A renderer resolves every built-in page, draws every built-in schema component and hosts application extensions. Its frontend package and each edition's server package implement the same agreement.

## Bundle files

The server serves a renderer under `/vendor/halogen-{id}/`. The build uses that base and supplies these files:

| File | Purpose |
|---|---|
| `app.js` | Starts the Inertia application |
| `app.css` | Default panel stylesheet |
| `fonts.css` | Fonts linked beside the panel stylesheet or its replacement theme |
| `manifest.json` | Vite manifest with the shared runtime modules marked as entries and each built-in page's module as an entry |
| `runtime/halogen-core.js` | Shared core runtime |
| `runtime/halogen-core-registry.js` | Shared application registry |
| `runtime/inertia-core.js` | Shared Inertia router and HTTP client |

The renderer also supplies entries for its framework's runtime. Chunks and fonts ship alongside the fixed entries. Content-versioned vendor URLs support immutable caching. The main script, main stylesheet and fonts stylesheet contribute to Inertia's asset version.

The [edition renderer guide](../rust/extending/renderer-integration.md) covers the server declaration, embedded assets and packaging checks. Those checks compare the schema version, required files, manifest entries, page entries and generator templates.

## Root document

The initial HTML contains Inertia's `#app` and its page data, the import map, the module preloads of the first page's code, stylesheet links, brand variables and the script's CSP nonce. A first-paint shell uses those props until the renderer mounts.

The server reads the preloads from `manifest.json`: every chunk that the `app.js` entry imports, then the visited page's own chunk and every chunk it imports, each a `<link rel="modulepreload">` with the request's nonce, before the bundle's script. Entries load at their own URLs and aren't preloaded. The error page preloads the bundle's chunks alone.

Preserve the request nonce for scripts and styles created in the browser. Core exposes it as `cspNonce`. Avoid runtime code generation or a second router that bypasses the panel's request handling.

## The import map

Every renderer shares `@halogenhq/core`, `@halogenhq/core/registry` and `@inertiajs/core` through the runtime entries above. An application module leaves these specifiers external.

The React renderer also shares `react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react`, `@halogenhq/react` and `@tiptap/core`. Each has a manifest entry and preserves its public exports. The entries and feature chunks use the same implementation modules so there is one registry, router and framework instance.

Direct `@ui-sdk/*` imports aren't in that map. Application React controls compose the renderer's exported primitives.

## Pages

Resolve the complete [page-component inventory](pages.md#page-components). A typed map keyed by core's generated `PageComponent` catches missing built-in pages. Keep application pages outside `Halogen/` and resolve them through the registry.

Load each built-in page as a lazy import of its own source module, which the bundler splits into a chunk and the manifest lists as a dynamic entry. Its key is the pages' source directory, the page component's name without `Halogen/`, and the framework's file extension: the React renderer's `Halogen/Resources/Index` is `src/pages/Resources/Index.tsx`. Each edition's server package names the directory and the extension, and its packaging check fails on a page whose entry or chunk is missing.

Honor once schemas, optional modal props, deferred records, badges and widget data, live updates and partial visits. Absent optional props must not be replaced with null. A list whose table sets `isLazyLoaded` receives its `records`, `can` and `query` as deferred props: draw the table's frame with placeholders of its rows until they arrive. A registered custom page renders inside the persistent panel layout with its title, width and authorized header actions.

## The registry

Load `panel.assetModules` through `loadAssetModules` before resolving the first page. Then use the registered component, page, element, icon and editor-extension loaders. Feature code loads on first use; keep its loading placeholder within the component's region.

| Function | Renderer use |
|---|---|
| `registeredComponent` | Custom field, column, entry, widget or hook component |
| `registeredPage` | Custom page component |
| `registeredElement`, `defineHalogenElement` | Element definition and its loaded tag |
| `registeredIcon` | Custom icon node |
| `registeredEditorExtensions` | Rich-editor plugin extensions |
| `describeMissing` | Translated missing-registration or load-failure feedback |

An unknown component displays a notice in place. A failed custom page displays an error inside the panel layout. One failed module doesn't prevent unrelated regions from rendering.

## Drawing requirements

| Area | Guarantee |
|---|---|
| Built-ins | Every corpus component and state renders without an unknown-component fallback |
| Layout | Responsive schema values follow their container, including inside a modal |
| Visits | A visit to another page that runs past `SLOW_VISIT_DELAY`, which core's `watchSlowVisits` reports, swaps the page it leaves for a busy skeleton |
| Extensions | Framework components and all six custom-element kinds receive the documented props |
| Hooks | Every render-hook place, scope and computed-props request is honored |
| Styling | Core tokens, patterns, fonts and documented CSS hooks remain available |
| Icons | The contract's Lucide release and custom icon nodes render |
| Security | Request nonce and authorized record projections are preserved |
| Accessibility | Named controls, keyboard operation, focus restoration and WCAG checks hold |

## Generator templates

Provide templates named `component.field`, `component.column`, `component.entry`, `page.custom`, `extensions.vite.config` and `theme.css`. The framework-specific file extension belongs to the renderer. The Vite template externalizes the import map's specifiers; the theme template imports the renderer's stylesheet.

## Conformance

Package suites check the frozen corpus and custom-element fixtures. The browser suite checks complete workflows, widths and themes against The Forge. Server packaging checks verify required assets, page entries and templates; they don't inspect the published npm package, so also verify its exported stylesheet when packing it.

## See also

- How-to: [Build custom components](custom-components.md)
- Reference: [Core JavaScript exports](javascript-core.md)
- Testing: [Frontend conformance](frontend-conformance.md)
