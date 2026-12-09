---
title: Asset modules
description: Register components with ES modules, with targets, manifests, registry functions, content versions, stylesheets and boot checks.
type: reference
related:
  - extending/custom-components
  - extending/custom-elements
  - extending/build-a-plugin
  - extending/renderer-contract
prerequisites:
  - core-concepts/frontend
---

An asset module is an ES module that registers your components under their Rust types' names. The panel loads it beside the renderer's bundle.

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

A panel built only from Halogen's own components needs no asset module, and no Node.

## `AssetModule`

| Method | Takes | Does |
|---|---|---|
| [`new::<T>`](#new) | a path of the public directory | A module of the application, written for the target `T` |
| [`embedded::<T>`](#embedded) | a namespace, an `Embedded` bundle, a path in it | A module that a plugin carries in its binary |
| [`components`](#components) | component names | Lists the fields', columns', entries', widgets' and render hooks' components that it registers |
| [`pages`](#pages) | page component names | Lists the custom pages' components that it registers |
| [`schema`](#schema) | `u32` | Says which schema version its bundle was built for |
| [`stylesheets`](#stylesheets) | paths | Links stylesheets with the module |

`Panel::asset_module(module)` adds a module to the panel. Each panel lists its own: an application with [several panels](../panels/multiple-panels.md) adds a module to each panel that shows one of its components, listing what that panel renders of it.

### `new`

`AssetModule::new::<T>(url)` is a module of the application, at a path of its `public` directory, such as `/build/halogen-extensions.js`, without a query or a fragment. The panel hashes the module and the files it can read through relative imports. It fails to boot when the module URL is outside the public directory or the entry file is missing at startup.

Missing imported files are skipped when hashing; they fail in the browser when loaded. Ship the module and all its imported files together.

### `embedded`

`AssetModule::embedded::<T>(namespace, files, path)` is a module of a bundle that a plugin embeds with `laravel::embed!`, so the application copies nothing into `public`:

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

The panel serves the bundle at `/vendor/{namespace}/`, as `/vendor/stock-alerts/stock-alerts.js`, the way a package's assets are served, so the module imports its other files by relative paths. The panel fails to boot when:

- the namespace is empty, starts with `.`, or contains anything besides ASCII letters, digits, `-`, `_` and `.`;
- the namespace is `halogen` or starts with `halogen-`, which the panel keeps for itself and its renderers;
- the bundle has no file at `path`, or at one of the module's stylesheets.

### `components`

Lists the names that the module registers for custom fields, columns, entries and widgets, and for render hooks. See [Manifests](#manifests).

### `pages`

Lists the names that the module registers for [custom pages](../panels/custom-pages.md). See [Manifests](#manifests).

### `schema`

Lists the schema version that the module's bundle was built for: the version of the `@halogenhq/core` that built it. A plugin's modules must list it, the same as the plugin's [`SCHEMA`](plugin-reference.md#schema). An application's module, which builds with the application, may list it, and must then list this Halogen's `halogen::schema::VERSION`. A module that lists another version fails the boot, so a bundle built before a schema change never draws a page.

### `stylesheets`

Lists the stylesheets that the page links with the module, after Halogen's own stylesheet; cascade layers and specificity still decide which rules win: paths of the bundle for an embedded module, such as `stock-alerts.css`, and public paths or external URLs for an application's module. Local files load at their content hashes. An external stylesheet keeps its URL and needs its origin allowed by `style-src` in the panel's Content Security Policy. The panel fails to boot when a local file is missing or an external origin is refused.

`Panel::stylesheet(url)` links a stylesheet from every page without a module: [`Plugin`](plugin-reference.md#stylesheets) covers both.

## Targets

A module's type parameter says what its components are written for:

| Target | Its components are | The panel loads it |
|---|---|---|
| A renderer, such as `halogen_react::React` | Components of that renderer's framework, React components for `React` | When that renderer draws the panel |
| `halogen::CustomElements` | [Custom elements](custom-elements.md) | Whatever renderer draws the panel |

An application's module written for another renderer than the panel's fails the boot, since none of its components could render. A React module on a panel that a [renderer of your own](write-a-renderer.md), `Svelte`, draws:

```text
the asset module `/build/halogen-extensions.js` is written for the renderer `react` (React), but the panel's renderer is `svelte` (Svelte): build it for the panel's renderer, as `AssetModule::new::<Svelte>(url)`, or as custom elements
```

A plugin's module for another renderer is left out instead, since a plugin may bring one module for each renderer it supports.

## Registering components

A module imports the register functions from `@halogenhq/core/registry`. The page's import map resolves that specifier to the panel's own registry, so the module's calls fill the registry that the renderer reads.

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

A loader is a function that imports the component's file. The renderer calls it the first time a page shows the component, so each component downloads when it is first needed, and the module that loads up front holds little besides these calls.

Each function throws when its own registry already contains the name. Components, pages and elements share a name check; icons and editor extensions each have a separate registry. `registerHalogenComponent` also throws on the name of one of Halogen's own components, and `registerHalogenPage` on a name in Halogen's `Halogen/` namespace. `registerHalogenElement` throws on a tag without a hyphen or with Halogen's `halogen-` prefix.

## Manifests

`components([..])` and `pages([..])` are the module's manifest: the names it registers. The panel's boot checks that every component it renders is listed by a module that it loads:

- a component of the application, by any of the panel's modules, for its renderer or as custom elements;
- a component of a plugin, by one of that plugin's own modules.

```text
the panel at `/admin` can't boot:
- ProductResource renders the component `StockStepper`, which none of the panel's asset modules lists: register it in one, and list it, as in `AssetModule::new::<R>(url).components(["StockStepper"])`
```

The check runs before the first request, so a component whose module would never register it fails the deploy rather than a page. `make:halogen-component` and `make:halogen-page --custom` add the name they register to the module's list in the panel.

## Loading and versions

The renderer imports every module of the panel before it renders the layout's first page, and the page preloads each one.

- **Versions.** The page loads a module at a URL that carries its version, as `/build/halogen-extensions.js?id=…`. For a public module, the URL's version hashes the module and every readable file reached through relative imports. An embedded module's URL carries its entry file's hash; its full import graph still contributes to the Inertia version. The import map points each of those files at its own content hash too.
- **Deploys.** The modules' versions are part of the panel's Inertia version, beside the hashes of the renderer's bundle and the page's stylesheets. A deploy that changes a module, or any file behind it, reloads the pages that browsers hold open, so no page runs a stale file.
- **Reads.** The panel reads an application module's files once, or on each request while `APP_DEBUG` is on. An embedded module's import graph is read once from its embedded files.
- **Shared modules.** Through the page's import map, a module shares the panel's own instances of `@halogenhq/core`, `@halogenhq/core/registry`, `@inertiajs/core` and the renderer's own specifiers, such as `react` and `@halogenhq/react` for `React`. Its components run on the panel's one Inertia router and one framework. [The renderer contract](renderer-contract.md#the-import-map) lists the map.
- **Content Security Policy.** The renderer's script, which carries the request's nonce, imports the modules. Under the panel's strict policy, `'strict-dynamic'` extends trust to what that script loads, so a module needs no source in the policy, and `customElements.define` needs no directive.

## Building a module

A module of custom elements needs no build: its files are plain ES modules in the public directory. A module of a renderer's components is built with Vite's library mode, from the configuration that the renderer's template writes, `vite.halogen.config.ts`:

```shell
npm run build:halogen
```

The build leaves external every specifier of the import map, Halogen's and the renderer's, so the module never bundles a second copy of what the panel shares. For `React`, it also leaves `@ui-sdk/*` external, so a direct import of UI SDK fails as the module loads rather than loading a second copy of its core: compose the primitives that `@halogenhq/react` exports instead. The module gets a fixed name, `public/build/halogen-extensions.js`, and each chunk a fixed name under `public/build/halogen/`, since the panel versions every file by its content.

## When a module is missing

A module that fails to load, such as one that a deploy left out, is reported in the browser's console, and the rest of the panel keeps working:

| What fails | What shows in its place |
|---|---|
| A field, column, entry, widget or render hook | A notice that names the component and the module |
| A custom page | The panel's error page, inside the layout with the sidebar in place |

The notice's text says why:

| Cause | Text |
|---|---|
| The module failed to load | "StockStepper can't show, since the asset module /build/halogen-extensions.js failed to load." |
| The module loaded and registers no such name | "No asset module registers StockStepper. The panel loads /build/halogen-extensions.js." |
| The panel loads no module | "No asset module registers StockStepper, since the panel loads none." |
| The component's own file failed to load | "The code of StockStepper failed to load. Reload the page to try again." |

## See also

- How-to: [Write a custom field, column or entry](custom-components.md)
- How-to: [Write a component for every renderer](custom-elements.md)
- How-to: [Build a plugin](build-a-plugin.md)
- Reference: [docs.rs: `AssetModule`](https://docs.rs/halogen/latest/halogen/struct.AssetModule.html)
