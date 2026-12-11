---
title: Package and register a renderer
description: Build a renderer with a framework-specific frontend, embedded Rust assets, generator templates and the shared conformance suites.
type: how-to
related:
  - shared/renderer-contract
  - shared/write-a-renderer
  - extending/asset-modules
  - testing/extensions
prerequisites:
  - concepts/schema-and-renderers
---

Package a renderer's built frontend in a crate and select it on a Rust panel. Build its browser implementation using Shared's [renderer guide](../../shared/write-a-renderer.md) and [renderer contract](../../shared/renderer-contract.md) first.

## Prepare the bundle

The crate carries its prebuilt `dist` directory. Required files are `app.js`, `app.css`, `fonts.css` and Vite's `manifest.json`, plus shared runtime entries and imported chunks. Commit the files a published crate must embed and include them in its Cargo package.

The frontend build and page handling belong to Shared. The crate binds those files to Halogen's server, generators and import map.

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

Replace the sample's bundle and template constants with `laravel::embed!("dist")` and the package's included stubs. The sample demonstrates the trait shape; embedding arbitrary public files isn't a conforming renderer.

| Constant | Purpose |
|---|---|
| `ID` | Plain renderer name and vendor namespace suffix |
| `PATH` | Rust path written by generators |
| `PACKAGE` | Frontend package installed for themes |
| `STYLESHEET` | Stylesheet inside that package |
| `SCHEMA` | Contract version the crate implements |
| `ASSETS`, `DIST` | Embedded files and development directory |
| `SHARED_MODULES` | Import-map specifier and runtime-entry pairs |
| `EXTENSION` | Component file extension |
| `STUBS` | Generator templates by contract name |

Halogen serves the bundle under `/vendor/halogen-{ID}/`. In debug mode it reads the development directory while present, allowing a watching frontend build without rebuilding Rust.

## Supply shared entries

The bundle must contain Halogen's core, registry and Inertia core entries as well as each renderer-specific shared module. Every shared file must also be an entry in the Vite manifest. Application asset modules import those specifiers externally so they share the renderer's runtime.

The shared [asset-module contract](../../shared/asset-module-contract.md) defines runtime loading and registration. Do not bundle a second registry into application extensions.

## Supply generator templates [#stubs]

Provide `component.field`, `component.column`, `component.entry`, `page.custom`, `extensions.vite.config` and `theme.css`. Their names are independent of frontend file extension. The extension constant determines generated component filenames.

The templates must target the renderer's public package entries and build options. [Customize the generators](generators.md) explains application overrides.

## Register the renderer on a panel

The application adds the renderer crate as a dependency and selects its type with `Panel::renderer::<R>()`. Modules targeting that renderer use the same type as their `AssetModule` target. Each panel chooses one renderer; custom elements remain available across choices.

## Check both packages

`assert_renderer_conforms::<R>()` checks the crate's ID, schema version, required files, manifest entries, shared entries, stylesheet package path and six stubs. Run it against the actual packaged assets. The declaration sample includes the test call.

Server conformance doesn't render pages. Run `@halogenhq/conformance` against the browser implementation as described in [frontend conformance](../../shared/frontend-conformance.md), including the frozen corpus and custom-element cases.

## See also

- Reference: [Asset modules](asset-modules.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
- Testing: [Test server extensions](../testing/extensions.md)
