# P19: Docs and agent skill

- **Status:** in progress
- **Effort:** about 6 d (estimate) (+3 d for the v1 audit additions)
- **Source:** `docs/research/filament-parity-2026-12-02.md` (section 5, P19); `docs/research/rust-first-differentiators-2026-12-02.md` (agent skill, version-matched docs)

- **Milestone:** M7, after every feature phase
- **Depends on:** P18
- **Priority:** must-v1. T19.2 no longer slips: under the 2026-12-04 decision nothing does.
- **Goal:** complete docs whose examples compile, shipped inside the crate so every installed version has matching docs, and a bundled agent skill that lets coding agents translate Filament PHP into Halogen Rust.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T19.1 | **Docs.** The docs are Markdown in `crates/halogen/docs/`, absorbing today's `docs/getting-started.md` and `docs/testing.md`. Pages:<br>- installation, resources, and one page each for fields, columns, filters, actions and entries;<br>- panel configuration, security (from T36.1), testing, deployment (no asset step, nothing to cache), upgrade, version support, contributing and plugins;<br>- a positioning page against Filament 6 and its inertia-pages branch, with citations. It first compares the unaudited `laravel-rust-admin` 0.1.1 crate. P38's benchmark numbers are added when T38.2 lands.<br>Every example compiles as a doctest or under `examples/`. | `crates/halogen/docs/**`, `docs/getting-started.md`, `docs/testing.md` | done |
| T19.2 | **Agent skill and version-matched docs.** See the notes below. | `crates/halogen/Cargo.toml` (`include`), `crates/halogen/resources/agents/halogen/**` (new), `crates/halogen/src/console/install.rs` | done |
| T19.3 | **The v1 audit's corrections (DX-03, DX-04, DX-07–DX-09, OPS-03).** Every docs sample compiles against the current `laravel/rust` skeleton in CI, its `u64` user id included (after P52); the README and the crate README are rewritten from the current API, with the field, column and filter tables generated from the builders; a crate-level rustdoc with a quick start and a module map; the CHANGELOG entry regenerated from the done phases; the guide teaches a `HasOptions` enum; the deployment page becomes a production checklist (TrustProxies, TrustHosts, HTTPS and Secure cookies, a queue worker and the scheduler, a private files disk, `APP_DEBUG=false`) that `halogen:doctor` cross-checks; a "Building a plugin" guide over `make:halogen-plugin`, which covers the steps that `--crate` prints rather than applies (`cargo add --path`, the provider and `.plugin(..)`) and the Vite build of a plugin crate's embedded asset module, which the scaffold leaves out; its place in the demo is the Redirects plugin and its `dist/redirects.js`. | `README.md`, `crates/halogen/README.md`, `crates/halogen/src/lib.rs`, `CHANGELOG.md`, `crates/halogen/docs/**` | todo |
| T19.4 | **The pages that P38, P39, P12, P15, P18 and P53 leave to rewrite.** Each rewritten whole: `panel.md` with the realtime section (broadcasting, live lists, presence and live record forms, broadcast notifications; the demo's map links `#requests-and-writes` until then); `plugins.md` with the render hooks' places, scopes, `props_using` and `visible`, stylesheets, routes, `Plugin::boot`, `SCHEMA` as a literal with `AssetModule::schema(n)`, and the host's checked manifest; `actions.md` with `queued()`, the in-request time budget and the progress under the top bar; `resources.md`, whose queued export still reads as ranges of sort values where it freezes the keys (P39's as built), with a failed import kept for `workflow:retry`; `deployment.md` with `halogen:prune`'s import receipts; `testing.md` with `assert_panel_boots` in a `#[laravel::test]`, the queue and broadcast assertions and the MFA test kit; `installation.md`'s boot test; and the skills `halogen-components`, `halogen-frontend`, `writing-laravel-rust-packages` and `testing-halogen`, with the bundled skill. | `crates/halogen/docs/**`, `.agents/skills/**`, `crates/halogen/resources/agents/**` | done |
| T19.5 | **Live component previews.** A reference page shows its component live, drawn by the real `@halogenhq/react` from the schema that its own first sample emits, in Halogen's default theme, light and dark; the site's Markdown, `llms.txt` and no-JS readers get a PNG of each. See the notes below. | `examples/shop/build.rs`, `examples/shop/tests/docs_previews.rs` (new), `examples/shop/previews/**` (new), `packages/react/preview/**` (new), `packages/react/vite.preview.config.ts` (new), `packages/react/src/corpus.test.tsx`, `crates/halogen/tests/docs.rs`, the `preview` key of the pages' front matter, `.agents/skills/writing-halogen-docs/**` | in progress |

**T19.2 notes**
- **Bundled docs:** the halogen crate ships its Markdown docs (`include = ["/docs"]`).
- **Install flag:** `halogen:install --agents` writes `.agents/skills/halogen/SKILL.md` and a `docs-path.sh` that resolves the docs for the locked halogen version. This mirrors the framework's own skill (`REG/laravel-rust-0.1.4/docs/development.md:156-190`).
- **Translation table:** the skill translates Filament PHP into Halogen:

  | Filament | Halogen |
  |---|---|
  | `make()` | `new()` |
  | string columns | `Post::title` |
  | `form()` / `->form()` | `schema()` |
  | `actions()` | `record_actions` |
  | `callAction('x')` | `call_action::<X>()` |

- **Compiled examples:** every code sample in the skill is a doctest.

**T19.5 notes**
- **The marker.** A page asks for a preview with one front matter key, `preview: <alt text>`, which describes the state the preview shows. The source stays plain Markdown and the body is untouched. The preview is drawn from the page's first `rust,standalone_crate` sample, and the page's section says what it shows: a resource's form on its Edit page (`forms/`), its list page (`tables/`) or its infolist (`infolists/`). The site places it under the page's opening paragraph, where the reference template puts it, and leaves out the old `![…](/previews/…)` placeholders.
- **The schema.** `examples/shop/build.rs` reads each marked page with `pulldown-cmark`, takes that sample's code with rustdoc's hidden lines shown, finds its `#[halogen::resource]` impl or its free `form` or `infolist` function with `syn` (a free `infolist` goes into a resource of its model, since only a resource's infolist names the relations of its relationship entries), and writes a module that `include!`s the sample (Cargo's documented code generation into `OUT_DIR`). `tests/docs_previews.rs` compiles those modules, calls the sample's own builder, and writes the scene that `@halogenhq/conformance` defines (`FormScene`, `ListScene`, `InfolistScene`) to `examples/shop/previews/<section>/<page>.json`, over a few of the seed's records per model. As `crates/halogen/tests/corpus.rs` does, it rewrites a stale file and fails, removes a file whose page lost its marker, and fails on a field, column or entry whose record holds no value. The scenes are committed, so the site builds without Rust. Computed states (`state`, `icon_using`), which need a model instance, are left out.
- **The renderer.** The React binding of the conformance suites mounts a scene without a server; its scene components move to `packages/react/preview/scene.tsx`, which `corpus.test.tsx` and the preview frame both import. The frame (`packages/react/preview/`, built by `vite.preview.config.ts`, not part of the panel's bundle or the published package) boots Inertia with `createInertiaApp({ page })` over the scene's page props, cancels every visit with a `before` listener, answers its selects' `fields/{field}/options` requests from the options that the scene carries through Inertia's `http.setClient`, loads the scene by `?page=` through `import.meta.glob`, and draws it with the panel's stylesheet and fonts. Inertia's router owns the history of its document, so the frame runs in an iframe: the docs page keeps its own router and Tailwind build, and the preview gets the panel's CSS untouched. The frame follows `?appearance=` and a `postMessage` from the page, and posts its height back.
- **The site.** The website builds the frame from its `halogen` submodule into `public/previews/frame/` before `next build`, renders `<Preview>` from the front matter through its remark plugin, and after the build screenshots each frame with Playwright, light and dark, into `out/previews/<section>/<page>-{light,dark}.png`, which the page's `<noscript>`, its Markdown and `llms.txt` use.

**As built**
- **Doctests:** the guide, the READMEs and the agent skill compile as doctests of `examples/demo` (`src/docs.rs`), against The Forge's models: their samples declare `#[model]`s and `#[halogen::resource]`s, which need laravel-rust's `database` feature with a driver, and `halogen` builds without one. `cargo test -p halogen-demo --doc` runs them, as does `cargo test --workspace`, and `crates/halogen/tests/docs.rs` checks that every page is listed.
- **Positioning:** Filament's `feat/inertia-pages` pull request closed unmerged on 2026-12-02, and its branch is gone, so the page cites the branch at its last commit and the discussion that followed. The benchmark section waits for T38.2, which owns it.

**Acceptance**
- Every docs code sample compiles in CI (doctests or `examples/`), and internal links resolve.
- The examples come from the demo's domain, and each row of the coverage map in `examples/demo/README.md` links its docs page.
- The skill's doctests pass, and `halogen:install --agents` writes the skill and a `docs-path.sh` that finds the bundled docs.
- The positioning page cites its sources for every claim about Filament.

**v1 audit notes**
- **Scope:** T19.1 now documents every extension point that M5 and M6 add (DX-05), and T19.2's samples are compiled (DX-06). P19 runs after the last feature phase, so the docs describe what ships.

**Acceptance of the v1 audit additions**
- The getting-started guide, pasted into a fresh skeleton, builds and passes its tests in CI.
