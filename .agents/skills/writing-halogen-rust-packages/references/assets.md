# Assets, themes and asset modules

`laravel::embed!` reads a directory as the crate compiles and skips dotfiles. A missing directory is a compile error, so each renderer's `dist/` is committed, as CI's copy of the npm build (`halogen-frontend` has the table of copies). With `APP_DEBUG` the files are read from disk while the directory exists, so a watching build needs no Rust rebuild.

## The files' routes

The framework's asset route marks a file immutable only at the `?id=<hash>` of `vendor_asset` (U27), but the bundle's chunks import each other by hashed names without it. The panel therefore serves `/vendor/halogen-{id}/{*path}` itself (`http/handlers/assets.rs`):

- A file under `assets/` is immutable at any URL, any other file at its `?id=` alone.
- A browser that accepts Brotli gets the copy that the renderer's build wrote beside the file, `app.js.br`, with the file's own content type. The middleware compresses any other file on the request.
- Each response has `Vary: Accept-Encoding` and a weak `ETag` of the file's hash, the same in every encoding. `If-None-Match` is answered with a 304.
- `routing().assets(..)` still registers the namespace, for `vendor_asset`. The panel's route answers first.

The host's files in `public/` that the panel's pages load get routes too: the theme, the `Panel::stylesheet`s, and a public asset module with the chunks and the stylesheets of its manifest (`Panel::public_files` in `panel/assets.rs`). The framework serves `public/` with no `Cache-Control` and no compression, and a route answers before it does, so the URL and the host's declaration stay as they are.

- **`PublicFile`** (`public_file.rs`) reads a file once, hashes it, and compresses it with Brotli for the first browser that asks. With `APP_DEBUG` it reads the file on every request and leaves the compression to the middleware.
- A chunk is immutable at its own name, any other file at its `?id=` alone.
- Two panels that load one file share its route (`RoutedFiles` in `panel/provider.rs`), since a router refuses a second one.
- A public file that no page names stays the framework's to serve.

A locale's messages are a module that no file holds: `export default` and the messages as JSON, sorted by key, with the host's `Panel::translations` over Halogen's `en` (`Translator::module` in `i18n/mod.rs`).

- The module is built, hashed and compressed with Brotli once. `AnyPanel::catalog_url(locale)` gives `{panel}/lang/{locale}.js?id={hash}`, and the module is immutable there. A tenant shares it with the panel.
- Another `?id=`, or none, gets the current messages with `no-cache` and the `ETag`. That is what a tab of an older deploy asks for, so it reads the messages of the deploy that answers it.
- A locale without messages is a `404`.
- The route runs no session, and a tenant domain has one of its own, so the policy's `'self'` covers it.

All three answer through `respond` in `http/handlers/assets.rs`, and `conformance/http/assets/` holds what every implementation answers.

## Stylesheets and themes

The page links `fonts.css`, then the renderer's `app.css` or the host's theme in its place, then each theme preset, the asset modules' stylesheets and the `Panel::stylesheet`s. The branding's fonts and its nonced `<style>` follow. A later one wins at equal specificity.

- **A host's theme.** `Panel::theme(url)` names a file of the public directory, the Tailwind build that `make:halogen-theme` sets up (`panel/branding/mod.rs`). The boot refuses a missing file. It is a `PublicFile`, linked at its content hash.
- **A theme crate** implements `halogen::Theme` (`theme.rs`): an `ID`, the `CONTRACT` version it targets, `ASSETS` with a `theme.css`, an optional `DENSITY` and `colors()`.
  - `Panel::theme_preset::<T>()` serves its files at `/vendor/{ID}/`. The panel's own `colors` and `density` win over the theme's.
  - The boot refuses another version of the theme contract than `theme.rs`'s own `CONTRACT`, an ID under `halogen`, files without `theme.css`, and a stylesheet that loads a missing file or an origin which the panel's policy doesn't allow.
  - A theme brings no component and no script. `halogen::testing::assert_theme_conforms::<T, R>()` checks it against that version's tokens and hooks, which `resources/theme-contract.json` copies from core.
- **Colours.** `panel/branding/palette.rs` derives a brand colour's shades. Its Go twin is `go/internal/palette/palette.go`.

## Asset modules

An asset module is the script that registers a host's or a plugin's components and pages (`AssetModule` in `plugin.rs`).

- **`AssetModule::new(target, url)`** is a file of the public directory. **`AssetModule::embedded(target, namespace, files, path)`** is a plugin's, served at `/vendor/{namespace}/`.
- **The target** is a renderer's value, such as `React`, its ID as `RendererId("react")`, which a plugin uses so that it doesn't depend on the renderer's crate, or `halogen::CustomElements`. The panel loads its renderer's modules and the custom elements'. A plugin's custom-element module loads only where the plugin has none for the renderer, since both would register the same names. A host's module for another renderer fails the boot, a plugin's is left out.
- **`.components([..])` and `.pages([..])`** list what the module registers. The boot refuses a component that no module lists, and a name that two modules of a page list.
- **`.schema(version)`** is the schema version that a plugin's bundle was built for, which the boot compares with Halogen's.
- **`.stylesheets([..])`** joins its stylesheets. A plugin's own imports core's `plugin.css`.
- **Its manifest.** Vite writes a `manifest.json` beside the module.
  - The page loads the module at its content hash. The hash that joins the panel's Inertia version covers the file and that manifest, so a change to any chunk reloads the open pages.
  - The page preloads the module and its static imports.
  - The boot refuses a manifest without the module's entry, or one that lists a missing chunk.
- **Its chunks.** An embedded module's chunks map to their `?id=` URLs in the import map, since the vendor route caches nothing else. A public module's chunks load at their hashed names.

The host's Vite config writes `public/build/halogen-extensions/` with `extensions.js`, `manifest.json` and the hashed chunks. `make:halogen-component` creates it from the renderer's `extensions.vite.config` stub.

## The import map

`plugin::head` writes it before every module script, with one `modulepreload` per module and static import. It exists only where the panel loads a module.

- Halogen's half is `SHARED_MODULES` in `plugin.rs`: `@halogenhq/core`, `@halogenhq/core/registry`, `@inertiajs/core` and `@tiptap/core`. Every renderer's bundle provides their `runtime/*.js` entries.
- The renderer adds its own `Renderer::SHARED_MODULES`, such as the framework and the package's host exports.
- A host's module therefore shares the panel's core, registry, Inertia router and framework. The generated Vite config marks the same specifiers external, filled in from both lists, so the two can't drift apart.
