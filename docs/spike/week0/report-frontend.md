# frontend bundle + embedding (S2), plus the Inertia root-view and version wiring it relies on (S1)

S2 works from start to finish, and Rust tests in a scratch crate confirm it. Vite 8 builds a single dist/app.js (345.5 KB, 108 KB gzip), a single dist/app.css and no extra chunks, with React 19, @inertiajs/react and Tailwind 4 all bundled. Two builds in a row gave the same file hash. `laravel::embed!("dist")` turns each file into an `include_bytes!` at compile time. Paths resolve against CARGO_MANIFEST_DIR of the crate that calls the macro. When APP_DEBUG is on and the original directory still exists, files are read from disk instead. `Registrar::routing().assets("halogen", ..)` serves them at /vendor/halogen/<path>. Content types come from mime_guess (.js gives text/javascript). Responses carry an ETag made from the first 8 bytes of a SHA-256 of the file, and `Cache-Control: no-cache`, or `public, max-age=31536000, immutable` when the request has `?id=<hash>`. The `vendor_asset()` template function adds that `?id` itself, so file names can stay fixed and no manifest is needed. A `halogen::app` root view loaded only Halogen's bundle and produced `<script data-page="app">` plus `<div id="app">`.

**Critical finding:** if Halogen's routes sit inside the host's `web` group, which already has the host's Inertia middleware, the outer host middleware checks the asset version first. Every Inertia request inside /admin then gets a 409 and turns into a full page reload. Halogen must register /admin outside the `web` group with `routing().routes()` and its own session/CSRF/auth middleware. It must also override `Middleware::version()` with a value of its own, and call `.without_ssr()` on its pages. Two copies of React never share a page: /admin is its own HTML document, and moving between host and admin pages goes through a version-mismatch 409 and a full reload, which tests confirmed.

## APIs
- **laravel::embed!** @ laravel-rust-macros-0.1.2/src/lib.rs:117; expansion laravel-rust-macros-0.1.2/src/embed.rs:11-34; re-export laravel-rust-0.1.2/src/lib.rs:156-159
```
#[proc_macro] pub fn embed(input: TokenStream) -> TokenStream  // usage: laravel::embed!("dist") -> laravel::embed::Embedded
```
Expands to `{ static FILES: &[(&str, &[u8])] = &[(name, ::core::include_bytes!(abs_path) as &[u8]), ...]; ::laravel::embed::Embedded::__new(abs_dir, FILES) }`. The path is CARGO_MANIFEST_DIR of the calling crate joined with the literal. A missing directory is a compile error ("there's no directory `..` to embed"). Files and directories whose names start with '.' are skipped, so dist/.vite/manifest.json is never embedded. Files are sorted, the walk is recursive, paths must be UTF-8, and there is no size limit in the code. The expansion hard-codes `::laravel`, so the calling crate must have the dependency available as `laravel` (the laravel-rust lib name; do not rename it). Usable in a `const`, which compiled.
- **laravel::embed::Embedded** @ laravel-rust-core-0.1.2/src/embed.rs:16-21; re-export laravel-rust-0.1.2/src/embed.rs:7-8
```
#[derive(Clone, Copy)] pub struct Embedded { directory: &'static str, files: &'static [(&'static str, &'static [u8])] }
```
The public method is `pub fn get(&self, path: &str) -> Option<&'static [u8]>` (embed.rs:38), which always returns the embedded bytes. `pub const fn __new(..)` is #[doc(hidden)] (embed.rs:24-28) and is only for the macro. `EmbeddedInternals` (files/on_disk/read/path) is not exported from `laravel`. on_disk = debug && directory.is_dir() (embed.rs:68-70). read() rejects paths that are not plain (no '..', no dot-segments, no '\' or ':') (embed.rs:72-82, 98-103).
- **Routing::assets** @ laravel-rust-http-0.1.2/src/routing/files.rs:55-63
```
#[track_caller] pub fn assets(&mut self, namespace: &str, files: Embedded) -> &mut Self
```
Serves files at /vendor/<namespace>/<path>. Panics if the namespace is not a plain name. Registering a namespace again replaces its assets (the last one wins: assets.rs:46-50 uses .rev()). The backing field `pub assets: Vec<(String, Embedded)>` is #[doc(hidden)] (files.rs:20-21).
- **Registrar::routing / Registrar::views** @ laravel-rust-0.1.2/src/container/registrar.rs:329,341
```
pub const fn routing(&mut self) -> &mut Routing; pub const fn views(&mut self) -> &mut ViewConfig
```
Provider registrations run before the app's own with_routing/with_views callbacks.
- **ViewConfig::namespace** @ laravel-rust-http-0.1.2/src/view/config.rs:60; From<Embedded> for ViewSource at view/finder.rs:38-42
```
pub fn namespace(&mut self, namespace: &str, source: impl Into<ViewSource>) -> &mut Self
```
views.namespace("halogen", laravel::embed!("resources/views")) lets page.view("halogen::app") resolve. A host override goes in resources/views/vendor/halogen/app.html.
- **laravel::url::vendor_asset** @ laravel-rust-http-0.1.2/src/routing/url.rs:100-115; template function at view/jinja.rs:167-169
```
#[track_caller] #[must_use] pub fn vendor_asset(namespace: &str, path: &str) -> String
```
Returns `{origin}/vendor/{ns}/{path}?id={sha256[..8] hex}`. Panics outside an application Context. The hash is taken from the embedded bytes, or from the on-disk file in debug mode.
- **Assets::respond (internal)** @ laravel-rust-http-0.1.2/src/routing/assets.rs:73-124
```
fn respond(&self, request: &Request) -> Option<Response>
```
GET/HEAD only. ETag is "<hash>". Cache-Control is `public, max-age=31536000, immutable` when the query contains id=<hash>, otherwise `no-cache`. Honors If-None-Match (304). Content-Type comes from mime_guess::from_path().first_or_octet_stream() (mime_guess 2.0.5: js→text/javascript, css→text/css, woff2→font/woff2, svg→image/svg+xml). No compression. Serving order (table.rs:683-685): matched routes, then storage::web, then ServeDir(public/), then vendor assets, then route fallbacks. So public/vendor/halogen/* overrides the embedded files, and a host `fallback` route does not hide /vendor.
- **inertia::Middleware** @ laravel-rust-http-0.1.2/src/inertia/mod.rs:37-136
```
pub trait Middleware: Send + Sync + 'static { fn root_view(&self, page: &RootPage<'_>) -> Result<Html>; fn version(&self) -> Option<String>; fn share(&self, request: &Request) -> impl Future<Output = Result<Props>> + Send; fn configure(&self, config: Config) -> Config; fn error_page(&self) -> Option<&str>; }
```
Every method has a default. The default version() of None falls back to the hash of the host's Vite manifest (mod.rs:976-979), which is wrong for Halogen. SSR is switched on per request from the host's settings.inertia.ssr (mod.rs:981-987), and Config has no public way to remove the gateway.
- **inertia::middleware** @ laravel-rust-http-0.1.2/src/inertia/mod.rs:154
```
pub const fn middleware<M: Middleware>(middleware: M) -> Adapter<M>
```

- **RootPage::view** @ laravel-rust-http-0.1.2/src/inertia/mod.rs:936-946 (struct at 883)
```
#[track_caller] pub fn view(&self, name: &str) -> View
```
The template receives `page`, `inertia` (body HTML) and `inertia_head`. Other methods: page(), head(), body(), ssr(), view_data().
- **inertia::Page::without_ssr** @ laravel-rust-http-0.1.2/src/inertia/mod.rs:263
```
pub fn without_ssr(self) -> Self
```
Renders this page on the client even when the host has INERTIA_SSR=true. Required on every Halogen page so the host's SSR server is never asked to render Halogen components.
- **inertia::render** @ laravel-rust-http-0.1.2/src/inertia/mod.rs:417
```
#[track_caller] pub fn render(component: impl Into<String>, props: impl IntoProps) -> Page
```

- **createInertiaApp (client, @inertiajs/react 3.8.0 installed in host)** @ host node_modules/@inertiajs/react/types/createInertiaApp.d.ts:27-42; @inertiajs/core/types/types.d.ts:438-488
```
export default function createInertiaApp<SharedProps extends PageProps = PageProps & SharedPageProps>(options?: InertiaAppOptionsAuto<SharedProps>): Promise<void | RenderFunction<SharedProps>>  // options: { id?, resolve?, pages?, layout?, setup?, title?: (title, page) => string, serverHead?: boolean|string|fn, progress?: ProgressOptions|false, nonce?, defaults?, http?, dev?, strictMode?, withApp? }
```
The host calls createInertiaApp({ serverHead: true, progress: { color: '#F53003' } }) with no resolve. The @inertiajs/vite plugin adds `resolve` with import.meta.glob('./pages/**/*') at build time (vite/dist/index.js:378-394). Halogen's standalone bundle must pass `resolve` explicitly. The default id 'app' matches the server's root_id (inertia-laravel-rust-0.1.1/src/config.rs:52). serverHead: true reads page.props.head, which the framework shares by default (head/config.rs:28).

## Facts
- [V] embed! is compile-time: one include_bytes! per file, resolved against CARGO_MANIFEST_DIR of the crate whose source calls the macro (the Halogen crate, not the host). — laravel-rust-macros-0.1.2/src/embed.rs:12-13,25; docs packages.md 'resolved relative to your package's Cargo.toml'
- [V] With APP_DEBUG on, embedded views and assets are read from the original absolute directory if it still exists on this machine. Otherwise the embedded bytes are used. Adding a new file requires a rebuild. — laravel-rust-core-0.1.2/src/embed.rs:12-15,68-82; Assets::new(.., config.app.debug) at laravel-rust-0.1.2/src/foundation/mod.rs:1184
- [V] A missing embed directory is a compile error, so a fresh git clone or git dependency without a built dist/ fails to build. — laravel-rust-macros-0.1.2/src/embed.rs:14-16
- [V] Dotfiles and dot-directories are skipped, so Vite's default manifest location (dist/.vite/manifest.json) is never embedded. — laravel-rust-macros-0.1.2/src/embed.rs:40-42
- [V] Docs require `include = [..., "dist/**"]` in Cargo.toml for publishing even when .gitignore lists dist, and recommend `cargo package --list` to check. A scratch crate's package list showed dist/app.js and dist/app.css. — packages.md#including-the-build-in-the-published-crate; ran cargo package --list in scratchpad/embed-spike
- [V] The Vite 8 config (rolldownOptions.output.entryFileNames='app.js', codeSplitting:false, cssCodeSplit:false, base '/vendor/<ns>/') produces exactly dist/app.js + dist/app.css with no other chunks. React 19.3 + @inertiajs/react 3.8 + Tailwind 4.3 came to 345,527 B of JS (108 KB gzip) and 4.8 KB of CSS. Two consecutive builds gave the same file hash. No process.env define was needed. — Built with host node_modules (vite-plus-core 8.3.8001) in scratchpad/spike-react; manifest showed {src/app.tsx→app.js, style.css→app.css}
- [V] The official docs give this same pattern (rolldownOptions, codeSplitting:false, cssCodeSplit:false, base:'/vendor/dashboard/') and link the files with vendor_asset in the view. — packages.md#building-assets-with-vite (lines ~352-392 of fetched md)
- [V] In the CSS entry, Tailwind 4's `@import "tailwindcss" source("../")` is needed. Otherwise automatic source detection scans the previous dist/app.js and the CSS output changes between builds (4.8 KB vs 7.9 KB observed). — scratch build experiment
- [V] GET /vendor/halogen/app.js returns 200, content-type text/javascript, cache-control no-cache, ETag "<16 hex>". With ?id=<hash> it returns cache-control `public, max-age=31536000, immutable`. — scratchpad/embed-spike/tests/embed.rs passed; source assets.rs:82-116
- [V] A root view `halogen::app`, registered with views().namespace("halogen", embed!("resources/views")) and rendered via RootPage::view, outputs vendor_asset URLs with ?id and the Inertia body `<script data-page="app" type="application/json">…</script><div id="app"></div>`. The page JSON includes the shared props `errors` and `head`. — scratch test output; inertia-laravel-rust-0.1.1/src/response.rs:305
- [V] If Halogen's Inertia middleware is attached to a group inside the host's `web` group (which already has the host's Inertia middleware), the inner middleware wins for root_view, props and version. But the OUTER host middleware checks X-Inertia-Version first, so an Inertia GET carrying Halogen's version gets 409, and so does one carrying the host's version. Every SPA navigation in /admin becomes a full reload. — scratchpad/embed-spike/tests/nested.rs: 'with halogen version -> status=409' under routing.web; inertia-laravel-rust-0.1.1/src/protocol.rs:16-34
- [V] Registering /admin through routing.routes() (no group) with Halogen's Inertia middleware fixes this: an Inertia GET with Halogen's version returns 200 JSON, and one with the host's version returns 409 (a full reload, correct when crossing from host to admin). — scratchpad/embed-spike/tests/nested.rs after switching lib.rs to routing.routes
- [V] Two copies of React never share a document. /admin's HTML loads only /vendor/halogen/app.js, and the host's app.html loads only the host's Vite entry. Inertia visits between the two get 409 + X-Inertia-Location because the versions differ, which forces a full page load. This holds only if Halogen's version() differs from the host's. — protocol.rs:16-34; scratch tests (409 with location http://localhost/admin)
- [V] The host frontend uses @inertiajs/react 3.8.0, @inertiajs/vite 3.8.0, react/react-dom 19.3.0, vite = npm:@voidzero-dev/vite-plus-core@8.3.8001 (via vite-plus 1.8.0, `vp build`), laravel-vite-plugin 3.2.0, tailwindcss and @tailwindcss/vite 4.3.3, @vitejs/plugin-react 6.1.1, and typescript ^5.9.3. app.tsx calls createInertiaApp({serverHead:true, progress:{color:'#F53003'}}). app.html uses vite("resources/js/app.tsx", "resources/js/pages/" ~ page.component ~ ".tsx") and vite_react_refresh(). — ~/Workspaces/laravel-rust/package.json, vite.config.ts, resources/js/app.tsx, resources/views/app.html; node_modules versions
- [V] Latest npm versions (2026-12-02): @inertiajs/react 3.11.0 (also core and vite), react/react-dom 19.3.1, vite 8.4.0, tailwindcss and @tailwindcss/vite 4.3.5, @vitejs/plugin-react 6.3.0 (peer vite ^8), @tanstack/react-table 9.3.1 latest (latest v8 is 8.21.3), typescript 7.0.2, vite-plus 1.8.0. — curl registry.npmjs.org dist-tags
- [V] The @inertiajs/react 3.11.0 peer @laravel/echo-react is optional and its dist/index.js does not import it, so bundling works without installing it. — registry peerDependenciesMeta; grep of the 3.11.0 tarball's dist/index.js
- [V] No response compression is applied by default (tower-http features are only cors and fs). — laravel-rust-http-0.1.2/Cargo.toml:324-329
- [V] The docs page https://laravel.com/rust/docs/0.x/documentation.md returns HTML (404 for .md). packages.md and inertia.md return text/markdown. — curl -w content_type

## Risks
- (blocker) Nesting Halogen's Inertia middleware inside the host's `web` group (which has the host's HandleInertiaRequests) makes the outer middleware return 409 for every Halogen Inertia visit, which breaks SPA navigation. → Register /admin with routing.routes() (no group) and attach Halogen's own session/CSRF/auth plus inertia::middleware(HalogenInertia) to the prefix group. Verified that this works for Inertia. The S1 owner must confirm the exact session/CSRF middleware types.
- (high) If version() is left at its default (None), Halogen uses the host's Vite manifest hash. The versions then match, the admin client tries to render host components ("Page not found") on cross-links, and Halogen bundle updates never trigger a reload. → Override Middleware::version() with a hash of the embedded app.js/app.css, computed once with OnceLock (sketch below).
- (medium) With INERTIA_SSR=true on the host, Halogen pages are sent to the host's SSR server, which doesn't know Halogen components. It falls back to client rendering, but adds latency and error logs. → Call .without_ssr() on every inertia::render in Halogen and keep error_page() None, because error pages bypass without_ssr.
- (medium) A git or path dependency (or a fresh clone) without dist/ fails to compile, since embed! requires the directory. → Commit crates/halogen/dist (about 350 KB). In CI, run `npm ci && npm run build && git diff --exit-code crates/halogen/dist`. Alternatively commit dist/.gitkeep, since embed! skips dotfiles: it then compiles with no files, but the admin page would have no JS.
- (low) A stale public/vendor/halogen/* in the host silently overrides the embedded bundle (ServeDir runs first), while vendor_asset's ?id still uses the embedded hash. → Document this. Optionally have a Halogen boot check warn if public/vendor/halogen exists.
- (low) The bundle is not compressed (345 KB raw). Whether host-wide tower middleware (e.g. CompressionLayer) wraps the vendor asset fallback service is UNVERIFIED. → Keep the bundle lean (one chunk, minified). Test CompressionLayer as global middleware later.
- (low) Vite was verified with vite-plus-core 8.3.8001 (the host's node_modules), not stock vite 8.4.0. Option names (rolldownOptions, output.codeSplitting) are confirmed in vite-plus-core's .d.ts files. → Re-run the build in packages/react with stock vite 8.4.0 during the spike.
- (low) @tanstack/react-table latest is v9 (9.3.1), whose API differs from the widely documented v8 (8.21.3). → Decide v8 vs v9 at the start of the spike. Pin the exact version.
- (low) The absolute build-machine path of dist is compiled into the binary as Embedded.directory. If the same path exists on a server running with APP_DEBUG=true, files are read from that path instead. → Accept this (framework behavior). Production should never run with APP_DEBUG.

## Corrections
- https://laravel.com/rust/docs/0.x/documentation.md returns HTML (no markdown TOC). Individual pages such as packages.md and inertia.md do return markdown.
- The host's `vite` dependency is not stock Vite: it is npm:@voidzero-dev/vite-plus-core@8.3.8001, driven by `vp` (vite-plus 1.8.0), and node_modules/.bin has no `vite` binary. Halogen's packages/react should depend on stock vite 8.4.0.
- Host page resolution is not written in app.tsx: the @inertiajs/vite plugin injects `resolve` at build time. A standalone Halogen bundle must pass `resolve` explicitly.
- Hashed file names and a Rust-read manifest are not needed: vendor_asset() appends ?id=<sha256 prefix> and that URL gets immutable caching. Vite's default manifest location (.vite/) would be skipped by embed! anyway.

## Open
- S1: which session, CSRF and auth middleware types to attach to the /admin group once it is outside `web`. Does Inertia's flash/validation-error support need the session middleware applied before inertia::middleware? Untested: the scratch tests had no session layer, and the shared `errors` prop was still present.
- Is host-wide global middleware (e.g. tower CompressionLayer via MiddlewareConfig) applied to the /vendor asset fallback service? UNVERIFIED.
- Should Halogen commit dist/ to git, or require `npm run build` before using it as a git dependency? Recommendation: commit it and have CI check that it is up to date.
- @tanstack/react-table v8 (8.21.3) or v9 (9.3.1, new API)?
- Browser-level rendering of the bundle (React mounting into #app) was not run in a real browser. The build output and server HTML are verified; the client mount is not.
- Dev loop: with APP_DEBUG=true and a path dependency, `vite build --watch` output is served from disk without recompiling the Rust crate. HMR with a Vite dev server for Halogen is not designed (it would need a hot-file mechanism like the host's vite()).

## Sketch
// ===== Layout =====
// halogen/
//   packages/react/           (Node project; builds into ../../crates/halogen/dist)
//   crates/halogen/{Cargo.toml, src/, resources/views/app.html, dist/app.js, dist/app.css}

// ===== crates/halogen/Cargo.toml (additions) =====
// [package]
// include = ["src/**", "resources/views/**", "dist/**", "Cargo.toml", "README.md", "LICENSE.md"]
// [dependencies]
// laravel-rust = { version = "0.1.2", default-features = false, features = ["minijinja"] }  # must stay importable as `laravel` (embed! expands to ::laravel::...); feature set UNVERIFIED beyond default (spike used defaults)

// ===== crates/halogen/resources/views/app.html =====
// <!DOCTYPE html>
// <html lang="en">
//   <head>
//     <meta charset="utf-8">
//     <meta name="viewport" content="width=device-width, initial-scale=1">
//     <link rel="stylesheet" href="{{ vendor_asset("halogen", "app.css") }}">
//     <script type="module" src="{{ vendor_asset("halogen", "app.js") }}"></script>
//     {{ inertia_head }}
//   </head>
//   <body class="antialiased">{{ inertia }}</body>
// </html>

// ===== crates/halogen/src/lib.rs  (compiled and tested in scratchpad/embed-spike) =====
use std::sync::OnceLock;

use laravel::container::Registrar;
use laravel::embed::Embedded;
use laravel::foundation::ServiceProvider;
use laravel::inertia::{self, RootPage};
use laravel::view::Html;

pub const ASSETS: Embedded = laravel::embed!("dist");

pub struct HalogenServiceProvider;

impl ServiceProvider for HalogenServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.views().namespace("halogen", laravel::embed!("resources/views"));
        let routing = app.routing();
        routing.assets("halogen", ASSETS);
        // NOT routing.web(..): the host's web group already has its own Inertia middleware (see risks).
        routing.routes(|route| {
            route
                .prefix("/admin")
                // S1: also attach session / CSRF / auth middleware here (types: see S1 findings)
                .middleware(inertia::middleware(HalogenInertia))
                .group(|route| {
                    route.get("/", || async {
                        inertia::render("Dashboard", inertia::props! { resources => Vec::<String>::new() })
                            .without_ssr()
                    });
                });
        });
    }
}

pub struct HalogenInertia;

impl inertia::Middleware for HalogenInertia {
    fn root_view(&self, page: &RootPage<'_>) -> laravel::Result<Html> {
        page.view("halogen::app").render()
    }

    fn version(&self) -> Option<String> {
        static VERSION: OnceLock<String> = OnceLock::new();
        Some(VERSION.get_or_init(asset_version).clone())
    }
}

fn asset_version() -> String {
    // FNV-1a; avoids a sha2 dep (laravel's embed::hash is not exported)
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for file in ["app.js", "app.css"] {
        for byte in ASSETS.get(file).unwrap_or_default() {
            hash = (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    format!("halogen-{hash:016x}")
}

// ===== test (passed) =====
// #[tokio::test] async fn bundle_is_served() {
//   let app = Application::configure().replace_env(Env::from_iter([("APP_DEBUG","false"),("APP_KEY","base64:...")]))
//       .with_providers(|p| { p.add(HalogenServiceProvider); }).create();
//   app.get("/vendor/halogen/app.js").await.assert_ok().assert_header("content-type","text/javascript");
//   let html = app.get("/admin").await.text();
//   assert!(html.contains("/vendor/halogen/app.js?id=") && html.contains(r#"<script data-page="app""#));
// }

/* ===== packages/react/package.json ===== */
// {
//   "name": "@halogen/react", "private": true, "type": "module",
//   "scripts": { "build": "vite build", "dev": "vite build --watch --mode development", "types:check": "tsc --noEmit" },
//   "dependencies": {
//     "@inertiajs/react": "3.11.0", "react": "19.3.1", "react-dom": "19.3.1",
//     "@tanstack/react-table": "8.21.3"            // or 9.3.1 — decide
//   },
//   "devDependencies": {
//     "vite": "8.4.0", "@vitejs/plugin-react": "6.3.0",
//     "tailwindcss": "4.3.5", "@tailwindcss/vite": "4.3.5",
//     "typescript": "5.9.3", "@types/react": "^19.3.0", "@types/react-dom": "^19.3.0"
//   }
// }

/* ===== packages/react/vite.config.ts  (built OK with vite-plus-core 8.3.8001) ===== */
// import react from '@vitejs/plugin-react';
// import tailwindcss from '@tailwindcss/vite';
// import { defineConfig } from 'vite';
//
// export default defineConfig({
//     base: '/vendor/halogen/',          // relative font/img URLs in CSS resolve under the asset route
//     publicDir: false,
//     plugins: [react(), tailwindcss()],
//     build: {
//         outDir: '../../crates/halogen/dist',
//         emptyOutDir: true,              // required: outDir is outside the Vite root
//         cssCodeSplit: false,
//         manifest: false,                // stable names + vendor_asset ?id hashing make a manifest unnecessary
//         assetsInlineLimit: 8192,
//         rolldownOptions: {
//             input: 'src/app.tsx',
//             output: {
//                 entryFileNames: 'app.js',
//                 assetFileNames: (info) =>
//                     info.names?.[0]?.endsWith('.css') ? 'app.css' : 'assets/[name]-[hash][extname]',
//                 codeSplitting: false,   // single file: no un-?id'd chunk URLs, no new files needing a cargo rebuild
//             },
//         },
//     },
// });

/* ===== packages/react/src/css/app.css ===== */
// @import "tailwindcss" source("../");   /* scope scanning; otherwise the previous dist/app.js is scanned */

/* ===== packages/react/src/app.tsx ===== */
// import './css/app.css';
// import { createInertiaApp } from '@inertiajs/react';
// import type { ComponentType } from 'react';
//
// const pages = import.meta.glob<{ default: ComponentType<any> }>('./pages/**/*.tsx', { eager: true });
//
// void createInertiaApp({
//     id: 'app',                                   // matches server root_id "app"
//     resolve: (name) => {
//         const page = pages[`./pages/${name}.tsx`];
//         if (!page) throw new Error(`Halogen page not found: ${name}`);
//         return page.default;
//     },
//     serverHead: true,                            // reads props.head, shared by the framework
//     progress: { color: '#4f46e5' },
// });
