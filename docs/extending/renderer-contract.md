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

The renderer contract defines the Rust declaration, embedded assets, pages, shared modules and conformance checks required to draw a panel.

## The `Renderer` trait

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

Schema checks compare `SCHEMA` to the panel's `halogen::schema::VERSION`. They don't compare crate release numbers. `PATH` supports Rust scaffolding, while `PACKAGE`, `EXTENSION` and `STUBS` control frontend scaffolding.

## The bundle

| File | What it is |
|---|---|
| `app.js` | The script that starts the panel |
| `app.css` | Its stylesheet, which a [theme](themes.md) replaces |
| `fonts.css` | The fonts' stylesheet, linked beside `app.css` or the theme |
| `manifest.json` | Vite's manifest of every chunk, each shared module's entry marked as an entry |
| `runtime/halogen-core.js`, `runtime/halogen-core-registry.js`, `runtime/inertia-core.js` | The entries of Halogen's shared modules |
| The entries of `SHARED_MODULES` | The framework's shared modules |

Serve the bundle under `/vendor/halogen-{ID}/`, using that base in the build. Required entry names stay fixed. The vendor route compresses files and serves content-versioned URLs as immutable assets.

The main script, stylesheet and fonts hashes contribute to Inertia's version. With `APP_DEBUG` enabled and `DIST` present, files are read from that directory; otherwise the embedded bundle supplies them.

## The root view

Halogen writes the initial HTML. Its head includes the CSP nonce metadata, the import map and module preloads when modules are present, font and main stylesheet links, brand variables, shell styles and the nonce-bearing renderer script.

The body holds Inertia's `#app` with the initial page data. A first-paint shell uses those props until the renderer populates the root. Core exports the request nonce as `cspNonce` for scripts and styles created in the browser.

## The import map

Asset modules import shared runtime code by bare specifiers. Every renderer supplies the neutral entries:

| Specifier | Entry | What a module shares through it |
|---|---|---|
| `@halogenhq/core` | `runtime/halogen-core.js` | The types' runtime values, the formatters, the translator, the colour map and the rules |
| `@halogenhq/core/registry` | `runtime/halogen-core-registry.js` | The registry that the module fills |
| `@inertiajs/core` | `runtime/inertia-core.js` | Inertia's router and HTTP client, so a module never runs a second router |

`SHARED_MODULES` adds renderer-specific entries. React supplies `react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react`, `@halogenhq/react` and `@tiptap/core`.

Each shared entry must be a bundle file and a manifest entry with its exports preserved. Chunks should import shared implementation chunks rather than versioned entry facades, avoiding duplicate runtime instances. Extension builds keep all import-map specifiers external.

## Pages

Resolve each `PageComponent` name to a renderer page accepting its generated props:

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
| `Halogen/OAuth/Authorize` | `OAuthAuthorizeProps` |

The generated TypeScript `PageComponent` union can type a complete page map. Each page also receives `SharedProps`, including panel configuration, navigation, asset modules, render hooks, translations and the authenticated user. Optional props arrive when requested.

Names outside `Halogen/` identify registered [custom pages](../panels/custom-pages.md). Draw them inside the panel layout with their title, content width and server-provided header actions. [Schema](../reference/schema.md) documents the wire types.

## The registry

Load modules before resolving the initial page, then use the registered loaders and definitions:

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

Host elements according to [the custom element contract](element-contract.md). Assign their properties before connection and on updates, handle field change and blur events, and forward page layout events. Keep field labels, helper text and errors outside the element.

## What a renderer draws

| Requirement | Behavior |
|---|---|
| Schema coverage | Draw every built-in component; identify unknown components visibly |
| Responsive layout | Apply container-size values within their region, from `xs` through `7xl` |
| Render hooks | Render every [documented place](render-hook-places.md) with resource and page filters and computed-props loading |
| CSS hooks | Set the shared [region and density attributes](css-hooks.md) |
| Design system | Use core's tokens, preset, patterns and fonts |
| Icons | Use the lucide release required by the schema corpus |
| CSP | Carry the request nonce on dynamically created scripts and styles |
| Accessibility | Pass the conformance suite's WCAG 2.2 A and AA axe checks |

## Stubs

| Name | Template of |
|---|---|
| `component.field` | A custom field's component |
| `component.column` | A custom column's cell |
| `component.entry` | A custom entry's component |
| `page.custom` | A custom page's component |
| `extensions.vite.config` | The Vite configuration that builds the application's asset module; `{{ external }}` is filled with the import map's specifiers |
| `theme.css` | A theme's entry; `{{ stylesheet }}` is `STYLESHEET` and `{{ build }}` the command that builds it |

`halogen:stubs` publishes component and page templates with the renderer's `EXTENSION`; other names use `.stub`. The stylesheet template also receives `{{ build }}`, the build command.

## Conformance

Check the crate, component rendering and full application behavior separately.

### The crate's check

```rust,no_run,test_harness {title="tests/renderer.rs"}
use halogen_react::React;

#[test]
fn the_react_renderer_conforms() {
    halogen::testing::assert_renderer_conforms::<React>();
}
```

`assert_renderer_conforms` checks the ID, schema number, required files, parseable manifest, shared entries and six stub names. It also checks that `STYLESHEET` begins with `PACKAGE` followed by `/` and a nonempty path. It doesn't inspect files in the npm package, so verify that export when packaging.

### The package suites

Implement `mount(scene, container)` to draw a conformance scene and return its unmount function:

```ts {title="src/conformance.test.ts"}
import { runCorpus, runElements } from '@halogenhq/conformance';
import pkg from '../package.json' with { type: 'json' };
import { mount } from './conformance-mount';

runCorpus({ mount, lucide: pkg.dependencies['@lucide/svelte'] });
runElements({ mount });
```

| Suite | What it checks |
|---|---|
| `runCorpus({ mount, lucide })` | Renders every case of the schema corpus, forms, infolists, lists and widgets generated from Halogen's builders in each of their states, for every schema version included in the checkout. It clicks what a case clicks, finds what it expects by role, label and text, and checks each case's layout per container size. A case fails on a component drawn as unknown, a console error or an axe violation of WCAG 2.2 A or AA. The suite also fails when `lucide` isn't the release that the schema's icons follow |
| `runElements({ mount })` | Registers a fixture custom element of each kind and checks the renderer hosts it: a field's label names the element's control, `halogen-change` writes the form's value and `focusout` sends a live field's state, a column's and an entry's values show, a widget's and a render hook's props arrive, and a custom page's `halogen-layout` sets its title while its header shows its actions, whose modal opens and runs |

Scenes cover forms, infolists, lists, widgets, render hooks and custom pages. They run under `/admin` with the English catalog. The framework-free suites find controls by roles, labels and text.

`@halogenhq/conformance` is a private workspace package in Halogen's repository. Run it from a checkout rather than installing it from npm.

### The reference app's scenarios

Run the reference application's Playwright scenarios in a project named by the renderer ID, with its own server and screenshot baselines. The scenarios cover six widths from 390 to 1920 pixels, in light and dark modes. Renderer-specific scenarios carry a tag such as `@react`.

## See also

- How-to: [Write a renderer](write-a-renderer.md)
- Concept: [Renderers](renderers.md)
- Reference: [The custom element contract](element-contract.md)
- Testing: [Test plugins, stores and renderers](../testing/extensions.md)
