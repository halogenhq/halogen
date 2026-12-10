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

The `/vendor/halogen-react/` route serves embedded `app.js`, `app.css`, `fonts.css`, Vite's `manifest.json`, page/component chunks and shared module entries. The page's import map shares `@halogenhq/core`, `@halogenhq/core/registry`, `@inertiajs/core`, `react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react` and `@halogenhq/react` with application asset modules. Those modules use the panel's single React, Inertia router, registry and UI primitives.

Application themes import `@halogenhq/react/app.css`. `make:halogen-theme` writes that theme entry.

## What it hosts

The renderer draws Halogen pages, fields, columns, entries, widgets and actions, together with application components registered by an asset module. `make:halogen-component` and `make:halogen-page --custom` generate React components from this crate's TypeScript templates.

It also hosts framework-free custom elements, the shared extension contract for components such as plugins that support every renderer. Read the [plugins guide](https://halogenhq.dev/docs/extending/build-a-plugin) for both forms and the [renderers guide](https://halogenhq.dev/docs/extending/renderers) for the contract this crate implements.

## Conformance

Crate tests call `halogen::testing::assert_renderer_conforms::<React>()` to verify the bundle, manifest, shared entries, templates and stylesheet. The npm renderer's tests render every schema component's corpus and `@halogenhq/conformance`'s custom-element cases through React.

## Building the bundle

The crate's `dist/` directory contains the embedded build. In the Halogen repository, root `npm run build` compiles `packages/react` into `crates/halogen-react/dist` with base `/vendor/halogen-react/`. The repository retains this output so the crates.io package ships its bundle. CI alone commits it; pull requests and agent branches contain sources.

To verify a local change, run root `npm run build`, then `npm --prefix examples/demo run build:theme` and `npm --prefix examples/demo run build:halogen`. Run `npm run check` after building because its renderer bundle/tree checks read dist. Rebuild the demo binary to embed that dist, or set `APP_DEBUG=true`: while the directory exists, debug delivery reads it from disk and a watching build appears without recompiling Rust.

Keep the local build until tests and E2E finish. Immediately before committing, restore both retained outputs to HEAD:

```shell
git restore --source=HEAD --staged --worktree -- crates/halogen-react/dist examples/demo/public/build
git clean -fdq -- crates/halogen-react/dist examples/demo/public/build
```

The demo's public/build contains only `halogen/theme.css` from build:theme and asset module `halogen-extensions.js`/`halogen/*.js` from build:halogen. CI builds them into an empty directory to remove obsolete chunks that the demo's Vite outDir preservation would retain.

The `frontend` jobs in `.github/workflows/tests.yml` and `bench.yml` build source-matching output and upload `frontend-build`. Rust, database, skeleton, E2E, MCP authorization-server and benchmark jobs replace committed output with it. The assets workflow builds before check, types:check, tests and size-limit; it does not compare committed output against sources.

After source-changing pushes to `main`, `.github/workflows/build.yml` builds `main`'s latest commit and commits output as github-actions[bot]. Its GITHUB_TOKEN push starts no workflow run. Releases use a commit whose bundle was built from its own sources.

## License

Halogen is open-source software under the [MIT license](LICENSE.md).
