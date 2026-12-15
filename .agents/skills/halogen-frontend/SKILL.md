---
name: halogen-frontend
description: Develop Halogen's framework-free core, React renderer, conformance binding and docs preview frame. Covers package boundaries, types generated from the contract, the catalog, registry and elements, Inertia requests, the session lock's retry, optimistic writes, forms, lists, navigation, widgets, notifications, UI SDK (with the ui-sdk skill that @ui-sdk/core ships) and TanStack Table (with its table-state skill), tokens, themes, accessibility, CSP, localization, builds, budgets, tests and upgrades. Use for packages/, the root npm workspace, and the bundle's and the catalog's copies in rust/halogen-react/dist, go/react/dist, rust/halogen/resources/lang/en.json and go/lang/en.json.
---

# Developing Halogen's frontend

Start with the part of the panel that needs the change. D57 gives each package a job.

- Put wire types, rules, stores, the registry and custom-element contracts in `packages/core` (`@halogenhq/core`). Core also owns colours, page cards, UI SDK primitives, tokens, pattern CSS and the English catalog.
- Draw pages, layouts and components in `packages/react` (`@halogenhq/react`). Keep hooks and framework bindings thin.
- Bind each renderer to the framework-free corpus and element suites in `packages/conformance`.

The renderer writes the panel to `packages/react/dist/panel`. Each backend embeds the bundle and core's catalog. Keep local copies while verifying the change. CI commits the [build output](#build-output-and-ci).

Read `halogen-components` for work across layers and `testing-halogen` for verification. Use `writing-laravel-rust-packages` and `writing-halogen-go-packages` for the renderer contract, assets, import maps and props on each backend. Use `inertia-frontend` for a host's `resources/js`. Follow `writing-halogen-docs` for preview samples and alt text. This skill covers how the frame draws them and talks to the website.

Use the dependency skills that the root `prepare` links into `.agents/skills` under the installation rules in `AGENTS.md`.

- Load `ui-sdk` from `@ui-sdk/core` before changing an interactive control, primitive or keyboard behavior in either package. Read it for suspected defects too. See [UI SDK, the documented way](#ui-sdk-the-documented-way).
- Load `table-state` from `@tanstack/react-table` before changing how `DataTable` controls, reads or subscribes to Table state. See [Lists and tables](#lists-and-tables).

## Work from the checkout's contracts

The private npm workspace has one lockfile. It covers `packages/*`, `rust/examples/demo`, the Redirects plugin in `rust/examples/demo/plugins/redirects` and `conformance/browser`. The Forge uses workspace packages and path crates. Use Node 24 from `.node-version`. Running `npm ci` at the root links the skills through `prepare`. CI checks `skills-lock.json`.

Read the implementation and primary references before choosing an API. Check a dependency's version at its registry before `npm install <pkg> --workspace <name>`. Use documented imports, cache controls and build options.

Build before checking. The renderer checks the contents of `packages/react/dist/panel`. At the root, `npm run check` needs no Cargo tool. It runs these steps in order.

1. `neutrality:check` enforces the framework boundary.
2. Knip uses `knip.jsonc` to find unused npm code. It skips The Forge, Redirects and the browser suite. For unused crate dependencies see `cargo machete` in `rust/` and `testing-halogen`.
3. `props:check` regenerates component props from the demo, Redirects and Shop `.schema.json` files and fails on a difference.
4. Each workspace runs its `check`. The browser suite runs oxlint alone.

The root `types:check`, `test` and `build` use `--workspaces --if-present`. Select a package with `--workspace @halogenhq/react` or its counterpart. Run `npx oxfmt` from that package to pick up its `.oxfmtrc.json`. Vite and Vitest in the renderer resolve core with `@halogenhq/source`. They see edits even if the library build is stale.

For a demo session, set `APP_DEBUG=true` in `rust/examples/demo/.env`. Run `npm run watch --workspace @halogenhq/react` to build into `rust/halogen-react/dist`. While that directory exists, debug mode reads `halogen_react::React::DIST` from disk. Reload to see changes without rebuilding Rust. The theme at `public/build/halogen/theme.css` replaces `app.css`. After renderer or demo class changes, run `npm --prefix rust/examples/demo run build:theme`. For the demo components use `npm --prefix rust/examples/demo run build:halogen`. Keep the files through the tests and restore them before committing.

## Keep the framework boundary enforceable

Keep framework, adapter and framework-library names out of neutral code, comments, tests, stubs and data. This covers the contract, conformance outside the browser suite, core, the conformance package, `halogen`, `halogen-schema`, `halogen-macros` and Go outside `go/react` and `go/examples`. React belongs in `packages/react`, `rust/halogen-react` and `go/react`.

The neutrality check uses whole words and ignores case. Its `git grep` pattern is `react|tsx|jsx|vue|svelte`. For `halogen` it scans `src`, `tests`, `resources/views`, `resources/lang` and `Cargo.toml`. Go's README and the two neutral packages' oxlint configurations are exempt. Those configurations restrict imports, including framework icons, charts, editors and adapters. Only the core packages of Inertia, UI SDK and Table fit here. `npm ls` must find no React, React DOM, Vue or Svelte in either neutral package.

| Concern | Owner |
|---|---|
| Schema, page props, shared props, paginators, flash, query string, uploads and broadcasts | The contract, `contract/v1`, which json2ts writes into core's `contract.gen.ts` |
| A host's or plugin's component props | The `<name>.schema.json` beside the component, which the generators write and json2ts types |
| Every text a renderer shows | Core's catalog, `packages/core/lang/en.json` (D17) |
| Conditions, values, queries, patches, requests, formatting, storage, image and file rules | Core, with framework-free dependencies and tests |
| Keyboard or pointer behavior built from UI SDK blocks when no suitable component exists | A core `definePrimitive` over `@ui-sdk/core`, drawn by the renderer |
| Drawing, hooks, adapters and framework icons, charts, editors and tables | The React renderer |
| A shared store | Core's rules and a thin renderer binding |

Move dependencies with the behavior they support. Import straight from core. Remove redundant bindings and aliases. Avoid forwarding another package's exports. The main entry loads with the shell. Give rules used by a single lazy consumer a suitable core entry. If none fits and the code only serves that chunk, keep it beside the renderer component.

## Core modules and exports

Read `packages/core/src/index.ts` for the exact exports of `@halogenhq/core`. A module may export helpers that only its siblings use.

| Source under `packages/core/src` | Responsibility |
|---|---|
| `contract.gen.ts`, `version.ts` | Generated schema, `PageComponent`, page and shared props, paginators, flash and broadcast payloads. Contract constants type `VERSION` and `LUCIDE_VERSION`. |
| `types.ts`, `realtime.ts` | `LayoutProps` and Inertia's `sharedPageProps`, `flashDataType` and `layoutProps` augmentation. Use `SharedProps & PageProps` because the generated interface lacks an index signature. Check event names against `BroadcastEvent`. |
| `components.ts`, `custom.ts`, `elements.ts` | Narrow `Component` with `isBuiltin`, `isLayout` and `isPresented`. Use `placement` for grids and `unreachable` to finish exhaustive switches. `shownComponents` and `shownFields` select what the operation shows. Host props and element interfaces include `HALOGEN_CHANGE` and `HALOGEN_LAYOUT`. |
| `form-values.ts`, `form-patches.ts`, `form-merge.ts`, `form-session.ts` | Decode and derive values, resolve patches, merge edits and coordinate validation, uploads and submission. See [Forms, entries and repeated values](#forms-entries-and-repeated-values). |
| `field-text.ts`, `expr.ts`, `mask.ts` | Required marks, code-point counts, blur validation, `descriptionId`, `hintId`, `errorId` and `hasError`. Expressions determine field state. Masks handle input formats. |
| `table-layout.ts`, `record.ts` | Order, visibility, pins, widths and density. Record keys, URLs and breadcrumbs. `recordTitle` reads `$title` and `cellState` reads `$cells`. |
| `i18n.ts`, `format.ts`, `color-map.ts` | Translator, CLDR and `MessageKey` from `lang/en.json`. Panel dates and numbers. `COLOR_CLASSES` and `colorClass`. |
| `writes.ts`, `errors.ts`, `undo.ts` | Request ordering, session lock retries, record patches and failures. Error descriptions, `refusalToast`, `refusedWriteToasts` and 410 responses. Undo URLs and cleanup. |
| `navigation.ts`, `slow-visits.ts`, `toast.ts`, `user-storage.ts`, `remember.ts` | Placement, active groups, skeleton timing, toaster mounting, translation, placement and drawer access. Scoped persistence and drafts. |
| `cache-tags.ts`, `csp.ts`, `derive.ts`, `login.ts`, `member.ts`, `prose.ts`, `url.ts`, `width.ts` | Shell rules and common utilities. |

Import navigation, writes, undo, colours and slow visits from the main entry. Import the following entries with their consumers.

- Use `./registry` for host components, pages, elements, icons and editor extensions.
- Use `./upload` for targets, queue and stored names. `./image` prepares images through UI SDK. `./rich-content` handles mention searches, block forms, previews and attached-image Markdown.
- `./chart` handles labels, empty and partial buckets, comparisons and `CHART_LABELS_HOOK`. `./import` reads headers and maps columns.
- `./sortable` combines `createReorder` with announcements. `./stepper` groups wizard steps under one roving stop. Unreachable steps carry `aria-disabled`. `./rows` combines `createRovingFocus` and `createFocusRecovery` with record keys. `ROW_KEYS` supplies the shortcut sheet.
- `./table` gathers `table-*.ts` and `saved-views.ts`. Use it for `RECORD_PROPS`, visit parameters, embedded namespaces, sort, group joins, search debounce, pagination, totals, announcements, summaries, ranges, exclusions, lazy loading and saved view URLs. It exports `rowTarget` and `RowTarget` from `record.ts`. It also exports `isEditableColumn` and `isCustomColumn` from `table-columns.ts`, where `isLazyColumn` lives.
- `./filters` handles placement, applying filters, options, summaries, chips and trashed states. `./date-filter` supplies range presets and endpoints. `./query-builder` encodes rules and Or groups and defines operators, inverses, limits and value types.
- `./heading` supplies `withHeading`. `./record-modal` supplies `RECORD_MODAL`, `RECORD_MODAL_VISIT` and URLs with `?create=1` or `?edit=<key>`. `./page-cards` separates standalone cards from groups of intervening components.
- `./tenant-menu` enables search at ten tenants. `./number-input` parses and formats by locale and preserves large integers exactly.
- `./discussions` handles threads, mentions and unread state. `./collaboration` synchronizes field documents.
- `./lang/en.json` supplies the catalog both backends embed. `./tokens.css`, `./preset.css` and `./fonts.css` supply variables, Tailwind utilities, patterns and Fontsource faces. A plugin imports `./plugin.css` for utilities and patterns in the `components` layer without preflight or token values.

For each JavaScript entry, declare an `exports` key with `@halogenhq/source`, add a `vite.lib.config.ts` input and describe the entry in the index. Vite and unplugin-dts build the library. Ship the catalog used by the `MessageKey` declarations. Core peers on Inertia's core. Its dependencies include `laravel-precognition`, framework-free UI SDK, fonts, CSS and collaboration packages. Code that processes Markdown or prose in core brings its runtime dependencies with it, including `marked` and `dompurify` where used.

Change the wire in `contract/v1` under the contract README's rules. In the same commit update Rust and Go types and both copies in `rust/halogen-schema/contract/v1` and `go/schema/contract/v1`, and run `(cd go && go generate ./schema)` for Go's icon constants. Generate `contract.gen.ts` with `npm run contract:types --workspace @halogenhq/core`. Core runs json2ts again during `check` and rejects drift. Never hand-edit the output. A definition's `title` supplies its type name. Open object values read as `unknown` and tuples have fixed length. Rust's `halogen-schema/tests/contract.rs` and Go's `schema` suite validate and round-trip corpus and presence cases. Page assertions reject extra props. Run core's Vitest suites independently and with `--sequence.shuffle`. They need no framework resolution.

Scope browser state with `userStorageKey(name, owner, path)`. Derive the owner from `auth.user` and the tenant URL. Lists, searches, columns, dashboards, polling and discussions use keys such as `halogen:list:7:/admin/posts` or `halogen:list:7@https://example.com/admin/forge:/admin/posts`. Recent records carry `storageOwnerKey`. Logout calls `forgetUserStorage` and preserves preferences such as `halogen:single-key-shortcuts`. Handle refused storage in private windows.

## Host registry and elements

Register asset modules without framework imports. The import map gives all modules the same core registry.

| Registration | What the loader supplies |
|---|---|
| `registerHalogenComponent(name, () => import('./map-picker'))` | A field, column, entry, widget or render hook |
| `registerHalogenPage(name, load)` | A page |
| `registerHalogenElement(name, tag, load)` | A module defining a lowercase custom tag with a hyphen outside the `halogen-` prefix |
| `registerHalogenIcon(name, iconNode)` | Lucide `[tag, attributes][]` nodes for `Icon::custom` |
| `registerHalogenEditorExtensions(name, load)` | Default-exported TipTap extensions for `RichEditorPlugin::NAME`, sharing `runtime/tiptap-core.js` |

An editor loads each combination of plugins once. Log a failing plugin and keep the editor usable. Components, pages and elements share duplicate checks. Reserve built-in names for components and `Halogen/` for pages. Apply both restrictions to elements. Icons and editor extensions each check duplicates separately.

Read registrations through `registered*`. `loadAssetModules` imports each URL once and remembers failures. Use `describeMissing(t, name, urls, isBroken)` to distinguish a broken registration module, failed component code, an unknown name and a panel without modules. A missing host page uses the error page within the persistent layout.

In `lib/registry.ts`, `loadHostComponent(name)` starts a registered loader once. It returns the cached promise or `undefined` for an unknown name. A rejection logs the error, records failure and settles the promise so page resolution can finish. The first `hostComponent(name, broken)` lookup chooses the loaded component, the failure component or one `React.lazy` over the pending promise. Retain that choice by name to preserve state. `HostComponent` passes `UnknownComponent` with `isBroken` for failures.

Even a resolved promise suspends on the first lazy render. Lazy has no preload. When a component must appear with the page, await `loadHostComponent` before looking it up. See [Pages and persistent shell](#pages-and-persistent-shell) for immediate hooks.

Core's `defineHalogenElement(name)` caches its promise and loads the definition once. It checks `customElements.get(tag)` and resolves to the tag or `undefined`. Log failures and missing definitions. `whenDefined` could wait forever. `HostElement` draws a defined tag in the first commit when it has no `onLayout` callback. Otherwise it suspends on the definition promise. A page with `onLayout` suspends once so the layout can receive the connection event after mounting. Failures show `UnknownComponent`.

Implement `elements.ts` in every renderer. Set properties before connection and on each render. Setters redraw the values. Map field `id` to `controlId`, page `title` to `pageTitle` and `ariaDescribedBy` to `describedBy`. Fields bubble `halogen-change` with the value in `detail` and use native `focusout` for blur. Pages emit `halogen-layout` with title and breadcrumbs. The renderer draws server header actions and custom field labels, help and errors. Use light DOM for external labels and theme utilities. Mount on connection and unmount on disconnection. React 19 delivers properties to `HostElement` with `onhalogen-change` and `onBlur` for events.

## Renderer sources and installed tooling

Read the manifests and `skills-lock.json` for the checkout's versions. The renderer uses React 19, Inertia 3, Vite 8 with Rolldown and Tailwind 4 with `@tailwindcss/vite`. `components.json` selects `ui-sdk-nova` with shadcn CLI `4.24.1` and base `ui-sdk`. Pin UI SDK core and React to `0.1.0-beta.25`. Keep the exact core pins identical across both packages (D54). TanStack React Table is pinned to `9.3.1`.

Match `lucide-react` to the schema. Use Recharts with shadcn (D18), TipTap 3 with the declared extensions, `marked` with `dompurify`, and CodeMirror 6 with JSON and Lezer highlighting. Serve Inter and JetBrains Mono locally. Verification uses Vitest, jsdom, Testing Library, user-event, axe-core and size-limit.

Use the supplied UI SDK base, components and blocks. Avoid parallel headless, toast, command or shortcut libraries and compatibility wrappers. Record gaps in the owning phase, correct stale specs and prepare upstream reports for the maintainer. Table must share its store instance. Keep `@tanstack/react-store` and `@tanstack/store` out of direct dependencies. Leave React Compiler off. Consult Table issue #6677 and the installed guidance before reconsidering it.

| Source | Responsibility |
|---|---|
| `src/app.tsx` | `createInertiaApp` with `http: retryingLockedSession(xhrHttpClient)`, page and layout resolution, asset modules, immediate hook definitions and code, host and missing pages, nonce, language, direction, flash, errors and lazy toaster. No provider or CSS import. |
| `src/index.ts`, `src/css/app.css` | The host API and the exported stylesheet |
| `src/pages/**` | The PascalCase PageComponent files: Dashboard and Error, the Auth pages, Resources' Index, Create, Edit, View and Related, Pages/Show, Activity/Index and OAuth/Authorize |
| `src/layouts/**` | The persistent application shell and the auth layout |
| `src/components/fields`, `layouts`, `entries`, `widgets` | Controls, editors, uploads and image editing, layout dispatch, values, charts, stats, tables and dashboard filters |
| `src/components/actions`, `columns`, `filters` | Action triggers, runners and modals, cell dispatch, editing and writes, and filter compositions |
| `src/components/form-*`, `table/`, `relation-managers` | Form dispatch and chunks, table composition and rows, bulk actions, reorder, lazy expansion, relation forms and simple-resource forms |
| `src/components/patterns`, `ui` | Shared compositions and the unedited registry output |
| Other components | Loading-counted Suspense, renderers, host components, elements and hooks, navigation, toasts and the drawer, action progress, the palette, the shortcut sheet, import and export dialogs, the record modal, network status, impersonation, presence and visibility loaders |
| `src/hooks` | Form binding, breakpoints, list queries, scrolling, record modals, row navigation, live records, sidebar and keyboard bindings |
| `src/lib` | Class merging, i18n, toast, writes, optimistic rows, registry loading, page map, table features, modal width, clipboard, passkeys, realtime and shared code highlighting |
| `src/types/index.ts` | Core's `LayoutProps` with framework action nodes |
| `src/corpus.test.tsx`, `src/previews.test.tsx` | Conformance, committed scenes, toast sizing and loading, frame rest detection |
| `preview/scene.tsx`, `preview/main.tsx`, `preview/rest.ts`, `preview/index.html` | The shared scene binding, the standalone docs frame, its protocol and `atRest` |

Add a loader to `lib/pages.ts` for each `PageComponent` variant. It satisfies `PageMap`, a `Record<PageComponent, ...>`. `pages.test-d.ts` proves that a missing loader fails tsc. Registry pages and elements get `PageHeaderActions`. Pages and layouts use default exports. Components, hooks and lib files use kebab-case names and named exports. Put `use-*` hooks in `hooks/` or their component folder. Knip checks files, exports and dependencies. Registry primitive exports are exempt.

Outside `components/ui`, import `cn` from `@/lib/cn`. This `createCn` from `cn/config` registers preset type roles in tailwind-merge's `font-size` group. The default merge treats `text-small` and `text-count` as colours and drops them before a colour. Registry primitives keep their own `cn`, so check roles passed through `className`. Oxlint rejects `import { cn } from 'cn'` elsewhere. `lib/cn.test.ts` reads core's `preset.css`. Register each added role in `lib/cn.ts`. Avoid `clsx`.

Split files around six hundred lines by concern. Static siblings share their importer's loading path. Keep static imports out of the eager path to a lazy module. Rolldown warns about `INEFFECTIVE_DYNAMIC_IMPORT` when the two mix. Use `@/components/suspense` in extracted files too.

Use `MAX_WIDTHS` for pages and `lib/modal-width.ts` for dialogs and sheets from `sm`. Confirmations and slide-overs default to `md`. Content, field and footer-action dialogs default to `2xl`.

Size content by container. Forms, infolists, lists (`@container/list`), cards and widget grids establish containers. `ResponsiveCount`, `ResponsiveColumnSpan` and `ResponsiveOrder` take `default` and sizes from `xs` (20rem) through `7xl` (80rem). `fields/grid.tsx` uses inherited properties for columns, span, start, order and choices. Write complete classes such as `@3xl:grid-cols-(--grid-columns-3xl)`.

Use `useIsBelow(ScreenSize)` for window decisions from the first render. Mobile cards and responsive sheets use `sm`. Navigation uses the shell's configured breakpoint. In `hooks/use-breakpoint.ts` a module-level map keeps one `MediaQueryList` per breakpoint. Until theme CSS defines `--breakpoint-*`, the hook caches nothing and the snapshot returns false. Once defined, the hook reads the width once, subscribes to changes and reads `.matches` for each snapshot.

## UI SDK, the documented way

Read the installed `ui-sdk` skill at `.agents/skills/ui-sdk`, linked to `node_modules/@ui-sdk/core/skills/ui-sdk`. Start with local documentation before GitHub or ui-sdk.dev.

1. Open `node_modules/@ui-sdk/react/docs/llms.txt`. Read the component's Composition, API, state attributes and reasons. Check the relevant topics on composition, events, styling, popups, forms, lists, controllers and rendering. Shortcuts and async options have hook guides. Search `docs/core.md` by heading for primitives. ToggleGroup uses `toggle.md`, RadioGroup `radio.md`, DropdownMenu `menu.md` and OTP `otp-input.md`. If declarations and docs leave a gap, use the temporary Vitest probe in `references/create-component.md` and report the gap. Avoid inferring beta APIs from `dist/*.js`.
2. Look up the behavior in `references/build-interface.md`. Use Trigger Menu for mentions and File Input for drops, pastes and picking. Use Password Input, Progress, Toolbar, Tabs and their panels where appropriate. Give a specific reason for any hand-written listbox, menu, dialog, tablist, switch, slider, radiogroup, toolbar, tree, focus movement, live region or measured popup. See `roadmap/research/ui-sdk-conformance-2026-12-10.md`. Number fields use a spinbutton over `./number-input` to preserve unreadable input for server validation and exact large integers. UI SDK's Number Input holds numbers and reverts, clamps and snaps on commit. Track the requirements in P58's Gaps.
3. For missing behavior, specify the WAI-ARIA pattern. Read `references/create-component.md` and `references/patterns.md`. Build a core primitive with `definePrimitive` over public blocks such as `createRovingFocus`, `createListbox`, `createGridFocus`, `createSelection`, `createTypeahead`, `createFocusRecovery`, `createReorder`, `createPopup` and `announce`. Follow `sortable`, `stepper` and `rows`. Draw with `createParts`. Give slots roles, express state with ARIA and data attributes, key by stable id or value and style slots in CSS. Supply `agent`.
4. Run `npx shadcn@4.24.1` in `packages/react`. Verify `info --json` identifies ui-sdk. Keep generated wrappers verbatim, including client directives. Formatting skips them. `ui:check` dry-runs the registry and checks its skip report. Compose around registry defects in callers until an upstream release fixes them.
5. D53 defers `createAgent`, `data-agent-*` and the bridge tests in `references/agent-ready.md` until after v1. `bundle:check` rejects `data-agent-`. Declare no actions in primitive `agent` keys. Keep controls named and use UI SDK parts and change callbacks. D45 selects the registry and Halogen tokens over `web.css` and `--ui-*`. Comment only on non-obvious reasons.
6. Follow `references/report-a-bug.md` for defects. Reread the guide and reproduce with UI SDK parts alone. Compare the pin with `npm view @ui-sdk/core version`. Search `gh issue list --repo vercel-labs/ui --state all`. Registry defects belong to shadcn-ui/ui. Give the maintainer a title, body, reproduction and search results. Leave filing and comments to them. Link the issue in one comment by any caller workaround and record it in the phase's Gaps for removal during upgrades.

Check each composition against the installed guidance and shadcn's ui-sdk rules.

- Compose through `render={<Link ... />}` and preserve semantics. Avoid `asChild` and `nativeButton`. No tooltip, direction, CSP or toast providers are needed. `app.tsx` synchronizes `<html dir>`.
- Put placeholders and data-backed `items` on Select roots. Name slider thumbs and preserve scalar and range shapes. Use strings for Accordion and ToggleGroup, `indeterminate` for mixed checks, ISO dates, `[start, end]` or null for ranges and `HH:MM` or `HH:MM:SS` for times. Set ComboboxChip's value. Read `details.reason` in `onValueChange(value, details)` when the cause matters.
- Use `virtualFocus` on select-only comboboxes to keep trigger focus. Mount the list and empty content for `aria-controls`. Name tablists and connect `TabsPanel`. Include AlertDialogDescription and preserve NavigationMenu disclosure semantics. Check assembled patterns with `checkPattern`.
- Limit menus to items, groups and separators. Put tenant search in a popover with links and buttons so pointer focus leaves typing alone.
- Supply catalog names where surrounding labels cannot name time spinbuttons, range thumbs, searches, editable cells, CodeMirror, calendar triggers and navigation. Use button-triggered toggleable tooltips for touch explanations.
- Declared popups use the browser top layer without portals. Exclude `[popover]` from child selectors. Avoid `z-*` and overflow fixes for popup positioning. Use `container` to separate dialog forms from parent forms. Follow the discussion sheet's `ui/sheet.tsx`.
- Logical `side` values start and end produce physical `data-side` values left and right. Boolean attributes are empty strings. Use `data-[selected]:`, `in-data-[selected]:` or `group-data-[selected]/...:`. The shadcn variant expects `data-selected="true"`. Outside registry output `tree:check` rejects `data-selected:` and `data-selected/`. Presence variants work for open, closed, checked, unchecked, disabled and active. Use starting and ending styles during transitions. Keep `data-slot` internal to styling.
- Key changing lists by stable id or value to keep inputs, popovers and focus with each item.
- `ResponsiveDialog` draws a bottom sheet below `sm` and a centred dialog above. Explicitly choose breakpoint behavior for action, View, select-option and block dialogs and filter, View and search popovers. Touch detection cannot make this decision.
- Follow P35 for initial focus. Focus a danger dialog's heading, otherwise its submit button or first field. Restore focus to a surviving menu trigger. Translate pending and list announcements. For changes without focus, call `announce` after `prepareAnnouncements`. UI SDK announces danger toasts assertively.

Compose calendar months, chip removal names, slider thumbs, select triggers, toaster placement, sidebar controls, modal widths and colour roles in callers. Extract repeated parts into shared patterns with core CSS. Test them in `patterns.test.tsx`. Use PageHeader, Section, the ResizeObserver priority-plus Toolbar, ActionButton, FilterTrigger, SelectionBar, EmptyState, Banner, DescriptionList, StickyActionBar, StatusBadge, ProgressBar, MentionList and ResponsiveDialog with its Content.

Use logical directions (`ms-`, `pe-`, `start-`, `text-start`), tokens and preset utilities. Add missing utilities or tokens for sizes and durations. Remove a `values:check` exception with its last arbitrary value.

Prefer registry wrappers. Direct imports cover the editor toolbar, toggle and MenuCheckboxItem, cropper, async options, SelectClear, date and time parts, SliderValue, tree, colour picker, OTP, Trigger Menu, File Input, Password Input, Progress, shortcuts, announcements, `createParts` from `@ui-sdk/react/primitive` and the notifications Button outside Inertia.

## Pages and persistent shell

In `app.tsx`, Inertia's `resolve` starts the built-in page, persistent layout and panel asset modules together. Wait for modules on app-layout pages and on auth pages with hooks. Resolve host pages after registration. Use `renderHooksOn(page)` to match page and resource scopes. Skip entries with `propsKey`. Await `defineHalogenElement` or `loadHostComponent` for each immediate hook so its content paints with the page.

In `components/render-hook.tsx`, `useRenderHook(hook)` filters the same selection from `usePage()` in registration order. Immediate entries take `{ props: item.props }`. With `propsKey`, wait for optional `renderHookProps` through `WhenVisible`. Load the code then and supply the matching value.

Give layouts the title, optional heading and subheading, breadcrumbs, actions and width. Join the title and `panel.brandName` with a spaced middle dot (U+00B7). Use core formatting with the panel locale and `useTimeZone`. Convert instants to that zone. Preserve calendar days and wall times.

For visits to another page that exceed `SLOW_VISIT_DELAY`, `app-layout.tsx` covers the departing page with a sized skeleton and sets `aria-busy`. See `watchSlowVisits` and `awaitsAnotherPage`. Exclude prefetches, partial reloads, async and instant visits and writes.

Tag prefetched links with `linkCacheTags(panel.path, url)`. Invalidate `resourceCacheTag(slug)` on writes. Send options, live state, uploads, mentions, blocks, expansion and undo through Inertia's `http`. This preserves XSRF, shared callbacks and lock retries. Use that client for `useAsyncOptions` too.

Reserve space for deferred props with skeletons. `WhenShown` uses IntersectionObserver for widgets and managers. Request only missing props, wait for writes, honor eager loading, avoid competing visibility reloads and treat rescued props as settled. Keep `WhenVisible` for View entries (D33). Defer `tabCounts` and request optional tenants when the menu opens.

For members, keep the layout, breadcrumbs, Go back and `panel.homeUrl` or the panel path on error pages. Offer guests a standalone login. Core's `describeError` handles status text, policy 403 and retained download 410. Supply a description for a missing host page. Home shows the dashboard or navigation cards when there is no dashboard.

Keep the sidebar mounted in `app-layout.tsx`. Share its breakpoint and `openMobile` through `hooks/use-shell-sidebar.ts` across navigation, sidebar, topbar and user controls. Dock at `panel.sidebar.breakpoint` (default `lg`) and use a sheet below it even when navigation cannot collapse. The registry fixes this at `md`. Core's `navigationPlace` selects sidebar, top navigation or `withoutNavigation`. Persist Nav-main groups and turn collapsed icon groups into menus. Top navigation uses NavigationMenu above the breakpoint and an overlay sidebar below. Preserve the brand and breadcrumbs without navigation.

Stick the sidebar header at topbar height. Keep the palette shortcut beside search and the notification and user controls unless placed in the footer. With `withoutTopbar`, move toggle and breadcrumbs into content and clear the offset. Omit the toggle without navigation. Share `matches` and `hasActiveChild` with the first server paint so nested active items open their parents. Use `--sticky-offset` for sticky content, including editor toolbars, to keep focus visible (WCAG 2.4.11).

Place the `panel.tenant` menu below the sidebar brand or after the topbar brand. Include avatar, name, label, authorized links to the same page, host URL and run items, profile, billing and registration. On open, wait for `afterWrites`, request optional tenants and show skeletons. From ten tenants, `isTenantSearchable` and `filterTenants` give the popover search insensitive to accents, case and spaces. `withoutSwitcher` omits choices. `without_tenant_menu` removes the menu and its hooks.

Truncate breadcrumbs, drop a lone duplicate heading and honor `withoutBreadcrumbs`. Below `sm`, turn the first linked parent into Back and retain unlinked server crumbs. Give SubNavigation a Pages landmark, absolute authorized URLs and `aria-current`. Support start, end and top placement with horizontal scrolling in narrow spaces. Preserve cluster navigation and active crumbs.

Resource pages use `withHeading` for title, heading, subheading and final crumb. Use `recordTitle` from `$title` on Edit, View, recent records and toasts. Include applicable resource, nested parent, list, record and page crumbs. Keep SubNavigation for List, Edit, View, record pages and Related. Use the manager title once as the Related heading.

For simple resources, `hooks/use-record-modal.ts` uses `recordModalUrl` and `RECORD_MODAL_VISIT`. Reload only `recordModal` so the list stays mounted. Offer `editInModal` on updatable rows. Load the modal first, then the relation manager form for Precognition, conflicts, uploads and Create & create another. Honor `modalAction` width and slide-over. Keep the modal Suspense separate from the rows. Replace the URL and clear the prop on close.

## Coordinate requests and realtime

A server session lock serializes requests to prevent stale session writes (U19, D38). A timeout returns `423 Locked` with `Retry-After`. The next request can still consume flash errors and toasts. Core's `writes.ts` synchronously tracks router start and finish and public HTTP request, response and error callbacks.

| API | Use |
|---|---|
| `isWriting` | Check for a writing visit. |
| `isRequesting` | Include visits, HTTP requests and waiting writes released to run. |
| `subscribeToRequests` | Observe lifecycle changes and retain the unsubscribe function. |
| `afterWrites` | Wait for writing visits. |
| `afterRequests` | Release one queued write and reserve its turn until it starts. |
| `withRecordPatch` | Patch one paginator record by key. |
| `withRecordsPatch` | Apply one patch to records whose keys match a predicate. |
| `withRecordOrder` | Order paginator records by dropped keys. |
| `retryingLockedSession` | Wrap the `http` client supplied to `createInertiaApp`. Retry a 423 once after `Retry-After`. Pass a 423 without that header through, including password confirmation. |

A repeated refusal keeps the page and shows `errors.locked` through `refusalToast`, alongside handling for 405, 413 and 503. Precognition uses its own client outside this retry. Return false from `onHttpException` after showing `refusedWriteToasts`.

Wait for writes before background reloads, polling, deferred loads and write-sensitive choices. Wait for live changes, uploads and outstanding requests before saving. Allow navigation and relation badge reloads to finish on a conflict landing before retrying a merge. Disable pending saved-view items. Serialize form actions and live changes with saves. Both `cellWrite` and `runOptimistic` wait for `afterRequests`.

Use Inertia optimistic visits for three operations.

- In `columns/cell-write.tsx`, send the record version and use `withRecordPatch` for regular and embedded records. Respect `withoutOptimistic`. Inertia rolls back failures. Show field errors beside the cell.
- In `actions/action-runner.tsx`, `runOptimistic` calls `optimisticRows` from `lib/optimistic-rows.ts`. It uses `withRecordsPatch` on `records` or the embedded prop, including relation managers. `actions/record-actions.tsx` takes the record state patch (`optimistic_with`) or the action patch (`optimistic`). `data-table-bulk-bar.tsx` applies the latter to permitted selected records on this page. Pages without a list, such as View, have nothing to patch. These actions take no input. Close the modal on run and omit the trigger spinner.
- In `data-table-reorder.tsx`, use `withRecordOrder` on drop.

Inertia live props run on the Pusher transport that Reverb speaks (D28, D33). For broadcasting panels, app-layout imports `lib/realtime.ts` after paint. Load pusher-js and configure live once. Authorize with `http` at the panel's broadcasting endpoint. Keep event names in core's `realtime.ts` (`RECORDS_CHANGED`, `NOTIFICATION`, `COLLABORATION_UPDATED`, `FIELD_FOCUS`, `CARET_AWARENESS`) and payload types in the contract. Send record keys and writer ID so reloads respect policy and projection. Offer an update count and Refresh without moving rows. `autoRefresh` reloads and resets infinite lists. Without broadcasting, `LIVE_POLLING` defaults to 15 seconds.

On Edit, `use-live-record` waits for requests and uses `mergeRecord` for untouched fields. Show overlaps or deletion in a review banner. Authorized presence shares only accessible field paths. Show three avatars and a count. Display broadcast notifications as panel toasts.

## Forms, entries and repeated values

Use `FormValues` from `form-values.ts` for every form's JSON values. `createFormSession(options)` in `form-session.ts` returns a `FormSession` with `subscribe`, `getSnapshot` and `setOptions`. `FormStore` is the snapshot type. `FormSessionOptions` includes the schema components, operation, record, draft, translator `t`, `notify` and the applicable `FormEndpoint`, `LiveEndpoint` and `ActionsEndpoint`.

In `packages/react/src/hooks/use-form-store.ts`, call `useFormStore({ components, operation, record, endpoint, live, actions, draft })`. The hook adds `t` from `useTranslator()` and `notify: toast`. A `useState` initializer creates one session. Each render calls `session.setOptions` and reads `useSyncExternalStore(session.subscribe, session.getSnapshot)`.

Keep these subscription rules intact.

- Every state change produces a distinct snapshot. Between changes `getSnapshot` returns the cached object. The other cache inputs are the identities of `components`, `operation`, `record`, `actions.states` and `t`, plus the presence of `endpoint`, `live` and `endpoint.wrap`.
- Like TanStack Table's React adapter, `setOptions` takes the current render's options without notifying listeners. Methods read endpoints when they run. An inline endpoint object alone leaves the snapshot stable.
- The first listener starts `subscribeToRequests`. Removing the last listener stops it and clears the waiting timer. An unfollowed session sends nothing.

Follow the data through core before changing a control.

| Module | What to change |
|---|---|
| `components.ts` | `shownComponents` selects by operation. `shownFields` descends into layouts and leaves item fields to their own list. |
| `form-values.ts` | `initialValues` applies record values or defaults, including repeater items. `initialValue` decodes one field. `textValue` handles text. `followers` and `derivedValues` track derived edits. Use `isDisabled`, `isLocked`, `runTransform`, `chosenOptionLabel`, `siblingChoices`, `fieldFocus` and `copyNotification` for their shared rules. |
| `form-patches.ts` | `resolveForm` combines expressions and live patches. `withStateValue` applies a value by path. `itemPatches` scopes patches to an item. `movedPaths` follows reordering. `stepPatch` reads `Halogen-Form-State` on a Precognition 204. `mergePatches` combines replies by field. |
| `form-merge.ts` | `FieldConflict` holds the field and both values. Each function takes one options object. `mergeConflict` handles a competing save, `mergeSaved` a live reload, `keepEdits` a partial save and `keepLater` edits during a save. |
| `field-text.ts` | Use `descriptionId`, `hintId`, `errorId` and `hasError` to connect the control, help and errors. |

From the main entry import `initialValues` and the other public value helpers. `initialValue` stays within core. The entry exposes `resolveForm` and `itemPatches` from patches and the `FieldConflict` type from merges. It exports the session factory, session and snapshot types, endpoint types and options. Check `index.ts` before importing.

Submit through `@inertiajs/core` with `router[method]`. Follow Inertia's form helper rules. Start sets `processing` and finish clears it. A failure replaces the errors. Success clears them and uses the current values as defaults unless the save already set defaults. Keep the merge base separate from the defaults used by `isDirty`. Send the starting version on edit. On a flashed conflict, retry a clean merge and let the user choose between competing field values (D24).

Use the resolved values for submission. Omit locked and disabled fields and fields hidden by live patches, including nested item paths. Omit condition-hidden fields unless `dehydratedWhenHidden` keeps them. Leave out fields whose conditions fail to settle and show their errors.

Validate with `createValidator` from `laravel-precognition` using the save endpoint and its wrapping rule. Core depends on the package directly. npm deduplicates it with the copy configured by `@inertiajs/core`. On `errorsChanged`, convert errors with `toSimpleValidationErrors`. Route refusals to `notify`. Focus the first invalid field with `useFocusFirstError(container, pending, failed)` after a failed pending save. Leave focus alone during typing validation.

Use `pageCards` on forms and infolists. Give sections, contained tabs, flex groups of independently carded children and self-carded components such as Profile's AI access their own space. Group the components between them in shared cards. A section aside starts at container `3xl`. The server resolves bare counts with 14rem minima. Flat sections space descriptions, fields and footers without card padding. Stick the contents list below the topbar. Auth pages share the schema and session alongside external inputs specific to the page.

At grid `@sm`, give inline labels one of three columns and the control, helper and errors the other two. With hints or actions, span the heading across the subgrid. Place the label first and the rest above the control. Preserve row fields and the heading's first-row padding. Exclude headings and in-place popovers from broad control selectors. `EntryView` aligns first lines in a horizontal Field with `items-start`, a `w-32 sm:w-40 flex-none! pt-0.5` label and a flexible value and helper column.

`FormRenderer` loads text, textarea, checkbox, toggle, light layouts and content eagerly. `form-chunks.ts` maps other controls, tabs, wizard and View entries. Preload nested modules together on mount. `form-field.tsx` dispatches controls, context and placeholders. `form-renderer.tsx` handles layouts, content and visibility. Match `FieldPlaceholder` to the label and registry input's `h-8` or coarse-pointer height. `EditorPlaceholder` reserves toolbar and body. `LayoutPlaceholder` reserves a row or block. Cached chunks render immediately. Login uses basic fields only.

Form action context supplies hint, affix and row actions. Reserve equal space for lazy menu, tooltip and confirmation triggers. Revealable passwords use Password Input with a catalog name on the toggle. The default autocomplete token requests a fresh password, including on Profile unless configured otherwise.

Use core's stepper for Wizard. Provide one tab stop, arrow movement, focusable `aria-disabled` future steps and `aria-current="step"` on the open step. Next validates with Precognition. On failure pass the step body to `useFocusFirstError`.

MFA uses fixed forms for final-digit and passkey submission, recovery, provider selection, resend and proof for each factor change. Show recovery codes once in a dialog. uqr emits a single SVG path. `lib/passkeys.ts` uses native WebAuthn JSON parsing, `toJSON` and capability checks. `OneTimeCodeInput` puts one autocomplete input beneath UI SDK OTP slots. Keep it outside `ui` because registry generation would change subsequent client directives.

Combine DatePicker and CalendarMonths or TimeControl and TimeInput. Support stepped selects and native inputs. `usePickerParts` splits and rejoins instants, wall times and dates in the selected zone. DateRangePicker connects both values and errors through RangeField to one calendar. Use the spinbutton over `./number-input` for number and money modes, with locale separators, symbols, preserved invalid text and exact large digit strings. Keep the currency symbol separate. See [UI SDK, the documented way](#ui-sdk-the-documented-way).

Use `fields/select.tsx` for plain and searchable selects, `select-relationship.tsx` for related searches and create or edit forms, and `select-parts.tsx` for shared triggers, chips and options. Style focusable disabled toggle options with `data-disabled:opacity-50`. Native `:disabled` misses them. Fill column-direction choices top to bottom with full-width flex blocks.

Draw repeaters as cards, rows with hidden labels or simple fields. Keep a minimum for table columns without explicit widths so phones can scroll. Match handles and actions to input height. `fields/item-list.tsx` shares `ItemList`, `ListItem`, `ItemActions` and nested `itemStore` transforms with Builder. Use `toast(copyNotification(t, done))` for the item's copy result. Preserve abilities, edits, aligned add controls and grouped, icon, search and column block choices. Include item and block names in paths.

Bind core sortable with `createParts` in `fields/sortable.tsx`. Use stable keys, drag and move attributes, pointer input, Space, arrows, Home, End and Escape. Announce moves in the panel locale, retain focus and commit once on drop. Stop tag handles propagating to the combobox. Keep end chips usable when a move is disabled.

Keep one CodeMirror EditorView. Reconfigure value, name, description and read-only compartments. Only the editor and code entry load the shared token-based HighlightStyle and lazy highlighting.

### Live fields and uploads

Send live changes and server form actions through `http.getClient()`. Live fields send state on change, blur or debounce. Apply required, hidden, disabled and options patches. Accept returned values for untouched fields. Ignore superseded replies, keep one waiting change and toast failures. Before saving, flush pending state and wait for replies. Hold changes during saves.

FileUpload uses `uploadFile` at `{panel}/uploads` to get a validated token. `trackUpload` and `uploading` hold saves, autosaves and section saves during multipart transfers. Submit the form as JSON. Pass the stored URLs and `UploadTarget` through file props.

- Use `{ resource, record?, action? }` for resource forms, record forms and their action modals.
- Use `{ page, action? }` for page forms and actions. For record pages, `Pages/Show` passes the slug with its path on the record.
- Include the opening action for footer-action uploads. Keep paths such as `speakers.headshot` and `sections.sponsor.logo`. Without a target the field cannot upload. Server errors use the same field label as saves.

In `file-drop-zone.tsx`, compose File Input for dropping, pasting and picking. Give its trigger the field name. Identify files refused by type or count and announce the accepted count. Show a compact Replace zone for an existing single file. Present size, count, image ratio and dimension limits up front. Preserve list, grid and avatar layouts, square grid tiles, stored names and URLs, local pending previews, downloads, open links, deletion permissions and `file-items.tsx` reordering. Prepend multiple files unless `appendFiles` applies. Check parallelism, count and size before uploading. Core owns the queue and tokens.

Core prepares JPEG, PNG and WebP with UI SDK. Apply EXIF orientation, automatic or chosen crop and width reduction. Use transparent PNG for circles. Pass unsupported formats through. Keep images upright for server header checks of dimensions and ratio. The lazy cropper supports pan, zoom, rotate, flip, aspect and dimension choices and free crop. Reserve the row during loading. Closing skips the image. Use ProgressBar over UI SDK Progress.

### Rich content

TipTap stores server-sanitized HTML, optional JSON or null. Match allowed nodes and marks. Use UI SDK Toolbar for arrow-key groups, overflow, floating controls and sticky positioning below `--sticky-offset`. Share state in `tools-context.tsx` and dropdowns in `toolbar-menus.tsx`. Focus the link popover's named URL input. Use the registry focus ring (`ring-3 ring-ring/50`) and invalid rings.

Track File Input attachments with other uploads. Use the token's `data-id`. Keep local and stored sources separate until save. Give custom blocks type, id, config, edit and remove frames and lazy dialogs for validated forms and previews. Load stored previews once per editor, block and config without rerunning form rules.

Use Trigger Menu and top-layer MentionList. `fields/rich-editor/mentions.ts` connects TipTap through TextEditorAdapter. Discussions use textFieldAdapter. Insert mention id and label or literal named braces for merge tags. Searches come from `./rich-content`. Await registered plugin extensions before drawing the editor.

For Markdown use the registry Textarea, a selection toolbar and `matchesShortcut`. Sanitize the marked preview with DOMPurify before `withImageSources` restores permitted local previews. `markdownImage` inserts token references. Saving substitutes stored URLs. Use null for empty nullable content. Core prose styles both formats, collapsible sections and responsive grids.

## Lists and tables

`DataTable` uses server-driven TanStack Table v9. Keep initial search, toolbar, headers, pins, presentations and pager on the list path. Defer secondary controls. Start in `packages/react/src/components/table/`.

| File | Responsibility |
|---|---|
| `data-table.tsx` | `DataTable`, `ClientDataTable`, `DataTableLoading` and the composition of `ListTable` |
| `use-row-target.ts` | `useRowTarget` derives record keys, checks abilities, delegates links to core's `rowTarget` and decides selection and whether clicks do more than follow links. |
| `use-table-layout.ts` | `useTableLayout` persists layout and computes shown and link columns, title and pins. It tracks table elements and uses `hooks/use-table-scrolling.ts` for sticky headers, shadows and pin offsets. |
| `use-row-expansion.tsx` | `useRowExpansion` owns expansion state and loads `RowExpansion` and `ExpandToggle` lazily from `data-table-expansion.tsx`. |
| `use-list-table.tsx` | `useListTable` builds column definitions and the TanStack table. It handles deferred rows, groups and collapse. |
| `use-rows-context.tsx` | `useRowsContext` memoizes the `RowsContext` value shared by grid and cards through `data-table-cells.tsx`. A layout effect refreshes a ref for input-only callbacks such as `runner.run`, `selection.toggle` and preview. |
| `list-toolbar.tsx` | `ListToolbar` renders the toolbar row and column searches and owns the search drafts. |
| `view-popover.tsx` | `ViewPopover` loads `DataTableView` on demand. |
| `list-cards.tsx` | `ListCards` and `CardsLoading` supply the card presentation and its fallback. |
| `list-frame.tsx` | `ListFrame` places the heading, tabs and filter sidebar around the list. |

`hooks/use-list-query.ts` handles visits, announcements and query persistence. It returns `searched` and `commitSearch` and holds no drafts. Reset the drafts during render when `searched` changes. Call `commitSearch` after the table debounce (500ms by default). With `searchOnBlur`, commit on blur or Enter instead. This keeps each keystroke local to the toolbar.

Read `table-state` for state work. The companion skills `core`, `table-features`, `table-state` and `custom-features` live in `node_modules/@tanstack/table-core/skills/<name>/SKILL.md`. They lack links because table-core is indirect. Use `table.Subscribe` from `@tanstack/react-table` for narrow subscriptions. Avoid `@tanstack/react-store`, including `useSelector` and `useCreateAtom`. Keep React Compiler off.

Declare `tableFeatures` once. Combine column kinds through `createColumnHelper` and `helper.columns`. Use controlled `functionalUpdate`, manual sorting and paging, `enableMultiSort`, `MAX_SORT_LEVELS` and `rowCount`. Keep prototype methods on their objects.

In `data-table-grid.tsx`, render each record through a memoized `RecordTableRow`. Pass the row, visible cells, index, tint, `selected`, `canSelect`, `expanded` and one memoized `cellLayout`. Read `click`, `clicks` and expansion content from `RowsContext`. Pass selection and expansion as values so memoization sees changes hidden behind row methods. See “Hiding builder reads” in `table-state`. Use `FlexRender` from `@tanstack/react-table` for cells and `table.FlexRender` for headers. Apply `h-row` as the minimum height even for short content.

Combine search, priority actions, polling, Filters and View in the toolbar. Selection replaces it and keeps headers. View loads sort, group, columns and saved views. Below list `md` it includes filters. Visits preserve state and scroll, replace history and request `RECORD_PROPS`, query and query-dependent widgets. Load the schema once and relationship filter choices through a separate prop.

Trust the server's `TableQuery`. Encode search, `search_columns`, sort levels, group, tab, page or cursor, `per_page` and filter pairs with `listParams`. Empty `filter[]` suppresses defaults. `group=` clears default grouping. Persist layout and query without totals per user, tenant and list. Explicit URLs take precedence, then default saved views, then remembered queries. `withoutQueryPersistence` clears stored queries.

Offer global and column search on tables and cards. Name column searches with Search and the column. `without_global_search` leaves column search available. Use the server placeholder or a localized ListFormat of column labels. Announce results and offer refinement for `searchCapped`. Click headers to sort. Shift adds up to five numbered levels. Give only the first `aria-sort`. Offer default, single and current multi-sort in View for cards too.

Use `RecordGroup` for server order, key, title, start and count. `groupRows`, `groupParam` and `joinGroups` handle headings, collapse, clearing defaults and infinite joins. Empty summaries have no cells. Reserve height for lazy tabs. Select the query tab, default or first in that order. Show deferred count and colour badges, reload them on visits and use TabsPanel for content.

Allow Shift ranges and matching-query all or except selections within limits across pages. Keep selection on paging and clear it on search or filter changes. Send keys or exclusions on bulk export. `data-table-reorder.tsx` uses core sortable and `withRecordOrder` to show the dropped order while submitting it.

Use cards below window `sm` unless disabled and at every width with `columnsLayout`. Share rows, actions, selection and grid. Split, stack and panel support collapsed content. Automatic placement shows the title once, even for a badge or description column. Follow with badge, description and meta. Omit unplaced fields and align title columns. Keep links tabbable and cards out of the tab order.

The grid statically imports `RecordRows` and `RecordRow` from `data-table-row.tsx`. Bind core rows to the table body and key records individually. Up, Down, Home and End move a single tab stop. Enter on the row follows the link. Space on the row or `x` inside it selects via `onRowToggle`. Focus and clicks within a row move the stop. When the focused row disappears, focus its replacement or the last row. Preserve input and open popover keys. Use `ROW_KEYS` for shortcuts and `useHasRowNavigation` from `hooks/use-row-navigation.ts` for mounted rows.

Core's `css/patterns/record-row.css` puts inset `--color-ring` shadows on cells. Include pins in focus, tint and striping. `recordClick` supports page and simple-modal links, selection, expansion and preview. Exclude interactive descendants, `data-without-click` and completed text selections.

Load editable controls behind small skeletons. Use header names and preserve click ownership, commit and cancel behavior. Authorized `CellEdit` provides key, version and update URL. Otherwise show the value. `cellWrite` serializes optimistic requests and displays inline alerts.

Keep expansion off the static row path so ordinary lists load no infolist or entries. `RowExpansion` requests Index's optional expansion through `http` with the `expand` key and retained list URL. Draw it with `InfolistRenderer`. Embedded tables cannot expand. Read-only tables show values without state, actions or selection. Use schema text, icon, actions and host content for lazy empty states. Offer Reset for narrowed lists with no matches.

Follow framework links and cursors. Use panel controls for length-aware, simple and cursor pagination since UI SDK Pagination requires a page count (P58). Only length-aware lists have totals. Offer numbered and extreme pages and All within selection limits. Show the size at container `lg`, summary at `xl`, size label at `3xl`, numbered pages at `5xl` and Go to page at `6xl`. Keep applicable previous, current and next controls when narrow. Hide the pager on an empty first page. Focus and scroll the caption on page turns.

`withoutPagination` keeps supplied previous and next links but hides size and numbered controls. `pageTurn` carries totals. `cappedTotal` shows count+ and omits last, numbered pages and Go to page. Allow null `recordsTotal`. Avoid totals on uncounted bulk actions and exports.

`InfiniteScroll` merges cursor records, abilities and groups without changing URLs. Reset on independent visits. Poll only record props and pause during saves and past page one of infinite lists. Persist pauses by owner and list. Client lists receive all rows and load models lazily. Keep server search and sort until ready, then use `router.replace` for local queries. Tabs and filters still visit. TanStack `includesString` folds case, preserves accents and matches one string. Server search splits words.

Load the saved views menu and naming and deletion dialogs lazily. Support apply, copy, save, overwrite owned, rename, share, default and delete. Core checks ownership and sharing and compares queries without page or cursor. Serialize writes, disable pending items and apply the layout on default redirects.

### Filters, export and widgets

Load dropdown and modal filters behind triggers. Above and below layouts start at list `3xl` (48rem), sidebars at `4xl` (56rem). Use triggers in narrower containers, View below list `md` and a sheet below window `sm`. Give FiltersPanel a group name and optional collapse. Fit 14rem columns, four by default, with configured width and max height. Include mandatory, active and user-added filters in `alwaysOn`. Load Add filter for the rest. Defer by default behind triggers or with `deferFilters`. Apply batches edits. Debounce live rules and fields by 500ms.

Dispatch known filter names and skip unknown ones. Show counts and checks on multiple selects and use bracket-form selected styling. Use a combobox for searchable, server or more than seven choices, a phone sheet and virtualization beyond 100. Name triggers by label and value. Encode query filters as 1 and ternary filters as 1, 0 or absent. Describe deleted visibility in trashed choices. Date ranges use presets, time and `from..until`. Write typed QueryBuilder constraints, operators, inverses and positioned Or rules under `filter[builder]`. Keep ids stable and submit complete rules within depth and count limits. Use FormRenderer for custom forms, nested keys, server errors, indicators, field clearing and Reset. Omit remove buttons on fixed chips.

Load export and import dialogs on open. Start exports as writes with visible columns, format and list or selection scope without paging. Streamed downloads are single use. Queued work notifies on completion. Read CSV headers from the first 64 KiB. Respect BOM UTF-8 and UTF-16, then valid UTF-8 or Windows-1252. Honor `headerOffset` and detect delimiters outside quotes. The server reads workbook headers. Submit chosen or guessed mappings, omit unassigned columns and link the sample CSV. Validate the whole file on the server before importing.

Place dashboard filters above widgets or in a header modal with a count. Validate before widget queries. Preserve forms during reloads and request choices at the dashboard URL. Persist valid filters by identity and dashboard (D22). Applying none clears them.

Use GridLayout with 14rem defaults, spans and container visibility. Load `widget:{name}` immediately or through Deferred or WhenShown. Size skeletons and support independent retries and polling after writes. Use tile-grid for stats and home. Stats show value, icon, comparison, description, sparkline and link. Charts use declared Recharts types, accessible disclosure tables, formatted axes and tooltips, partial, empty and comparison states and `CHART_LABELS_HOOK`. Table widgets namespace resource tables and reload their own prop.

## Notifications and keyboard behavior

Core's `toast.ts` coordinates mounting, translation, panel path, placement and database drawer opening. The lazy `toaster.tsx` owns `createToaster`, the queue, ToastRegion, logical side and align stacking and the localized region name. Show status or custom icons, colour, title, text or HTML, actions, renderer buttons and close. Check surface and body contrast. Map danger to error and persistent duration to Infinity. Apply `proseClass` to server-sanitized `bodyHtml`.

`lib/toast.ts` imports the toaster, icons and notification actions outside Suspense. Await `toast()` when insertion must finish first. Mount after `hasToasts`. Preload from the layout after paint and queue early messages. The region sits beside Inertia so it uses UI SDK's Button directly.

Show every flashed toast in order. On HTTP failure keep the page and show the 429 flash or refusal text. Respect server scheme and authorization checks. Close before following links or `runUrl` when requested. Use `undoUrl` with `UNDO_ACTION` or a named inverse. On dismissal check for an Undo click in a microtask. Otherwise let `forgetUndo` wait for writes before DELETE. Report changed and unauthorized records that undo preserved.

Poll only the unread count after writes. Hide a null count on storage failure. The drawer requests optional `databaseNotifications` and queued-export links. Broadcasts update counts. Show `components/action-progress.tsx` below the topbar. Allow DELETE cancellation and refresh by live props or polling paused during writes. Pass ProgressBar's value to UI SDK Progress. Its root owns the ARIA range and value. The indicator sizes the fill. Style both track and fill with tokens and `announce` task changes.

Register runnable shortcuts in scope with UI SDK. Use mod, alt or shift plus a key, spaces between alternatives and literal `?`. Reread the single-key preference on every press (WCAG 2.1.4). Allow modified shortcuts inside inputs and single keys outside. Respect top layers and keys handled by controls. Boot reserves the palette, `?` and form `mod+s`. Use `matchesShortcut` for editor and row keys. The pinned beta matches physical punctuation with Alt and Shift. Boot allows schema Alt+Shift+Slash as `alt+shift+/` independently of typed punctuation.

Use CommandDialog for the palette, fuzzy groups and shortcut hints. Global search debounces and cancels through `useAsyncOptions` and `http`. Trust the server's results. Preserve identity for recent records and simple-resource create links. When opening the shortcut sheet, read runnable registrations and format platform hints and `ariaKeyshortcuts`.

## Tokens, patterns, themes and security

Core tokens define light and dark colours, surfaces, boundaries, type, radii, elevation, layers, spacing, motion, densities and sticky offsets (D45). The preset imports shadcn, tw-animate and patterns, supplies utilities and breakpoints and scans core classes. Preserve registry names. Read variables from JavaScript themes and highlighting.

Use the colour map's solid, hover, foreground, subtle or surface and text roles for primary, success, warning, info, danger and gray. Apply them to rows, banners, toasts, pressed and checked controls and charts. Use chart-1 through chart-5 for unnamed series. Require 4.5:1 for surface text and icons and 3:1 for controls, focus rings and state fills. Distinguish decorative borders from input boundaries and border-strong. Read-only controls are clear and dashed. Disabled controls are inset and muted.

Use shadows to raise light surfaces and lightness to raise dark ones. Coordinate background, inset, card, popover and dialog overlay. In dark mode check these steps in `tokens.test.ts`.

- Separate card from page by at least 1.1:1. Raise popover above card.
- Separate a highlighted menu item (`--accent`) from popover by at least 1.1:1 and hairline from card by at least 1.25:1.
- Reduce primary solid and hover chroma. `Panel::colors` keeps 85% of brand chroma for those dark roles. Change `tokens.css`, `rust/halogen/src/branding/palette.rs` and `go/branding_palette.go` together. Both palettes derive from default surfaces and test `#3654d5` and `#1447e6`.

Use body 14/20, small 12/16, medium label 14/20, semibold section 16/24, page 24/32 (20/28 on phones) and stat 30/36. Use tabular figures. Derive radii from 0.375rem and shadows from elevation. Keep raised, sticky, shell, overlay and toast layers distinct from the browser top layer. Use `p-page` at 16, 24 and 32px, region, section and field gaps, `p-section`, topbar utilities, 1280px content, a 320px aside and 14rem column minima.

The shell sets `data-halogen-density`. Nested comfortable regions restore defaults.

| Density | Default control | Small | Large | Row |
|---|---|---|---|---|
| Comfortable | 2rem (`h-8`) | 1.75rem (`h-7`) | 2.25rem (`h-9`) | 3rem |
| Compact | 1.75rem | 1.5rem | 2rem | 2.5rem |

Compact mode tightens padding and gaps. Size neighboring elements with `h-control`, `size-control`, `min-h-control`, `h-control-sm`, `size-control-sm`, `size-hit`, `h-row` and `h-nav-item`. Avoid `h-(--control-h)`. Choose the matching registry size variant first because its `cn` can retain both height classes. Coarse targets grow to 44px. `hit-area` gives small controls 24px mouse and 44px coarse targets. Renderer `app.css` gives coarse tabs control height in both dimensions. Keep width for short labels and let lists fit or scroll.

Reserve `min-h-11` in CalloutView for `h-7` action buttons and vertical insets even beside short headings. In `css/patterns/section.css`, keep `--section-inset` bottom padding on collapsed card headers, including section-aside. The hidden body supplies none. Flat and compact sections have separate spacing. Fix patterns or renderer code and leave registry output intact.

Use duration and easing tokens. Under reduced motion, suppress slide, zoom and spin and cap fades at 100ms. Core prose covers editor and notification headings, lists, quotes, code, links, images, tables, details and grids. Keep `assetsInlineLimit` at 0 for font files since CSP rejects data URLs. Nonced branding styles calculate contrast and override fonts. Avoid assuming token values. Token tests cover themes, densities, blending, sizes, control heights, dark surface steps and layers. Fix variables when assertions fail. Check browser state contrast under the UI SDK skill.

### Stylesheets, public hooks and host API

Ship `app.css` source as `React::STYLESHEET`. Start with `@import '@ui-sdk/core/layer.css'` for layer order, popup defaults and RTL. Use Tailwind `source(none)`, core preset and tokens and relative `@source '..'`. A host theme imports this stylesheet and adds sources for one ordered pass. `Panel::theme` replaces `app.css`. A theme crate uses `theme_preset` to layer its stylesheet over it. Set explicit root and dark appearance overrides. Keep `fonts.css` separate with hashed vendor URLs because the host CLI leaves fonts in place. Compile plugin styles importing core `plugin.css` with Tailwind CLI.

The Forge's `build:theme` combines renderer `app.css` and demo components into `rust/examples/demo/public/build/halogen/theme.css`. Rebuild after core, renderer or demo class changes. Follow [Build output and CI](#build-output-and-ci). Public hooks use `data-halogen-` with `layout`, `navigation`, `page-header`, `table`, `form` and `chart-labels` (`CHART_LABELS_HOOK`). Browser scenarios cover the first five. Corpus and visual checks cover chart labels. `data-halogen-shell` marks first paint. Keep `data-halogen-sub-navigation` internal until documented and tested.

Host entries are core, core/registry, react and react/app.css. Core provides wire, custom and element types, formatters, translator, colours, storage and `openDatabaseNotifications`. The registry includes editor extensions. React exports AppLayout, LayoutProps, DataTable, FormRenderer, useFormStore, Icon, UnknownComponent, toast, hooks, patterns and selected primitives. Match documentation to `src/index.ts`. Keep button-group, calendar, chart, command, kbd, navigation, sidebar, slider, toast and standalone-toggle wrappers and registry `useIsMobile` internal until needed. Omit tooltip providers, portals and select scroll buttons.

Share core, registry, Inertia core, React, JSX runtime, React DOM, Inertia React adapter, Halogen React and TipTap core through import maps. Keep one UI SDK instance without a map entry. The scaffold Vite config externalizes `@ui-sdk/` imports. Compose exported primitives in hosts and add renderer exports for actual needs.

Read `<meta property="csp-nonce" nonce="...">` with core `cspNonce`. UI SDK reads it for runtime styles. Supply the nonce to Inertia, charts, the rich editor, CodeMirror `EditorView.cspNonce` and every other style element. P46 permits unsafe-inline style attributes. Use documented parts and CSS for primitive slots. Let Progress size the indicator. Same-origin modules and elements require no extra directive. Check page kinds with `csp.spec.ts`.

### Messages and icons

Put visible strings in `packages/core/lang/en.json` (D17). CI copies it into both backends. Derive `MessageKey` there. Use `useTranslator` in components and `translator(props)` in layouts, including CLDR counts. Preserve resolved host labels. UI SDK supplies keyboard names. Both packages run `packages/core/scripts/lint-strings.mjs` during `check`. It rejects text between tags, naming attributes and English literals outside the catalog. Localize skipped registry defaults at call sites. The `halogen` tests check every catalog lookup. Test page props default to English.

`contract/v1/icons.schema.json` lists names in `LucideIcon` and pins their release in `LucideVersion`. Check the release in one place. `packages/conformance/src/contract.test.ts` reads the root's pinned `lucide-static` from `node_modules/lucide-static`. It compares the version in `package.json` with `LucideVersion` and the sorted keys of `icon-nodes.json` with `LucideIcon`. Match the renderer's Lucide release to it.

Rust's `halogen-schema` tests `NAMES` and `LUCIDE_VERSION` against its embedded contract in `src/icon.rs`. In Go, `(cd go && go generate ./schema)` reads the embedded `icons.schema.json` and writes `schema.Icon` constants such as `schema.IconEye` to `go/schema/icons.go`. CI reruns generation and rejects differences.

In `icon.tsx`, load DynamicIcon or registry nodes lazily with a sized placeholder that counts toward loading. Use named imports locally and panel aliases where icons can change. Load built-in action aliases with actions and supply menu fallbacks. Preserve immutable hashed assets and the separate icon-runtime chunk (D13).

## Scenes, docs frame and conformance

Define framework-free `Scene` in `packages/conformance/src/scene.ts`. Use the renderer's `preview/scene.tsx` for corpus, preview tests and the frame. `scenePage` supplies `/admin`, English, UTC, translations and scene props. `SceneView` dispatches forms, infolists, lists, relation tables, widgets, render hooks, custom pages and the action, resource and notification scenes.

- `listProps` merges query and paginator overrides, groups, `tabCounts`, `searchCapped` and `savedViews` and supplies sample abilities and actions. Use RelationManagerTable for header-action tables.
- Bind forms to the real session, options, errors, actions and live props. Keep element layout events and server header actions.
- ActionScene opens the named action with the real runner and reserves measured dialog height plus spacing. ResourcePageScene draws Index, Create, Edit and View with real layout, props and header actions. Omit unavailable widgets, managers and sub-navigation. Leave navigation and topbar out of both scene kinds.
- NotificationScene takes `{ toasts: Notification[] }`. Toasts awaits real `toast()` insertions in order, keeps messages persistent at bottom-end and dismisses on unmount. Keep Loading mounted through insertion promises, including icon and action imports outside Suspense.

The fixed toaster needs reserved height. Use the tallest content `scrollHeight` plus 12px per extra toast and 16px per edge. The growing toast box gives the wrong first height. Observe the children of `[data-slot="toast-content"]` with ResizeObserver. They respond to fonts and wrapping independently of the box. Pass additions from MutationObserver to ResizeObserver. Report initial height, resizes and removals.

`runCorpus` mounts each supported version from `conformance/corpus`, bundled by `@halogenhq/conformance`. Check Lucide equality, layout contracts, semantics, unknown components, console errors and axe WCAG 2.2 A and AA. `runElements` exercises `packages/conformance/elements` for properties, events, naming, live state, values, header actions and axe. Use exact whole text at a fixed data-halogen hook only when the hook forms the contract. Cover shell, tenant and navigation separately in renderer and browser tests.

Derive cases from the contract and Halogen rules. Preserve released cases and `conformance/corpus/v1.sha256` checksums. Add separate files with checksum entries and declarations in `conformance/parity/cases.json`. Check builders with `cargo test -p halogen --test parity` in `rust/` and `go test ./halogentest/parity` in `go/`. Rust's `assert_renderer_conforms::<React>()` checks files, shared entries, manifest entries under `React::PAGES` for every `PageComponent::ALL` page, stubs and stylesheet.

### Preview frame, protocol and sizing

Build the standalone frame from the root.

```shell
npm run build:preview --workspace @halogenhq/react -- --outDir <folder>
```

`vite.preview.config.ts` selects the preview root, relative base, file fonts and no public directory. Default `preview/dist` stays outside the panel and published package. A lazy `import.meta.glob` resolves `?scene=forms/text-input/3` to `rust/examples/shop/previews/<section>/<page>/<n>.json`. Load only the requested scene and fail on unknown names. Share scripts, styles and fonts across frames.

The separate [halogenhq.dev](https://halogenhq.dev) repository builds and deploys the site manually. It builds frames from committed sources and scenes without Rust. Each marked sample gets a frame over light and dark PNG posters. Verify embedding and layout changes there.

`main.tsx` loads panel CSS and fonts and initializes `createInertiaApp` with explicit `scenePage` props and `SceneView` independently of production `app.tsx`. `Rendered` marks the first commit through an effect. Use `?appearance=dark` for dark mode. Iframes isolate styles and history. Cancel visits in `before`. `http.setClient` only answers decoded `fields/{field}/options` from `scene.options` with case-insensitive search. Throw HttpNetworkError for missing options and other requests. Local controls work. Supply server sorting, grouping and filtering through prepared list state. `index.html` clears layout min-height and adds 1.5rem padding so height follows content.

| Message | Direction | Meaning |
|---|---|---|
| `{ halogenPreview: { appearance: 'light' \| 'dark' } }` | Parent to frame. Accept only from `window.parent`. | Select the theme |
| `{ halogenPreview: { height } }` | Frame to parent on measured height changes | The rounded-up document height from ResizeObserver on document.documentElement |
| `{ halogenPreview: { ready: true } }` | Frame to parent, once | The scene is at rest |

Send ready after the commit and `preview/rest.ts`'s `atRest()`. Wait two animation frames to establish a drawn frame. Collect running animations with finite end times from `document.getAnimations()`, including CSS animations and transitions. Include `document.fonts.ready` while layout-requested fonts load and `whenLoaded()` during Suspense fallbacks, icon placeholders and toast insertion.

Resolve an empty set. Otherwise use `Promise.allSettled` so cancellation settles, then inspect another drawn frame. Fields can start icon and font loads and toasts can start transitions. Ignore endless spinners. Count imports outside Suspense with Loading. Measure independently sized parts at rest and observe later resizes.

The website reserves boxes, shows posters and reveals frames on ready. Measure the actual docs layout including sidebars, contents, padding, borders and scrollbars to derive heights and responsive poster ranges. Keep the reserved minimum and allow taller reports after input. Investigate shifts or gaps at rest without input.

Inspect both appearances at 286, 433 and 661px and the site's measured limiting widths. Standalone frames post to their own window. Listen there for ready, then set viewport height to the posted height before capturing dialogs and toasts. Remeasure on width changes. An oversized viewport displaces fixed overlays.

`previews.test.tsx` eagerly reads committed JSON and requires scenes. It renders via `scenePage` and `SceneView`, waits for lazy content and nonempty text and rejects console errors and unknown components. Disable ResizeObserver for Recharts' initial jsdom size. Stub `scrollHeight`, `offsetHeight` and initial and explicit resize reports for toast entry and wrapping. Stub frames, fonts, `getAnimations` and loading counts for chained loads, finite and cancelled animations and endless spinners. Delay a toast import to prove rest waits for insertion. Shop's `rust/examples/shop/docs/previews` crate covers extraction, missing values and scene drift. Verify appearance in a browser.

## Build, loading and verification

The renderer builds `packages/react/dist/panel` at `/vendor/halogen-react/`. Include `app.js`, `app.css`, `fonts.css`, `manifest.json`, shared runtime entries and hashed assets. Match inputs to Rust's `SHARED_MODULES` for core, registry, Inertia core and renderer runtimes. Strict `preserveEntrySignatures` shares modules without importing `app.js` or unversioned runtime entries. CommonJS wrappers list installed React exports. Keep `app.js` as the shell facade and stylesheets as independent inputs. Renderer contract tests inspect files, manifest and shared entries. Browser scenarios check delivery. Core and conformance build libraries. Renderer `build:lib` externalizes host dependencies.

Use documented Rolldown splitting with one module per `import()` and `React.lazy`. Avoid static imports of deferred code from eager consumers. Keep `data-table-row` static and `data-table-expansion` lazy. For immediate render hooks, await shared registry promises and definitions in page resolution. Draw loaded components and defined non-page elements directly.

The root view preloads the entry's imports followed by the initial page chunk and its imports. `React::PAGES` and `React::EXTENSION` determine keys such as `src/pages/Resources/Index.tsx`. A move or rename changes the manifest key checked by `assert_renderer_conforms`.

Load modals before forms. Defer import, export, secondary list controls, filters, saved views, selection, tooltips, tabs, groups, cards, expansion, empty states, polling, infinite and client models. Do the same for top navigation, tenant menu, palette, shortcut sheet, charts, dashboard actions, non-basic controls, layouts, editors and toaster. Load initial list form controls only where needed. Size placeholders and disable triggers while loading.

Use `@/components/suspense` everywhere. Its fallback and icon placeholders mount Loading. Keep Loading mounted for imports outside boundaries until they finish, including preview toast insertion. `whenLoaded()` returns a promise while loading and undefined otherwise. The frame awaits it before reporting rest. Review extracted modules and lazy components by hand. No lint catches direct React boundaries or uncounted imports. `suspense.test.tsx` checks fallback and content counts.

Keep heavy core entries separate. Only the editor and code entry need the shared CodeMirror highlighting chunk. Build groups include icon-runtime, the shell app chunk and the shared field kernel. UI SDK parts load with their controls. `lib/cn.ts` with `cn/config` has its own `cn` chunk for layout, pages and fields. Keep it off the shell path. Registry primitives bring default `cn` into the field kernel.

Measure gzip before adding heavy dependencies or raising budgets. Record the increase and reason in the phase and commit. More chunks can lengthen preload lists (P38 T38.9). `packages/react/package.json` sets size-limit globs for the shell, posts page and table, and the entire first posts load including layout, shell and all static chunks and icons. Compare globs with the manifest's static imports recursively. Include added dependencies and watch for matches on later chunks. Run `npm run size --workspace @halogenhq/react`. Separately, `posts-table.spec.ts` measures login JavaScript including demo asset modules, enforces its own limit and annotates the result.

### Build output and CI

Each published crate or Go module carries embedded files so a checkout can serve the panel without Node. Root `npm run copies` builds the workspaces and writes real files because Go module zips drop symbolic links.

| Source | Rust copy | Go copy |
|---|---|---|
| `packages/react/dist/panel` | `rust/halogen-react/dist` | `go/react/dist` |
| `packages/core/lang/en.json` | `rust/halogen/resources/lang/en.json` | `go/lang/en.json` |
| `rust/halogen-react/stubs` | | `go/react/stubs` |
| `rust/examples/demo/resources/lang/halogen` | | `go/examples/demo/resources/lang/halogen` |

The root build runs the demo build. Empty `rust/examples/demo/public/build` first to clear stale chunks. `build:theme` writes `halogen/theme.css` and `build:halogen` writes `halogen-extensions.js` and `halogen/*.js`. The demo Vite config preserves the directory during the asset build so the theme survives.

CI alone commits build output and frontend copies. Keep them off agent branches and pull requests. Commit the Rust and Go contract copies with `contract/v1`. `npm run copies:check` compares all copies, including the contract.

#### Verify a local build

After root `npm ci`, run `npm run copies` before `npm run check` so bundle and tree checks can read `dist`. Rebuild the demo binary to embed the files or use `APP_DEBUG=true` for disk reads. Keep the copies until the last dependent test. Immediately before committing, run `npm run copies:restore` to restore committed files and remove extra hashed chunks.

#### Check a pull request

The `frontend` job in `ci.yml` runs `npm ci` and `npm run copies` once on the commit under test. It uploads the `copies` artifact for all Rust and Go jobs including browser tests. Those jobs replace committed copies. The frontend job checks copies, compares the rebuilt Redirects stylesheet with the committed one and runs root `check`, `types:check`, `test` and size-limit. Changes outside roadmap and CI trigger it because checks span the tree and backend jobs need copies. Weekly `bench.yml` builds its own copies. So does `full.yml`, which also runs `npm audit` (D73).

#### Build and deploy from main

`build.yml` runs on pushes to `main` affecting `contract/**`, `packages/**`, root `package.json`, `package-lock.json`, `.node-version`, `rust/Cargo.toml`, `rust/Cargo.lock`, `rust/rust-toolchain.toml`, the four crates, `rust/examples/demo/**` or the workflow. With Halogen Bot's token it checks out latest main, runs `npm run copies` and `copies:check` and commits differences as `halogen-bot[bot]` with `[skip ci]` to avoid triggering workflows. Runs queue in order. A racing merge can make the push fail. Its own build follows.

On successful completion `deploy.yml` deploys the latest main commit to [demo.halogenhq.dev](https://demo.halogenhq.dev), even if copies stayed identical. Other build outcomes skip deployment. Both workflows accept manual runs on main.

### Checks

Rebuild the hashed bundle and demo theme for core or renderer changes. Review baselines for visual changes. Root checks cover neutrality, Knip, generated props and workspace checks. Renderer checks cover formatting, lint including `cn` imports, strings, agent attributes in the binary-marked bundle, replaced-library names in maintained paths, invalid selected variants, registry output and arbitrary values. Exclusions include historical roadmap research, changelogs, fonts and screenshots.

`ui:check` compares live shadcn output. An upstream change can cause a local failure. Regenerate with the pinned CLI and review. Avoid hand edits and preserve generated fixes. Browser oxlint enforces semantic selectors and allowed hooks. Type checks include page-map proofs.

### Tests

Follow the installed UI SDK `references/testing.md`. Core and renderer Vitest default to Node. Mark DOM suites `@vitest-environment jsdom`. Renderer `vitest.setup.ts` supplies English `usePage` props and stubs top layer, focus, animation, scrolling, geometry and media, including `elementFromPoint`, `elementsFromPoint` and editor Range bounds. `__UI_SDK_STRICT__` makes development warnings fail tests. Remove body announcers after each test to isolate delayed messages.

In jsdom, `matchMedia` evaluates `window.innerWidth` whenever a list's `matches` is read. It recognizes `(width < 40rem)`, the same strict comparison in px, and inclusive `(max-width: 767px)`. A rem counts as 16px. Other queries return false. Set width with `vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390)` so even cached breakpoint lists read the test width.

Await lazy components. Assert synchronous first commits where required. Keep `app.test.tsx` coverage of resolution waiting for render hooks, `lib/registry.test.tsx` and `host-element.test.tsx` coverage of first paint without fallback, and `render-hook.test.tsx` coverage of `renderHooksOn` scopes.

Exercise hooks with `renderHook` and rerender. Use `setPlatform`, `checkPattern`, Enter on full-date gridcells and `EditorView.findFromDOM` where applicable. Drive IntersectionObserver for visibility. Mock Deferred's fallback when data is incidental and verify requested props. Keep suites independent of order. jsdom axe disables contrast checks that require layout or canvas. Use tokens and browser tests for contrast.

- For shipped components, verify names, values, callbacks and submissions. Exercise Space on checkboxes and switches, all dialog buttons including Cancel, restored focus after dialogs and menus, empty required submissions and absent state attributes. Check assembled patterns without duplicating library tests.
- Mount core primitives with `@ui-sdk/core/testing`. Exercise typing, clicks, dragging, arrows, tab stops, Space, Enter and state attributes. Use `checkPattern`, `checkServer` and `checkDirection` where supported. For vertical rows verify Left and Right do nothing in both directions. Pick up sortable items before direction checks. Run the skill's break-it check and report its count. Exercise rendered pages with user-event where fireEvent lacks browser defaults.
- Test layout, top-layer placement, typing after focus movement, typeahead timing, focus rings over pins and contrast in `conformance/browser` with `testing-halogen`.

### Upgrade the primitive stack deliberately

Read release notes since the pin, P58's Gaps and linked issues. Pin the same exact UI SDK core version in `packages/core/package.json` and `packages/react/package.json` and match the renderer's React package. Run `npm install` to update the root lock and relink skills through `prepare`. Include `package-lock.json` and `skills-lock.json` with the bump. Reread installed skills and API guides.

Verify shadcn's release. Inspect `add --diff` and regenerate wrappers unchanged with `--overwrite`. Align `ui:check` and stack commands. Check that `info --json` identifies ui-sdk. Review regenerated mismatches. Adapt callers through public APIs. Remove resolved workarounds, their Gaps entries, boot refusals and workaround-only tests. Preserve behavioral regression coverage. Recheck Number Input and other outstanding requirements against the release.

For TanStack Table, bump the package, run `npm install`, include both locks and reread `table-state`. Verify upgrades with root build, checks, types, tests, budgets and the browser, axe and visual checks in `testing-halogen` against local copies. Inspect images and update intended baselines. Record budget measurements and reasons. Restore outputs after testing as [Build output and CI](#build-output-and-ci) describes. Rewrite this skill whole under `AGENTS.md` and describe the upgrade in `CHANGELOG.md`.
