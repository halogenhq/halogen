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

A renderer draws a panel from its schema and props. The contract lists what it provides for that: a declaration on the server, a built bundle, a page for each built-in page, the shared modules of the import map, and the conformance checks that say it's complete.

## The `Renderer` trait

On the Rust side a renderer is a type that implements `halogen::Renderer`, which a panel picks with `.renderer::<R>()`:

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

The boot compares `SCHEMA` with the panel's `halogen::schema::VERSION`, never the crates' release numbers. `PATH` serves the Rust scaffolding; `PACKAGE`, `EXTENSION` and `STUBS` serve the frontend's.

## The bundle

| File | What it is |
|---|---|
| `app.js` | The script that starts the panel |
| `app.css` | Its stylesheet, which a [theme](themes.md) replaces |
| `fonts.css` | The fonts' stylesheet, linked beside `app.css` or the theme |
| `manifest.json` | Vite's manifest of every chunk, each shared module's entry marked as an entry |
| `runtime/halogen-core.js`, `runtime/halogen-core-registry.js`, `runtime/inertia-core.js` | The entries of Halogen's shared modules |
| The entries of `SHARED_MODULES` | The framework's shared modules |

The panel serves the bundle under `/vendor/halogen-{ID}/`, so the build uses that base. The entries keep the names above. The vendor route compresses the files and serves content-versioned URLs as immutable assets.

The hashes of the main script, its stylesheet and the fonts' stylesheet make up Inertia's asset version. With `APP_DEBUG` on and `DIST` present, the panel reads the files from that directory; otherwise the embedded bundle serves them.

## The root view

Halogen writes the first HTML response. Its head holds the CSP nonce's metadata, the import map and the module preloads when the panel has asset modules, the links to the fonts and the main stylesheet, the brand's variables, the shell's styles and the renderer's script with its nonce.

The body holds Inertia's `#app` with the first page's data. A first-paint shell draws from those props until the renderer fills the root. Core exports the request's nonce as `cspNonce` for the scripts and styles that the browser creates.

## The import map

Asset modules import shared runtime code by bare specifiers. Every renderer provides these entries:

| Specifier | Entry | What a module shares through it |
|---|---|---|
| `@halogenhq/core` | `runtime/halogen-core.js` | The types' runtime values, the formatters, the translator, the colour map and the rules |
| `@halogenhq/core/registry` | `runtime/halogen-core-registry.js` | The registry that the module fills |
| `@inertiajs/core` | `runtime/inertia-core.js` | Inertia's router and HTTP client, so a module never starts a second router |

`SHARED_MODULES` adds the framework's own entries. React's are `react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react`, `@halogenhq/react` and `@tiptap/core`.

Each shared entry is a file of the bundle and an entry of its manifest, with its exports kept. Chunks import the shared implementation chunks, never the versioned entries, so that the page runs one instance of each runtime. An extension's build keeps every specifier of the import map external.

## Pages

The server renders each built-in page under its Inertia component's name, and the renderer resolves that name to a page that takes the page's props. The props' types come from the contract's definitions and ship in `@halogenhq/core`:

| Component | Props type in `@halogenhq/core` |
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
| `Halogen/OAuth/Authorize` | `OauthAuthorizeProps` |

The generated `PageComponent` union types a complete map of pages. Each page's props include `SharedProps`: the panel's configuration, its navigation, asset modules and render hooks, the translations and the signed-in user. Optional props arrive when the page asks for them.

A name outside `Halogen/` is a registered [custom page](../panels/custom-pages.md). The renderer draws it inside the panel's layout, with its title, its content width and the header actions that the server sends. [Schema](../reference/schema.md) documents the wire's types.

## The registry

The renderer loads the panel's asset modules before it resolves the first page, then draws from what they registered:

| Function | What the renderer does with it |
|---|---|
| `loadAssetModules(urls)` | Imports `panel.assetModules` before the layout's first page; a module that fails is reported and left out |
| `registeredComponent(name)` | The loader of a custom field's, column's, entry's, widget's or render hook's component in its framework |
| `registeredPage(name)` | The loader of a custom page's component in its framework |
| `registeredElement(name)` | The custom element's registration: `{ tag, load }`, or `undefined` |
| `defineHalogenElement(name)` | A promise of its tag once the module has loaded, or `undefined` if it fails |
| `registeredIcon(name)` | The icon node that `Icon::custom(name)` names |
| `registeredEditorExtensions(name)` | A rich editor plugin's extensions |
| `describeMissing(t, name, urls, isBroken)` | The text of the notice or error page in place of a component that can't render |

The renderer hosts custom elements as [the custom element contract](element-contract.md) describes. It sets their properties before they connect and on each update, handles a field's change and blur events, and forwards a page's layout events. A field's label, helper text and errors stay outside the element.

## What a renderer draws

| Requirement | Behavior |
|---|---|
| Schema coverage | Every built-in component, and a visible notice for an unknown one |
| Responsive layout | Container-size values within their region, from `xs` through `7xl` |
| Render hooks | Every [documented place](render-hook-places.md), with its resource and page filters and its computed props loaded on request |
| CSS hooks | The shared [region and density attributes](css-hooks.md) |
| Design system | Core's tokens, preset, patterns and fonts |
| Icons | The lucide release that the schema corpus follows |
| CSP | The request's nonce on every script and style created in the browser |
| Accessibility | The conformance suite's axe checks of WCAG 2.2 A and AA |

## Stubs

| Name | Template of |
|---|---|
| `component.field` | A custom field's component |
| `component.column` | A custom column's cell |
| `component.entry` | A custom entry's component |
| `page.custom` | A custom page's component |
| `extensions.vite.config` | The Vite configuration that builds the application's asset module; `{{ external }}` is filled with the import map's specifiers |
| `theme.css` | A theme's entry; `{{ stylesheet }}` is `STYLESHEET` and `{{ build }}` the command that builds it |

`halogen:stubs` publishes the component and page templates with the renderer's `EXTENSION`, and the others with `.stub`.

## Conformance

Three checks cover a renderer: its crate, its drawing of components, and the whole application in a browser.

### The crate's check

```rust,no_run,test_harness {title="tests/renderer.rs"}
use halogen_react::React;

#[test]
fn the_react_renderer_conforms() {
    halogen::testing::assert_renderer_conforms::<React>();
}
```

`assert_renderer_conforms` checks the ID, the schema version, the required files, a manifest that parses, the shared entries and the six stubs' names. It also checks that `STYLESHEET` is `PACKAGE` followed by `/` and a path. It doesn't read the npm package, so check that the package exports the stylesheet when you pack it.

### The package suites

The renderer implements `mount(scene, container)`, which draws a conformance scene and returns its unmount function:

```ts {title="src/conformance.test.ts"}
import { runCorpus, runElements } from '@halogenhq/conformance';
import pkg from '../package.json' with { type: 'json' };
import { mount } from './conformance-mount';

runCorpus({ mount, lucide: pkg.dependencies['@lucide/svelte'] });
runElements({ mount });
```

| Suite | What it checks |
|---|---|
| `runCorpus({ mount, lucide })` | Renders every case of the schema corpus, the forms, infolists, lists and widgets generated from Halogen's builders in each of their states, for every schema version in the checkout. It clicks what a case clicks, finds what it expects by role, label and text, and checks each case's layout per container size. A case fails on a component drawn as unknown, a console error or an axe violation of WCAG 2.2 A or AA. The suite also fails when `lucide` isn't the release that the schema's icons follow |
| `runElements({ mount })` | Registers a fixture custom element of each kind and checks that the renderer hosts it: a field's label names the element's control, `halogen-change` writes the form's value and `focusout` sends a live field's state, a column's and an entry's values show, a widget's and a render hook's props arrive, and a custom page's `halogen-layout` sets its title while its header shows its actions, whose modal opens and runs |

The scenes cover forms, infolists, lists, widgets, render hooks and custom pages. They run under `/admin` with the English catalog, and the suites find controls by role, label and text, whatever the framework.

`@halogenhq/conformance` is a private package of Halogen's repository: run it from a checkout, since npm doesn't publish it.

### The reference app's scenarios

The reference application's Playwright scenarios run in a project named by the renderer's ID, with its own server and screenshot baselines. They cover six widths, from 390 to 1920 pixels, in light and dark mode. A scenario that only one renderer runs carries its tag, such as `@react`.

## See also

- How-to: [Write a renderer](write-a-renderer.md)
- Concept: [Renderers](renderers.md)
- Reference: [The custom element contract](element-contract.md)
- Testing: [Test plugins, stores and renderers](../testing/extensions.md)
