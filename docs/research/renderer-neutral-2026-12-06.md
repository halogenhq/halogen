# Renderer neutrality: the React coupling and how to remove it (2026-12-06)

On 2026-12-06 the maintainer decided that Halogen must be fully prepared for other frontend stacks, Vue and Svelte first, so that adding one later takes a renderer and nothing else: nothing in the Rust crates, the schema, the plugin contract, the theme, the generators or the tests is redesigned for it, and a plugin's component can be written once for every renderer. v1 ships one renderer, React. Building the Vue or Svelte renderer is after v1.

This document is the evidence for D57 and P63. Section 1 lists what was checked and against which sources. Section 2 says what is neutral already. Section 3 is the coupling inventory, with file and line on `main` at `468acf3`, and how each item becomes neutral. Section 4 is the ecosystem a second renderer would build on. Section 5 is the design that P63 implements, section 6 what a future renderer package must implement, and section 7 the framework-free components that every renderer hosts.

## 1. Method and sources

- **The repository** at `468acf3` (`main`, 2026-12-06), searched with `git grep -wiE 'react|tsx|jsx'` over `crates/`, `packages/`, `examples/demo/`, `.github/`, `.agents/skills/`, `crates/halogen/docs/`, `crates/halogen/resources/agents/` and the top-level files, then read file by file. Matches that are content rather than coupling are named as such (the demo's tag "React", the post "React 19 in practice", the bench's seeded tag).
- **Registries,** checked on 2026-12-06 with `npm view`: `@inertiajs/core`, `@inertiajs/react`, `@inertiajs/vue3`, `@inertiajs/svelte` and `@inertiajs/vite` 3.11.0; `@ui-sdk/core`, `@ui-sdk/react`, `@ui-sdk/vue`, `@ui-sdk/svelte` and `@ui-sdk/solid` 0.1.0-beta.24 (`@ui-sdk/vue` peers on `vue >=3.5`, `@ui-sdk/svelte` on `svelte >=5.33`, both on `@ui-sdk/core ^0.1.0-beta.24`); `shadcn` 4.24.1, `shadcn-vue` 2.9.0, `shadcn-svelte` 1.8.2; `vue` 3.5.47, `svelte` 5.60.2; `lucide-react`, `lucide-static`, `@lucide/vue` and `@lucide/svelte` 1.88.0; `@tanstack/table-core` and `@tanstack/vue-table` 9.3.1, `@tanstack/svelte-table` 9.3.2; `@tiptap/core` and `@tiptap/vue-3` 3.35.1; `@testing-library/dom` 10.4.2, `@testing-library/react` 16.3.3, `@testing-library/vue` 8.1.0, `@testing-library/svelte` 5.4.2; `@playwright/test` 1.65.2, `@axe-core/playwright` 4.14.1; `eslint-plugin-playwright` 2.12.2; `oxlint` 1.96.0.
- **Inertia 3** from the clone `.claude/references/inertia` (`5d892c6`, 3.11.0): `packages/{react,vue3,svelte}/src/index.ts`, and `packages/react/types/index.d.ts:2`, which re-exports `http`, `progress`, `router` and `socketId` from `@inertiajs/core`.
- **UI SDK** from the docs that `@ui-sdk/core` 0.1.0-beta.24 ships (read in the P58 lane's `node_modules`, read only): `docs/agents.md:38` ("The same primitive can render in React, Vue, Svelte, Solid, Web Components and Angular") and `:151-220` (each framework's package carries its own `docs/llms.txt`).
- **shadcn:** [shadcn-ui/ui#12942](https://github.com/shadcn-ui/ui/pull/12942) adds the `ui-sdk` base on `@ui-sdk/react` only ("There are no ui-sdk pages on ui.shadcn.com"); [ui.shadcn.com/docs/changelog](https://ui.shadcn.com/docs/changelog) lists the Base UI, React Aria and Radix bases; shadcn-vue builds on Reka UI ([changelog](https://www.shadcn-vue.com/docs/changelog), August 2026); shadcn-svelte has an open, unanswered request for a ui-sdk base, [huntabyte/shadcn-svelte#2997](https://github.com/huntabyte/shadcn-svelte/issues/2997) (2026-12-03).
- **Lucide** from the 1.88.0 tarballs: `lucide-react` exports `Icon` with an `iconNode` prop and `lucide-react/dynamic`; `@lucide/vue` exports `createLucideIcon(iconName, iconNode)` and per-icon modules; `@lucide/svelte` exports `Icon` with `iconNode` and `./icons/*`; `lucide-static` ships `icon-nodes.json`. Neither `@lucide/vue` nor `@lucide/svelte` has a `dynamic` entry.
- **Reference designs:** Refine (`.claude/references/refine/packages`: `core`, the UI packages `antd`, `mui`, `chakra-ui`, `mantine`, and `ui-types` and `ui-tests`, a shared suite that each UI package binds, as `mui/src/components/autoSaveIndicator/index.spec.tsx:1-7` does); React-Admin (`ra-core` and `ra-ui-materialui`); Filament's `feat/inertia-pages` (`packages/panels/resources/js/inertia/{react,vue,svelte}.js`, one stub set per framework under `packages/panels/stubs/Inertia/`, and `--react`, `--vue`, `--svelte` flags in `CanGenerateInertiaPages.php:22`); Filament 5.x and 6.x's `JsField` (`packages/forms/docs/22-custom-fields.md:301-340`): a custom field written in React, Vue, Svelte or plain JavaScript, as a module whose `mount(host, props)` returns `update` and `destroy`.
- **Filament's cross-language specification** (`schemas-and-components.md`, "Shared frontend boundary"): shared frontend data is "serializable and language-neutral, with types derived from one source. A renamed or missing value should be caught by a build or test rather than silently breaking the UI." Its `future-scope.md` defers machine-readable component contracts "once a real component works with more than one backend".
- **laravel-rust** (`.claude/references/laravel-rust-framework`, `573bfd8`): `docs/documentation.md:28` lists "Inertia (React / Vue / Svelte)"; the server side of Inertia is framework-neutral.
- **Playwright** ([TestConfig](https://playwright.dev/docs/api/class-testconfig)): `snapshotPathTemplate` takes `{projectName}`, and `webServer` takes an array. **Oxlint** ([JS plugins](https://oxc.rs/docs/guide/usage/linter/js-plugins.html)): ESLint v9 plugins run in oxlint, in alpha, with `eslint-plugin-playwright` among the known-supported plugins.

## 2. What is neutral already

- **The wire.** Rust builders produce `halogen-schema`'s serde types, which travel as Inertia props. Nothing in them names a React concept: components are `{ component, ...props }` objects (D2), layouts nest `children` as Filament's schema components do, icons are lucide names, key bindings use UI SDK core's grammar after P58 T58.3, a rich editor's JSON is TipTap's document (ProseMirror JSON, which `@tiptap/core` reads on any framework), and a chart is labels and datasets.
- **The server side of Inertia.** Inertia component names (`Halogen/Resources/Index` and nine others) are strings the client resolves; `HandleInertiaRequests` renders `halogen::app`, whose `#app` element and shell are plain HTML and CSS custom properties.
- **Tests on the server.** `halogen::testing` asserts on props, never on markup, and the demo's feature tests run without a browser.
- **The evaluators' shared cases.** `crates/halogen-schema/fixtures/expr-cases.json` and `field-state-cases.json` already define what every evaluator must agree on, in data.
- **The corpus's expectations.** `packages/react/src/corpus.test.tsx:41-48` describes what each case must show as Testing Library queries in data (a role and name, a label, a text), which `@testing-library/dom` answers for any framework.
- **The design tokens.** Precision's tokens are CSS custom properties under `:root` and `.dark` (`packages/react/src/css/app.css:22-231`) and a Tailwind 4 `@theme` mapping (`preset.css:14-105`); the server's own branding writes the same properties (`crates/halogen/src/branding.rs:259-395`).
- **Every Inertia 3 primitive Halogen uses** exists in the Vue and Svelte adapters with the same names: `router` and `http` (from core), `createInertiaApp`, `Deferred`, `Form`, `useForm`, `useHttp`, `usePoll`, `usePrefetch`, `useProp`, `useRemember`, `WhenVisible`, `InfiniteScroll` and `setLayoutProps` (`packages/{react,vue3,svelte}/src/index.ts`).

## 3. Coupling inventory

Each row gives the evidence, what it couples, and how P63 makes it neutral. "Core" is `@halogenhq/core`, the framework-free package that P63 adds; "the renderer" is the `Renderer` trait and its React implementation, the `halogen-react` crate with the `@halogenhq/react` package (section 5).

### 3.1 `halogen-schema`

| Evidence | Coupling | Neutral form |
|---|---|---|
| `src/typescript.rs:1,11` | The generated types are written into `packages/react/src/types/schema.gen.ts` | Written into core, `packages/core/src/schema.gen.ts`, which every renderer imports |
| `src/lib.rs:4`, `README.md:5` | Docs name `@halogenhq/react` as the consumer | Name core and "the panel's renderer" |
| `src/corpus.rs:2`; `fixtures/components/**` | The corpus is described as rendered by `packages/react/src/corpus.test.tsx` | The corpus moves into `@halogenhq/conformance`, which every renderer runs |
| `fixtures/expr-cases.json:2`, `fixtures/field-state-cases.json:2` | Name `packages/react/src/lib/expr.ts` as the TypeScript evaluator | Name core's evaluator, the only TypeScript one |
| `src/icon.rs:1-3` | The icon list is "the keys of lucide-react 1.85.0's `dynamicIconImports`", so the schema's icon set follows a React package | The list follows a lucide release, checked against `lucide-static`'s `icon-nodes.json`; every renderer pins its framework's lucide package at that release (lucide versions all its packages together) |
| No type for the Inertia page names | Handlers pass `"Halogen/Resources/Index"` and nine more as strings (`crates/halogen/src/http/handlers/{auth,dashboard,pages,resources}.rs`); `packages/react/src/app.tsx:16` maps files by glob, so a renderer that misses a page fails at run time | A typed `PageComponent` in `halogen-schema`, exported as a string union, which each renderer's page map must cover (`Record<PageComponent, …>` fails `tsc` on a missing page) |
| No types for the shared and page props | `packages/react/src/types/index.ts:18-169` hand-writes `ResourceRecord`, `OptionLabels`, `FileUrls`, `TableQuery`, `RecordAbilities`, `RecordUrls`, `RecordActionStates`, `RelationManagerTable`, `BulkActionNames` and `SharedData`; a second renderer would write them again | Rust types for the shared props and each page's props, exported by ts-rs into core; the framework's paginator JSON stays hand-typed in core, as framework JSON is left as is (D6) |

No schema type encodes a React-only concept. The one design assumption that crosses renderers is that `Width` values and the theme are Tailwind 4 vocabulary; that is a contract every renderer meets (section 5), not a React coupling.

### 3.2 `halogen`

| Evidence | Coupling | Neutral form |
|---|---|---|
| `src/http/handlers/assets.rs:10,13` | `embed!("dist")` embeds the one React bundle in the crate | The renderer's crate embeds its bundle; the panel serves `R::ASSETS` |
| `src/panel.rs:895`; `src/routes.rs:23-27` | Registers and serves that bundle as the `halogen` assets at `/vendor/halogen/*` | Served at `/vendor/halogen-{id}/*`, the renderer's own namespace |
| `src/http/middleware/handle_inertia_requests.rs:44`; `src/branding.rs:214`; `resources/views/app.html:7,42` | `app.js`, `app.css` and `fonts.css` are named as Halogen's files | The same names, as the renderer contract's fixed files, under the renderer's namespace |
| `resources/views/app.html:14` | "React renders into `#app`" | "The renderer renders into `#app`" |
| `src/plugin.rs:443-452` (`SHARED_MODULES`), `:445` | The import map's shared specifiers are `react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react`, `@halogenhq/react` and `@halogenhq/react/registry` | Two lists: the neutral specifiers that Halogen owns (`@halogenhq/core`, `@halogenhq/core/registry`, `@inertiajs/core`, and `@ui-sdk/core` if P58 T58.4 shares it), and the framework's, which the renderer declares |
| `src/plugin.rs:80-83,165-178` | An asset module's manifest names `registerHalogenComponent` and `registerHalogenPage` of `@halogenhq/react/registry`; a module isn't tied to any frontend | A module is built for one renderer and says so by type (`AssetModule::new::<React>(url)`); the registry is core's |
| `src/panel.rs:246` | `theme`'s docs name `@halogenhq/react/app.css` | The renderer's stylesheet, `R::STYLESHEET` |
| `src/panel.rs:532-542` | `asset_module`'s docs show React's `lazy` and list React's specifiers | A neutral example on core's registry; the specifiers come from the renderer |
| `src/custom.rs:1-8` | "Components and pages that the host's own React renders", with `lazy(() => import(..))` | "…that the panel's renderer renders", registered by loaders |
| `Cargo.toml:18` | The `custom-components` feature is "what the host's own React renders" | "…what the host's own components render" |
| `src/console/make_component.rs:14,50,56,63-70,92,149-160,173,180-190` | Writes `.tsx` components from `component.*.tsx.stub`, inserts `import { lazy } from 'react'`, and writes a Vite config with `@vitejs/plugin-react` and React's externals | The stubs, the file extension and the Vite config come from the renderer; registration takes a loader, so the line in the extensions entry is the same for every renderer and no framework import is inserted |
| `src/console/make_page.rs:16-29,37-38,48-61,77,89,109-110,161-195` | `--react` makes a custom page, written from `page.react.tsx.stub` | `--custom` (the page is a `CustomPage`), written from the renderer's page stub |
| `src/console/make_theme.rs:55,101`; `stubs/theme.css.stub:11` | `npm install … @halogenhq/react` and `@import '@halogenhq/react/app.css'` | `R::PACKAGE` and `R::STYLESHEET` |
| `src/console/stubs.rs:26-40`; `stubs/component.{column,entry,field}.tsx.stub`, `page.react.tsx.stub`, `page.react.rs.stub` | React stubs embedded in Halogen | Move to `halogen-react`, which serves them by the contract's names |
| `src/panel.rs:939-941` (`HalogenServiceProvider`) | `halogen:install` scaffolds a panel without knowing the frontend; the panel it writes assumes the one bundle | `HalogenServiceProvider::<R>`: the installer writes `.renderer::<R>()` with `R::PATH`, and the generators use `R`'s stubs |
| `src/testing/page.rs:1024,1181`; `src/url.rs:2`; `tests/corpus.rs:4` | Comments point at `packages/react/src/lib/{expr,form-store,url}.ts` and `corpus.test.tsx` | Point at core and the conformance package |
| `src/form/fields/tags_input.rs:173-180`; `src/entries/text_entry.rs:526,548` | Test data uses the word "react" | Content, not coupling; other words, so the neutrality gate needs no exceptions |

`halogen-macros` has no React coupling.

### 3.3 `packages/react`

| Evidence | Coupling | Neutral form |
|---|---|---|
| `package.json:2,84-89` | `@halogenhq/react` is both the renderer and the only home of the types, logic, registry and tokens; it peers on React and `@inertiajs/react` | The renderer keeps its components, pages, layouts and hooks; everything framework-free moves to core |
| `src/lib/{cache-tags,csp,derive,errors,expr,login,member,prose,record,table-layout,url,user-storage,width}.ts` | Framework-free already, but in the React package | Move to core unchanged |
| `src/lib/{writes,remember,upload,toast}.ts` | Import `router` or `http` from `@inertiajs/react` (`writes.ts:2`, `remember.ts:1`, `upload.ts:2`, `toast.ts:2`), which re-exports them from `@inertiajs/core` | Core imports them from `@inertiajs/core`; the React parts (`useSyncExternalStore` in `writes.ts:3`, `createElement` in `toast.ts:3`) stay as thin bindings in the renderer |
| `src/lib/{form-store,i18n,format}.ts` | Mix the rules (value decoding, the translator, date and number formatting) with React hooks and `usePage` (`form-store.ts:2-3`, `i18n.ts:1-2`, `format.ts:1`) | The rules move to core; each renderer binds them with its own hooks |
| `src/lib/registry.ts:1,26-75,111` | The registry types components as React `ComponentType`, takes `lazy(..)` components, and a custom icon is a React SVG component | Core's registry takes loaders for components and pages and lucide icon nodes for icons; the props each kind receives (`CustomFieldProps` and the others, D14) are plain data and callbacks, typed in core |
| `src/types/{index,components}.ts`, `global.d.ts` | The hand-written wire types, `AnyComponent` with `isBuiltin` (D1), and Inertia's `InertiaConfig` augmentation of `@inertiajs/core` | Core, with the wire types generated (3.1) and `isBuiltin` kept hand-written as D1 requires |
| `src/css/{app,preset,fonts}.css` | The Precision tokens, the preset and the fonts are in the renderer, beside `@source '..'` (`app.css:9-11`) | Tokens, preset and fonts in core; the renderer's `app.css` imports Tailwind and core's CSS and adds its own sources |
| `src/tests/tokens.test.ts` | The tokens' contrast test runs in the React package | Moves to core, with the tokens |
| `vite.config.ts:14-27,70,72,75` | Builds the shared entries (`runtime/*`) and writes to `crates/halogen/dist` under `/vendor/halogen/` | Builds into `crates/halogen-react/dist` under `/vendor/halogen-react/`, with core's shared entries beside React's, and emits Vite's manifest |
| `vite.lib.config.ts:8-20` | Ships the `en` catalog's types in the React package | Core ships the catalog's `MessageKey` |
| `src/components/icon.tsx:2,8` | Draws schema icons with `lucide-react/dynamic` | Stays: each renderer draws icons with its framework's lucide package |

### 3.4 The demo

| Evidence | Coupling | Neutral form |
|---|---|---|
| `package.json:9`; `resources/css/halogen/theme.css:11` | The theme imports `@halogenhq/react/app.css` | Unchanged in substance: the demo uses React, and `make:halogen-theme` writes the renderer's stylesheet |
| `public/build/halogen-extensions.js:7-8` and `public/build/halogen/*.js` | The host components are React modules, registered with `lazy` and React's `createElement` for the anvil icon | Registered by loaders through core's registry; the anvil becomes a lucide icon node; the components stay React, declared by `AssetModule::new::<React>(..)` |
| `tests/pages/calendar.rs:27-32` | Asserts the import map's React specifiers at `/vendor/halogen/runtime/*` | Asserts core's specifiers and the renderer's, at the renderer's namespace |
| `tests/install.rs:199` | `make:halogen-page Calendar --react` | `--custom` |
| `benches/panel/main.rs:115`, `bundle.rs:99-102` | Reads `crates/halogen/dist` and parses `./pages/{page}.tsx` keys out of the bundle | Reads the renderer's bundle through Vite's manifest, the standard map from sources to chunks |
| `e2e/**` (143 `.locator()` calls, among them `[data-slot="toast"]` 8, `[data-slot="sidebar"]` 8, `svg.lucide-arrow-up`, `tbody tr`) | Selectors that depend on shadcn's slots, lucide's class names and the React renderer's markup | Roles, labels and text only (`getByRole` already makes 504 of the calls, `getByLabel` 144), with `data-halogen-*` hooks where a theme contract is what the test checks; enforced by `playwright/no-raw-locators` |
| `e2e/asset-delivery.spec.ts:10-13,76,112,121-145` | Checks React DevTools' hook and React internals to prove one React DOM | A renderer-tagged scenario (`@react`), run only in the React project; the neutral half (one registry, modules at their hashes) runs everywhere |
| `e2e/first-paint.spec.ts:26`, `custom-components.spec.ts:2,21` | Messages and comments name React | Name the renderer |
| `README.md:5,120-128`; `seed.rs:31`, `tests/posts/*` "React" tags; "React 19 in practice" | Content about the magazine | Not coupling; unchanged |

### 3.5 Docs, skills, CI and the repo's own instructions

| Evidence | Coupling | Neutral form |
|---|---|---|
| `crates/halogen/docs/plugins.md:13,26-27,35-49,63,71` | Custom components are documented as React only, with React's externals | A renderer section: the neutral contract (registry, loaders, props), then the React renderer's specifics |
| `crates/halogen/docs/panel.md:174-197,232-236,366,628` | The theme, the exported primitives and the custom icon in React | The theme from the renderer's stylesheet; the icon as a lucide icon node; the primitives as the React renderer's |
| `crates/halogen/docs/{installation,deployment,upgrade,resources,fields,columns,entries,version-support,contributing,positioning,README}.md` | "The React bundle", "your own React", `--react`, `packages/react` builds into `crates/halogen/dist` | Rewritten whole (AGENTS.md) around "the panel's renderer", with `halogen-react` as v1's |
| `.agents/skills/{halogen-frontend,halogen-components,testing-halogen,writing-laravel-rust-packages}/**`; `crates/halogen/resources/agents/halogen/SKILL.md:134` | Paths and procedures assume one React package and `crates/halogen/dist` | Rewritten whole for core, the renderer contract, the conformance suite and the new paths |
| `AGENTS.md:12,23,26,62,108` | The layout table, commands and naming rule assume one React package | Lists core, conformance, `halogen-react` and the renderer rule |
| `.github/workflows/assets.yml:21-59`; `tests.yml:163,291` | Installs, checks, tests and builds `packages/react` alone, and checks `crates/halogen/dist` for drift | npm workspaces at the root; every workspace checked; drift checked on `crates/halogen-react/dist`; the neutrality gate |

### 3.6 Findings beside the inventory

- **A second Inertia router is possible today.** `SHARED_MODULES` maps `@inertiajs/react` but not `@inertiajs/core` (`crates/halogen/src/plugin.rs:447-452`), and the host module's Vite config leaves `@inertiajs/core` bundled (`make_component.rs:190`). A host component that imports `router` from `@inertiajs/core` gets a router of its own, which neither sees the panel's visits nor sends through its queue. Core's specifiers in the import map close it, for every renderer.
- **The page names aren't typed,** so a page added to the server without a page in the renderer fails only when a user opens it (3.1).
- **The wire types are hand-written in TypeScript** (3.1), against the specification's "types derived from one source".

## 4. The ecosystem a second renderer builds on

| Need | React (v1) | Vue | Svelte |
|---|---|---|---|
| Inertia adapter | `@inertiajs/react` 3.11.0 | `@inertiajs/vue3` 3.11.0 | `@inertiajs/svelte` 3.11.0 |
| Primitives | `@ui-sdk/react` (P58) | `@ui-sdk/vue` 0.1.0-beta.24 | `@ui-sdk/svelte` 0.1.0-beta.24 |
| shadcn's styled components on that base | `--base ui-sdk`, `ui-sdk-nova` (shadcn 4.24) | None: shadcn-vue is on Reka UI and has no ui-sdk base | None: shadcn-svelte is on bits-ui; a ui-sdk base is requested (#2997) |
| Table | `@tanstack/react-table` 9 | `@tanstack/vue-table` 9.3.1 | `@tanstack/svelte-table` 9.3.2 |
| Rich editor | `@tiptap/react` 3 | `@tiptap/vue-3` 3.35.1 | `@tiptap/core` with Svelte, as TipTap documents |
| Icons | `lucide-react` (with `dynamic`) | `@lucide/vue` (per-icon modules, no `dynamic`) | `@lucide/svelte` (`./icons/*`, no `dynamic`) |
| Charts | Recharts through shadcn's `chart` (D18) | No Recharts; a Vue chart library, decided by that renderer | No Recharts; a Svelte chart library, decided by that renderer |
| Component tests | `@testing-library/react` | `@testing-library/vue` 8.1.0 | `@testing-library/svelte` 5.4.2 |

What follows for the contract:
- **Precision's components are written once per renderer.** The tokens, the preset, the fonts and the `data-halogen-*` hooks are shared through core; the class strings of each component live in its renderer, as shadcn's do in each port. A Vue or Svelte renderer ports the React renderer's vendored shadcn files onto `@ui-sdk/vue` or `@ui-sdk/svelte` by hand, until shadcn or its ports offer the base.
- **Icon loading is the renderer's.** React's renderer keeps `DynamicIcon`; a Vue or Svelte renderer loads the icon module by name with a dynamic `import()`, which Vite splits per icon. The list of names is lucide's, the same for all (3.1).
- **Charts stay schema-shaped.** The schema's chart is labels and datasets, which any chart library draws, so D18's Recharts is the React renderer's choice, not the contract.
- **Layout props are Inertia's.** The page components' `layout` property in the React renderer becomes Inertia 3's `setLayoutProps`, which all three adapters export.

How others split the same problem:
- **Inertia** itself is a framework-free core with an adapter per framework, and `@inertiajs/react` re-exports core's `router`. Halogen follows it: `@halogenhq/core` and one package per renderer.
- **Refine** keeps its logic in `@refinedev/core`, its shared UI types in `@refinedev/ui-types` and a shared suite in `@refinedev/ui-tests`, which each UI package binds to its own components. Halogen's conformance package follows the pattern, across frameworks rather than within React.
- **React-Admin** splits `ra-core` from `ra-ui-materialui`, within React.
- **Filament's `feat/inertia-pages`** carries one stub set and one mount helper per framework and asks the developer for `--react`, `--vue` or `--svelte` on each generator. Halogen keeps the stubs with the renderer and takes the choice from the panel's type, so a generator has no framework flag and can't write a component for a stack the panel doesn't use.
- **Filament's `JsField`** (5.x and 6.x) lets one custom field be written in any framework, as an ES module whose `mount(host, props)` returns `update` and `destroy`. Halogen keeps renderer components and adds a framework-free kind on standard Custom Elements, which section 7 covers.

## 5. The design

P63 implements it; D57 records it.

- **`@halogenhq/core`,** framework-free, with no dependency on any UI framework or framework adapter: the generated schema types and the generated prop types, `AnyComponent` and `isBuiltin`, the page names, the props that custom components receive, the expression evaluator and field-state resolver, value decoding, URLs, cache tags, the writes queue on `@inertiajs/core`'s router, remembered state, uploads, the translator and `MessageKey`, formatting, table layout and user storage, the registry, the Inertia config augmentation, and the Precision CSS (tokens, preset, fonts) with its contrast test.
- **A renderer is a pair:** an npm package that renders the schema on one framework, and a Rust crate that embeds its built bundle and its generator stubs and implements `halogen::Renderer`. In v1: `@halogenhq/react` and `halogen-react`. `halogen` names no framework.
- **`Panel::renderer::<R>()`,** required; a panel without one fails to boot, naming it, except a panel that serves no UI (P59's `without_ui`). The renderer selects the bundle served at `/vendor/halogen-{id}/`, the framework half of the import map, the theme's stylesheet and the generators' stubs.
- **`HalogenServiceProvider::<R>`** lets `halogen:install` write `.renderer::<R>()` and the generators use `R`'s stubs before a panel exists.
- **The plugin contract:** a schema-only plugin (resources, pages, navigation, schema render hooks) runs on any renderer. An asset module is typed by its target, one renderer or `CustomElements`; the panel loads its renderer's modules and every custom-element module; boot fails, naming the plugin and the component, when a component the plugin renders has neither a module for the panel's renderer nor a custom-element module. Components and pages register by loaders, custom icons as lucide icon nodes, so a module's registrations read the same on every renderer.
- **The theme contract:** Tailwind 4 with core's preset, Precision's tokens and the `data-halogen-*` hooks; a host theme targets only tokens and hooks, never `data-slot` or a renderer's class names.
- **Framework-free components:** a field, column, entry, widget, render hook or page written as a custom element, registered with `registerHalogenElement`, which every renderer hosts with properties in and a `halogen-change` event out, in its light DOM (section 7).
- **The conformance suite:** `@halogenhq/conformance` runs the schema corpus and its custom-element cases through a renderer's mount function with `@testing-library/dom` and axe; the demo's E2E scenarios are Playwright projects, one per renderer, with selectors by role, label and text only, per-project screenshot baselines and renderer-tagged scenarios for internals; `halogen::testing::assert_renderer_conforms::<R>()` checks the embedded bundle in Rust.
- **The gate:** `git grep` over the neutral crates and packages, oxlint's `no-restricted-imports` in core and conformance, and `npm ls` of the frameworks in the neutral workspaces, in `npm run check`.

## 6. What a future renderer package must implement

A Vue, Svelte or other renderer is complete when it has:

1. **An npm package** (`@halogenhq/vue`) that depends on `@halogenhq/core` and its framework's Inertia adapter, and:
   - starts the app with its adapter's `createInertiaApp`, resolving every `PageComponent` through a page map that `tsc` checks for completeness, and host pages through core's registry;
   - renders every built-in component, column, filter, entry, action, widget and render hook of the schema, and `UnknownComponent` for anything else (D2);
   - passes custom components the props that core types, and loads them through core's registry;
   - hosts custom elements: sets their props as properties, writes a field's value from `halogen-change`, and passes a page's `halogen-layout` to its layout;
   - builds into its crate's `dist/` with the fixed files (`app.js`, `app.css`, `fonts.css`), Vite's manifest, and an entry for each shared specifier, core's and its framework's, under `/vendor/halogen-{id}/`;
   - imports Tailwind 4 and core's CSS in its `app.css`, and renders the `data-halogen-*` hooks;
   - draws schema icons with its framework's lucide package at the release that `halogen-schema` lists, and registered icons from their icon nodes;
   - binds `@halogenhq/conformance` in its tests, and passes it.
2. **A Rust crate** (`halogen-vue`) whose type implements `halogen::Renderer`: its ID, path, npm package, stylesheet, embedded bundle, framework specifiers, file extension and stubs (custom field, column and entry, custom page, the extensions entry, the extensions' Vite config), and `const SCHEMA`; it passes `assert_renderer_conforms`.
3. **The demo under it:** a Playwright project and server for it, the demo's renderer components in its framework (the Redirects notice, a custom element, runs as it is), and every scenario passing with axe on every engine; its own screenshot baselines.

Nothing in `halogen`, `halogen-schema`, `halogen-macros`, core, the conformance package, the plugin trait, the generators' commands or the demo's scenarios changes.

## 7. Framework-free components

Filament 5.x and 6.x's `JsField` takes a custom field written in React, Vue, Svelte or plain JavaScript through one mount contract, so a plugin's field works whatever the frontend. Without such a kind, a plugin that supports several renderers ships one module per renderer. The maintainer asked for this readiness in v1 too, so P63 T63.6 adds a framework-free kind on the platform's own contract, Custom Elements:

- **Every framework renders them.** React 19 "adds full support for custom elements and passes all tests on Custom Elements Everywhere"; on the client, "props that match a property on the Custom Element instance will be assigned as properties" ([react.dev, React 19](https://react.dev/blog/2024/12/05/react-19)). Vue sets a custom element's props as DOM properties when the key is present, and its events are native `CustomEvent`s ([vuejs.org, Vue and Web Components](https://vuejs.org/guide/extras/web-components.html)).
- **Every framework produces them.** Vue's `defineCustomElement` returns "a custom element constructor that extends `HTMLElement`" (same page), and Svelte compiles a component to one with the `customElement` option ([svelte.dev, Custom elements](https://svelte.dev/docs/svelte/custom-elements)); plain classes and Lit need no framework at all.
- **Light DOM is possible in each.** Vue 3.5's `defineCustomElement(.., { shadowRoot: false })` ([vuejs.org, Custom Elements API](https://vuejs.org/api/custom-elements.html)) and Svelte's `shadow: "none"` (same Svelte page) render without a shadow root. Halogen needs that, since the panel's label and descriptions name the control by `id` (`for`, `aria-describedby`), which doesn't reach into a shadow root, and the host theme's utility classes, which don't cross a shadow root as Precision's inherited custom properties do, must style the element's content.
- **The contract stays small.** Properties in (the props that core types for each kind), a bubbling `halogen-change` event out for a field's value, `focusout` for blur, and `halogen-layout` for a page's title and breadcrumbs. The platform's `connectedCallback` and `disconnectedCallback` replace `JsField`'s `mount`, `update` and `destroy`.

The kind is a module target, `CustomElements`, beside the renderers, so the Rust side keeps one type per component kind, and the boot check, the conformance suite and the generators (`--element`) cover it as they cover a renderer's components. In the demo, the Redirects plugin's notice is one, so the whole plugin runs on any renderer.
