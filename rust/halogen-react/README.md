# halogen-react

`halogen-react` draws [Halogen](https://crates.io/crates/halogen) panels with React in a [Laravel for Rust](https://laravel.com/rust) application. It implements `halogen::Renderer` for `React` and embeds the bundle built by `@halogenhq/react`: React 19, Inertia's React adapter and shadcn components on UI SDK.

Halogen sends a versioned schema to the browser. This renderer draws that schema and serves its code from your application binary, without Node or an application frontend build.

## Choosing it

Add `halogen-react` beside `halogen` and select `React` on your panel:

```rust
use halogen::Panel;
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).renderer::<React>()
}
```

Before creating a panel, register `halogen::HalogenServiceProvider::<React>::new()` with your providers. `halogen:install` scaffolds a panel with `.renderer::<halogen_react::React>()`; generators use this crate's frontend templates. The crate shares Halogen's release version. A panel refuses to boot if the renderer's schema version differs from its own.

## What it serves

The `/vendor/halogen-react/` route serves the embedded `app.js`, `app.css`, `fonts.css`, Vite's `manifest.json`, the page and component chunks and the shared modules' entries. The page's import map shares `@halogenhq/core`, `@halogenhq/core/registry`, `@inertiajs/core`, `react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react` and `@halogenhq/react` with the application's asset modules, so those modules use the panel's single React, Inertia router, registry and UI primitives.

Application themes import `@halogenhq/react/app.css`. `make:halogen-theme` writes that theme entry.

## What it hosts

The renderer draws Halogen's pages, fields, columns, entries, widgets and actions, together with the application components that an asset module registers. `make:halogen-component` and `make:halogen-page --custom` generate React components from this crate's TypeScript templates.

It also hosts framework-free custom elements, the shared extension contract for components, such as a plugin's, that work on every renderer. Read [Build a plugin](https://halogenhq.dev/rust/docs/0.x/plugins/build) for both forms, [Declarations, the schema and the renderer](https://halogenhq.dev/rust/docs/0.x/concepts/schema-and-renderers) for where a renderer sits, and [Renderer requirements](https://halogenhq.dev/docs/0.x/shared/renderer-contract) for the contract this crate implements.

## Conformance

The crate's tests call `halogen::testing::assert_renderer_conforms::<React>()` to verify the bundle, its manifest, the shared entries, the templates and the stylesheet. The npm renderer's tests render every schema component's corpus and `@halogenhq/conformance`'s custom-element cases through React, and the repository's browser suite drives the panel in a browser against The Forge.

## Building the bundle

The crate's `dist/` directory holds the embedded build. In the Halogen repository the crate lives at `rust/halogen-react`, inside the Cargo workspace in `rust/`. `npm run build` at the repository's root compiles `packages/react` into that package's own `dist/panel`, with the base `/vendor/halogen-react/`, and CI copies it into `rust/halogen-react/dist`, since a published crate carries only the files under its own directory. The repository keeps the copy so that the crates.io package ships its bundle. CI alone commits it; pull requests and agent branches carry the sources only.

To verify a local change, run these at the repository's root, then `npm run check`, whose bundle and tree checks read `packages/react/dist/panel`:

```shell
npm run build
rm -rf rust/halogen-react/dist && cp -R packages/react/dist/panel rust/halogen-react/dist
npm --prefix rust/examples/demo run build:theme
npm --prefix rust/examples/demo run build:halogen
```

Rebuild the demo binary to embed that `dist`, or set `APP_DEBUG=true`: while the directory exists, debug delivery reads it from disk. `npm run watch --workspace @halogenhq/react` builds straight into `rust/halogen-react/dist` on every change, so a reload shows the change without recompiling Rust.

Keep the local build until the tests and the browser suite finish. Immediately before committing, restore the kept outputs to `HEAD`:

```shell
git restore --source=HEAD --staged --worktree -- rust/halogen-react/dist rust/halogen/resources/lang/en.json rust/examples/demo/public/build
git clean -fdq -- rust/halogen-react/dist rust/examples/demo/public/build
```

The demo's `public/build` holds only `halogen/theme.css`, from `build:theme`, and the asset module's `halogen-extensions.js` and `halogen/*.js`, from `build:halogen`. CI builds them into an empty directory, which drops the obsolete chunks that the demo's Vite build would keep in its `outDir`.

The `frontend` jobs in `.github/workflows/tests.yml` and `bench.yml` build output that matches the sources, copy the bundle into `rust/halogen-react/dist` and core's catalog into `rust/halogen/resources/lang/en.json`, and upload them as `frontend-build`. The Rust, database, skeleton, browser, MCP authorization-server and benchmark jobs replace the committed output with it and run Cargo in `rust/`. The `assets` workflow builds before `npm run check`, `types:check`, the tests and size-limit.

After a push to `main` that changes the sources, `.github/workflows/build.yml` builds `main`'s latest commit, copies the bundle and the catalog, checks every copy against its source and commits the output as `github-actions[bot]`. Its `GITHUB_TOKEN` push starts no workflow run. A release uses a commit whose bundle was built from its own sources.

## License

Halogen is open-source software under the [MIT license](LICENSE.md).
