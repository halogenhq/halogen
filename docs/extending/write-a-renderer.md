---
title: Write a renderer
description: Draw Halogen's panels with another UI framework, as an npm package on @halogenhq/core and a crate that implements Renderer, checked by the conformance suites.
type: how-to
related:
  - extending/renderer-contract
  - extending/renderers
  - extending/element-contract
  - reference/schema
  - testing/extensions
prerequisites:
  - extending/renderers
---

Draw Halogen's panels with a UI framework of your choice. Build an npm package on `@halogenhq/core`, then embed its bundle in a crate. A panel chooses the renderer with `.renderer::<R>()`.

Before you start: [Renderers](renderers.md) explains what a renderer owns, and [the renderer contract](renderer-contract.md) is the list this guide fills. The React renderer, `packages/react` and `crates/halogen-react` in Halogen's repository, is the reference implementation: read its code beside each step.

This guide writes a renderer for Svelte: an npm package and a crate, both named `svelte-halogen`, whose type is `Svelte`. Any framework with an Inertia adapter works the same way.

## Lay out the two packages

A renderer is two packages, released together at Halogen's version:

```text
svelte-halogen/
  package.json          the npm package: its sources, its build, its tests
  vite.config.ts        builds the bundle into crate/dist
  src/
    app.ts              starts the panel
    app.css             the stylesheet
    pages/              one page per name the server renders
    conformance.test.ts the conformance suites, bound to the renderer
  crate/
    Cargo.toml          the crate
    src/lib.rs          `Svelte`, which implements `halogen::Renderer`
    stubs/              the generators' templates
    dist/               the built bundle, committed
```

The npm package depends on `@halogenhq/core`, on the framework and its Inertia adapter, here `svelte` and `@inertiajs/svelte`, and on the framework's lucide package, `@lucide/svelte`. Everything framework-free that Halogen runs, the form's rules, the writes, the translator, the formatters, the colour map and the registry, comes from `@halogenhq/core`, so the renderer writes only the drawing.

## Build the bundle

The panel serves the bundle at `/vendor/halogen-{ID}/` and loads its files by fixed names, so the build sets its base, writes a manifest, and keeps every shared module's entry intact:

```ts {title="vite.config.ts"}
import { svelte } from '@sveltejs/vite-plugin-svelte';
import tailwindcss from '@tailwindcss/vite';
import { defineConfig } from 'vite';

// The modules that an application's asset module shares with the panel, each an entry of its own.
const runtime = {
    'runtime/halogen-core': '@halogenhq/core',
    'runtime/halogen-core-registry': '@halogenhq/core/registry',
    'runtime/inertia-core': '@inertiajs/core',
    'runtime/svelte': 'svelte',
    'runtime/inertia-svelte': '@inertiajs/svelte',
};

const stylesheets: Record<string, string> = { 'stylesheet.css': 'app.css', 'fonts.css': 'fonts.css' };

export default defineConfig({
    base: '/vendor/halogen-svelte/',
    publicDir: false,
    plugins: [svelte(), tailwindcss()],
    build: {
        outDir: 'crate/dist',
        emptyOutDir: true,
        manifest: 'manifest.json',
        // Fonts are files of their own: the panel's `font-src 'self'` refuses a `data:` URL.
        assetsInlineLimit: 0,
        rolldownOptions: {
            // No chunk imports an entry, so the page never loads a second instance of a shared module.
            preserveEntrySignatures: 'strict',
            input: {
                app: '/src/app.ts',
                stylesheet: '/src/app.css',
                fonts: '@halogenhq/core/fonts.css',
                ...runtime,
            },
            output: {
                entryFileNames: '[name].js',
                chunkFileNames: 'assets/[name]-[hash].js',
                assetFileNames: (asset) => stylesheets[asset.names[0]] ?? 'assets/[name]-[hash][extname]',
            },
        },
    },
});
```

The build writes `app.js`, `app.css`, `fonts.css`, `manifest.json` and an entry for each shared module, Halogen's three and the framework's, which the crate lists in `SHARED_MODULES`. The page loads each at its content hash, so chunk names may carry hashes, while the contract's files keep their names. Commit `crate/dist` with every change of the sources: the crate embeds it at compile time.

## Start the panel

`app.ts` starts the panel with the adapter's `createInertiaApp`. Its resolver returns a module with a `default` component, as [Inertia's Svelte adapter](https://github.com/inertiajs/inertia/blob/3.x/packages/svelte/src/types.ts) requires. It loads the application's asset modules before resolving the first page:

```ts {title="src/app.ts"}
import { cspNonce, type PageComponent, type SharedProps } from '@halogenhq/core';
import { loadAssetModules, registeredElement, registeredPage } from '@halogenhq/core/registry';
import { createInertiaApp, type ResolvedComponent } from '@inertiajs/svelte';
import HostPage from './components/HostPage.svelte';

// One page per name the server renders: a name that `PageComponent` adds and the map lacks fails `tsc`.
const pages = {
    'Halogen/Auth/Login': () => import('./pages/Auth/Login.svelte'),
    'Halogen/Auth/RequestPasswordReset': () => import('./pages/Auth/RequestPasswordReset.svelte'),
    'Halogen/Auth/ResetPassword': () => import('./pages/Auth/ResetPassword.svelte'),
    'Halogen/Auth/Register': () => import('./pages/Auth/Register.svelte'),
    'Halogen/Auth/EmailVerificationPrompt': () => import('./pages/Auth/EmailVerificationPrompt.svelte'),
    'Halogen/Auth/MultiFactorChallenge': () => import('./pages/Auth/MultiFactorChallenge.svelte'),
    'Halogen/Auth/SetUpRequiredMultiFactorAuthentication': () => import('./pages/Auth/SetUpRequiredMultiFactorAuthentication.svelte'),
    'Halogen/Auth/ConfirmPassword': () => import('./pages/Auth/ConfirmPassword.svelte'),
    'Halogen/Dashboard': () => import('./pages/Dashboard.svelte'),
    'Halogen/Error': () => import('./pages/Error.svelte'),
    'Halogen/Pages/Show': () => import('./pages/Pages/Show.svelte'),
    'Halogen/Resources/Index': () => import('./pages/Resources/Index.svelte'),
    'Halogen/Resources/Create': () => import('./pages/Resources/Create.svelte'),
    'Halogen/Resources/Edit': () => import('./pages/Resources/Edit.svelte'),
    'Halogen/Resources/View': () => import('./pages/Resources/View.svelte'),
    'Halogen/Resources/Related': () => import('./pages/Resources/Related.svelte'),
    'Halogen/Activity/Index': () => import('./pages/Activity/Index.svelte'),
} satisfies Record<PageComponent, () => Promise<ResolvedComponent>>;

void createInertiaApp({
    nonce: cspNonce,
    resolve: async (name, page) => {
        const props = page?.props as SharedProps | undefined;
        await loadAssetModules(props?.panel?.assetModules ?? []);
        if (name in pages) return pages[name as PageComponent]();
        // A custom page: the application's component in this framework, or its custom element.
        return registeredPage(name) || registeredElement(name)
            ? { default: HostPage }
            : pages['Halogen/Error']();
    },
});
```

This resolver assumes you have written each page and `HostPage`. `HostPage` wraps both kinds of custom page. It loads a registered framework component or hosts an element by [the custom element contract](element-contract.md). It passes the title and content width to the layout and draws the server's header actions for both kinds. For elements, it also handles `halogen-layout`.

Catch loader failures in this wrapper and show the error page with its required props. Attach the persistent app or auth layout to each page as appropriate. When registration or loading fails, pass `describeMissing`'s text to the error page; returning its component alone doesn't supply its error props.

The root view that Halogen renders holds the first page's props in Inertia's `#app` element, with a shell that paints the layout until the renderer draws into it. `cspNonce` from `@halogenhq/core` reads the request's nonce, which every `<style>` and `<script>` that the renderer adds carries, since the panel's Content Security Policy is strict.

## Write the stylesheet

The stylesheet imports Tailwind and `@halogenhq/core`'s preset and tokens, and names the renderer's components as its source:

```css {title="src/app.css"}
@import 'tailwindcss' source(none);
@import '@halogenhq/core/preset.css';
@import '@halogenhq/core/tokens.css';
@source '.';
```

The preset maps the design tokens to utilities such as `bg-primary` and `rounded-lg`, and holds the patterns' CSS. With the tokens shared, an application's [theme](themes.md), which imports this stylesheet first and adds its own sources, compiles every utility in one pass. The package exports the file, as `svelte-halogen/app.css`, which the crate names in `STYLESHEET`.

## Draw the pages

Each page draws its props, which `@halogenhq/core` types as the page's props type, such as `ResourcesIndexProps` for `Halogen/Resources/Index`, beside the `SharedProps` that every page receives. [The renderer contract](renderer-contract.md#pages) lists every page. Build them on what core already holds rather than writing it again:

- the form store's rules for values, decoding, conditions and drafts, and the writes in flight;
- `translator` for Halogen's messages in the panel's locale, and `formatDate` and `formatNumber` for every date and number;
- the colour map, which gives each schema color its classes in each role;
- the table's layout, sorting, grouping, search, selection and pagination rules, from `@halogenhq/core/table` and the modules beside it.

Then keep the visible contract that every renderer keeps:

- **Layout by container size.** A schema value per container size applies at the width of the region it lays out, through Tailwind's container queries, never the window's breakpoints.
- **The CSS hooks** at their places: `data-halogen-layout` and `data-halogen-density` on the layout's root, `data-halogen-navigation`, `data-halogen-page-header`, `data-halogen-table`, `data-halogen-form`, `data-halogen-sub-navigation` and `data-halogen-chart-labels`. [CSS hooks](css-hooks.md) lists them.
- **Render hooks** at each [place](render-hook-places.md), filtered by their resources and pages.
- **Custom elements**, hosted by [the custom element contract](element-contract.md): props as properties, `halogen-change` and `focusout` from fields, `halogen-layout` from pages.
- **Unknown components** drawn as a notice that names them, with the text of `describeMissing`, rather than failing the page.

## Implement `Renderer` in the crate

The crate depends on `halogen` and `laravel-rust`, embeds the bundle, and implements `halogen::Renderer`. `src/lib.rs` starts by embedding `dist` with `const BUNDLE: Embedded = laravel::embed!("dist");` and listing the templates in `TEMPLATES`, each as `("component.field", include_str!("../stubs/component.field.svelte.stub"))`; the sample below starts after those two lines.

```rust,standalone_crate {title="crate/src/lib.rs"}
# const BUNDLE: laravel::embed::Embedded = laravel::embed!("public");
# const TEMPLATES: &[(&str, &str)] = &[];
use halogen::Renderer;
use laravel::embed::Embedded;

/// Draws a panel's pages with Svelte and Inertia's Svelte adapter.
pub struct Svelte;

impl Renderer for Svelte {
    const ID: &'static str = "svelte";
    const PATH: &'static str = "svelte_halogen::Svelte";
    const PACKAGE: &'static str = "svelte-halogen";
    const STYLESHEET: &'static str = "svelte-halogen/app.css";
    const SCHEMA: u32 = halogen::schema::VERSION;
    const ASSETS: Embedded = BUNDLE;
    const DIST: &'static str = concat!(env!("CARGO_MANIFEST_DIR"), "/dist");
    const SHARED_MODULES: &'static [(&'static str, &'static str)] = &[
        ("svelte", "runtime/svelte.js"),
        ("@inertiajs/svelte", "runtime/inertia-svelte.js"),
    ];
    const EXTENSION: &'static str = "svelte";
    const STUBS: &'static [(&'static str, &'static str)] = TEMPLATES;
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_svelte_renderer_conforms() {
        halogen::testing::assert_renderer_conforms::<super::Svelte>();
    }
}
# fn main() {}
```

`SCHEMA` is `halogen::schema::VERSION` as the crate compiled it. The panel refuses to boot when that value differs from its own schema version. `DIST` lets the panel read the bundle from disk while `APP_DEBUG` is on, so `vite build --watch` shows in the browser with no Rust rebuild.

## Write the generators' templates

The generators write an application's components in the panel's renderer, from six templates by the contract's names: `component.field`, `component.column`, `component.entry`, `page.custom`, `extensions.vite.config` and `theme.css`. Each component template receives the props that `@halogenhq/core` types for its kind, such as `CustomFieldProps<P>`. The Vite template builds the application's asset module with every specifier of the import map, which the generator fills in as `{{ external }}`, left external. The theme template imports `{{ stylesheet }}` first. React's templates, in `crates/halogen-react/stubs`, show each one.

## Pass the conformance suites

The crate's test, at the end of `src/lib.rs` above, checks its half of the contract with `assert_renderer_conforms`: the ID, the schema version, the bundle's files and the manifest's entries, the six templates, and the stylesheet's path under the package name. The assertion checks this prefix; check that the published npm package contains the file too.

The package's test binds `@halogenhq/conformance`'s suites to a `mount(scene, container)` that draws a scene of the schema with the renderer's own components and returns the function that unmounts it:

```ts {title="src/conformance.test.ts"}
import { runCorpus, runElements } from '@halogenhq/conformance';
import pkg from '../package.json' with { type: 'json' };
import { mount } from './conformance-mount';

runCorpus({ mount, lucide: pkg.dependencies['@lucide/svelte'] });
runElements({ mount });
```

`runCorpus` renders every case of the schema corpus, for the current schema version and the previous one, and fails on a component drawn as unknown, a renamed key, a console error or an axe violation of WCAG 2.2 A or AA. `runElements` checks that the renderer hosts a custom element of each kind. [The renderer contract](renderer-contract.md#conformance) lists what each checks. `@halogenhq/conformance` isn't published to npm: develop the renderer in a checkout of Halogen's repository, where it is a workspace package beside `packages/react`.

Last, run the reference app's end-to-end scenarios as a Playwright project of the renderer, named by its ID, with screenshot baselines of its own.

## Choose it in a panel

`cargo add svelte-halogen` adds the crate, and `.renderer::<svelte_halogen::Svelte>()` puts it in place of `.renderer::<React>()` on the panel, as [Renderers](renderers.md#a-panel-chooses-its-renderer) shows. `HalogenServiceProvider::<svelte_halogen::Svelte>::new()` gives `halogen:install` and the generators the renderer before a panel exists. Plugins whose components are custom elements run on it as they are; a plugin with React components only brings a module for `Svelte` when its authors build one.

## Troubleshooting

### The panel fails to boot: the bundle has no file of the contract

```text
the renderer `svelte` (Svelte)'s bundle has no `fonts.css`, `runtime/svelte.js`, the entry of `svelte`: build it, and embed the directory that holds it
```

The crate embedded a `dist` that the build didn't fill, or an entry name differs from `SHARED_MODULES`. Run the build, check that `entryFileNames` keeps each entry's name, and rebuild the crate.

### The panel fails to boot: another schema version

```text
the renderer `svelte` (Svelte) was built for schema version 1, but this Halogen's is version 2: update it to a release built for version 2
```

The renderer declares a different schema version. Release the renderer at Halogen's version, rebuilt against its `@halogenhq/core`.

### An application's components never show

The application's asset module registered them in a second copy of the registry: the module's build bundled a specifier that the import map shares, or a chunk of the renderer imported an entry instead of the shared chunk behind it. Keep `preserveEntrySignatures: 'strict'`, and keep the `extensions.vite.config` template's externals in step with Halogen's specifiers and `SHARED_MODULES`.

## See also

- Reference: [The renderer contract](renderer-contract.md)
- Concept: [Renderers](renderers.md)
- Reference: [The custom element contract](element-contract.md)
- Testing: [Test plugins, stores and renderers](../testing/extensions.md)
