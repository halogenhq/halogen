---
title: Renderers and the frontend
description: How Rust, browser core and the renderer share responsibilities, and when an application needs its own frontend build.
type: concept
related:
  - extending/renderers
  - extending/custom-components
  - extending/custom-elements
  - extending/themes
  - core-concepts/schema
---

A renderer turns a panel's schema into browser pages. Halogen's React renderer ships as a prebuilt bundle embedded in a Rust crate, so a panel using its built-in components builds and runs with Cargo. Frontend tooling enters your application when you add your own components, pages or compiled theme.

## The division of work

| Layer | Responsibility | Packages |
|---|---|---|
| Rust | Builders, schema types, page props, handlers, policies and boot checks | `halogen`, `halogen-schema`, `halogen-macros` |
| Browser core | Generated types, form rules, request state, registry, formatting, storage and design tokens | `@halogenhq/core` |
| Renderer | Components and page layouts in a UI framework | `@halogenhq/react` and `halogen-react` |

The core contains logic a renderer can use without importing a UI framework. The renderer binds that logic to its components. Halogen ships the React renderer; its npm package builds the files that its Rust crate embeds.

## Renderer selection and assets

The panel selects its renderer by type:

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

That type declares the embedded bundle, supported schema version, shared module entries, generator templates and theme stylesheet. Boot rejects a missing renderer, a schema-version mismatch or an incomplete bundle. Matching schema versions establishes compatibility with the contract; it does not require identical package release numbers.

`halogen-react` embeds its `dist` directory with `laravel::embed!`. The panel serves those files beneath `/vendor/halogen-react/`, with compression and content-versioned URLs cached as immutable. Your application can deploy the panel inside its binary without publishing files to `public/` or building assets on the server.

The renderer's main assets, theme and registered modules contribute to the Inertia asset version. A changed version causes open pages to reload during a later visit.

## Application frontend code

There are three common reasons to add a frontend build:

- A component with application-specific interaction, such as a delivery map: `make:halogen-component` generates its Rust declaration and renderer component.
- A custom page whose own component draws the screen: `make:halogen-page --custom` generates both sides.
- A theme with your own compiled Tailwind utilities: `make:halogen-theme` starts from the renderer's stylesheet.

Use Node and Vite to build these assets. Your module uses the page's import map for the panel's shared modules, including the renderer's framework, Inertia and `@halogenhq/core`.

Rust registers the module and the component names it supplies:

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

The module registers a loader for the component:

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenComponent } from '@halogenhq/core/registry';

registerHalogenComponent('DeliveryMap', () => import('./halogen/components/delivery-map'));
```

Registration makes the component discoverable; the dynamic import loads its implementation on first use. [Write a custom field, column or entry](../extending/custom-components.md) covers the declaration and props, while [Write a custom theme](../extending/themes.md) covers styling.

## Components across renderers

A custom element uses the browser's element contract instead of a renderer's component type. `make:halogen-component --element` generates a plain ES module that can run without a build. Each renderer hosts its tag and passes the schema's props as element properties.

This is useful when one component must work with several renderers. A renderer component can instead compose that renderer's primitives and use its framework directly. [Write a component for every renderer](../extending/custom-elements.md) describes the custom-element contract.

## The renderer contract

A renderer must draw the built-in schema and host custom elements. Its conformance tests exercise the generated schema corpus and element fixtures, checking for unknown built-ins, console errors and accessibility violations. An unregistered application component displays a notice identifying the missing component rather than preventing the rest of the page from rendering.

Layouts respond to their container width. A section can therefore use two columns in a wide page and one in a narrow modal. Themes can target the documented `data-halogen-*` hooks on layouts, navigation, forms and tables. The renderer must also operate under the panel's Content Security Policy.

[Renderers](../extending/renderers.md) explains how a renderer implements these requirements.

## Why it works this way

Embedding a prebuilt bundle makes ordinary panel deployment part of the Cargo build. Custom application assets keep their own build, with an import map sharing the runtime modules that must have one instance.

Separating browser logic from drawing gives another renderer the same rules and wire types. The cost is a contract that every renderer must implement and test, rather than permission to interpret built-ins differently.

Filament customization includes publishing or overriding Blade views. Halogen's markup belongs to the renderer; application customization uses themes, documented CSS hooks, render hooks and registered components.

## See also

- How-to: [Write a custom field, column or entry](../extending/custom-components.md)
- How-to: [Write a custom theme](../extending/themes.md)
- Reference: [`@halogenhq/core` and `@halogenhq/react`](../reference/javascript.md)
- Concept: [The schema](schema.md)
- Concept: [Renderers](../extending/renderers.md)
