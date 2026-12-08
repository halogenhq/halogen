# Renderers

- [Introduction](#introduction)
- [Choosing the renderer](#choosing-the-renderer)
- [What a renderer is made of](#what-a-renderer-is-made-of)
- [The bundle](#the-bundle)
- [The import map](#the-import-map)
- [What a renderer draws](#what-a-renderer-draws)
- [What a renderer hosts](#what-a-renderer-hosts)
- [The conformance suite](#the-conformance-suite)
- [The React renderer](#the-react-renderer)

## Introduction

Halogen's Rust builders describe a panel as a versioned JSON schema, which travels to the browser as Inertia props. A renderer is the frontend that draws it: every page, form, table, entry, action and widget of the schema, and the layout around them, in one UI framework.

Halogen itself names no UI framework. The crates `halogen`, `halogen-schema` and `halogen-macros`, and the npm package `@halogenhq/core`, hold everything that doesn't depend on how the panel is drawn:

- the schema, the name and the props of every page, and their TypeScript types, which `halogen-schema` generates from the Rust types into `@halogenhq/core`;
- the rules that a renderer runs: the conditions of a form's fields, its values and their decoding, drafts, uploads, the writes in flight, the toasts' queue, the translator of Halogen's messages and the formatters of dates and numbers, all on Inertia's framework-free `@inertiajs/core`;
- the registry of the application's own components, pages and icons, `@halogenhq/core/registry`;
- the props that the application's components receive, and the contract of the components that it writes as custom elements;
- the design system: the design tokens, light and dark at each density, the Tailwind preset that names them, the utilities of the patterns that every page is built from, such as the page header, the section card, the toolbar and the selection bar, the colour map that gives each schema colour its classes in each role, and the fonts.

A renderer adds the drawing. Halogen's renderer is React: the crate `halogen-react`, which embeds the built bundle so that the application serves the panel from its binary, and the npm package `@halogenhq/react`, which builds that bundle and which the application's own frontend code builds against when it has some. Each panel chooses the renderer that draws it, and the bundle that its pages load, their import map, the stylesheet of a custom theme, the templates of the generators and the asset modules that the panel loads all follow that choice.

## Choosing the renderer

A panel names its renderer by type, as it names its plugins:

```rust,standalone_crate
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

The choice belongs to the panel rather than to the application, so each panel keeps its own configuration. The panel's handlers never read it: the root view, the import map, the asset modules' check and the generators do, so `Panel<User>` takes no type parameter for it.

The panel refuses to boot, with the problem in its [boot report](testing.md#the-boot-check), when:

- it has no renderer, which the report words as "no renderer draws its pages";
- the renderer was built for another schema version than `halogen`'s, which the report names, so a `halogen-react` of another release than `halogen` never serves a page;
- the renderer's bundle lacks a file of the contract or the entry of a shared module, which a renderer crate whose bundle wasn't built or embedded does;
- the renderer's ID isn't a plain name, such as `react`;
- an asset module of the application is written for another renderer than the panel's.

`halogen:install` writes the panel before the panel can name a renderer, so the application names it on Halogen's service provider first: `HalogenServiceProvider::<React>::new()` registers Halogen's commands with React, and the installer writes `.renderer::<halogen_react::React>()` into the panel it scaffolds (see [Installation](installation.md#installing-halogen)). A registered panel registers the same commands with its own renderer, so each generator writes the frontend code of the renderer that draws the panel.

## What a renderer is made of

A renderer is two things released together under Halogen's version:

- **An npm package**, such as `@halogenhq/react`, which depends on `@halogenhq/core` and on its framework's Inertia adapter. It starts the panel with the adapter's `createInertiaApp`, resolves every Halogen page through a page map that the TypeScript compiler checks for completeness, and builds the bundle.
- **A Rust crate**, such as `halogen-react`, which embeds that bundle and exports a type that implements `halogen::Renderer`, such as `React`.

`Renderer` is a trait of constants, which tell Halogen what it serves and what its generators write:

| Constant | What it is | React's |
|---|---|---|
| `ID` | A plain name, which the boot's problems, the asset modules' target and the bundle's namespace use | `react` |
| `PATH` | The path that the application's code names the type by, which `halogen:install` writes | `halogen_react::React` |
| `PACKAGE` | The npm package, which `make:halogen-theme` installs | `@halogenhq/react` |
| `STYLESHEET` | The stylesheet that a custom theme imports, a file of the package | `@halogenhq/react/app.css` |
| `SCHEMA` | The schema version that the bundle renders, `halogen::schema::VERSION` as the crate compiled it | `1` |
| `ASSETS` | The built bundle, which `laravel::embed!` embeds | `dist/` |
| `DIST` | The directory that `ASSETS` embeds, which the panel reads with `APP_DEBUG` on | the crate's `dist/` |
| `SHARED_MODULES` | The framework's specifiers of the [import map](#the-import-map), each with its entry in the bundle | five, from `react` to `@halogenhq/react` |
| `EXTENSION` | The file extension of the components that the generators write | `tsx` |
| `STUBS` | The templates that the generators write the renderer's code from | six, by the names below |

The templates go by the contract's names: `component.field`, `component.column` and `component.entry` for a [custom field, column or entry](plugins.md#custom-fields-columns-and-entries), `page.custom` for a [custom page](plugins.md#custom-pages), `extensions.vite.config` for the Vite configuration that builds the application's asset module, and `theme.css` for the entry of a [custom theme](panel.md#custom-theme). Halogen keeps its own templates, which write Rust and the framework-free custom elements, and `halogen:stubs` publishes both sets into the application (see [Generators](installation.md#generators)).

## The bundle

Every renderer's bundle holds the same files, by the same names:

- `app.js`, the script that starts the panel;
- `app.css`, its stylesheet, which a [custom theme](panel.md#custom-theme) replaces;
- `fonts.css`, the stylesheet of the fonts, which the page links beside `app.css` or the theme;
- `manifest.json`, Vite's manifest of every chunk;
- an entry for each module that the page's import map shares, Halogen's and the renderer's.

The panel serves the bundle from the binary at `/vendor/halogen-{ID}/`, as React's at `/vendor/halogen-react/`, so two renderers' bundles never share a URL. The route compresses each file, and the page loads each one at its content hash, as `?id=`, which the browser keeps as immutable; the hashes of `app.js`, `app.css` and `fonts.css` join the panel's Inertia version, so a release that changes the bundle reloads the pages that browsers hold open. A plugin's embedded module can't take the namespace `halogen` or any `halogen-{id}`, which the panel keeps for itself.

With `APP_DEBUG` on, the panel reads the bundle's files from the renderer's `DIST` directory while it exists, as `laravel::embed!` does, so a build that watches the renderer's sources shows in the browser without rebuilding the Rust application. In a release build the panel serves the embedded files, even when `public/vendor/halogen-react/` holds a copy (see [Deployment](deployment.md#no-asset-step-nothing-to-cache)).

## The import map

The application's [asset modules](plugins.md#asset-modules) import what they share with the panel by bare specifiers, and the page's import map resolves each one to the panel's own entry, so a module runs on the panel's instances rather than on copies beside them. The map has two halves.

Halogen owns the neutral half, which every renderer's bundle provides:

| Specifier | Entry | What a module shares through it |
|---|---|---|
| `@halogenhq/core` | `runtime/halogen-core.js` | The types' runtime values, the formatters, the translator, the colour map and the rules |
| `@halogenhq/core/registry` | `runtime/halogen-core-registry.js` | The registry that the module fills |
| `@inertiajs/core` | `runtime/inertia-core.js` | Inertia's router and HTTP client, so a module never runs a second router |

The renderer adds its framework's half through `SHARED_MODULES`. React's is `react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react` and `@halogenhq/react`, so a React component of the application renders with the panel's one React, its Inertia adapter, its UI primitives and its patterns.

A module built with Vite leaves every specifier of the map external, which the template `extensions.vite.config` lists from the two halves, so the build can't drift from the map. The map also loads each file that a module imports by a relative path at its own content hash, and the page preloads each module before the first page of the panel's layout renders.

## What a renderer draws

A renderer draws every built-in component of the schema: the forms' fields and layouts, the tables' columns, filters and actions, the View pages' entries, the widgets, the modals, the auth pages, the error pages, the command palette, the toasts and the layout. Anything the schema names that it doesn't know, it draws as an unknown component, which names it, rather than failing the page.

The schema's layout is given by container size, never by the window's width: a grid's columns, an item's span and order, a column's visibility and a widget's columns each hold a value per container size, from `xs` (20rem) to `7xl` (80rem). A renderer lays each region out by the width that region has, so a section with two columns on a page shows one in a narrow modal with no code of its own. Only what the screen itself changes follows the window, through the theme's breakpoints: the sidebar opening over the page below its breakpoint, and a dialog or a popover rising as a sheet on a phone.

Every renderer keeps the same visible contract with the application's styles and tests:

- **Tailwind 4 and the design tokens.** Its `app.css` imports Tailwind and the preset and tokens of `@halogenhq/core`, so a custom theme compiles the panel's utilities and the application's in one pass, against the same tokens and pattern utilities (see [Custom theme](panel.md#custom-theme)).
- **The CSS hooks.** It marks the layout, the navigation, a page's header, a table and a form with the `data-halogen-*` attributes, which a theme may target from one release to the next, and the layout's root with the panel's density, `data-halogen-density` (see [CSS hooks](panel.md#css-hooks)).
- **lucide's icons.** It draws the schema's icons with its framework's lucide package, at the lucide release whose icon list `halogen::Icon` follows, and an icon that the application registers from its lucide icon node (see [Icons](panel.md#icons)).
- **The panel's Content Security Policy.** Its scripts and styles run under the panel's strict policy and its nonce, with no change to the policy's directives (see [Security](security.md#content-security-policy)).

## What a renderer hosts

The application's own components come in two forms, and every renderer hosts both (see [Plugins and custom components](plugins.md)):

- **The renderer's own components.** An asset module that targets the renderer, `AssetModule::new::<React>(url)`, registers components and pages written in its framework by loaders, `registerHalogenComponent(name, () => import(..))` and `registerHalogenPage(name, () => import(..))`. The renderer loads each one the first time a page shows it, and passes it the props that `@halogenhq/core` types.
- **Custom elements.** An asset module that targets `halogen::CustomElements` registers components written as the platform's custom elements, `registerHalogenElement(name, tag, () => import(..))`. The panel loads such a module whatever its renderer, so a plugin whose components are custom elements runs on every renderer, as The Forge's Redirects plugin does.

A renderer hosts a custom element by the [element contract](plugins.md#the-element-contract): it renders the tag in the component's place and sets the component's props as the element's properties, before the element connects and again on each render; it writes a field's value from the element's bubbling `halogen-change` event and marks the field touched on the native `focusout`; it draws a field's label, helper text and error around the element, as it does around its own components; and it passes a page element's `halogen-layout` event, with a title and breadcrumbs, to its layout. A module that fails to load, or defines no element of the registered tag, renders as an unknown component.

Around every custom page, whether a component of the renderer or a custom element renders its content, the renderer's layout draws the page's header: its title and the [header actions](plugins.md#header-actions) that the server gives it, with their modals, drawn by the renderer's own action components.

## The conformance suite

A renderer is complete when it passes three checks, which hold every renderer to the same contract.

**The crate's contract.** `halogen::testing::assert_renderer_conforms::<R>()` checks the Rust half: the ID is a plain name, `SCHEMA` is this Halogen's schema version, the bundle holds `app.js`, `app.css`, `fonts.css` and a Vite manifest that parses, every shared module's entry, Halogen's and the renderer's, is a file of the bundle and an entry of the manifest, there is a template of each of the contract's names, and `STYLESHEET` is a file of `PACKAGE`. `halogen-react` runs it in its tests:

```rust,no_run,test_harness
use halogen_react::React;

#[test]
fn the_react_renderer_conforms() {
    halogen::testing::assert_renderer_conforms::<React>();
}
```

**The package's suites.** `@halogenhq/conformance` is a framework-free npm package of Vitest suites, which Halogen's repository keeps in `packages/conformance` rather than publishing it to npm. A renderer binds the suites to its own `mount(scene, container)` function, the function that draws a scene of the schema into a container with the renderer's components:

```ts
import { runCorpus, runElements } from '@halogenhq/conformance';
import pkg from '../package.json' with { type: 'json' };

runCorpus({ mount, lucide: pkg.dependencies['lucide-react'] });
runElements({ mount });
```

- `runCorpus` renders every case of the schema corpus, which the package ships for each schema version under `corpus/v{N}`: a form, a View page's entries or a list, generated from Halogen's builders in each of their states. It clicks what a case clicks, then finds what the case expects by role, label and text, with Testing Library's DOM queries, which every framework's Testing Library is built on, and checks that each case's layout props, its columns and spans per container size, arrive as the builders set them. A test fails on a component drawn as unknown, a renamed key, a console error, or an axe violation of WCAG 2.2 A or AA. It also fails when the renderer's lucide package isn't at the release of the schema's icons. The corpus of the previous schema version keeps rendering, so a renderer still reads what a plugin of that version emits (see [Version support](version-support.md#the-schema)).
- `runElements` registers a fixture custom element of each kind, from `@halogenhq/conformance/elements`, and checks that the renderer hosts it: a field's label names the element's control, its value arrives as a property, `halogen-change` writes the form's value and `focusout` sends a live field's state; a column's and an entry's value show; a widget's and a render hook's props arrive; and a custom page's `halogen-layout` sets its title, while its header shows the actions from its props, whose modal opens and runs. Each case runs under axe too.

**The reference app's scenarios.** The Forge's end-to-end scenarios run as one Playwright project per renderer, named by its ID, with a server and screenshot baselines of its own at six widths, from a 390 px phone to a 1920 px screen, in light and dark mode. They find what they check by role, label and text, which a lint holds them to, so every scenario applies to every renderer. A scenario about one renderer's internals, such as the check that React loads once per page, carries the renderer's tag, `@react`, and runs only in that renderer's project.

## The React renderer

`halogen-react` draws the panel with React 19, Inertia's React adapter, TanStack Table and shadcn's `ui-sdk-nova` components on UI SDK, as the registry ships them, composed into Halogen's patterns and drawn in the design tokens. It renders every page and component that Halogen has, and it is the renderer that The Forge and every page of this guide use.

- **Installing it.** `cargo add halogen halogen-react` adds it from crates.io beside `halogen` (see [Installation](installation.md#installing-halogen)). The application needs no Node to serve the panel.
- **Its package.** `@halogenhq/react`, which the application's frontend code installs from npm, exports the panel's UI primitives, its patterns, its form and table renderers, its layout and its hooks, for the application's React components (see [UI primitives](panel.md#ui-primitives)), and its stylesheet, `@halogenhq/react/app.css`, for a custom theme. The types, the props of the application's components, the translator, the formatters and the colour map are `@halogenhq/core`'s, and the registry is `@halogenhq/core/registry`; neither package re-exports the other's names.
- **Its templates.** The generators write a React component in TypeScript, `.tsx`, for a custom field, column, entry or page, a Vite configuration with React's plugin for the asset module, and a theme that imports `@halogenhq/react/app.css`.
- **Its bundle.** The crate embeds `dist/`, which `npm run build` in `packages/react` writes under the base `/vendor/halogen-react/`, and which the repository commits with every change of the renderer's sources (see [Contributing](contributing.md#the-frontend)).
