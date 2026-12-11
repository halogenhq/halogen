---
title: Asset modules
description: Register components with ES modules, with targets, manifests, registry functions, content versions, stylesheets and boot checks.
type: reference
related:
  - extending/custom-components
  - extending/custom-elements
  - plugins/build
  - extending/renderer-integration
prerequisites:
  - concepts/schema-and-renderers
---

An asset module is an ES module that registers application or plugin components in the panel's registry.

## `AssetModule`

| Method | Takes | Does |
|---|---|---|
| [`new::<T>`](#new) | a path of the public directory | A module of the application, written for the target `T` |
| [`embedded::<T>`](#embedded) | a namespace, an `Embedded` bundle, a path in it | A module that a plugin carries in its binary |
| [`components`](#components) | component names | Lists the fields', columns', entries', widgets' and render hooks' components that it registers |
| [`pages`](#pages) | page component names | Lists the custom pages' components that it registers |
| [`schema`](#schema) | `u32` | Says which schema version its bundle was built for |
| [`stylesheets`](#stylesheets) | paths | Links stylesheets with the module |

Use `Panel::asset_module` on each [panel](../panels/multiple-panels.md) that needs the module:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{AssetModule, CustomElements, Panel};
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .asset_module(
            AssetModule::new::<React>("/build/halogen-extensions.js")
                .components(["StockStepper", "StockLevel", "StockLevelEntry"])
                .pages(["Restock"]),
        )
        .asset_module(
            AssetModule::new::<CustomElements>("/halogen/elements.js")
                .components(["LoginHelp"]),
        )
}
# fn main() {}
```

Built-in components need no application module or Node runtime.

### `new`

`AssetModule::new::<T>(url)` points to an entry in the application's public directory. Supply an absolute URL path, such as `/build/halogen-extensions.js`, without a query or fragment. Invalid paths fail structural checks; a missing entry file fails startup.

The panel hashes the entry and readable files reached through relative imports. Missing imports are skipped by the hash traversal and fail when the browser requests them, so deploy the complete output together.

### `embedded`

`AssetModule::embedded::<T>(namespace, files, path)` serves files embedded in a crate:

```rust,standalone_crate {title="src/admin/plugins/stock_alerts.rs"}
use halogen::{AssetModule, CustomElements};
use laravel::embed::Embedded;

const BUNDLE: Embedded = laravel::embed!("src/admin/plugins/stock_alerts/dist");

pub fn module() -> AssetModule {
    AssetModule::embedded::<CustomElements>("stock-alerts", BUNDLE, "stock-alerts.js")
        .components(["StockAlertsNotice"])
        .stylesheets(["stock-alerts.css"])
        .schema(1)
}
# fn main() {}
```

The example serves `/vendor/stock-alerts/stock-alerts.js`. Relative imports resolve beside the entry, and no copy in `public` is needed.

The namespace must be nonempty, must not start with `.`, and may contain only ASCII letters, digits, hyphens, underscores and dots. `halogen` and names starting with `halogen-` are reserved. The entry and every listed stylesheet must exist in the embedded files.

### `components`

Lists registry names for custom fields, columns, entries, widgets and render hooks. The boot check uses this list as a [manifest](#manifests).

### `pages`

Lists registry names for [custom pages](../pages/custom-pages.md), including page implementations written as custom elements.

### `schema`

Declares the schema version the assets implement. Each plugin module must declare the same value as its plugin's [`SCHEMA`](../plugins/reference.md#schema). Application modules may omit it; when supplied, it must equal `halogen::schema::VERSION`.

This is a schema number, independent of the npm package's release number.

### `stylesheets`

Links CSS after the panel's main stylesheet. Embedded modules use paths within their bundle. Public modules use public URL paths or external URLs.

Local stylesheets are content-versioned and must exist at startup. External URLs retain their supplied URLs and need their origin allowed by `style-src` in the panel's Content Security Policy. CSS layers and specificity determine precedence. For CSS without a module, use [`Panel::stylesheet`](../plugins/reference.md#stylesheets).

## Targets

| Target | Its components are | The panel loads it |
|---|---|---|
| A renderer, such as `halogen_react::React` | Components of that renderer's framework, React components for `React` | When that renderer draws the panel |
| `halogen::CustomElements` | [Custom elements](custom-elements.md) | Whatever renderer draws the panel |

An application module targeting another renderer fails boot:

```text
the asset module `/build/halogen-extensions.js` is written for the renderer `react` (React), but the panel's renderer is `svelte` (Svelte): build it for the panel's renderer, as `AssetModule::new::<Svelte>(url)`, or as custom elements
```

A plugin can supply modules for multiple [renderers](renderer-integration.md). The panel leaves out modules for other renderers and loads its matching modules plus custom-element modules.

## Registering components

Import registry functions from `@halogenhq/core/registry`. The panel's import map resolves them to the registry used by its renderer.

| Function | Registers |
|---|---|
| `registerHalogenComponent(name, load)` | A renderer's component for a custom field, column, entry, widget or render hook |
| `registerHalogenPage(name, load)` | A renderer's component for a custom page |
| `registerHalogenElement(name, tag, load)` | A custom element for any of these, with its tag |
| `registerHalogenIcon(name, iconNode)` | The icon that `Icon::custom(name)` names, as a lucide icon node (see [Icons](../panels/icons.md)) |
| `registerHalogenEditorExtensions(name, load)` | The TipTap extensions of a [rich editor](../forms/rich-editor.md)'s plugin |

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenComponent, registerHalogenPage } from '@halogenhq/core/registry';

registerHalogenComponent('StockStepper', () => import('./halogen/components/stock-stepper'));
registerHalogenPage('Restock', () => import('./halogen/pages/restock'));
```

Component and page loaders return modules with a default export. Loading is deferred until the component is needed. Custom-element loaders instead import a file that defines the registered tag.

Components, pages and elements share a duplicate-name check. Component registration also rejects built-in names; page registration rejects `Halogen/` names; element registration applies both restrictions and validates the tag. Icons and editor extensions each have a separate duplicate-name check.

## Manifests

The `components` and `pages` lists declare which names the module registers. Boot checks compare rendered names against compatible modules. Application components can use any panel module; plugin components must use their own plugin's modules.

```text
the panel at `/admin` can't boot:
- ProductResource renders the component `StockStepper`, which none of the panel's asset modules lists: register it in one, and list it, as in `AssetModule::new::<R>(url).components(["StockStepper"])`
```

A manifest checks the declared names, rather than executing JavaScript at startup. Keep its entries aligned with the registry calls. The component and custom-page generators write both registrations.

## Loading and versions

The renderer awaits `loadAssetModules` before resolving the first page. The root view preloads each module, and the registry caches each import for that URL.

For a public module, the entry URL carries a hash of the readable import graph. Embedded entry URLs carry the entry file's hash. Both contribute their full readable graphs to Inertia's asset version, and import-map entries version imported files individually.

The panel reads public files once in production and on each request with `APP_DEBUG` enabled. Embedded graphs are cached. A version mismatch on an Inertia visit triggers a full reload.

Modules share core, the registry, Inertia and the renderer's declared runtime entries through [the import map](renderer-integration.md). Leave those specifiers external when building. The nonce-bearing renderer script imports the modules; the panel's `'strict-dynamic'` policy permits that loading chain.

## Building a module

Plain JavaScript custom elements can run directly from the public directory. Renderer components use the generated Vite library build:

```shell
npm run build:halogen
```

The configuration writes a fixed entry at `public/build/halogen-extensions.js` and chunks under `public/build/halogen/`. It keeps shared specifiers external. For React it also excludes `@ui-sdk/*` from bundling: those specifiers have no import-map entries, so direct browser imports fail. Compose the primitives exported by `@halogenhq/react`.

## When a module is missing

The registry logs loading failures and lets other modules continue. Components show a notice; custom pages show an error inside the layout.

| What fails | What shows in its place |
|---|---|
| A field, column, entry, widget or render hook | A notice that names the component and the module |
| A custom page | The panel's error page, inside the layout with the sidebar in place |

| Cause | Text |
|---|---|
| The module failed to load | "StockStepper can't show, since the asset module /build/halogen-extensions.js failed to load." |
| The module loaded and registers no such name | "No asset module registers StockStepper. The panel loads /build/halogen-extensions.js." |
| The panel loads no module | "No asset module registers StockStepper, since the panel loads none." |
| The component's own file failed to load | "The code of StockStepper failed to load. Reload the page to try again." |

Use the message to distinguish a failed module, a missing registration and a failed component loader.

## See also

- How-to: [Write a custom field, column or entry](custom-components.md)
- How-to: [Write a component for every renderer](custom-elements.md)
- How-to: [Build a plugin](../plugins/build.md)
- Reference: [docs.rs: `AssetModule`](https://docs.rs/halogen/latest/halogen/struct.AssetModule.html)
