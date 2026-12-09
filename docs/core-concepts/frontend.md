---
title: Renderers and the frontend
description: How Rust, the framework-free @halogenhq/core and the React renderer divide the work, why a panel needs no Node, and when you write TSX.
type: concept
related:
  - extending/renderers
  - extending/custom-components
  - extending/custom-elements
  - extending/themes
  - core-concepts/schema
---

A Halogen panel is a single-page app, but you write it in Rust. The JavaScript that draws it comes prebuilt inside a Rust crate, so a panel builds and runs with Cargo alone. This page explains how the work divides between Rust, the framework-free core and the renderer, and when your own frontend code joins in.

## Three layers

| Layer | What it holds | Where it lives |
|---|---|---|
| Rust | The builders, the [schema](schema.md), the pages' props, the handlers, the policies, the boot check | `halogen`, `halogen-schema`, `halogen-macros` |
| The core | Everything in the browser that doesn't depend on a UI framework: the TypeScript types generated from Rust, the form's conditions and values, the writes in flight, the registry of your components, the translator and formatters, the design tokens | `@halogenhq/core` |
| The renderer | The drawing: every page, field, column, widget and layout, in one UI framework | `@halogenhq/react`, embedded by `halogen-react` |

The crates `halogen`, `halogen-schema` and `halogen-macros`, and `@halogenhq/core`, name no UI framework. A check in Halogen's own CI keeps them that way. Halogen's renderer is React: the npm package `@halogenhq/react` builds the bundle, and the crate `halogen-react` embeds it.

## The panel chooses its renderer

A panel names the renderer that draws it, by type:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).renderer::<React>()
}
# fn main() {}
```

The renderer decides which bundle the pages load, the import map your own modules share, the stylesheet a custom theme starts from, and the templates the generators write. The panel refuses to boot without a renderer, or with one built for another schema version, so the Rust and the JavaScript of a release always match.

## Why a panel needs no Node

`halogen-react` holds the React renderer's built bundle and embeds it into your binary with `laravel::embed!`. The panel serves it from `/vendor/halogen-react/`, compressed, each file at its content hash and cached by the browser as immutable. A release build is one binary with the whole panel inside, so deploying it takes no `npm install`, no asset build and no copy of files into `public/`.

A new release of the bundle changes the hashes, which joins the panel's Inertia version, so pages already open reload once when you deploy a release with a different bundle.

## When you write TSX

Most panels never need frontend code. You write some in three cases:

- **A component Halogen doesn't have,** such as a field that picks a location on a map. `make:halogen-component` writes the Rust side and a React component in `resources/js/halogen/components/`, and registers it in an asset module that the panel loads.
- **A page drawn by your own component,** rather than composed from fields, tables and widgets. `make:halogen-page --custom` writes both halves.
- **A custom theme,** which compiles your own Tailwind utilities with the panel's. `make:halogen-theme` writes it, starting from the renderer's stylesheet.

For these you install Node and build your module with Vite. The panel's bundle stays as it is: your module imports React, Inertia and `@halogenhq/core` through the page's import map, so it runs on the panel's one copy of each.

The Rust side registers the module on the panel, and the module registers each component by a loader, so it loads the first time a page shows it:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{AssetModule, Panel};
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .asset_module(
            AssetModule::new::<React>("/build/halogen-extensions.js")
                .components(["DeliveryMap"]),
        )
}
# fn main() {}
```

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenComponent } from '@halogenhq/core/registry';

registerHalogenComponent('DeliveryMap', () => import('./halogen/components/delivery-map'));
```

A component that must run under any renderer is written as a custom element instead: `make:halogen-component --element` writes a plain ES module that imports no framework and needs no build, and every renderer hosts it. [Write a component for every renderer](../extending/custom-elements.md) explains the contract.

## What a renderer guarantees

Whatever draws the panel, the contract with your code and your styles holds:

- It draws every built-in component of the schema. A component it doesn't know shows as an unknown component that names itself, rather than breaking the page.
- It lays regions out by the width they have, not the window's: a section with two columns on a page shows one in a narrow modal, with no code of yours.
- It marks the layout, navigation, headers, tables and forms with `data-halogen-*` attributes, which a theme may target from one release to the next.
- It runs under the panel's strict Content Security Policy, with no change to its directives.
- It passes Halogen's conformance suite: the schema corpus rendered with no unknown component, console error or accessibility violation, and every kind of custom element hosted.

## Why it works this way

**Inertia instead of an API and a client.** Inertia makes each page a server response, so the panel keeps routing, validation and authorization on the server and still navigates like a single-page app. Halogen writes no JSON API for its own pages and no client-side router.

**A prebuilt bundle, not a build step.** Filament ships its JavaScript as compiled assets that `php artisan filament:assets` publishes. Halogen goes one step further and serves the bundle from the binary, so there is nothing to publish or cache-bust by hand, and a server without Node runs the panel.

**A framework-free core.** Everything a second renderer would need beside drawing, such as the conditions, the value decoding and the queue of writes, lives in `@halogenhq/core`, tested with no framework installed. Adding another frontend stack takes a renderer, an npm package and a crate, with no change to Halogen's crates or your Rust code. Halogen ships one renderer, React. [Renderers](../extending/renderers.md) describes the contract a renderer implements.

:::note[Coming from Filament]
There's no Blade view to publish or override. A page's markup is the renderer's, and you change it through a theme, the CSS hooks, render hooks or a custom component, each of which keeps working across releases.
:::

## See also

- How-to: [Write a custom field, column or entry](../extending/custom-components.md)
- How-to: [Write a custom theme](../extending/themes.md)
- Reference: [`@halogenhq/core` and `@halogenhq/react`](../reference/javascript.md)
- Concept: [Renderers](../extending/renderers.md)
