---
title: Write a renderer
description: Build a renderer with a framework-specific frontend, embedded Rust assets, generator templates and the shared conformance suites.
type: how-to
related:
  - extending/renderer-integration
  - concepts/schema-and-renderers
  - shared/element-contract
  - shared/schema
  - testing/extensions
prerequisites:
  - concepts/schema-and-renderers
---

Implement Halogen's UI contract with another framework, then package the frontend as embedded assets in a Rust crate.

Before you start: read [Renderers](../concepts/schema-and-renderers.md) and [The renderer contract](renderer-integration.md). Keep the React renderer open beside this guide as the reference implementation: its npm package lives in [`packages/react`](https://github.com/halogenhq/halogen/tree/main/packages/react) and its crate in [`rust/halogen-react`](https://github.com/halogenhq/halogen/tree/main/rust/halogen-react).

## Lay out the two packages

This example uses an npm package and a crate named `svelte-halogen`, which export the Rust type `Svelte`:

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

The npm package needs core, the framework, its Inertia adapter and its lucide package: here `@halogenhq/core`, `svelte`, `@inertiajs/svelte` and `@lucide/svelte`. Core supplies the shared behavior; the renderer supplies the framework bindings and the drawing.

## Build the bundle

Set the vendor base, the required file names, the manifest and the shared runtime entries:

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

The build writes `app.js`, `app.css`, `fonts.css`, `manifest.json` and each runtime entry. Fonts stay separate files for the panel's `font-src 'self'` policy, and strict entry signatures keep the shared exports intact.

Commit `crate/dist` with the source changes that produce it. The Rust crate embeds it at compile time, and the panel serves each file with its content version.

## Start the panel

Use the framework adapter to resolve the page names that Halogen renders:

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
    'Halogen/OAuth/Authorize': () => import('./pages/OAuth/Authorize.svelte'),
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

The resolver waits for the asset modules to register before it resolves a page. Its result has a default component, following [Inertia's Svelte adapter](https://github.com/inertiajs/inertia/blob/3.x/packages/svelte/src/types.ts).

Implement every imported page and `HostPage`. `HostPage` loads a registered framework page or hosts a custom element inside the layout. It renders the header actions the server provides, sets the title and width, and handles `halogen-layout` events from page elements.

Attach the persistent app or auth layout to each page that needs one. Handle a missing registration or a loader failure with an error page that carries its required props and the `describeMissing` text. The fallback in the resolver above selects that component; it doesn't supply those error props.

Carry `cspNonce` on every script and style the renderer creates. Halogen's HTML view supplies the initial root and the first-paint shell.

## Write the stylesheet

Import the shared preset and tokens, and scan the renderer's sources:

```css {title="src/app.css"}
@import 'tailwindcss' source(none);
@import '@halogenhq/core/preset.css';
@import '@halogenhq/core/tokens.css';
@source '.';
```

Export this file as `svelte-halogen/app.css` and declare it in `STYLESHEET`. An application's [theme](themes.md) imports that entry and adds its own sources, for a single Tailwind compilation.

## Draw the pages

Use each generated props type, such as `ResourcesIndexProps`, together with `SharedProps`. [Pages](renderer-integration.md) lists the required names.

Bind to core's form rules, decoding, expressions, drafts and write state. Use its translator, date and number formatters, color map and table state instead of separate rules in the renderer.

Implement the container-size layout, the shared [CSS hooks](../../shared/css-hooks.md) and every [render-hook place](render-hooks.md). Host custom elements through [their contract](../../shared/element-contract.md), with their properties, field events and page layout events. Show a named notice for a schema component the renderer doesn't support, and use `describeMissing` for an application component that failed to load.

## Implement `Renderer` in the crate

Depend on `halogen` and `laravel-rust`. Before the implementation below, declare `const BUNDLE: Embedded = laravel::embed!("dist");` and a `TEMPLATES` slice that includes each stub, for example `("component.field", include_str!("../stubs/component.field.svelte.stub"))`.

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

The panel compares `SCHEMA` with its own version and checks the required bundle files. `DIST` lets debug builds read the bundle from disk during development, so rebuilding watched assets needs no Rust compilation.

## Write the generators' templates

Supply six named templates: `component.field`, `component.column`, `component.entry`, `page.custom`, `extensions.vite.config` and `theme.css`.

Component templates accept the matching props type from core. The extension build template keeps the `{{ external }}` specifiers external, and the theme imports `{{ stylesheet }}` first. The React crate's stubs show the placeholders and the file structure.

## Pass the conformance suites

The crate test above checks the Rust declaration, the embedded files, the manifest entries, the stubs and the stylesheet prefix. Verify the npm stylesheet export on its own.

Bind the package suites to a scene mount adapter:

```ts {title="src/conformance.test.ts"}
import { runCorpus, runElements } from '@halogenhq/conformance';
import pkg from '../package.json' with { type: 'json' };
import { mount } from './conformance-mount';

runCorpus({ mount, lucide: pkg.dependencies['@lucide/svelte'] });
runElements({ mount });
```

`runCorpus` exercises the schema cases, layout and accessibility; `runElements` exercises custom-element hosting. [Conformance](renderer-integration.md) gives the full checks. Develop inside a Halogen checkout, where the private `@halogenhq/conformance` workspace package is available.

Run the reference application's browser scenarios as a Playwright project named after the renderer's ID, with its own screenshot baselines.

## Choose it in a panel

Add the renderer crate as a dependency, then select `.renderer::<svelte_halogen::Svelte>()` on the panel. Give the installation commands the same renderer through `HalogenServiceProvider::<svelte_halogen::Svelte>::new()`.

Custom-element plugins work with the renderer as they are. Framework-component plugins need a module built for it. See [A panel chooses its renderer](../concepts/schema-and-renderers.md).

## Troubleshooting

### The panel fails to boot: the bundle has no file of the contract

```text
the renderer `svelte` (Svelte)'s bundle has no `fonts.css`, `runtime/svelte.js`, the entry of `svelte`: build it, and embed the directory that holds it
```

Build the assets, compare the file names with `SHARED_MODULES`, and rebuild the crate that embeds that directory.

### The panel fails to boot: another schema version

```text
the renderer `svelte` (Svelte) was built for schema version 1, but this Halogen's is version 2: update it to a release built for version 2
```

Build the renderer against compatible core types and declare the schema version its assets implement.

### An application's components never show

Check that extension builds leave the shared specifiers external. Keep `preserveEntrySignatures: 'strict'` in the renderer's build so that shared implementation chunks are reused without a second registry instance.

## See also

- Reference: [The renderer contract](renderer-integration.md)
- Concept: [Renderers](../concepts/schema-and-renderers.md)
- Reference: [The custom element contract](../../shared/element-contract.md)
- Testing: [Test plugins, stores and renderers](../testing/extensions.md)
