---
title: Asset modules and renderers
description: Register browser code, choose a renderer target and package a renderer with its shared dependencies and generator templates.
type: reference
api:
  rust: halogen::AssetModule
  go: halogenhq.dev/halogen.AssetModule
related:
  - extending/custom-components
  - extending/custom-elements
  - reference/commands
  - shared/element-contract
  - shared/renderer-contract
---

An asset module registers browser components and pages for a renderer or for every renderer that hosts custom elements.

::include[../../rust/examples/shop/docs/extending/src/asset_modules.rs#extending/asset-modules/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/asset-modules/admin/panel.go#extending/asset-modules/1]{meta='title="admin/panel.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Registration | `asset_module` | `AssetModules` | Adds modules to the panel. |
| Application files | `AssetModule::new` | `NewAssetModule` | Loads an entry under `public` by URL. |
| Packaged files | `AssetModule::embedded` | `NewEmbeddedAssetModule` | Serves an embedded directory under a vendor namespace. |
| Registrations | `components`, `pages` | `Components`, `Pages` | Lists component names and custom page names separately. |
| Compatibility | `schema` | `Schema` | Declares the wire version. Required for a plugin and optional for the host. |
| Module CSS | `stylesheets` | `Stylesheets` | Links stylesheets with the module. |
| Panel CSS | `stylesheet` | `Stylesheet` | Links a standalone stylesheet after module styles. |

Use a plain namespace outside `halogen` and `halogen-`. Embedded paths start at the bundle root. Supply the entry, every imported chunk and each stylesheet.

::include[../../rust/examples/shop/docs/extending/src/asset_modules.rs#extending/asset-modules/2]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/docs/extending/asset-modules/embedded/module.go#extending/asset-modules/2]{meta='title="admin/plugins/stock_alerts.go"'}

## Targets

Pass the renderer or :rust[`RendererId("react")`]:go[`halogen.RendererID("react")`] to target it by ID. A host module must suit the panel. A plugin can ship several targets. When it has a match for this renderer, Halogen skips that plugin's :rust[`CustomElements`]:go[`halogen.CustomElements{}`] modules. Include all registrations in each alternative.

::include[../../rust/examples/shop/docs/extending/src/asset_modules.rs#extending/asset-modules/5]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/docs/extending/asset-modules/targets/stock_alerts.go#extending/asset-modules/5]{meta='title="admin/plugins/stock_alerts.go"'}

Boot checks the files and declared names. Each component needs exactly one loaded registration. A plugin must supply its own. A missing browser export can still fail when the loader runs.

## Loading and versions

Host modules and plugins with no listed names load on every panel page. A plugin with listed names loads its module on pages that use them, including through visible hooks. Put globally needed icons or editor extensions in a separate module with no listed names.

Keep Vite's `manifest.json` beside the entry. The manifest and entry contribute to the Inertia version. Public chunks keep their content hashes in their filenames. The import map versions embedded chunks individually. Without a manifest, only the entry gets a versioned URL. Changing an imported file alone then leaves the Inertia version unchanged.

Static imports preload with the entry. Dynamic imports load on first use. Debug mode checks public files again on requests. Restart production workers after deploying changed files.

## Building a module

Run `npm run build:halogen` once or `npm run watch:halogen` during development. Keep `public/build/halogen-extensions` dedicated to this build. Vite empties it before writing. Deploy the whole output directory. Keep the [import map dependencies](../shared/element-contract.md) external so each loader writes to the panel's registry. For a plugin's Tailwind utilities, import `@halogenhq/core/plugin.css` in its CSS entry and ship the compiled stylesheet.

## Package a renderer [#renderer-integration]

:::rust
Implement `Renderer` in a crate. Set `ID` and the generated Rust `PATH`. Define `BUNDLE` with `laravel::embed!("dist")`. Use it as `ASSETS` and point `DIST` at the development files. Include `app.js`, `app.css`, `fonts.css`, `manifest.json` and `version.json` with the schema version from core.

Set `PACKAGE` and `STYLESHEET` for theme builds. Map shared specifiers to runtime entries in `SHARED_MODULES`. Match `PAGES` and `EXTENSION` to the manifest's source keys so the panel can preload the first page. Define `TEMPLATES` as the six [generator template](../reference/commands.md#generators) names paired with their source text. Assign it to `STUBS`.
:::

:::go
Implement `halogen.Renderer` with matching IDs on the value and `RendererBundle`. Embed the built directory and register its files under `halogen-<id>`. Include `app.js`, `app.css`, `fonts.css`, `manifest.json` and `version.json` with the schema version from core.

Set `Package` and `Stylesheet` for themes. Map shared specifiers to runtime entries in `SharedModules`. Match `Pages` and `Extension` to the manifest's source keys for preloading. Supply six [generator templates](../reference/commands.md#generators) in `Stubs`.
:::

::include[../../rust/examples/shop/docs/extending/tests/samples/asset_modules.rs#extending/asset-modules/renderer-integration-1]{meta='title="crate/src/lib.rs"'}

::include[../../go/examples/shop/docs/extending/asset-modules/svelte/svelte.go#extending/asset-modules/renderer-integration-1]{meta='title="svelte/svelte.go"'}

:::rust
Select `.renderer::<Svelte>()`. Check the [renderer contract](../shared/renderer-contract.md) against the packaged bundle, including all built-in pages.
:::

:::go
Select `.Renderer(svelte.New())`. Boot runs `RendererBundle.Check`. Run `halogentest.AssertRendererConforms(t, svelte.New())` against a complete bundle. Shop's fixture demonstrates registration and omits the built-in pages this check requires.
:::

::include[../../rust/examples/shop/docs/extending/tests/samples/asset_modules.rs#extending/asset-modules/renderer-integration-2]{meta='title="crate/tests/conforms.rs"'}
