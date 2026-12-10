# halogen-react

The React renderer of [Halogen](https://crates.io/crates/halogen), an admin panel framework for [Laravel for Rust](https://laravel.com/rust).

Halogen describes a panel as a versioned schema, and a renderer draws that schema in the browser. This crate embeds the bundle that the npm package `@halogenhq/react` builds, with React 19, Inertia's React adapter and shadcn's components on UI SDK, and implements `halogen::Renderer` for `React`. Your application serves the panel from its binary, with no Node and no frontend build.

## Choosing it

Add the crate beside `halogen`, and choose it on the panel:

```rust
use halogen::Panel;
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).renderer::<React>()
}
```

Before the application has a panel, register `halogen::HalogenServiceProvider::<React>::new()` among its providers: `halogen:install` then scaffolds the panel with `.renderer::<halogen_react::React>()`, and the generators write their frontend code from this crate's templates. The crate is released with `halogen` under the same version, and the panel refuses to boot with a renderer built for another schema version than its own.

## What it serves

The panel serves the bundle from the binary at `/vendor/halogen-react/`: the entry `app.js`, its stylesheet `app.css`, the fonts' `fonts.css`, Vite's `manifest.json`, the page and component chunks, and the entries of the modules that a host's asset module shares with the panel through the page's import map. Those are Halogen's `@halogenhq/core`, `@halogenhq/core/registry` and `@inertiajs/core`, and this renderer's `react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react` and `@halogenhq/react`, so a host's module runs on the panel's one React, Inertia router, registry and set of UI primitives. A host's theme imports `@halogenhq/react/app.css`, which `make:halogen-theme` writes.

## What it hosts

The renderer draws every page, field, column, entry, widget and action that Halogen has, and the host's custom components in two forms: React components that the host's asset module registers, which `make:halogen-component` and `make:halogen-page --custom` write from this crate's TypeScript templates, and the framework-free custom elements that every renderer hosts, such as a plugin's components that must run under any renderer. Halogen's [plugins guide](https://halogenhq.dev/docs/extending/build-a-plugin) shows both, and the [renderers guide](https://halogenhq.dev/docs/extending/renderers) the contract that this crate keeps.

## Conformance

The crate's tests run `halogen::testing::assert_renderer_conforms::<React>()`, which checks the bundle, its manifest, its shared entries, its templates and its stylesheet against the renderer contract, and `@halogenhq/react`'s tests run the corpus of every schema component and the custom elements' cases of `@halogenhq/conformance` through React.

## Building the bundle

`dist/` is built from `packages/react` in Halogen's repository with `npm run build`, under the base `/vendor/halogen-react/`. Halogen's CI builds it on `main` after each change to the renderer's sources and commits it, and a release is published from a commit whose bundle was built from that commit's own sources. With `APP_DEBUG` on, the panel reads the bundle from this directory while it exists, so a watching build shows without rebuilding the Rust application.

## License

Halogen is open-source software licensed under the [MIT license](LICENSE.md).
