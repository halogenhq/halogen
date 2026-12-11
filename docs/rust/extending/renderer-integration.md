---
title: Package and register a renderer
description: Package a renderer's frontend in a crate with its embedded assets and generator templates, register it on a panel, and check it with the server and frontend conformance suites.
type: how-to
related:
  - shared/renderer-contract
  - shared/write-a-renderer
  - extending/asset-modules
  - testing/extensions
prerequisites:
  - concepts/schema-and-renderers
---

Package a renderer's built frontend in a crate and choose it on a Rust panel. Build its browser half first, with Shared's [renderer guide](../../shared/write-a-renderer.md) and [renderer contract](../../shared/renderer-contract.md).

## Prepare the bundle

The crate carries its prebuilt `dist` directory: `app.js`, `app.css`, `fonts.css` and Vite's `manifest.json`, with the shared runtime entries and the chunks they import. Commit the files that the published crate embeds, and include them in its Cargo package.

The frontend's build and its page handling are Shared's. The crate binds those files to Halogen's server, generators and import map.

## Declare the renderer

Implement the public `Renderer` trait:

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

A real crate sets the bundle to `laravel::embed!("dist")` and the templates to its included stubs. The sample shows the trait's shape; embedding arbitrary public files doesn't make a conforming renderer.

| Constant | Purpose |
|---|---|
| `ID` | The renderer's plain name, the suffix of its vendor namespace |
| `PATH` | The Rust path that the generators write |
| `PACKAGE` | The frontend package that a theme installs |
| `STYLESHEET` | The stylesheet inside that package |
| `SCHEMA` | The schema version that the crate draws |
| `ASSETS`, `DIST` | The embedded files and the development directory |
| `SHARED_MODULES` | The import map's specifiers, each with its runtime entry |
| `EXTENSION` | The file extension of a generated component |
| `STUBS` | The generator templates, by the contract's names |

Halogen serves the bundle under `/vendor/halogen-{ID}/`. In debug mode it reads the development directory while it exists, so a watching frontend build needs no Rust rebuild.

## Supply shared entries

The bundle contains Halogen's core, registry and Inertia core entries, and each of the renderer's own shared modules. Every shared file is an entry of the Vite manifest too. An application's asset modules import those specifiers as externals, so they share the renderer's runtime.

The shared [asset-module contract](../../shared/asset-module-contract.md) defines how modules load and register. Never bundle a second registry into an application's extensions.

## Supply generator templates [#stubs]

Provide `component.field`, `component.column`, `component.entry`, `page.custom`, `extensions.vite.config` and `theme.css`. Their names don't depend on the frontend's file extension, which the `EXTENSION` constant gives the generated components.

The templates target the renderer's public package entries and build options. [Customize the generators](generators.md) explains an application's overrides.

## Register the renderer on a panel

The application adds the renderer's crate as a dependency and chooses its type with `Panel::renderer::<R>()`. Its asset modules for that renderer name the same type as their `AssetModule` target. Each panel has one renderer, and custom elements work under any of them.

## Check both packages

`assert_renderer_conforms::<R>()` checks the crate's ID, its schema version, the required files, the manifest's entries, the shared entries, the stylesheet's package path and the six templates. Run it against the assets the crate packages; the declaration's sample includes the test.

The server's check renders no page. The browser half passes `@halogenhq/conformance`, which npm publishes with `@halogenhq/core` at the same version: its frozen corpus of every schema version the renderer reads, its custom-element cases and its CSS hooks, as [frontend conformance](../../shared/frontend-conformance.md) describes. Run it in the renderer's CI at the version of the Halogen release the crate pins.

## See also

- Reference: [Asset modules](asset-modules.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
- Testing: [Frontend conformance](../../shared/frontend-conformance.md)
- Testing: [Test server extensions](../testing/extensions.md)
