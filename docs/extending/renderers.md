---
title: Renderers
description: What a renderer is, how a panel chooses one, what it draws and what it hosts, and why Halogen keeps every UI framework inside one.
type: concept
related:
  - extending/write-a-renderer
  - extending/renderer-contract
  - extending/custom-elements
  - core-concepts/schema
prerequisites:
  - core-concepts/frontend
---

A renderer turns Halogen's versioned schema and Inertia props into an interactive panel. It owns the UI framework, page components and layout. Understanding that boundary helps you choose whether to write a custom component, a portable element or a renderer.

## Shared behavior

The Rust builders describe the panel without a UI framework. `halogen-schema` defines its wire types and generates the corresponding TypeScript types in `@halogenhq/core`.

Core also holds behavior that renderers share: form state and expressions, validation decoding, drafts, uploads, writes in flight, toasts, translations, formatting and table state. Its registry connects application asset modules to custom components. Its CSS supplies tokens, patterns, the color map and fonts.

Renderer code binds that behavior to its framework and draws the controls. The repository's neutrality checks keep framework dependencies inside renderer packages and crates. This gives each renderer the same rules for values, requests and schema interpretation.

## The two packages

A renderer supplies an npm package and a Rust crate:

| Half | What it does | React's |
|---|---|---|
| An npm package | Depends on `@halogenhq/core` and its framework's Inertia adapter. Starts the panel with the adapter's `createInertiaApp`, resolves every page that the server renders, and builds the bundle | `@halogenhq/react` |
| A Rust crate | Embeds the built bundle, and exports a type that implements `halogen::Renderer` | `halogen-react`, with `React` |

Applications need the crate to serve a panel. They need the npm package when building their own framework components or themes. The server runs from its compiled binary without Node.

## A panel chooses its renderer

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

Each [panel](../panels/multiple-panels.md) makes its own choice. That choice controls the served assets, shared import-map entries, [generator templates](generators.md), [theme import](themes.md) and compatible [application modules](asset-modules.md). The panel's Rust type remains `Panel<User>`.

Before a panel exists, `HalogenServiceProvider::<React>::new()` selects the renderer for [installation commands](../getting-started/installation.md). `halogen:install` uses its `PATH` to write the panel's renderer registration.

Boot rejects an absent renderer, an incompatible schema version, missing required bundle files, or an application module targeting a different renderer. Schema compatibility is checked independently of crate release numbers.

## Drawing and hosting

A renderer draws the schema's fields, layouts, tables, entries, widgets, actions, dialogs and pages. It also supplies navigation, authentication screens, errors and toasts. Unknown schema components produce a visible notice naming the unsupported component.

Responsive schema values use container widths, from `xs` at 20 rem to `7xl` at 80 rem. A region therefore adapts when shown in a modal or nested layout. Window width controls screen-level behavior, such as a sidebar overlay or a dialog becoming a sheet.

Every renderer hosts two forms of application content:

- [Framework components](custom-components.md) registered by a module targeting that renderer.
- Standard custom elements following [the element contract](element-contract.md), registered by a `CustomElements` module.

Both receive the core-defined props. Custom pages keep the panel layout and server-provided [header actions](../actions/placing-actions.md) around their content. Every renderer also implements the shared [CSS hooks](css-hooks.md), [render-hook places](render-hook-places.md), design tokens and strict Content Security Policy behavior.

## The React renderer

Shop uses `halogen-react` and `@halogenhq/react`. The renderer uses React 19, Inertia's React adapter, TanStack Table and shadcn's `ui-sdk-nova` components on UI SDK.

`@halogenhq/react` exports UI primitives, page patterns, form and table renderers, layouts and hooks for application components. Its `app.css` is the entry imported by a React panel's theme. Core retains the schema types, custom-component props and framework-free functions; each package exports its own API.

The renderer's generator templates write TSX components and a Vite extension build configured to share the panel's runtime modules. Applications compose the exported primitives to retain the panel's styling, density and interaction behavior.

## Why it works this way

Filament integrates server-rendered Blade, Livewire and JavaScript components. Halogen's server sends typed data, leaving markup and framework bindings to the renderer.

That separation allows the renderer bundle to be built independently and embedded in a crate. It also lets custom elements cross the framework boundary using browser properties and events. Another UI framework can implement the same contract while reusing core's behavior.

The tradeoff is that framework components depend on the selected renderer. A React component requires a React panel. For plugins intended for applications with different renderers, custom elements avoid that dependency. A full renderer carries more work: it must draw every schema component and pass the shared [conformance suites](renderer-contract.md#conformance).

## See also

- How-to: [Write a renderer](write-a-renderer.md)
- Reference: [The renderer contract](renderer-contract.md)
- How-to: [Write a component for every renderer](custom-elements.md)
- Concept: [The schema](../core-concepts/schema.md)
