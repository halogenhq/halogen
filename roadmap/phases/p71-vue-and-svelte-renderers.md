# P71: The Vue and Svelte renderers

- **Status:** in progress. The maintainer resumed it on 2026-12-24. T71.1 is done, and T71.13 starts once React's renderer on the registry's components (D96, #1156) is on `main`.
- **Size:** React's renderer is 465 source files and 57,338 lines, with 147 test files. Each renderer writes them again in its own framework.
- **Source:** D57, D96, D18, D54, D60 and D66; `packages/react` at `2e96db3f4b`; the registries, packages and issues that this page links, read on 2026-12-24
- **Milestone:** M6
- **Depends on:** P63 (the renderer-neutral core) and D96's rewrite of React's renderer, which this phase ports.
- **Upstream:** nothing in Laravel. [The registries](#the-registries) lists what shadcn's ports have on UI SDK. None gates the phase.
- **Priority:** must-v1 (D60)
- **Goal:** a Vue or Svelte host gets the panel that a React host gets, whole, from the same backend and schema, in Rust, Go and PHP. The npm packages are `@halogenhq/vue` and `@halogenhq/svelte`.

**Binding rules (D57, D96).**
- **A renderer and nothing else.** The contract, the backends, the scenarios of the browser suite and the plugin contract don't change for a renderer. A part of them that turns out to know React is a fault of its own, fixed there in a commit of its own.
- **Whole or not at all.** Each renderer draws every page, component and render hook of the schema. No feature flag, no placeholder. The phase closes with both renderers done.
- **One panel.** The tokens, the hooks and the words come from core. A page looks and behaves the same under each renderer, and a difference is a fault of the port.
- **Each framework's idiom.** Vue has single-file components with `<script setup lang="ts">`, and Svelte has runes. State follows the framework and its Inertia adapter, never a port of React's hooks.
- **The registry's parts stay as written.** `components/ui/**` holds shadcn's components on UI SDK and nothing of Halogen's. Halogen's own components compose them, as React's do.

## Tasks

| Task | Scope | Owns | Status |
|---|---|---|---|
| T71.1 | **The ground.** The workspaces take any package under `packages/`, and `neutrality:check` keeps Vue and Svelte out of core and the conformance package. | `package.json`, `knip.jsonc` | done |
| T71.12 | **React on Chart.js.** | `packages/react/src/components/widgets` | superseded: #853 landed it, and D96 draws the charts with the registry's `chart` |
| T71.13 | **What both renderers would write twice, in core first.** See [the shared parts](#the-shared-parts-in-core). | `packages/core/src/**`, `packages/react/src/{lib,hooks,components}/**` | todo: after #1156 |
| T71.2 | **Vue: the app, the primitives, the shell and the pages.** The bindings of core's sessions, the custom-element host, icons by name, the registry's components, the layouts and each `PageComponent`, with `vue-tsc` over the page map. | `packages/vue/**` but the folders of T71.3 and T71.4 | todo: two drafts, [#852 and #855](#the-two-drafts) |
| T71.3 | **Vue: forms.** Every field and layout, the form's state, Precognition, remembered forms, uploads, repeaters, builders, the rich text and Markdown editors, and option forms. | `packages/vue/src/components/{fields,form,layouts,files}/**` | todo |
| T71.4 | **Vue: lists, records, actions, widgets and the assistant.** The table, board, calendar and phone rows, filters, entries, actions with their modals, widgets and charts, relation managers, activity, discussions, the assistant and its screens. | `packages/vue/src/components/{table,columns,filters,entries,actions,widgets,relation-managers,activity,discussions,assistant,screens}/**` | todo |
| T71.5 | **Svelte: the app, the primitives, the shell and the pages,** as T71.2, with `svelte-check` over the page map. | `packages/svelte/**` but the folders of T71.6 and T71.7 | todo |
| T71.6 | **Svelte: forms,** as T71.3. | `packages/svelte/src/components/{fields,form,layouts,files}/**` | todo |
| T71.7 | **Svelte: lists, records, actions, widgets and the assistant,** as T71.4. | `packages/svelte/src/components/{table,columns,filters,entries,actions,widgets,relation-managers,activity,discussions,assistant,screens}/**` | todo |
| T71.8 | **The packages of the backends.** See [the packages](#the-packages). Go's and PHP's are part of P70 T70.54 and P78 T78.55, and land with Rust's. | `rust/halogen-{vue,svelte}/**`, `go/{vue,svelte}/**`, `php/{vue,svelte}/**`, `scripts/copies.json`, `.craft.yml`, `.github/workflows/**` | todo |
| T71.9 | **The conformance suite under each renderer.** See [what holds each renderer](#what-holds-each-renderer). | `packages/{vue,svelte}/preview/**`, `packages/{vue,svelte}/src/**/*.test.ts` | todo |
| T71.10 | **The Forge and the browser suite under each renderer.** See [what holds each renderer](#what-holds-each-renderer). | the three Forges' choice of a renderer, `rust/examples/demo/resources/js/halogen/**`, `conformance/browser/{playwright.config,forge}.ts`, `.github/workflows/browser.yml` | todo |
| T71.11 | **Docs, samples and skills.** `packages/{vue,svelte}/samples` beside React's, which gives each page its tab with no change to the page; the install page's renderer step; `docs/shared/renderer-contract.md`; the `halogen-frontend` and `halogen-components` skills; AGENTS.md's layout. | `packages/{vue,svelte}/samples/**`, `docs/**`, `.agents/skills/**`, AGENTS.md | todo |

## What is ported

A file keeps its path and name, with the framework's extension: `pages/Resources/Index.tsx` is `Index.vue` and `Index.svelte`. A file of the registry with several components becomes a folder of one file each with an `index.ts`, as both ports of shadcn lay them out. `hooks/` become composables in Vue's `lib/use-*.ts`, and rune modules in Svelte's `lib/*.svelte.ts`.

| Area of `packages/react/src` | Files | Lines | Task |
|---|---|---|---|
| Entries, `lib`, `hooks`, `types` | 77 | 3,230 | T71.2, T71.5 |
| `pages`, `layouts`, `components/shell`, `multi-factor`, `ai-access` | 42 | 6,182 | T71.2, T71.5 |
| `components/ui`, `components/patterns` | 84 | 8,696 | T71.2, T71.5 |
| The files at the top of `components` | 46 | 4,097 | T71.2, T71.5 |
| `components/fields`, `form`, `layouts`, `files` | 78 | 14,319 | T71.3, T71.6 |
| `components/table`, `columns`, `filters`, `entries` | 88 | 12,900 | T71.4, T71.7 |
| `components/actions`, `widgets`, `relation-managers`, `activity`, `discussions` | 37 | 6,072 | T71.4, T71.7 |
| `components/assistant`, `screens` | 13 | 1,842 | T71.4, T71.7 |

What each stands on, with the newest release that is a week old on 2026-12-24 (D76). T71.13 reads them again.

| Need | React | Vue | Svelte |
|---|---|---|---|
| Framework | `react` 19 | `vue` 3.5.47 | `svelte` 5.61.1 |
| Inertia | `@inertiajs/react` 3.11 | `@inertiajs/vue3` 3.12.0 | `@inertiajs/svelte` 3.12.0 |
| UI SDK, at React's pin | `@ui-sdk/react` 0.1.0-beta.25 | `@ui-sdk/vue` 0.1.0-beta.25 | `@ui-sdk/svelte` 0.1.0-beta.25 |
| Table | `@tanstack/react-table` 9.3.1 | `@tanstack/vue-table` 9.3.1 | `@tanstack/svelte-table` 9.3.2 |
| Rich text | `@tiptap/react` 3.35 | `@tiptap/vue-3` 3.35.2 | `@tiptap/core` 3.35.2, as TipTap documents for Svelte |
| Calendar | `@fullcalendar/react` 7 | `@fullcalendar/vue3` 7.2.0 | no package: `fullcalendar` 7.2.0, its plain JavaScript one |
| Charts | `recharts` 3 | `@unovis/vue` 1.8.1 | `layerchart` 2.17.0 |
| Icons, at the version of `lucide-static` | `lucide-react` 1.89.0 | `@lucide/vue` 1.89.0 | `@lucide/svelte` 1.89.0 |
| Type check | `tsc` | `vue-tsc` 3.4.3 | `svelte-check` 4.8.1 |
| Component tests | `@testing-library/react` | `@testing-library/vue` 8.1.0 | `@testing-library/svelte` 5.4.2 |

CodeMirror, Yjs and DOMPurify have no framework, and each renderer uses them as React does.

## The registries

UI SDK has the same parts for the three frameworks: `@ui-sdk/vue` and `@ui-sdk/svelte` 0.1.0-beta.26 export every subpath that `@ui-sdk/react` does. The registries on top of it differ.

| Registry | Its base | On UI SDK | Missing of the 53 files that React's renderer has |
|---|---|---|---|
| shadcn/ui | UI SDK among others ([#12942](https://github.com/shadcn-ui/ui/pull/12942)) | yes, `ui-sdk-nova` | none |
| shadcn-vue 2.9.0 | Reka UI, with Vase UI open in [#2029](https://github.com/unovue/shadcn-vue/pull/2029) | no. [#2050](https://github.com/unovue/shadcn-vue/issues/2050) asks for it, and no pull request has it | `toast`. It ships `sonner` |
| shadcn-svelte 1.8.2 | Bits UI | not released. [#2997](https://github.com/huntabyte/shadcn-svelte/issues/2997) asks for it, and the draft [#2999](https://github.com/huntabyte/shadcn-svelte/pull/2999) has 64 components | `combobox` and `toast`. The draft has all 53 |

- **Halogen ports shadcn's own `ui-sdk-nova` files** to each framework, with their classes, slots and part names unchanged. Taking a port on Reka UI or Bits UI would put a second library of behaviours in the panel, which D54 rules out.
- **The registry replaces the port** when it ships the base: the CLI writes the files, and Halogen's copies go. #2999 is in conflict with its base and waits on another pull request, so T71.5 reads it as a reference and installs nothing from a fork.
- **The chat's scroller** stands on `@shadcn/react`, which has no Vue or Svelte package. shadcn-vue holds the behaviour in its own `message-scroller` files. shadcn-svelte publishes `@shadcn-svelte/primitives` 0.0.1.
- **Charts (D18).** shadcn-vue's `chart` is on Unovis and shadcn-svelte's on LayerChart. LayerChart draws every type of the schema. Unovis draws all but the radar: its `CircularBar` is the polar area. T71.4 draws the radar as SVG in the registry's `ChartContainer`, over points that core computes.

## The shared parts in core

Core has the logic already: the form's and the list's sessions, actions, optimistic writes, presence, realtime, navigation, formatting and the assistant's stream. T71.13 moves what React's renderer still holds and a second renderer would copy, each with its test, and React imports it from core.

- **Files with no framework in them:** `lib/modal-width.ts`, `lib/focus-first-empty.ts`, `lib/part-load-error.ts` and `components/relation-managers/manager-prop.ts`.
- **A chart's shape:** the rows, series and axes that `widgets/chart-drawing.tsx` derives from the schema's chart, and the points of a radar.
- **The logic inside the largest components:** what `form-renderer`, `data-table`, `data-table-grid`, `data-table-calendar` and the rich editor decide without drawing. Each is read before Vue ports it. A function that takes data and returns data moves, and markup stays.
- **Classes that depend on data** are a function of core, as `avatarClass` and `colorClass` are. A static class stays with its component, and each port copies it.

What stays with a renderer: the primitives, the markup, focus inside a component, the framework's contexts and the names of its chunks.

## The two drafts

Both were written on 2026-12-19, before D96, and #855 stands on #852. Neither is merged as it is. T71.2 takes them onto a fresh branch from `main`.

| Draft | Serves | Goes |
|---|---|---|
| [#852](https://github.com/halogenhq/halogen/pull/852), `feat/vue-app` | The package's setup: `tsconfig` with strict templates, oxlint over the scripts and ESLint over the templates. The bindings in `src/lib`: of 43 files, 25 port a React file that hasn't changed since, and the other 18 take its changes. `host-element`, `toaster` and `unknown-component` as they are, `host-component`, `icon` and `notification-actions` with React's changes | Its move of `modalWidth` and `managerProp` into core, which T71.13 does. Its version pins |
| [#855](https://github.com/halogenhq/halogen/pull/855), `feat/vue-primitives` | Its 34 primitives with #852's two: of the registry's files behind them, only `field`, `input-group` and `toggle-group` have changed since, by two lines each. The `#render` slot in place of React's `render`, and the way that a required `value` is passed on | The parts that it left out as unused return, since a file is the registry's whole. The 16 files that React gained since are missing, `chart` too |

The 16 files: `attachment`, `bubble`, `code-block`, `empty`, `hover-card`, `input-otp`, `item`, `marker`, `message`, `message-scroller`, `pagination`, `progress`, `scroll-area`, `slider`, `spinner` and `trace`.

Two points of the drafts to check again in T71.2 and T71.5: whether `vue-tsc` runs on TypeScript 7, which the other packages use, where #852 pinned 6; and which lint finds a bare text in a Svelte template, since `eslint-plugin-svelte` had no rule for it.

## The packages

- **Rust:** `halogen-vue` and `halogen-svelte`, laid out as `halogen-react`: one type that implements `Renderer`, the bundle, the server bundle behind `ssr`, the shared modules and the stubs. The host writes `.renderer::<Vue>()`.
- **Go:** `halogenhq.dev/halogen/vue` and `/svelte`, whose `New()` declares a `RendererBundle`. `RendererBundle.Serve` serves it.
- **PHP:** `Halogen\Vue\Vue` and `Halogen\Svelte\Svelte` in `php/vue` and `php/svelte`, beside `Halogen\React\React`.
- **Stubs:** a field, a column, an entry, a custom page, the asset module's Vite configuration and the theme, in the framework's own form. The stubs of custom elements are one set for every renderer.
- **Copies and releases:** entries in `scripts/copies.json`, a `build:lib` in `release.yml`, and the packages' dependencies on each other in `.craft.yml`, which names React's.
- **A package reaches `main` when it is whole,** since a release publishes every package under `packages/`.

## What holds each renderer

**The conformance suite (T71.9).** `@halogenhq/conformance` gives the scenes, and a renderer gives `mount(scene, container)`. React's is `preview/scene.tsx`, which the docs' previews use too, so each renderer has its own `preview/`.

| Suite | Holds |
|---|---|
| `runCorpus` | Every file of the frozen corpus draws with no unknown component and no missing icon |
| `runElements` | Custom elements get their properties, and `halogen-change` and `halogen-layout` reach the panel |
| `runList`, `runActions` | What a list asks the server for, what a selection runs on, and how an action runs from its trigger, its modal and a link |
| `runPluginElements` | A plugin's elements, in the plugin's own tests |

Beside them, `assert_renderer_conforms`, `AssertRendererConforms` and `assertRendererConforms()` hold the bundle in each language: its files, its schema version, its shared modules and its stubs. React's 147 test files are ported where they test the renderer. One that tests core's logic goes to core.

**The browser suite (T71.10).** Its 99 specs find controls by role, label and text, so they run as they are.

- **The list `renderers`** of `playwright.config.ts` gains `vue` and `svelte`. Each entry has its own Forge, port and projects. No Forge reads which renderer to use, so each takes one from `FORGE_RENDERER`, React by default, and the config sets it.
- **`@react`** marks four scenarios of the host's own React components. The Forge's `location`, `map-picker` and `next-meetup` are written in Vue and Svelte too, and the tag goes where a scenario passes under each.
- **Axe** runs in the same scenarios, which closes P36 T36.12.
- **What CI runs:** `browser.yml` has a matrix of renderers. A pull request that changes what the browser gets runs them against the Rust Forge, and the night runs each renderer against each language's Forge, with WebKit (D97).
- **By eye:** the pages of #1156's shots, at 1440, 1024 and 390 in light and dark, beside React's. No screenshot gates CI (D88).

## Waves

Each wave ends on a green CI. Vue is first, since it settles how a primitive, a context and a slot are ported, and Svelte follows its map.

| Wave | Tasks | Ends when |
|---|---|---|
| V0 | T71.13 | React's suites pass with the parts in core, and the versions above are read again |
| V1 | T71.2 | The login, the dashboard's frame and an empty page draw in The Forge, on the server too |
| V2 | T71.3 and T71.4, side by side | `runCorpus`, `runElements`, `runList` and `runActions` pass for Vue |
| V3 | T71.8, T71.9 and T71.10 for Vue, in the three languages | The browser suite passes under Vue against each Forge, and the package goes to `main` |
| V4 | T71.5 | As V1 |
| V5 | T71.6 and T71.7, side by side | As V2 |
| V6 | T71.8, T71.9 and T71.10 for Svelte | As V3 |
| V7 | T71.11, with P70 T70.55 | Each page with a frontend sample has its three tabs, and the skills describe three renderers |

A change of React's renderer that lands during V1 to V6 is listed in the port's pull request and ported before its wave ends.

## Acceptance

- `npm run check`, `types:check`, `test` and `build` pass at the root with the three renderers.
- The conformance suite passes under each renderer, and the bundle's assertion in each language.
- The browser suite passes under each renderer against the three Forges, with axe.
- A host on Vue or Svelte installs Halogen in each language with no Node step, and `make:halogen-component` writes a component of its framework.
- The phase changes nothing in `rust/halogen`, the Go module outside `go/vue` and `go/svelte`, `php/src`, `contract` or the scenarios, but for the faults of the first rule.
