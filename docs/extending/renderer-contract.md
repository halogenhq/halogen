---
title: The renderer contract
description: The Renderer trait, bundle, import map, pages, props, registry and conformance suites that a renderer provides.
type: reference
related:
  - extending/write-a-renderer
  - extending/renderers
  - extending/element-contract
  - reference/schema
  - testing/extensions
prerequisites:
  - extending/renderers
---

The renderer contract is everything that a renderer implements and provides so that a panel can choose it: a Rust type, a bundle, the pages and props it renders, and the suites that check it.

```rust,no_run,test_harness {title="tests/renderer.rs"}
use halogen_react::React;

#[test]
fn the_react_renderer_conforms() {
    halogen::testing::assert_renderer_conforms::<React>();
}
```

[Write a renderer](write-a-renderer.md) builds one; this page is the list to check it against.

## The `Renderer` trait

A renderer's crate exports a type that implements `halogen::Renderer`, a trait of constants:

| Constant | Type | What it is | `React`'s |
|---|---|---|---|
| `ID` | `&'static str` | A plain name, which the boot's problems, the asset modules' target and the bundle's namespace use | `"react"` |
| `PATH` | `&'static str` | The path that application code names the type by, which `halogen:install` writes | `"halogen_react::React"` |
| `PACKAGE` | `&'static str` | The npm package, which `make:halogen-theme` tells you to install | `"@halogenhq/react"` |
| `STYLESHEET` | `&'static str` | The stylesheet that a theme imports, a file of `PACKAGE` | `"@halogenhq/react/app.css"` |
| `SCHEMA` | `u32` | The schema version that the bundle renders | `halogen::schema::VERSION` |
| `ASSETS` | `laravel::embed::Embedded` | The built bundle | `laravel::embed!("dist")` |
| `DIST` | `&'static str` | The directory that `ASSETS` embeds, read with `APP_DEBUG` on | `concat!(env!("CARGO_MANIFEST_DIR"), "/dist")` |
| `SHARED_MODULES` | `&'static [(&'static str, &'static str)]` | The framework's specifiers of the [import map](#the-import-map), each with its entry in the bundle | six, from `react` to `@tiptap/core` |
| `EXTENSION` | `&'static str` | The file extension of the components that the generators write | `"tsx"` |
| `STUBS` | `&'static [(&'static str, &'static str)]` | The generators' templates, by the [stubs' names](#stubs) | six |

`SCHEMA` is `halogen::schema::VERSION` as the crate compiled it, so a renderer crate declaring a different schema version fails the panel's boot. The check doesn't compare crate release numbers.

## The bundle

Every renderer's bundle holds these files, by these names:

| File | What it is |
|---|---|
| `app.js` | The script that starts the panel |
| `app.css` | Its stylesheet, which a [theme](themes.md) replaces |
| `fonts.css` | The fonts' stylesheet, linked beside `app.css` or the theme |
| `manifest.json` | Vite's manifest of every chunk, each shared module's entry marked as an entry |
| `runtime/halogen-core.js`, `runtime/halogen-core-registry.js`, `runtime/inertia-core.js` | The entries of Halogen's shared modules |
| The entries of `SHARED_MODULES` | The framework's shared modules |

The panel serves the bundle from the binary at `/vendor/halogen-{ID}/`, as React's at `/vendor/halogen-react/`, so two renderers never share a URL; build the bundle with that base. The route compresses each file, and the page loads each at its content hash, as `?id=`, which the browser keeps as immutable. The hashes of `app.js`, `app.css` and `fonts.css` join the panel's Inertia version, so a release that changes the bundle reloads the pages that browsers hold open.

With `APP_DEBUG` on, the panel reads the files from `DIST` while that directory exists, so a build that watches the renderer's sources shows in the browser without a Rust rebuild. With `APP_DEBUG` off, the panel serves the embedded files.

## The root view

Halogen renders the page's HTML; the renderer's script takes it over. The page's `<head>` holds, in order:

1. `<meta property="csp-nonce">` with the request's nonce, which `@halogenhq/core` reads as `cspNonce`;
2. the import map and a `modulepreload` of each asset module, when the panel has some;
3. the link to `fonts.css`, then to `app.css` or the panel's theme;
4. the panel's brand: favicon, theme color, its colors and fonts as CSS variables;
5. the first-paint shell's style, which reads only `@halogenhq/core`'s tokens;
6. `<script type="module" src="/vendor/halogen-{ID}/app.js?id=…">`, with the nonce.

The body holds Inertia's root element, `#app`, with the first page's props, and the shell that paints the layout from those props until the renderer draws. The shell hides as soon as `#app` has content.

## The import map

An asset module imports what it shares with the panel by bare specifiers, and the page's import map resolves each to the panel's own entry, so a module runs on the panel's instances rather than on copies beside them.

Halogen owns the neutral half, which every renderer's bundle provides:

| Specifier | Entry | What a module shares through it |
|---|---|---|
| `@halogenhq/core` | `runtime/halogen-core.js` | The types' runtime values, the formatters, the translator, the colour map and the rules |
| `@halogenhq/core/registry` | `runtime/halogen-core-registry.js` | The registry that the module fills |
| `@inertiajs/core` | `runtime/inertia-core.js` | Inertia's router and HTTP client, so a module never runs a second router |

The renderer adds its framework's half through `SHARED_MODULES`. React's is `react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react`, `@halogenhq/react` and `@tiptap/core`.

Each entry is an entry of the build whose exports stay as they are, and no chunk imports an entry, so the page never loads a second instance of a shared module. The `extensions.vite.config` template lists every specifier of both halves as external, so an application's module can't drift from the map.

## Pages

The server renders every page under a name of `halogen_schema::PageComponent`, and the renderer resolves each name to a page of its own:

| Name | Props type in `@halogenhq/core` |
|---|---|
| `Halogen/Auth/Login` | `AuthLoginProps` |
| `Halogen/Auth/RequestPasswordReset` | `AuthRequestPasswordResetProps` |
| `Halogen/Auth/ResetPassword` | `AuthResetPasswordProps` |
| `Halogen/Auth/Register` | `AuthRegisterProps` |
| `Halogen/Auth/EmailVerificationPrompt` | `AuthEmailVerificationPromptProps` |
| `Halogen/Auth/MultiFactorChallenge` | `AuthMultiFactorChallengeProps` |
| `Halogen/Auth/SetUpRequiredMultiFactorAuthentication` | `AuthSetUpRequiredMultiFactorAuthenticationProps` |
| `Halogen/Auth/ConfirmPassword` | `AuthConfirmPasswordProps` |
| `Halogen/Dashboard` | `DashboardProps` |
| `Halogen/Error` | `ErrorProps` |
| `Halogen/Pages/Show` | `PagesShowProps` |
| `Halogen/Resources/Index` | `ResourcesIndexProps` |
| `Halogen/Resources/Create` | `ResourcesCreateProps` |
| `Halogen/Resources/Edit` | `ResourcesEditProps` |
| `Halogen/Resources/View` | `ResourcesViewProps` |
| `Halogen/Resources/Related` | `ResourcesRelatedProps` |
| `Halogen/Activity/Index` | `ActivityIndexProps` |

`PageComponent` is the union of these names in `@halogenhq/core`, so a page map typed as `Record<PageComponent, …>` fails the type check when it lacks a page. Every page also receives `SharedProps`: the `panel` with its navigation, brand, locale, time zone, density, asset modules and render hooks, the `translations`, and the `auth` user. Optional shared props, such as navigation badges and computed render hook props, arrive when requested.

A name outside `Halogen/` is a [custom page](../panels/custom-pages.md): the renderer looks it up in the registry, and draws it inside its layout with the page's header and header actions. The [schema reference](../reference/schema.md) lists the props types in full.

## The registry

The renderer reads what the application's asset modules registered, through `@halogenhq/core/registry`:

| Function | What the renderer does with it |
|---|---|
| `loadAssetModules(urls)` | Imports `panel.assetModules` before the layout's first page; a module that fails is reported and left out |
| `registeredComponent(name)` | The loader of a custom field's, column's, entry's, widget's or render hook's component in its framework |
| `registeredPage(name)` | The loader of a custom page's component in its framework |
| `registeredElement(name)` | The custom element's registration: `{ tag, load }`, or `undefined` |
| `defineHalogenElement(name)` | A promise of its tag after loading the module, or `undefined` if it fails |
| `registeredIcon(name)` | The icon node that `Icon::custom(name)` names |
| `registeredEditorExtensions(name)` | A rich editor plugin's extensions |
| `describeMissing(t, name, urls, isBroken)` | The text of the notice or error page in place of a component that can't render |

A renderer hosts a custom element by [the custom element contract](element-contract.md): it renders the tag in the component's place, sets the props as properties before the element connects and again on each render, writes a field's value from `halogen-change`, marks the field touched on `focusout`, draws a field's label, helper text and error around it, and passes a page's `halogen-layout` to its layout.

## What a renderer draws

- **Every built-in component of the schema**, and an unknown component that names what it doesn't know, rather than failing the page.
- **Layout by container size.** Each schema value per container size, from `xs` to `7xl`, applies at the width of the region it lays out. Only the sidebar's overlay and dialogs as sheets follow the window.
- **Render hooks** at each [place](render-hook-places.md), filtered by their resources and pages, waiting for their computed props when they have some.
- **The [CSS hooks](css-hooks.md)**, at the same places as every other renderer, and `data-halogen-density` on the layout's root.
- **lucide's icons** from its framework's lucide package, at the release that `LUCIDE_VERSION` in `@halogenhq/core` names.
- **The panel's Content Security Policy.** Scripts and styles run under the strict policy with the nonce from `cspNonce`, with no change to the policy's directives.
- **Accessibility.** No axe violation of WCAG 2.2 A or AA, in light and dark mode.

## Stubs

`STUBS` holds the generators' templates by these names. The generators write a component or a page in the renderer's `EXTENSION`, and `halogen:stubs` publishes each as `{name}.{EXTENSION}.stub` or `{name}.stub`:

| Name | Template of |
|---|---|
| `component.field` | A custom field's component |
| `component.column` | A custom column's cell |
| `component.entry` | A custom entry's component |
| `page.custom` | A custom page's component |
| `extensions.vite.config` | The Vite configuration that builds the application's asset module; `{{ external }}` is filled with the import map's specifiers |
| `theme.css` | A theme's entry; `{{ stylesheet }}` is `STYLESHEET` and `{{ build }}` the command that builds it |

## Conformance

A renderer is complete when it passes three checks, which hold every renderer to the same contract.

### The crate's check

`halogen::testing::assert_renderer_conforms::<R>()` checks the Rust half, and fails with every problem at once when:

- `ID` isn't a plain name;
- `SCHEMA` isn't this Halogen's schema version;
- the bundle lacks `app.js`, `app.css`, `fonts.css`, or a `manifest.json` that parses as Vite's;
- a shared module's entry, Halogen's or the renderer's, isn't a file of the bundle and an entry of the manifest;
- a stub of the contract's names is missing;
- `STYLESHEET` doesn't start with `PACKAGE` followed by `/` and a nonempty path. This check doesn't inspect the npm package's files.

### The package suites

`@halogenhq/conformance` holds framework-free Vitest suites. A renderer binds them to its `mount(scene, container)`, the function that draws a scene of the schema into a container with the renderer's components and returns a function that unmounts it:

```ts {title="src/conformance.test.ts"}
import { runCorpus, runElements } from '@halogenhq/conformance';
import pkg from '../package.json' with { type: 'json' };
import { mount } from './conformance-mount';

runCorpus({ mount, lucide: pkg.dependencies['@lucide/svelte'] });
runElements({ mount });
```

| Suite | What it checks |
|---|---|
| `runCorpus({ mount, lucide })` | Renders every case of the schema corpus, forms, infolists, lists and widgets generated from Halogen's builders in each of their states, for the current schema version and the previous one. It clicks what a case clicks, finds what it expects by role, label and text, and checks each case's layout per container size. A case fails on a component drawn as unknown, a console error or an axe violation of WCAG 2.2 A or AA. The suite also fails when `lucide` isn't the release that the schema's icons follow |
| `runElements({ mount })` | Registers a fixture custom element of each kind and checks the renderer hosts it: a field's label names the element's control, `halogen-change` writes the form's value and `focusout` sends a live field's state, a column's and an entry's values show, a widget's and a render hook's props arrive, and a custom page's `halogen-layout` sets its title while its header shows its actions, whose modal opens and runs |

A scene is one of `FormScene`, `InfolistScene`, `ListScene`, `WidgetsScene`, `RenderHookScene` and `CustomPageScene`, each typed in the package. Each renders on a page of the panel at `/admin`, in `en`, with Halogen's `en` catalog.

`@halogenhq/conformance` is a workspace package of Halogen's repository, in `packages/conformance`, and isn't published to npm: a renderer runs it from a checkout of that repository.

### The reference app's scenarios

The reference app's end-to-end scenarios run as one Playwright project per renderer, named by its `ID`, with its own server and its own screenshot baselines at six widths, from a 390 px phone to a 1920 px screen, in light and dark mode. They find what they check by role, label and text, so every scenario applies to every renderer. A scenario about one renderer's internals carries the renderer's tag, such as `@react`, and runs only in that renderer's project.

## See also

- How-to: [Write a renderer](write-a-renderer.md)
- Concept: [Renderers](renderers.md)
- Reference: [The custom element contract](element-contract.md)
- Testing: [Test plugins, stores and renderers](../testing/extensions.md)
