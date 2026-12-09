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

Halogen's Rust builders describe a panel as a versioned JSON [schema](../core-concepts/schema.md), which travels to the browser as Inertia props. A renderer is the frontend that draws it: every page, form, table, entry, action and widget of the schema, and the layout around them, in one UI framework. Knowing where the line between Halogen and its renderer runs tells you what you write in Rust, what you write in TypeScript, and what runs on whichever renderer draws a panel.

## Halogen names no UI framework

The crates `halogen`, `halogen-schema` and `halogen-macros`, and the npm package `@halogenhq/core`, hold everything that doesn't depend on how the panel is drawn:

- **The schema and its types.** The schema, the name and props of every page, and their TypeScript types, which `halogen-schema` generates from the Rust types into `@halogenhq/core`.
- **The rules every renderer runs.** A form's field conditions, its values and their decoding, drafts, uploads, the writes in flight, the toasts' queue, the translator of Halogen's messages and the formatters of dates and numbers, all on Inertia's framework-free `@inertiajs/core`.
- **The registry.** `@halogenhq/core/registry`, where [asset modules](asset-modules.md) register your components, pages and icons.
- **The contract of your components.** The props each kind of component receives, and [the contract](element-contract.md) of the ones written as custom elements.
- **The design system.** The design tokens in light and dark at each density, the Tailwind preset that names them, the utilities of the patterns that pages are built from, the colour map that gives each schema color its classes in each role, and the fonts.

A renderer adds the drawing, and nothing else. A check in Halogen's own build fails on any mention of a UI framework in those crates and in `@halogenhq/core`, so the line holds.

## A renderer is two things

A renderer is two packages, released together under Halogen's version:

| Half | What it does | React's |
|---|---|---|
| An npm package | Depends on `@halogenhq/core` and its framework's Inertia adapter. Starts the panel with the adapter's `createInertiaApp`, resolves every page that the server renders, and builds the bundle | `@halogenhq/react` |
| A Rust crate | Embeds the built bundle, and exports a type that implements `halogen::Renderer` | `halogen-react`, with `React` |

The crate is what the panel names, so the application serves the panel from its binary, with no Node at runtime. The npm package is what the application's own frontend code builds against, when it has some.

## A panel chooses its renderer

A panel names its renderer by type, as it names its plugins:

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

The choice belongs to the panel, so each of an application's [panels](../panels/multiple-panels.md) keeps its own. Everything that touches the frontend follows it: the bundle that the pages load, their import map, the stylesheet that a [theme](themes.md) imports, the templates of the [generators](generators.md), and the asset modules that the panel loads. The panel's handlers never read it, which is why `Panel<User>` has no type parameter for it.

The panel refuses to boot when it has no renderer ("no renderer draws its pages"), when the renderer was built for another schema version than `halogen`'s, when the renderer's bundle lacks a file of the contract, and when an application's asset module is written for another renderer. A `halogen-react` of another release than `halogen` never serves a page.

`halogen:install` writes the panel before the panel names a renderer, so the application names it on Halogen's service provider first: `HalogenServiceProvider::<React>::new()` registers the commands, and the installer writes `.renderer::<halogen_react::React>()` into the panel it scaffolds. [Installation](../getting-started/installation.md) walks through it.

## What a renderer draws

A renderer draws every built-in component of the schema: the forms' fields and layouts, the tables' columns, filters and actions, the View pages' entries, the widgets, the modals, the auth pages, the error pages, the command palette, the toasts and the layout. What the schema names and the renderer doesn't know, it draws as an unknown component that names it, rather than failing the page.

The schema lays pages out by container size, never by the window's width. A grid's columns, an item's span and order, a column's visibility and a widget's columns each hold a value per container size, from `xs` (20 rem) to `7xl` (80 rem). A renderer lays each region out by the width that region has, so a section with two columns on a page shows one in a narrow modal, with no code of yours. Only what the screen itself changes follows the window: the sidebar opening over the page on a narrow screen, and a dialog rising as a sheet on a phone.

Every renderer keeps the same visible contract with your styles and your tests:

- **Tailwind 4 and the design tokens**, so a [theme](themes.md) compiles the panel's utilities and yours in one pass, against the same tokens.
- **The [CSS hooks](css-hooks.md)**, the `data-halogen-*` attributes that mark the layout, the navigation, a page's header, a table and a form.
- **lucide's icons**, at the release whose icon list `halogen::Icon` follows, in the framework's lucide package.
- **The panel's Content Security Policy**: its scripts and styles run under the strict policy and its nonce, with no change to the policy.

## What a renderer hosts

Your own components come in two forms, and every renderer hosts both:

- **The renderer's own components.** A module that targets the renderer, such as `AssetModule::new::<React>(url)`, registers components written in its framework. The renderer loads each the first time a page shows it, and passes it the props that `@halogenhq/core` types. [Write a custom field, column or entry](custom-components.md) builds one.
- **Custom elements.** A module that targets `halogen::CustomElements` registers components written as the platform's custom elements. The panel loads it whatever renderer draws the panel. [Write a component for every renderer](custom-elements.md) builds one.

Around every custom page, whichever form its content takes, the renderer's layout draws the page's header, with its title and the [header actions](../actions/placing-actions.md) that the server gives it.

## The React renderer

`halogen-react` draws the panel with React 19, Inertia's React adapter, TanStack Table and shadcn/ui's `ui-sdk-nova` components on UI SDK, composed into Halogen's patterns and drawn in the design tokens. It renders every page and component that Halogen has, and it is the renderer that Shop and every page of these docs use.

- **Installing it.** `cargo add halogen halogen-react` adds it beside `halogen`. The application needs no Node to serve the panel.
- **Its package.** `@halogenhq/react` exports the panel's UI primitives, its patterns, its form and table renderers, its layout and its hooks, for your React components, and its stylesheet, `@halogenhq/react/app.css`, for a theme. The types, the props of your components, the translator, the formatters and the colour map are `@halogenhq/core`'s; neither package re-exports the other's names.
- **Its templates.** The generators write a React component in TypeScript for a custom field, column, entry or page, a Vite configuration with React's plugin for the asset module, and a theme that imports `@halogenhq/react/app.css`.

## Why it works this way

Filament draws its panels with Blade and Livewire on the server, and a component that needs JavaScript of its own, such as a map, reaches for Alpine or a `JsField` that loads a script into the page. Its PHP describes the markup, so the frontend is part of the framework, and a different frontend means a different framework.

Halogen sends data instead of markup. Its Rust side describes what a page holds, as a schema with types on both sides, and a renderer decides how it looks. That split has three consequences:

- **A panel renders without Node.** The bundle is built once, by the renderer's maintainers, and embedded in its crate. Your application compiles and serves it.
- **A component written as a standard custom element runs everywhere.** Custom elements are the platform's own component model, which every framework can render and produce, so a plugin's elements don't depend on the renderer that an application chose. Halogen didn't invent a component protocol of its own.
- **Another framework is a renderer, not a fork.** Everything framework-free already lives in `@halogenhq/core`, typed from Rust, and [a conformance suite](renderer-contract.md#conformance) says when a new renderer is complete. React is the renderer that ships; [Write a renderer](write-a-renderer.md) covers the rest.

The cost is a boundary to respect: a React component of yours runs only where React draws the panel. When that matters, as for a plugin that other applications install, write the component as a custom element.

## See also

- How-to: [Write a renderer](write-a-renderer.md)
- Reference: [The renderer contract](renderer-contract.md)
- How-to: [Write a component for every renderer](custom-elements.md)
- Concept: [The schema](../core-concepts/schema.md)
