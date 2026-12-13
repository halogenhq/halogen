---
name: halogen-frontend
description: Develop Halogen's framework-free core, React renderer, conformance binding and docs preview frame. Covers package boundaries, types generated from the contract, the catalog, registry and elements, Inertia requests, the session lock's retry, optimistic writes, forms, lists, navigation, widgets, notifications, UI SDK (with the ui-sdk skill that @ui-sdk/core ships) and TanStack Table (with its table-state skill), tokens, themes, accessibility, CSP, localization, builds, budgets, tests and upgrades. Use for packages/, the root npm workspace, and the bundle's and the catalog's copies in rust/halogen-react/dist, go/react/dist, rust/halogen/resources/lang/en.json and go/lang/en.json.
---

# Developing Halogen's frontend

Follow D57 when placing behavior. `packages/core` (`@halogenhq/core`) holds the framework-free wire types, rules, stores, registry, custom-element contracts, colours, page cards, UI SDK primitives, tokens, pattern CSS and the `en` catalog. `packages/react` (`@halogenhq/react`) draws them through pages, layouts, components, hooks and thin bindings. `packages/conformance` supplies the framework-free corpus and element suites that each renderer binds.

The renderer builds the panel into `packages/react/dist/panel`. Rust and Go each embed a copy of the bundle and core's catalog. Build and copy them locally for testing, then leave the [build output](#build-output-and-ci) for CI to commit.

Load `writing-laravel-rust-packages` for the Rust renderer contract, assets, import maps and props, `writing-halogen-go-packages` for the Go side of them, `halogen-components` for components end to end, and `testing-halogen` for verification. A host application's `resources/js` belongs to `inertia-frontend`. `writing-halogen-docs` governs preview samples and alt text; this skill governs their drawing, the preview frame and its protocol with the website.

The root `prepare` script links dependency-owned skills into `.agents/skills` under the installation rules in `AGENTS.md`. Read the installed versions so the guidance matches the packages:

- **`ui-sdk`**, from `@ui-sdk/core`: load it before adding or changing a primitive, keyboard behavior or interactive control in core or the renderer, or investigating a suspected UI SDK defect. Follow [UI SDK, the documented way](#ui-sdk-the-documented-way).
- **`table-state`**, from `@tanstack/react-table`: load it before changing Table state reads, control or subscriptions in `DataTable`. Follow Halogen's constraints in [Lists and tables](#lists-and-tables).

## Work from the checkout's contracts

The private root npm workspace, at the repository's root, covers `packages/*`, `rust/examples/demo`, The Forge's Redirects plugin in `rust/examples/demo/plugins/redirects` and the browser suite in `conformance/browser`, under one lock file. `.node-version` selects Node 24. The root `npm ci` runs the skill-linking `prepare`, and CI requires a matching `skills-lock.json`. The Forge uses workspace packages and path crates. The root pins `lucide-static`, whose icon nodes are the schema's validation source.

The root `npm run check` runs `neutrality:check`, Knip, `props:check` and each workspace's `check`, in that order, and needs no Cargo tool. `props:check` regenerates the demo's, the Redirects plugin's and Shop's component prop types from their `.schema.json` files and fails on a difference. `knip.jsonc` checks unused code in the npm packages and leaves out The Forge, its Redirects plugin and the browser suite. The crates' unused dependencies are cargo-machete's, run as `cargo machete` in `rust/` (`testing-halogen`). Build before `check`: the renderer's bundle check reads `packages/react/dist/panel`. The root `types:check`, `test` and `build` dispatch through `--workspaces --if-present`; scope a command with `--workspace @halogenhq/react` or another package name. Run `npx oxfmt` from a package to select its `.oxfmtrc.json`. The browser suite's `check` is oxlint alone. The renderer's Vite and Vitest resolve core through the `@halogenhq/source` condition, so a stale library build can't hide a source change.

For demo development, set `APP_DEBUG=true` in `rust/examples/demo/.env` and run `npm run watch --workspace @halogenhq/react`, which builds into `rust/halogen-react/dist`. With `APP_DEBUG` on, the panel reads the bundle from `halogen_react::React::DIST` while that directory exists, so a reload shows the rebuilt files without a Rust rebuild. The demo's theme at `public/build/halogen/theme.css` replaces `app.css`. Rebuild it after a renderer or demo class change with `npm --prefix rust/examples/demo run build:theme`, and the demo's components with `npm --prefix rust/examples/demo run build:halogen`. Keep these local builds through the tests and restore them just before committing, as [Build output and CI](#build-output-and-ci) says.

Choose APIs from the code and the applicable primary references. Verify an external version against its registry before adding a dependency with `npm install <pkg> --workspace <name>`. Use documented imports, caching and build facilities rather than custom optimization machinery.

## Keep the framework boundary enforceable

The neutral crates (`halogen`, `halogen-schema`, `halogen-macros`), the Go module but `go/react` and `go/examples`, the contract, the conformance data but the browser suite, and the packages core and conformance name no UI framework, adapter or framework-specific library in source, comments, data, stubs or tests. React stays in `packages/react`, `rust/halogen-react` and `go/react`.

`neutrality:check` runs a whole-word, case-insensitive `git grep` for `react|tsx|jsx|vue|svelte` over `contract`, `conformance` without `conformance/browser`, `packages/core`, `packages/conformance`, the `halogen` crate's `src`, `tests`, `resources/views`, `resources/lang` and `Cargo.toml`, `rust/halogen-schema`, `rust/halogen-macros`, and `go` without its README, `go/react` and `go/examples`. Core's and conformance's oxlint configurations are exempt, so they can name forbidden imports. `npm ls` must find no React, React DOM, Vue or Svelte in either package. Restricted imports also cover framework icons, charts, editors and adapters; only the framework-free core members of the Inertia, UI SDK and Table families belong there.

| Concern | Owner |
|---|---|
| Schema, page props, shared props, paginators, flash, query string, uploads and broadcasts | The contract, `contract/v1`, which json2ts writes into core's `contract.gen.ts` |
| A host's or plugin's component props | The `<name>.schema.json` beside the component, which the generators write and json2ts types |
| Every text a renderer shows | Core's catalog, `packages/core/lang/en.json` (D17) |
| Conditions, values, queries, patches, requests, formatting, storage, image and file rules | Core, with framework-free dependencies and tests |
| Keyboard or pointer behavior built from UI SDK blocks when no suitable component exists | A core `definePrimitive` over `@ui-sdk/core`, drawn by the renderer |
| Drawing, hooks, adapters and framework icons, charts, editors and tables | The React renderer |
| A shared store | Core's rules and a thin renderer binding |

Move framework-free behavior with the dependencies it needs. Consumers import directly from core; remove redundant renderer wrappers, aliases and re-exports, and never re-export another package's names. Core's main entry joins the shell; framework-free logic that only one lazy chunk uses stays beside its renderer component unless a separate core entry fits it.

## Core modules and exports

Use the responsibilities in `packages/core/src` to locate rules:

| Modules | Contract |
|---|---|
| `contract.gen.ts`, `types.ts`, `version.ts`, `realtime.ts` | The generated schema, PageComponent, page props, SharedProps, the paginators, the flash and the broadcasts' payloads; VERSION and LUCIDE_VERSION typed by the contract's constants; the hand-written LayoutProps and Inertia's sharedPageProps (`SharedProps & PageProps`, since a generated interface has no index signature), flashDataType and layoutProps augmentation; the broadcast event names, each checked against the contract's `BroadcastEvent` |
| `components.ts`, `custom.ts`, `elements.ts` | AnyComponent, isBuiltin, isLayout and isPresented, built-in grid placement and the exhaustive `unreachable` at the end of every renderer switch; host props, element interfaces and HALOGEN_CHANGE and HALOGEN_LAYOUT |
| `form-store.ts`, `field-text.ts`, `expr.ts`, `mask.ts` | JSON decoding, defaults, repeater values, transforms and upload waits; required marks, code-point counts and blur validation; conditions and masks |
| `table-layout.ts`, `record.ts` | Persisted order, visibility, pins, widths and density; record keys and URLs, recordTitle's `$title`, cellState's `$cells` and breadcrumbs |
| `i18n.ts`, `format.ts`, `color-map.ts` | The translator, MessageKey (typed from `lang/en.json`) and CLDR; panel-locale dates and numbers; COLOR_CLASSES and colorClass |
| `writes.ts`, `errors.ts`, `undo.ts` | Request coordination, the session lock's retry, record patches and failures; error descriptions, refusalToast and refusedWriteToasts, including 410; undo URLs and cleanup |
| `navigation.ts`, `slow-visits.ts`, `toast.ts`, `user-storage.ts`, `remember.ts` | Navigation placement and active groups; the visits slow enough for a page's skeleton; toaster mounting, translation, placement and drawer opening; identity-scoped persistence and drafts |
| `cache-tags.ts`, `csp.ts`, `derive.ts`, `login.ts`, `member.ts`, `prose.ts`, `url.ts`, `width.ts` | Shell rules and shared utilities |

The main `.` entry keeps the shell's needs, such as navigation, slow visits, writes, undo and colours, together. Registry and consumer-specific rules use separate entries that arrive with their page or control:

- `./registry`: host components, pages, elements, icons and editor extensions.
- `./upload`, `./image`, `./rich-content`: upload targets, the queue and stored names; UI SDK image preparation; mention searches, block forms and previews, and attached-image Markdown.
- `./chart`, `./import`: chart labels, empty and partial buckets, comparisons and CHART_LABELS_HOOK; file headers and mapping.
- `./sortable`, `./stepper`, `./rows`: Halogen's three primitives. Sortable combines `createReorder` and announcements. Stepper provides one roving wizard-step group with unreachable steps `aria-disabled`. Rows combines `createRovingFocus` and `createFocusRecovery` into one tab stop keyed by record; `ROW_KEYS` feeds the shortcut sheet.
- `./table`: the list's query, sort, group, search, pagination, summaries, selection, lazy loading and saved views (`table-*.ts` and `saved-views.ts`), including a visit's RECORD_PROPS and parameters, namespaced embedded queries, debounce, totals, the announced page summary, group joins, ranges, exclusions and URLs.
- `./filters`, `./date-filter`, `./query-builder`: placement, apply behavior, options, summaries, chips and trashed states; range presets and endpoints; encoded rules, Or groups, operators, inverses, limits and value types.
- `./heading`, `./record-modal`, `./page-cards`: withHeading; RECORD_MODAL, RECORD_MODAL_VISIT and the `?create=1` and `?edit=<key>` URLs; standalone cards and grouped intervening components.
- `./tenant-menu`, `./number-input`: ten-tenant search and filtering; locale parsing and formatting with exact large integers.
- `./discussions`, `./collaboration`: threads, mentions and unread state; field-document synchronization.
- `./lang/en.json`: the `en` catalog, which CI copies into each backend.
- `./tokens.css`, `./preset.css`, `./fonts.css`, `./plugin.css`: variables, Tailwind and pattern utilities, Fontsource faces, and a plugin stylesheet's entry, which gives a plugin's markup Halogen's utilities and patterns in the `components` layer with no preflight and no token values.

A JavaScript entry needs an `exports` key with `@halogenhq/source`, a `vite.lib.config.ts` input and a description in the index's entry comment. The Vite and unplugin-dts library build emits the entries and ships the catalog that MessageKey's declarations read. Core peers on Inertia's core, depends on framework-free UI SDK, the fonts and CSS packages and the collaboration packages, and renders nothing. Moving Markdown or prose logic into core also moves its runtime dependencies, such as `marked` and `dompurify`, when that logic uses them.

Change the wire in the contract, `contract/v1`, by its README's rules, and copy it into `rust/halogen-schema/contract/v1` and `go/schema/contract/v1` in the same commit. Then run `npm run contract:types --workspace @halogenhq/core`, which runs json2ts over the contract's files and writes `contract.gen.ts`; core's `check` regenerates it and fails on a difference. Never edit the generated types. Each definition is a named type (its `title`); a definition that is an object of open values reads as `unknown`, and a tuple as a fixed-length array. The Rust and Go types change in the same commit: `rust/halogen-schema/tests/contract.rs` and `go/schema`'s contract suite validate and round-trip the corpus and the presence cases, and the page-prop assertions reject unknown props, so update every side together. Run core's Vitest suites on their own and with `--sequence.shuffle`; they need no framework resolution.

Use `userStorageKey(name, owner, path)` for browser state, with the owner from `auth.user` and the tenant URL. Lists, searches, columns, dashboards, polling and discussions are scoped by user and tenant: `halogen:list:7:/admin/posts` or `halogen:list:7@https://example.com/admin/forge:/admin/posts`. Recent records store `storageOwnerKey` with their data. Logout uses `forgetUserStorage` and keeps browser preferences such as `halogen:single-key-shortcuts`. A storage refusal in a private window must stay harmless.

## Host registry and elements

Asset modules register into the single core registry that the import map shares. Their registration code imports no framework:

- `registerHalogenComponent(name, () => import('./map-picker'))` registers fields, columns, entries, widgets and render hooks. `registerHalogenPage(name, load)` registers pages.
- `registerHalogenElement(name, tag, load)` registers a module that defines its tag. Use a lowercase custom-element name with a hyphen, outside the reserved `halogen-` prefix.
- `registerHalogenIcon(name, iconNode)` registers lucide `[tag, attributes][]` nodes for `Icon::custom`.
- `registerHalogenEditorExtensions(name, load)` registers default-exported TipTap extensions for `RichEditorPlugin::NAME`, sharing `runtime/tiptap-core.js`. An editor loads each plugin combination once; a failed plugin logs its error and leaves the editor usable.

Components, pages and elements share collision checks. Component names can't be built-ins, page names can't start with `Halogen/`, and element names obey both rules. Icons and editor extensions have separate duplicate checks. Read entries through `registered*`. `loadAssetModules` imports each URL once and remembers failures. `describeMissing(t, name, urls, isBroken)` localizes failed registering modules, failed component code, unregistered names and absent asset modules. A missing host page draws the error page within the persistent layout.

The renderer's `lib/registry.ts` keeps each host component's loading promise and chosen rendering component by name. `loadHostComponent(name)` starts the registered loader once and returns its promise, or `undefined` for an unregistered name. A rejection logs the error, marks the load failed and settles the promise, so page resolution can finish. On first use, `hostComponent(name, broken)` chooses the loaded component itself, `broken` after a failure, or one `React.lazy` over that same promise while it loads, and keeps that choice per name to preserve state. `HostComponent` supplies `UnknownComponent` with `isBroken` as `broken`.

A settled import promise alone doesn't make a first `React.lazy` render synchronous: lazy has no preload and still suspends once. Await `loadHostComponent` before the first `hostComponent` lookup when the component must paint with its page. For render hooks, Inertia's resolution owns that wait, as [Pages and persistent shell](#pages-and-persistent-shell) describes.

Core's `defineHalogenElement(name)` caches its promise, loads the definition module once, checks `customElements.get(tag)` and resolves to the tag or `undefined`. A failed load and a module that defines no registered tag log errors. Don't use `whenDefined`, which can't settle when a module defines nothing. The renderer's `HostElement` uses the registered tag directly when the platform defines it and no `onLayout` callback is supplied, rendering in the first commit without a fallback. Otherwise it uses the definition promise and suspends. A page element with `onLayout` still suspends once: its connection announces the layout, which the layout accepts after mounting. A failure draws `UnknownComponent`.

Every renderer implements core's `elements.ts` contract. Assign props as properties before connection and on each later render; setters redraw values. Map a field's `id` to `controlId`, a page's `title` to `pageTitle`, and `ariaDescribedBy` to `describedBy`. Fields bubble `halogen-change` with the value in `detail`; blur is the native `focusout`. Pages emit `halogen-layout` for the title and breadcrumbs; server header actions stay the renderer's. Use light DOM for external labels and theme utilities, mounting on connection and unmounting on disconnection. `HostElement` uses React 19's property delivery, `onhalogen-change` and `onBlur`. Halogen keeps the custom field's labels, help and errors.

## Renderer sources and installed tooling

The manifests select React 19, Inertia 3, Vite 8 with Rolldown and Tailwind 4 with `@tailwindcss/vite`. `components.json` selects shadcn's `ui-sdk-nova`; registry commands use the CLI `4.24.1` with the `ui-sdk` base. UI SDK's core and React packages are pinned to `0.1.0-beta.25`, with identical exact core pins in core and the renderer (D54). TanStack React Table is pinned to `9.3.1`. The manifests and `skills-lock.json` are the checkout's version authority.

The renderer uses the schema-matched `lucide-react`, Recharts with shadcn (D18), TipTap 3 and its declared extensions, `marked` and `dompurify` for Markdown, CodeMirror 6 with JSON and Lezer highlighting, and `cn` for class merging. Inter and JetBrains Mono are self-hosted. Vitest, jsdom, Testing Library with user-event, axe-core and size-limit verify it. Knip checks unused npm code, and cargo-machete, run in `rust/`, the Rust crates' unused dependencies.

Use UI SDK's primitive base and its supplied components or blocks. Don't add another headless base, toast, command or shortcut library, or compatibility wrappers. Track missing behavior in its owning phase, correct stale specs during implementation and prepare an upstream vercel-labs/ui issue for the maintainer. Keep the identical exact UI SDK pins. Don't depend directly on `@tanstack/react-store` or `@tanstack/store`: Table must share its store instance. Keep React Compiler off for this integration, and read Table issue #6677 and the installed guidance before changing that constraint.

| Source | Responsibility |
|---|---|
| `src/app.tsx` | createInertiaApp with `http: retryingLockedSession(xhrHttpClient)`; page and layout resolution that awaits asset modules and immediate render-hook definitions and code; host and missing pages, the nonce, the document's language and direction, flash and errors, and the lazy toaster; no provider or CSS import |
| `src/index.ts`, `src/css/app.css` | The host API and the exported stylesheet |
| `src/pages/**` | The PascalCase PageComponent files: Dashboard and Error, the Auth pages, Resources' Index, Create, Edit, View and Related, Pages/Show, Activity/Index and OAuth/Authorize |
| `src/layouts/**` | The persistent application shell and the auth layout |
| `src/components/fields`, `layouts`, `entries`, `widgets` | Controls, editors, uploads and image editing, layout dispatch, values, charts, stats, tables and dashboard filters |
| `src/components/actions`, `columns`, `filters` | Action triggers, runners and modals, cell dispatch, editing and writes, and filter compositions |
| `src/components/form-*`, `data-table*`, `relation-managers` | Form chunks, fields and layouts; table state, grid, cells, rows, bulk bar, reorder and the separate lazy expansion; relation and simple-resource forms |
| `src/components/patterns`, `ui` | Shared compositions and the unedited registry output |
| Other components | Loading-counted Suspense, renderers, host components, elements and hooks, navigation, toasts and the drawer, action progress, the palette, the shortcut sheet, import and export dialogs, the record modal, network status, impersonation, presence and visibility loaders |
| `src/hooks` | Renderer hooks: breakpoints, list queries and scrolling, record-modal state, row-navigation presence, live fields and records, the shell sidebar, key bindings and the rest of `use-*` |
| `src/lib` | Thin core bindings and renderer helpers: the class merge, forms, i18n, toast, writes, optimistic rows, registry loading, the page map, table features, modal width, clipboard, passkeys, realtime and shared code highlighting |
| `src/types/index.ts` | Core's LayoutProps parameterized by framework action nodes |
| `src/corpus.test.tsx`, `src/previews.test.tsx` | The conformance binding; committed scene rendering, toast sizing and loading, and the frame's rest detection |
| `preview/scene.tsx`, `preview/main.tsx`, `preview/rest.ts`, `preview/index.html` | The shared scene binding, the standalone docs frame, its protocol and `atRest` |

`lib/pages.ts` satisfies PageMap, a `Record<PageComponent, ...>`, and `pages.test-d.ts` proves that a missing loader fails tsc. Add a variant with its loader. Registry pages and elements receive `PageHeaderActions`. Use kebab-case file names and named exports for components, hooks and lib files. Hooks use `use-*` file names in `hooks/` unless they are cohesive with a component folder; pages and layouts use default exports. Knip checks unused files, exports and dependencies, with the registry primitives' exports exempted.

Merge classes with `cn` from `@/lib/cn` in every module outside `components/ui`. It is `cn/config`'s `createCn` with the preset's type roles in tailwind-merge's `font-size` group: the package's default merge takes `text-small` or `text-count` for a text color and drops it when a color follows, which this one doesn't. The registry's primitives keep the package's own `cn`, so a role passed into one through `className` still merges by the default rules. The renderer's oxlint refuses `import { cn } from 'cn'` outside `components/ui`, and `lib/cn.test.ts` reads the roles from core's `preset.css`, so a role added there fails the test until `lib/cn.ts` lists it. Join classes with `cn`, never `clsx`, to keep a role.

Split a component beyond about six hundred lines into cohesive siblings. Static imports share the importer's loading path, so a sibling split alone keeps the chunk and the budget. Keep lazy parts in modules that eager code doesn't import statically; mixing the paths defeats splitting and raises Rolldown's `INEFFECTIVE_DYNAMIC_IMPORT` warning. An extracted file that draws lazy content uses `Suspense` from `@/components/suspense`.

Core's `MAX_WIDTHS` maps page widths; `lib/modal-width.ts` maps dialog and sheet widths from `sm`. Confirmations and slide-overs default to `md`, and content, field and footer-action dialogs to `2xl`.

Make content follow its container. The responsive settings (`ResponsiveCount`, `ResponsiveColumnSpan`, `ResponsiveOrder`) have `default` and the sizes `xs` (20rem) through `7xl` (80rem). `fields/grid.tsx` maps placement to inherited custom properties for columns, span, start, order and choices, with complete classes such as `@3xl:grid-cols-(--grid-columns-3xl)`. Forms, infolists, lists (`@container/list`), cards and widget grids establish containers. For window-dependent behavior, `hooks/use-breakpoint.ts` supplies `useIsBelow(ScreenSize)` from the theme's `--breakpoint-*` values and matchMedia, from the first render. Mobile cards and responsive sheets use `sm`; the shell's navigation uses its configured breakpoint.

## UI SDK, the documented way

Load the installed `ui-sdk` skill for control work. `.agents/skills/ui-sdk` links to `node_modules/@ui-sdk/core/skills/ui-sdk`; consult that version's skill and documentation before GitHub or ui-sdk.dev.

- **Read the relevant installed guides.** Start with `node_modules/@ui-sdk/react/docs/llms.txt`, then the component's Composition, API, state attributes and reasons, plus the applicable composition, events, styling, popups, forms, lists, controllers or rendering topics. Shortcuts and async options have hook guides. Search the headings of `docs/core.md` for primitives. Guide names differ from registry names: ToggleGroup uses `toggle.md`, RadioGroup `radio.md`, DropdownMenu `menu.md`, OTP `otp-input.md`. Don't infer beta APIs from `dist/*.js`. Where the docs and declarations leave doubt, use the throwaway Vitest probe in `references/create-component.md` and report the documentation gap.
- **Choose a shipped component before writing a role.** Follow `references/build-interface.md`: Trigger Menu for mentions; File Input for drops, pastes and picking; Password Input, Progress, Toolbar, Tabs and their panels and the other documented components. A hand-written listbox, menu, dialog, tablist, switch, slider, radiogroup, toolbar, tree, focus-moving handler, live region or measured popup beside UI SDK needs an explicit reason. `roadmap/research/ui-sdk-conformance-2026-12-10.md` maps the compositions. Number fields use the spinbutton over core's `./number-input`, which keeps unreadable input for server validation and exact large integers. UI SDK's Number Input uses number values and reverts, clamps and snaps on commit; P58's Gaps records the behavior that adopting it needs.
- **Build missing behavior in core from public blocks.** Follow `references/create-component.md` and `references/patterns.md`: specify the WAI-ARIA pattern and define one primitive from the relevant blocks (`createRovingFocus`, `createListbox`, `createGridFocus`, `createSelection`, `createTypeahead`, `createFocusRecovery`, `createReorder`, `createPopup`, `announce`). Draw it with `createParts`. Slots own roles; ARIA and data attributes expose state; stable value or id keys identify parts. Supply the `agent` key and style primitive slots in CSS rather than inline. Follow `sortable`, `stepper` and `rows`.
- **Keep registry output verbatim.** Run the pinned `npx shadcn@4.24.1` in `packages/react` with `components.json`'s ui-sdk-nova; `info --json` must identify ui-sdk. Commit the wrappers exactly, client directives included. Formatting excludes them, and `ui:check` dry-runs the registry and checks the skip report. Fix a registry defect upstream, composing around it in callers until a release carries the fix.
- **Apply Halogen's precedence.** D53 defers the agent bridge (`createAgent`, `data-agent-*` and the testing in `references/agent-ready.md`) until after v1. `bundle:check` rejects `data-agent-`, and primitive `agent` keys declare no actions. Keep named controls, UI SDK parts and change callbacks. D45 selects the registry and Halogen's tokens over `web.css` and `--ui-*`. Comments explain only a non-obvious why, as `AGENTS.md` asks.
- **Investigate defects and prepare reports for the maintainer.** Follow `references/report-a-bug.md`: reread the guide, reproduce with UI SDK parts alone, compare the pin with `npm view @ui-sdk/core version`, and search `gh issue list --repo vercel-labs/ui --state all`. Registry defects belong to shadcn-ui/ui. Prepare the title, body, reproduction and search results; don't file or comment. Put a caller workaround's issue link in one explanatory comment and track it in the phase's Gaps, so an upgrade can remove it with its checks.

Apply the installed composition guidance together with shadcn's ui-sdk rules:

- Use `render={<Link ... />}` composition and keep its semantics. Avoid `asChild` and `nativeButton`. Tooltip, direction, CSP and toast providers are unnecessary; app.tsx keeps `<html dir>` in step.
- Select roots own placeholders and data-backed `items`. Keep a slider's scalar and range shapes and name its thumbs. Accordion and ToggleGroup compositions use documented string values, mixed checked state uses `indeterminate`, dates use ISO, ranges `[start, end]` or null, and times `HH:MM` or `HH:MM:SS`. Set ComboboxChip's value; read `onValueChange(value, details).reason` when the cause matters.
- Select-only comboboxes use `virtualFocus` to keep focus on the trigger and keep empty content and list mounted for aria-controls. Name tablists, connect `TabsPanel`, include AlertDialogDescription and keep NavigationMenu's disclosure semantics. Check assembled patterns with `checkPattern` without repeating shipped components' tests.
- Menus hold items, groups and separators only. Searchable tenant controls are popovers of links and buttons, so pointer focus can't interrupt typing.
- Name controls that surrounding labels can't name: time spinbuttons, range thumbs, searches, editable cells, CodeMirror and calendar triggers and navigation. Use catalog keys, and button-triggered toggleable tooltips for touch explanations.
- Declared popups sit in the browser's top layer without portals. Exclude `[popover]` from child selectors; overflow and z-index can't fix popup positioning, so add no `z-*` to popup content. Keep dialog forms outside parent forms through `container` where needed. Sheets use `ui/sheet.tsx`, as the discussion sheet does.
- A logical `side` of start or end yields a physical `data-side` of left or right. UI SDK's boolean attributes are empty strings. shadcn's `data-selected:` matches `data-selected="true"`; use `data-[selected]:`, `in-data-[selected]:` or `group-data-[selected]/...:` for UI SDK's selection. `tree:check` rejects `data-selected:` and `data-selected/` outside registry output. Presence-based open, closed, checked, unchecked, disabled and active variants work; use starting and ending styles for transitions. `data-slot` is an internal styling hook, not a host theme or scenario API.
- Key changing lists by a stable id or value, so focus, popovers and inputs stay with their item.
- ResponsiveDialog uses a bottom sheet below `sm` and a centred dialog above. Choose the breakpoint-based presentation explicitly for action, View, select-option and block dialogs and for filter, View and search popovers, rather than a touch-driven automatic one.
- Follow P35's initial focus: the heading of a danger dialog, otherwise the submit button or the first field. Restore focus to a surviving menu trigger. Localize pending and list announcements and use `announce` after `prepareAnnouncements` for changes without focus. UI SDK announces danger toasts assertively.

Compose caller behavior for calendar months, chip removal names, slider thumbs, select triggers, toaster placement, sidebar controls, modal widths and colour roles. The shared patterns are PageHeader, Section, the ResizeObserver priority-plus Toolbar, ActionButton, FilterTrigger, SelectionBar, EmptyState, Banner, DescriptionList, StickyActionBar, StatusBadge, ProgressBar, MentionList and ResponsiveDialog with its Content, backed by core's pattern CSS. Test compositions in `patterns.test.tsx` and extract repeated parts into patterns.

Use tokens, preset utilities and logical directions (`ms-`, `pe-`, `start-`, `text-start`). Add a token or utility instead of an arbitrary size or duration, and remove a `values:check` exception when its last arbitrary value goes. Direct UI SDK imports cover the parts without registry wrappers: the editor's toolbar, toggle and MenuCheckboxItem, the cropper, async options, SelectClear, date and time parts, SliderValue, tree, colour picker, OTP, Trigger Menu, File Input, Password Input, Progress, shortcuts and announcements, `@ui-sdk/react/primitive`'s `createParts`, and the notifications' Button outside Inertia. Prefer an existing wrapper, and `ui/sheet.tsx` for sheets.

## Pages and persistent shell

Inertia's `resolve` in `app.tsx` loads the page and the persistent layout beside the panel's asset modules. App-layout pages await those modules; auth-layout pages await them when the panel supplies render hooks. After registration, `renderHooksOn(page)` selects every hook component whose page and resource scopes match. Resolution awaits `defineHalogenElement` for registered elements or `loadHostComponent` for renderer components, leaving out entries with a `propsKey`. Their definitions and code arrive before the page paints, so immediate hook content paints with the page. A host page's resolution follows the module wait; built-in pages and layouts load beside it.

`components/render-hook.tsx` shares that selection: `useRenderHook(hook)` filters `renderHooksOn(usePage())` by hook, in registration order. Immediate entries receive `{ props: item.props }`. Entries with a `propsKey` wait through `WhenVisible` for the optional `renderHookProps`, then receive the matching value; resolution leaves their code to load with that later render. Keep scope selection and rendering in step.

Layouts take the title, an optional heading and subheading, breadcrumbs, actions and width. Browser titles join the title and panel.brandName with a spaced middle dot (U+00B7). Format through core with the panel's locale and `useTimeZone` rather than browser defaults. Instants follow the chosen zone; calendar dates and wall times keep their day and time.

`app-layout.tsx` hides the page it leaves behind a sized skeleton, with `aria-busy`, when a visit to another page runs past core's `SLOW_VISIT_DELAY` (`watchSlowVisits`, `awaitsAnotherPage`); prefetches, partial reloads, async and instant visits and writes don't count.

Use `linkCacheTags(panel.path, url)` for prefetched links and invalidate `resourceCacheTag(slug)` on writes, so cached lists refresh. Send non-visit options, live state, uploads, mentions, blocks, expansion and undo through Inertia's `http`, which keeps XSRF, the shared callbacks and the session lock's retry. UI SDK's `useAsyncOptions` uses this client too.

Deferred props use skeletons. Widgets and managers use `WhenShown`: its IntersectionObserver requests only the missing prop, waits for writes or loads eagerly when asked, avoids visibility reload races and treats rescued props as settled. View entries keep `WhenVisible` (D33). Tab badges defer tabCounts; tenant choices stay optional until the menu opens.

A member's error page keeps the panel layout, breadcrumbs, Go back and panel.homeUrl or path; a guest gets a standalone login offer. Core's `describeError` covers the status wording, a policy's 403 and a retained download's 410. A missing host page supplies its own description. The dashboard is home; a panel without a dashboard draws navigation cards.

`app-layout.tsx` keeps the sidebar mounted. `hooks/use-shell-sidebar.ts` shares the breakpoint and openMobile state across the sidebar, topbar, navigation and user controls. The sidebar docks at `panel.sidebar.breakpoint` (default `lg`) and is a sheet below it, also for non-collapsible navigation; the registry's fixed `md` can't do this. Core's `navigationPlace` chooses the sidebar, top navigation or withoutNavigation. Nav-main's groups persist; collapsed icon groups become menus. Top navigation uses NavigationMenu above the shell's breakpoint and an overlay sidebar below it. The topbar keeps the brand and breadcrumbs without navigation.

The sidebar header sticks at the topbar's height. The palette's search carries its shortcut hint beside the notification and user controls, unless their placement puts them in the footer. withoutTopbar moves the toggle and breadcrumbs into the content and clears the offset; a panel without navigation has no sidebar toggle. Active groups share matches and hasActiveChild with the server's first paint, so a nested item's parent opens on it. Sticky content, editor toolbars included, uses `--sticky-offset`, the shell's sticky height, so focus stays visible (WCAG 2.4.11).

When panel.tenant includes a menu, place it under the sidebar's brand or after the topbar's brand. Show the avatar, name and label, the authorized same-page tenant links, host URL and run items, profile, billing and registration. Opening requests the optional tenants after `afterWrites`, with skeletons. At ten tenants, `isTenantSearchable` and `filterTenants` provide a popover search that ignores accents, case and spaces. withoutSwitcher keeps the items but leaves out the choices; without_tenant_menu leaves out the menu and its hooks.

Breadcrumbs truncate, drop a lone duplicate heading and obey withoutBreadcrumbs. Below `sm`, the first linked parent becomes Back while unlinked server crumbs stay. SubNavigation names its Pages landmark, uses absolute authorized URLs and aria-current, supports start, end and top, and scrolls horizontally when narrow. Keep a cluster's active breadcrumbs and navigation.

Resource pages use `withHeading` for the title, heading, subheading and final crumb. `recordTitle` reads `$title` for Edit and View, recent records and toasts. Breadcrumbs show the resource, the nested parent, the list, the record and the page where they apply. List, Edit, View, record pages and Related keep SubNavigation; Related uses the manager's title once, as its heading.

A simple resource's modal state lives in the URL through `recordModalUrl` and RECORD_MODAL_VISIT in `hooks/use-record-modal.ts`. Reload recordModal alone and keep the list; editInModal is offered only on updatable rows. The lazy record modal and then the relation manager's form handle Precognition, conflicts, uploads and Create & create another. Closing replaces the URL and clears the prop. Honour modalAction's width and slide-over, and keep its Suspense apart from the list's rows.

## Coordinate requests and realtime

The server's session lock runs one request of a session at a time (U19, D38), so none writes back a session that another changed meanwhile. A request that waits past the lock's limit gets `423 Locked` with `Retry-After`. A flashed toast or errors still reach whichever request of the session comes next. Core's `writes.ts` keeps the browser's requests apart as well: it tracks the router's start and finish and the public http request, response and error callbacks synchronously.

| API | Meaning |
|---|---|
| isWriting | A writing visit is in flight |
| isRequesting | A visit, an http request or a released waiting write is in flight |
| subscribeToRequests | Observes request lifecycle changes; returns the unsubscribe |
| afterWrites | Waits for writing visits |
| afterRequests | Releases queued writes one at a time, reserving the turn until each starts |
| withRecordPatch | Patches one record of a paginator by key |
| withRecordsPatch | Patches each record of a paginator that a predicate on its key picks, with one patch |
| withRecordOrder | Puts a paginator's records in the order of the given keys, for a reorder |
| retryingLockedSession | The `http` client that `createInertiaApp` gets: it sends a request once more after the `Retry-After` of a session lock's `423`; a `423` without it, a password confirmation's, fails as it is |

A visit whose retry is refused again shows `errors.locked` as a refusal toast (`refusalToast`, beside `405`, `413` and `503`), and the page stays. Precognition runs on its own client and gets no retry.

Wait before background reloads, polling, deferred loads and write-sensitive choices. Saves follow outstanding live state, uploads and requests. Navigation and relation-badge reloads on a conflict's landing finish before a merged retry. Disable pending saved-view items; cellWrite and runOptimistic wait on afterRequests. Keep form actions and live changes from racing saves.

Writes that the page shows at once use Inertia's optimistic visits:

- An editable cell's write, `columns/cell-write.tsx`, patches its record with `withRecordPatch`, for records and embedded records alike, and sends the record's version. Inertia restores a failure, and an editable cell's error stays at the cell. withoutOptimistic opts out.
- An optimistic action, `runOptimistic` in `actions/action-runner.tsx`, shows its patch through `lib/optimistic-rows.ts`'s `optimisticRows`, which applies `withRecordsPatch` to the page's `records` or to an embedded table's prop, such as a relation manager's. A record action (`actions/record-actions.tsx`) uses the record's own patch from its state (`optimistic_with`) or the action's (`optimistic`); a bulk action (`data-table-bulk-bar.tsx`) applies the action's patch to each selected row on the page that allows it. A page that lists no records, such as View, shows nothing at once. Optimistic actions take no input, close their modal on run and leave the trigger without a spinner.
- A reorder, `data-table-reorder.tsx`, shows the dropped order with `withRecordOrder`.

`onHttpException` shows refusedWriteToasts and returns false to keep the page.

Realtime uses Inertia's live props through its Pusher transport, which Reverb speaks (D28, D33). After paint, app-layout lazily imports realtime for broadcasting panels. It loads pusher-js and configures live once; authorization uses http at the broadcasting auth endpoint that the panel provides. Core's `realtime.ts` names the events (`RECORDS_CHANGED`, `NOTIFICATION`, `COLLABORATION_UPDATED`, `FIELD_FOCUS`, `CARET_AWARENESS`) and the contract types their payloads; the renderer's `lib/realtime.ts` only connects. Events carry record keys and the writer's ID rather than record data, so reloads keep the policy and the projection. Lists offer an update count and Refresh without moving rows. autoRefresh reloads and resets infinite lists. Without broadcasting, live falls back to LIVE_POLLING at 15 seconds unless overridden.

Edit's `use-live-record` waits for requests and merges untouched fields through mergeRecord. A banner reviews overlaps or a deletion. Authorized presence sends field paths only, showing three avatars and a count; core leaves out inaccessible fields. Broadcast notifications become panel toasts.

## Forms, entries and repeated values

`useFormStore` binds one Inertia useForm of JSON values. Core handles decoding, defaults, transforms and upload waits; controls use the store and expr's conditions. Submission leaves out locked and disabled fields and fields hidden by live patches. Condition-hidden fields are left out unless `dehydratedWhenHidden` keeps their values.

Form and infolist pages use pageCards. Sections, contained tabs and flex groups of independently carded children stand alone; intervening components share cards. A component that draws its own card, such as Profile's AI access, stands alone too. A section's aside starts at container `3xl`; the server resolves bare column counts with 14rem minima. Flat sections space the description, fields and footer without card padding. The table of contents sticks below the topbar. Auth pages share the store and schema with their page-specific external inputs.

Inline form labels change at grid `@sm`: the heading takes one of three columns, the control, helper and error the other two. A heading with hints or actions spans three as a subgrid, placing its label first and the rest above the control. Row fields keep their layout. Broad control selectors exclude headings and in-place popovers; keep the heading's first-row and padding alignment. The infolist's `EntryView` uses a horizontal Field with items-start, a non-flexing label (`w-32`, `sm:w-40`, `flex-none!`, `pt-0.5`) and a flexible value and helper column, aligning first lines.

FormRenderer draws text, textarea, checkbox, toggle, light layouts and content eagerly. Other controls, tabs and wizard, and View entries use chunks. `form-chunks.ts` maps and preloads them; `form-field.tsx` dispatches controls, form context and placeholders; `form-renderer.tsx` handles layouts, content and visibility. Preload nested loaders on mount to avoid waterfalls. FieldPlaceholder reserves the label and control space that matches the registry input's `h-8` and the coarse-pointer height. EditorPlaceholder reserves the toolbar and body; LayoutPlaceholder reserves a row or block. Cached chunks draw at once; Login uses basic fields only. Form-action context supplies hint, affix and row actions with equally sized lazy menu, tooltip and confirmation triggers. Revealable passwords use Password Input with a catalog-named toggle; password autocomplete defaults to `new-password`, Profile's included unless configured otherwise.

`useFocusFirstError(container, pending, failed)` focuses the first invalid field after a pending save fails. Typing validation leaves focus alone. Wizard draws core's stepper: one tab stop, arrows, focusable `aria-disabled` future steps and `aria-current="step"` on the open step. Next validates with Precognition and passes the step's body to useFocusFirstError on failure.

MFA pages use fixed forms for final-digit and passkey submission, recovery, provider and resend flows, proof per factor change and a once-only recovery-code dialog. uqr emits one SVG path. `lib/passkeys.ts` uses native WebAuthn JSON parsing, toJSON and capability checks. OneTimeCodeInput puts one autocomplete input under UI SDK's OTP slots. Keep it outside `ui`, where registry generation would change the client directives of the files after it if it joined the set.

Date and time controls compose DatePicker with CalendarMonths, TimeControl with TimeInput, or stepped selects; native mode uses browser inputs. usePickerParts splits and rejoins instants, wall times and dates in the selected zone. DateRangePicker is a core layout that connects both values and errors through RangeField to one range calendar. Number and money text modes use the spinbutton over core's `./number-input` for locale separators and symbols, kept invalid input and exact digit strings for large integers; currency has a separate symbol. Apply the Number Input constraint in [UI SDK, the documented way](#ui-sdk-the-documented-way).

`fields/select.tsx` owns plain and searchable selects, `select-relationship.tsx` relationship search and the option forms that create or edit a related record, and `select-parts.tsx` the shared trigger, chip and option parts. Repeaters draw cards, table rows with hidden labels, or simple fields. Table-repeater columns without explicit widths keep a minimum for horizontal scrolling on a phone; handles and actions match the input's height. `fields/item-list.tsx` supplies itemStore's nested transforms and Builder's shared ItemList, ListItem and ItemActions. Keep abilities, edits, aligned add controls and grouped, icon, search and column block choices, with item and block names in paths. `fields/sortable.tsx` binds core's sortable through createParts: stable keys, drag and move attributes, pointer and Space, arrows, Home, End and Escape, localized announcements, kept focus and one commit on drop. Tag handles stop propagation to the combobox; disabling an end move must leave its chip usable.

Disabled toggle options use `data-disabled:opacity-50`: UI SDK marks focusable options with data-disabled, where the native `:disabled` doesn't apply. Column-direction choices fill top to bottom as full-width flex blocks.

CodeMirror holds one EditorView and reconfigures its value, name, description and read-only compartments. The editor and the code entry share the lazy code highlight and the token-based HighlightStyle; unrelated pages load neither.

### Live fields and uploads

Live fields send form state through http on change, blur or debounce. Apply the required, hidden, disabled and options patches and untouched values, discard superseded responses, keep one waiting change and toast failures. Saves flush the waiting state and await the replies; changes wait during saves.

FileUpload calls core's uploadFile at `{panel}/uploads` for a validated token. trackUpload and uploading hold saves, autosaves and section saves until the multipart upload completes; forms submit JSON. Core's `UploadTarget` is `{ resource, record?, action? }` or `{ page, action? }`: a resource's form, a record's, a resource or record action's modal, or a page's form or action, where a record page's `page` is its path on the record, as `Pages/Show` passes its slug. File props include the target and the stored URLs, and carry the opening action for footer-action uploads. A field without a target can't upload. Keep nested paths such as speakers.headshot and sections.sponsor.logo. Server refusals name the field's label, as save errors do.

`file-drop-zone.tsx` composes File Input for dropping, pasting and picking. Its field-named trigger opens the picker. Refusals name wrong-type and over-count files; announcements count the accepted files. A held single file uses a compact Replace zone named by the label. Hints give size and count limits and an image's ratio and dimension limits. Keep the list, grid and avatar layouts, square grid previews, stored names and URLs, local pending previews, download and open links, deletion permissions and `file-items.tsx` reordering. Multiple files prepend unless appendFiles; enforce the parallel, count and size limits before uploading. Core owns the queue and tokens.

Core uses UI SDK to prepare images with EXIF orientation for JPEG, PNG and WebP, a chosen or automatic crop and width reduction. Circle crops use transparent PNG; unsupported formats pass through. Dimension and ratio validation needs upright images, since the server reads headers. The lazy cropper offers pan, zoom, rotate, flip, aspect and dimension choices and a free-crop fallback. Closing it skips the image while its row reserves loading space. Upload progress uses the ProgressBar pattern over UI SDK's Progress.

### Rich content

TipTap stores HTML, optional JSON or null, which the server sanitizes. Match its allowed nodes and marks. Build the grouped arrow-key toolbar on UI SDK's Toolbar, with overflow, stickiness under `--sticky-offset` and floating controls. `tools-context.tsx` shares tool state; `toolbar-menus.tsx` owns the dropdowns. The link popover focuses its named URL input. Use the registry's focus (`ring-3 ring-ring/50`) and invalid rings. File Input's attachment controller takes part in upload waits and uses the token's data-id; stored and local sources stay apart until save. Custom blocks carry type, id and config, edit and remove frames and lazy validated form and preview dialogs. Stored previews load once per editor, block and config without reapplying form rules.

Use Trigger Menu for trigger-character lists. The rich editor's mentions and merge tags in `fields/rich-editor/mentions.ts` connect TipTap through TextEditorAdapter; discussions use textFieldAdapter. Both draw MentionList in the top layer. Mentions insert id and label, merge tags literal named braces; core's `./rich-content` supplies the searches. Await registered plugin extensions before drawing the editor.

Markdown uses the registry's Textarea, a selection toolbar and a DOMPurify-sanitized marked preview; shortcuts use matchesShortcut. Empty nullable content is null. markdownImage inserts token references and withImageSources restores permitted local previews after sanitizing; saving substitutes the stored URLs. Core's prose styles rich and Markdown display, collapsible sections and responsive grids.

## Lists and tables

DataTable uses server-driven TanStack v9. Its base includes the initial search, toolbar, headers, pins, presentations and pager; secondary controls load separately. `data-table.tsx` owns state, columns and the toolbar; `hooks/use-list-query.ts` owns visits, search, announcements and persistence; `hooks/use-table-scrolling.ts` owns sticky headers, shadows and pin offsets. `data-table-grid.tsx` draws the grid and statically imports RecordRows and RecordRow from `data-table-row.tsx`, which draw core's rows. `data-table-cells.tsx` holds the cells and the RowsContext shared with cards. `data-table-expansion.tsx` holds RowExpansion and ExpandToggle with their InfolistRenderer, which data-table.tsx imports lazily when shown. Keep expansion off the static rows path, so ordinary lists load no infolist or entries. A toolbar extraction adds prop names to the list's budget; measure it. Each record row uses `h-row` as its minimum density height, so comfortable and compact differ even with short content.

Load `table-state` for state changes. Its `@tanstack/table-core` companions (`core`, `table-features`, `table-state`, `custom-features`) aren't linked, since table-core isn't a direct dependency. Read one at `node_modules/@tanstack/table-core/skills/<name>/SKILL.md`. Halogen requires `table.Subscribe` from `@tanstack/react-table` for narrow subscriptions, forbids `@tanstack/react-store`, its useSelector and useCreateAtom included, and keeps React Compiler off.

One toolbar combines search, priority actions, polling, Filters and View. A selection replaces the toolbar but keeps the headers. View lazily holds sort, group, columns and saved views, and takes in the filters below list `md`. Visits keep state and scroll, replace history and request RECORD_PROPS, the query and the query-dependent widgets. The schema comes once; relationship-filter choices use their own prop. Treat the server's TableQuery as authoritative. listParams encodes search and search_columns, sort levels, group, tab, page or cursor, per_page and filter pairs. An empty `filter[]` suppresses defaults; `group=` clears the default grouping.

Declare tableFeatures once. Use createColumnHelper and helper.columns for mixed column kinds, controlled functionalUpdate, manual sorting and paging, enableMultiSort with MAX_SORT_LEVELS and rowCount. Draw table.FlexRender without destructuring prototype methods. Persist the layout and query by user, tenant and list, without totals. Explicit URLs win, then default saved views, then the remembered query; withoutQueryPersistence clears the persisted query.

A reorderable list draws `data-table-reorder.tsx`: core's sortable over the rows, which sends the dropped order and shows it at once with `withRecordOrder`.

Global and column search coexist in tables and cards, named Search plus the column. without_global_search still allows column searches. Placeholder text comes from the server or a locale ListFormat of column labels. The default debounce is 500ms; blur and Enter commit. Announce results and offer refinement for searchCapped. Header clicks sort; Shift adds up to five levels with numbered arrows, and only the first owns aria-sort. View provides default, single and current multi-sort choices for cards too.

RecordGroup supplies the server's order, key, title, start and count. groupRows, groupParam and joinGroups share headings, collapse, default clearing and infinite joins. Empty summaries have no cells. Lazy tabs reserve height, select the query's, the default or the first tab, show deferred count and colour badges and reload them on visits; content uses TabsPanel.

Selection spans pages with Shift ranges and matching-query all or except within limits. Search and filter changes clear the selection; paging keeps it. Bulk export sends keys or exclusions. Cards appear below window `sm` unless opted out, or at all widths for columnsLayout, sharing rows, actions, selection and grid. Split, stack and panel support collapsed content. Automatic placement draws the title once even if its column is a badge or description, followed by badge, description and meta, and leaves out unplaced fields. Align title columns. Links stay tabbable; cards have no focus stop.

RecordRows sets the table body's rows root; RecordRow keys rows by record. Up, Down, Home and End move one tab stop. Enter on the row follows its link; Space on the row or `x` inside it selects through onRowToggle. Focus or a click within a row moves the stop. Removing the focused row moves focus to its replacement or the last row. Inputs and open popovers keep their keys. ROW_KEYS feeds the shortcuts, and `hooks/use-row-navigation.ts` supplies useHasRowNavigation to report mounted rows. Core's `css/patterns/record-row.css` draws inset `--color-ring` shadows on cells, pinned cells included. recordClick handles page and simple-modal links, selection, expansion or preview, and leaves out interactive descendants, data-without-click and completed text selections. Row tint and striping include pinned cells through colour roles.

Editable controls load behind small skeletons, use header names and keep click ownership and commit and cancel behavior. Only an authorized CellEdit supplies the key, version and update URL; other cells draw values. The shared cellWrite serializes optimistic requests and shows inline alerts.

RowExpansion fetches Index's optional expansion through http with the expand key and the kept list URL, then draws InfolistRenderer. Embedded tables can't expand. Read-only tables leave out state, selection and actions and draw values. Lazy empty states use the schema's wording, icon, actions and host content; a narrowed no-match state offers Reset.

Follow the framework's pagination links and cursors. The panel's controls support length-aware, simple and cursor paginators without UI SDK Pagination's page count (P58). Length-aware lists offer numbered and extreme pages and All within selection limits; simple and cursor paginators have no total. Container thresholds: the summary at `xl`, page size at `lg`, its label at `3xl`, numbered pages at `5xl`, Go to page at `6xl`. Narrow layouts keep previous, current and next where they apply. Hide an empty first-page pager; focus and scroll the caption on page turns. withoutPagination hides the size and numbered controls but keeps supplied previous and next links. pageTurn carries totals; cappedTotal draws count+ without last, numbered pages or Go to page. recordsTotal may be null; never claim totals for uncounted bulk actions or exports.

InfiniteScroll merges cursor records, abilities and groups without changing URLs, and resets on independent visits. Poll record props only, pause during saves and after page one of infinite lists, and persist the pause by owner and list. Client-side lists receive all rows and lazy models: server search and sort stay until they load, then router.replace updates the local query; tabs and filters still visit. TanStack's includesString folds case, not accents, and matches one string rather than the server's word splitting.

Saved views use a lazy menu and naming and deletion dialogs for apply, copy, save, overwrite owned, rename, share, default and delete. Core handles ownership and sharing and compares queries without page or cursor. Serialize writes, disable pending items and apply a default redirect's layout.

### Filters, export and widgets

Dropdown and modal filters load behind triggers. Above and below layouts start at list `3xl` (48rem), sidebars at `4xl` (56rem); narrower containers use triggers. FiltersPanel is a named, optionally collapsible group. Window widths below `sm` use a sheet; list widths below `md` move filters into View. Forms fit 14rem columns, four by default, with a configured width and max height. alwaysOn includes mandatory, active and user-added filters, with a lazy Add filter for the rest. Defer defaults behind triggers or explicit deferFilters; Apply batches changes, and live rules and fields debounce 500ms.

Dispatch recognized filter components and ignore unknown names. Multiple selects use counts and checks and bracket-form data-selected styling. Searchable, server and over-seven choices use a combobox, a phone sheet and virtualization beyond 100. Name triggers by label and value. Query filters encode 1; ternary filters encode 1, 0 or absent. Trashed choices describe deleted visibility; date ranges use presets, time and from..until. QueryBuilder writes typed constraints, operators, inverses and positioned Or rules under filter[builder], within nesting and count limits, with complete submissions and stable ids. Custom filter forms use FormRenderer, nested keys, server errors and indicators, field clearing and Reset. Non-removable chips have no removal button.

Load the import and export dialogs on opening. Export chooses visible columns, the format and the list or selection scope without paging, and starts as a write. Streaming downloads are one-time; queued exports notify when complete. Import reads CSV and workbook headers for mapping. Core examines the first 64 KiB, handles BOM UTF-8 and UTF-16, otherwise valid UTF-8 or Windows-1252, respects headerOffset and picks delimiters outside quotes. Workbooks are read on the server. Submit the chosen or guessed mappings, leave out unassigned columns and link the sample CSV; the server validates the entire file before importing.

Dashboard filters sit above the widgets or in a counted header modal. Validate before widget queries, keep the form during reloads, request choices at the dashboard's URL and persist valid filters by identity and dashboard (D22); applying none clears them. Widgets use GridLayout, 14rem defaults, spans and container visibility. `widget:{name}` data is immediate, Deferred or WhenShown, with sized skeletons, independent retry and polling after writes. Stats and home use tile-grid. Charts draw the declared Recharts types, accessible disclosure tables, formatted axes and tooltips, partial, empty and comparison states and CHART_LABELS_HOOK. Stats include a value, icon, comparison, description, sparkline and link. Table widgets use namespaced resource tables and reload their own prop.

## Notifications and keyboard behavior

Core's `toast.ts` coordinates mounting, translation, the panel's path, placement and opening the database drawer. The lazy `toaster.tsx` owns UI SDK's createToaster, the queue, ToastRegion, logical side and align stacking and the translated region name. Draw status and custom icons, colours, the title, text or HTML, actions, renderer buttons and close. Keep the surface and body contrast, map danger to error and a persistent duration to Infinity, and apply proseClass to the server-sanitized bodyHtml.

The renderer's `lib/toast.ts` returns a promise once it has imported the toaster and any icon and notification-actions chunks and inserted the toast. Those imports run outside Suspense. Await toast() when the caller must know the insertion has finished.

Flash handlers show every toast in order. Http failures keep the page and show the 429 flash or the refusal wording. Notification links and runUrl buttons close first when configured; keep the server's scheme and authorization checks. Undo uses undoUrl and UNDO_ACTION or a named inverse. Dismissal checks in a microtask whether Undo was clicked; otherwise forgetUndo's DELETE waits for writes. Report changed and unauthorized records that undo kept. App mounts the toaster after hasToasts; the layout preloads it after paint, and early messages stay queued. Its region sits beside Inertia and uses UI SDK's Button rather than the Inertia-dependent panel button.

Bell polling requests only the unread count and waits for writes; null hides the count on a storage failure. The drawer loads the optional databaseNotifications and queued-export links, with broadcast count updates. Queued-action progress, `components/action-progress.tsx`, sits below the topbar, offers DELETE cancellation and refreshes through live props or write-paused polling. ProgressBar passes the value to UI SDK's Progress; the root owns the ARIA range and value and the indicator the fill size, with Halogen's token-based track and fill. Use announce for task changes.

Shortcuts use UI SDK's syntax: mod, alt or shift plus a key, space-separated alternatives and a literal `?`. Scope and runnable state gate registration; reread the single-key preference on each press (WCAG 2.1.4). Modified shortcuts work inside inputs, single keys outside them. Top layers arbitrate, and controls keep the keys they handle. The boot reserves the palette, `?` and the form's mod+s. Use UI SDK's registration and matchesShortcut for editor tools and row keys rather than modifier handlers. The pinned beta supports physical punctuation with Alt and Shift, and the boot permits it; the schema's Alt+Shift+Slash becomes `alt+shift+/` rather than depending on a typed `?`.

CommandDialog supplies the palette, fuzzy groups and shortcut hints. The server-authoritative global search uses http and useAsyncOptions with debounce and cancellation. Keep identity on recent records and simple-resource create links. The shortcut sheet reads the runnable registrations when opened and formats platform hints and ariaKeyshortcuts. Row navigation leaves fields and popups their keys.

## Tokens, patterns, themes and security

Core's tokens define light and dark colours, surfaces, boundaries, type, radii, elevation, layers, gaps, motion, densities and sticky offsets (D45). The preset imports shadcn, tw-animate and the patterns, supplies utilities and breakpoints and scans core's classes. Keep the registry's names. JavaScript themes and highlighting read CSS variables.

Use the colour map's roles for primary, success, warning, info, danger and gray: solid, hover, foreground, subtle or surface, and text as defined. Surface text and icons need 4.5:1; control boundaries, focus rings and state fills need 3:1. Apply roles to rows, banners and toasts, pressed and checked controls and charts; unnamed series use chart-1 through chart-5. Decorative borders differ from input's 3:1 boundary and border-strong. Read-only controls are clear and dashed; disabled controls inset and muted. Background, inset, card and popover surfaces sit with dialog overlays.

Light surfaces rise by shadow, dark ones by lightness. In dark mode each surface up is lighter: the card stands at least 1.1:1 off the page, the popover above the card, the menu's highlighted item (`--accent`) at least 1.1:1 off the popover, and the hairline at least 1.25:1 off a card, which `tokens.test.ts`'s dark-surface checks hold. Dark mode's primary solid and hover keep less chroma than light mode's. `Panel::colors` derives its shades in `rust/halogen/src/branding/palette.rs` and `go/branding_palette.go` against the default theme's surfaces, keeping 85 % of the brand's chroma for the dark solid and hover, and both tests pin the same shades of `#3654d5` and `#1447e6`; a change to the dark surfaces moves `tokens.css` and both palettes together.

Type roles: body 14/20, small 12/16, label 14/20 medium, section 16/24 semibold, page 24/32 (20/28 on phones), stat 30/36. Use tabular figures. Radius derives from 0.375rem, shadows from elevation. The raised, sticky, shell, overlay and toast layers can't replace the browser's top layer. Layout uses p-page at 16, 24 and 32px, region, section and field gaps, p-section, topbar utilities, 1280px content, a 320px aside and 14rem column minima.

The shell's data-halogen-density selects the density. The default, small and large control heights are 2, 1.75 and 2.25rem in the comfortable density, the registry's `h-8`, `h-7` and `h-9`, and 1.75, 1.5 and 2rem in the compact one; rows are 3 and 2.5rem, with tighter padding and gaps in compact. Size what sits beside the registry's controls with the token utilities, `h-control`, `size-control`, `min-h-control`, `h-control-sm` and `size-control-sm`, rather than `h-(--control-h)`, and use size-hit, h-row and h-nav-item; nested comfortable regions restore the defaults. A height class passed to a registry primitive sits beside the primitive's own, which the registry's `cn` keeps, so choose the primitive's size variant that matches first. Coarse targets grow to 44px; hit-area gives small controls 24px mouse and 44px coarse targets. The renderer's app.css gives coarse-pointer tabs at least the control's height in both dimensions and lets the list fit or scroll. Keep the target width for short labels.

CalloutView reserves min-h-11 for control actions, fitting h-7 buttons and vertical insets even with a short heading. In core's `css/patterns/section.css`, a collapsed section card's header keeps the `--section-inset` bottom padding, within section-aside too, because the hidden body supplies none. Flat and compact sections use their own spacing rules. Fix renderer or pattern code, and leave the registry output intact.

Use the motion duration and easing tokens, and reduced-motion fades of at most 100ms with slide, zoom and spin suppressed. Core's prose covers editor and notification headings, lists, quotes, code, links, images, tables, details and grids. Keep fonts as files with assetsInlineLimit 0, since the CSP refuses data URLs. Nonced branding styles derive contrast and override font families; components can't assume token values. Token tests cover themes and densities, blending, sizing, the control heights, the dark surfaces' steps and layers. Fix variables rather than assertions, and check contrast in browser states under the UI SDK skill.

### Stylesheets, public hooks and host API

The exported app.css is React::STYLESHEET, so its source ships. Its first import, `@import '@ui-sdk/core/layer.css'`, places UI SDK's layer before Tailwind and provides the initial popup and RTL rules. Tailwind uses source(none), core's preset and tokens and a relative `@source '..'`. A host's theme imports app.css and adds sources, for one ordered Tailwind pass. Panel::theme replaces app.css, and a theme crate's preset layers its stylesheet over it (`theme_preset`); appearance uses explicit root and dark overrides. Keep fonts.css separate, with hashed vendor URLs, because the host's CLI doesn't copy fonts. A plugin's stylesheet imports core's `plugin.css` and is compiled with the Tailwind CLI.

The Forge's `build:theme` compiles the renderer's `app.css` and the demo's components into `rust/examples/demo/public/build/halogen/theme.css`, so core, renderer and demo class changes affect it. Follow [Build output and CI](#build-output-and-ci) to verify and restore it. The public hooks are data-halogen-layout, navigation, page-header, table, form and chart-labels (CHART_LABELS_HOOK); data-halogen-shell marks the first paint. The browser suite covers the first five, and the chart corpus and visual checks the labels. data-halogen-sub-navigation stays internal until it is documented and tested as public.

The host entries are core, core/registry, react and react/app.css. Core exposes the wire, custom and element types, formatters, the translator, colours, storage and openDatabaseNotifications; the registry includes editor extensions. React exposes AppLayout and LayoutProps, DataTable, FormRenderer and useFormStore, Icon, UnknownComponent and toast, hooks, patterns and selected primitives. Follow `src/index.ts` for the exact exports and keep their documentation aligned. Keep the internal button-group, calendar, chart, command, kbd, navigation, sidebar, slider, toast and standalone-toggle wrappers and the registry's useIsMobile private until a host needs one. UI SDK needs no tooltip provider, portal or select scroll buttons.

Import maps share core, the registry, Inertia's core, React, the JSX runtime, React DOM, Inertia's React adapter, Halogen's React package and TipTap's core. UI SDK stays one instance without an import-map entry. Hosts compose the exported primitives; the scaffold's Vite config externalizes `/^@ui-sdk\//`, so direct imports can't duplicate behavior. Add renderer exports for the primitives a host actually needs.

Core's cspNonce reads `<meta property="csp-nonce" nonce="...">`. UI SDK reads that meta tag for its runtime style elements. Pass the nonce to Inertia, charts, the rich editor and CodeMirror's EditorView.cspNonce, and nonce every other style element. P46 permits unsafe-inline style attributes but requires nonces on style elements. Use documented parts and styling rather than hand-written inline primitive-slot styles. ProgressBar leaves the indicator's sizing to Progress. Same-origin asset modules and elements need no extra directive. The browser suite's `csp.spec.ts` checks the page kinds for violations.

### Messages and icons

Put every text the renderer shows in core's catalog, `packages/core/lang/en.json` (D17), which CI copies into `rust/halogen/resources/lang/en.json` and `go/lang/en.json`. Core types MessageKey from it; components use useTranslator and layouts translator(props), CLDR counts included. Show resolved host labels unchanged; UI SDK supplies keyboard names. Core's string lint, `packages/core/scripts/lint-strings.mjs`, which core's and the renderer's `check` run, rejects user-facing literals outside the catalog: text between tags, naming attributes and English-reading literals. It skips the registry's English defaults, which callers localize. The `halogen` crate's tests check that the catalog has every key that Halogen looks up. Tests default to English page props.

Schema icons validate against lucide-static at LUCIDE_VERSION. Pin the same renderer release; conformance checks equality. icon.tsx lazily loads DynamicIcon or registry nodes with a sized, loading-counted placeholder. Use named imports for local icons and panel aliases for replaceable icons, built-in action aliases loaded with actions included. Supply menu fallbacks. Hashed icon assets are immutable; the separate icon-runtime chunk keeps their caching (D13).

## Scenes, docs frame and conformance

The framework-free Scene lives in `packages/conformance/src/scene.ts`. React's `preview/scene.tsx` supplies scenePage and SceneView for the corpus tests, the preview tests and the frame. scenePage supplies `/admin`, English and UTC, translations and scene-specific props. SceneView dispatches forms, infolists, lists and relation tables, widgets, render hooks, custom pages, ActionScene, ResourcePageScene and NotificationScene.

List scenes accept query and paginator overrides, groups, tabCounts, searchCapped and savedViews. listProps merges them and grants sample rows their abilities and actions. Header-action tables use RelationManagerTable. Forms bind the real store, options, errors, actions and live props. Element scenes keep layout events and server header actions. Action scenes use the real runner to open the named action and reserve the measured dialog height plus breathing room. ResourcePageScene draws Index, Create, Edit and View with the real layout, props and header actions, and leaves out unavailable widgets, managers and sub-navigation. Action and resource scenes leave out navigation and the topbar.

NotificationScene is `{ toasts: Notification[] }`. The frame's Toasts invokes the real toast() in order, forces a persistent duration for inspection and dismisses on unmount. Loading stays mounted until every insertion promise resolves, which covers the icon and actions imports outside Suspense before the frame reports rest.

The toaster is fixed to the frame's window. Its wrapper reserves the tallest toast's height plus 12px per additional toast and 16px at each edge. Read the content's scrollHeight rather than the growing toast box for a correct first resting height. ResizeObserver watches the children of `[data-slot="toast-content"]`, whose sizes change with font loading and width wrapping; the content fills a box that the toaster sizes. MutationObserver passes added content parts to ResizeObserver. Initial, resize and removal reports keep the stack's height. Scenes default to bottom-end and show persistent toasts, without timeout or other placements.

runCorpus mounts every supported schema version's corpus from `conformance/corpus`, which `@halogenhq/conformance`'s build bundles, and checks lucide equality, layout contracts, semantic assertions, unknown components, console errors and axe's WCAG 2.2 A and AA. runElements checks the plain element fixtures in `packages/conformance/elements` for properties, events, naming, live state, values, header actions and axe. Use a fixed data-halogen hook with whole-text equality only when that hook is the contract. The corpus is written from the contract and Halogen's rules, never from one language's output; a released version is frozen by its checksums (`conformance/corpus/v1.sha256`), so extend it with separate case files and appended checksum entries, each mapped to its declaration in `conformance/parity/cases.json`, and never edit an existing case. Builder parity (`cargo test -p halogen --test parity` in `rust/`, `go test ./halogentest/parity` in `go/`) proves that each language's builders emit it. Corpus content leaves out shell props; test the shell, tenant and navigation in the renderer's tests and the browser suite. The Rust bundle passes `assert_renderer_conforms::<React>()`, which checks the bundle's files, its shared modules' entries, a manifest entry under `React::PAGES` for each page of `PageComponent::ALL`, the stubs and the stylesheet.

### Preview frame, protocol and sizing

Build the independent frame with the renderer's preview script.

```shell
npm run build:preview --workspace @halogenhq/react -- --outDir <folder>
```

`vite.preview.config.ts` sets the preview root, a relative base, no public directory and file-based fonts. The default output, `preview/dist`, sits outside the panel bundle and the published package. A lazy `import.meta.glob` loads only the requested `rust/examples/shop/previews/<section>/<page>/<n>.json`, addressed as `?scene=forms/text-input/3`. Unknown names fail. Frames can share scripts, styles and fonts.

The [halogenhq.dev](https://halogenhq.dev) website is built and deployed by hand from its separate repository. No workflow here deploys it. The site builds the frame from the committed sources and scenes without Rust and embeds one frame per marked sample over light and dark PNG posters. Check the integration there when changing embedding or layout.

`main.tsx` imports the panel's CSS and fonts and initializes createInertiaApp from explicit scenePage props and SceneView, apart from the production app.tsx. Rendered marks the first committed render through an effect. `?appearance=dark` selects the dark theme. Iframes isolate styles and Inertia's history. Cancel router visits in before; http.setClient answers only decoded `fields/{field}/options` requests from scene.options, with case-insensitive search. Missing options and other requests throw HttpNetworkError. Local controls work; the prepared list state supplies server sort, group and filter results instead of requests. index.html clears the layout's min-height and adds 1.5rem of scene padding, so the document's height tracks the content.

Keep the website's handler consistent with the frame's protocol:

| Message | Direction | Meaning |
|---|---|---|
| `{ halogenPreview: { appearance: 'light' \| 'dark' } }` | Parent to frame; accepted only from window.parent | Select the theme |
| `{ halogenPreview: { height } }` | Frame to parent on measured height changes | The rounded-up document height from ResizeObserver on document.documentElement |
| `{ halogenPreview: { ready: true } }` | Frame to parent, once | The scene is at rest |

Ready follows Rendered's commit and `preview/rest.ts`'s atRest(). After two animation frames establish a drawn frame, atRest collects:

- Running animations with finite end times from document.getAnimations(), CSS animations and transitions included.
- document.fonts.ready while fonts load, after layout requests the scene's fonts.
- whenLoaded() while Loading is mounted for a Suspense fallback, an icon placeholder or a toast insertion.

An empty set resolves. Otherwise Promise.allSettled accepts cancelled animations as settled and checks another drawn frame. Fields can request icons and fonts after loading; inserted toasts can start entry transitions. Endless animations are ignored, so spinners allow rest. Imports outside Suspense must keep Loading mounted until they are ready, as Toasts does. Content whose size settles after it appears needs resting measurements and ResizeObserver on its independently sized parts, as toast content does.

The website's integration reserves preview boxes, shows the light and dark posters and reveals frames on ready. Derive reserved heights and responsive poster ranges from the website's actual docs layout, its sidebars, table of contents, padding, borders and scrollbars included; they aren't frame constants. Keep the reserved minimum after ready and accommodate taller height messages from reader input. Investigate height changes at rest without input that shift surrounding content or leave gaps.

Inspect standalone frames at 286, 433 and 661px in both appearances, and at the website's measured limiting widths when its layout changes. A standalone frame posts to its own window, so a listener there receives ready. Capture after ready with the viewport's height set to the posted document height; include measured dialogs and toasts, and remeasure after width changes. An arbitrarily tall viewport misplaces fixed overlays.

`previews.test.tsx` eagerly reads the committed JSON, requires scenes, draws through scenePage and SceneView, awaits lazy content and non-empty text and rejects unknown components and console errors. Widget cases disable ResizeObserver for Recharts' initial jsdom size. Toast cases stub scrollHeight and offsetHeight and the initial and explicit ResizeObserver reports, to verify the resting height during entry and later wrapping. atRest's tests stub frames, fonts, getAnimations and loading counts for chained loads and fonts, finite and cancelled animations and endless spinners. A delayed toast-import mock proves that rest waits for insertion. Shop's docs_previews owns extraction, missing values and scene drift. Appearance in a browser needs separate checks.

## Build, loading and verification

The renderer's build writes `packages/react/dist/panel` with the base `/vendor/halogen-react/`: app.js, app.css, fonts.css, manifest.json, the shared modules' runtime entries and hashed assets. Its inputs mirror the Rust `SHARED_MODULES`: core, the registry, Inertia's core and the renderer's runtime entries. Strict preserveEntrySignatures shares modules without importing app.js or unversioned runtime entries. CommonJS wrappers list React's installed exports; app.js is the shell's facade, and the stylesheets are independent inputs. The renderer contract's tests check the files, the manifest and the shared entries, and the browser suite checks delivery. Core and conformance build libraries; the renderer's `build:lib` externalizes dependencies for hosts.

Use standard import() and React.lazy, one module per import and Rolldown's documented splitting. A dynamic module must avoid static imports from eager consumers, or splitting fails with INEFFECTIVE_DYNAMIC_IMPORT. Keep the concrete boundary between the static data-table-row and the lazy data-table-expansion. For immediate host render hooks, page resolution awaits the shared registry promises and definitions; keep the direct rendering of loaded components and defined non-page elements rather than introducing a lazy suspension after that wait.

The root view preloads the first page's chunks from the bundle's manifest, the entry's imports and then the page's own chunk and its imports, keyed by `React::PAGES` and `React::EXTENSION` (`src/pages/Resources/Index.tsx`). Moving or renaming a page file changes its manifest key, which `assert_renderer_conforms` checks.

Load modals before forms. Defer import and export, secondary list controls, filters, saved views, selection, tooltips, tabs, groups, cards, expansion, empty states, polling, infinite and client models, top navigation, the tenant menu, the palette, the shortcut sheet, charts, dashboard actions, non-basic controls, layouts and editors and the toaster until needed. Lists load form controls at first only for a concrete need. Keep sized placeholders and disabled triggers.

Every renderer Suspense boundary comes from `@/components/suspense`, whose fallback mounts Loading. Icon placeholders also mount Loading. Imports awaited outside boundaries keep Loading mounted until they complete, the preview's Toasts included, until toast() inserts them. whenLoaded() returns a promise while anything loads and undefined otherwise; the frame awaits it before reporting rest. Direct React boundaries and uncounted imports bypass this, and no lint detects them, so review added lazy components and extracted files; `suspense.test.tsx` covers the fallback's and the content's loading counts.

CodeMirror's shared highlighting is a substantial separate chunk that only the editor and the entry load. Measure gzip rather than assuming a fixed cost. Keep heavy core entries separate. The build's groups are icon-runtime, the shell's app chunk and the shared field kernel; other UI SDK parts travel with their components' chunks, so controls bring their own dependencies. `lib/cn.ts`, with `cn/config`'s engine, is a chunk of its own, `cn`, which the layout, the pages and the fields import and the shell doesn't; the package's default `cn` travels in the field kernel with the registry's primitives.

Measure gzip before adding a heavy dependency or raising a budget, and record the measured increase and its reason in the phase and the commit. Additional chunks can lengthen preload lists (P38 T38.9). `packages/react/package.json` owns the size-limit globs and gzip limits of three budgets: the shell, which every page loads; the posts list's page and table; and the posts list's whole first load, the shell, the layout, the page and every chunk and icon they import. The whole-load globs list the chunks by name and can match later chunks too, so read the manifest's static import closure when interpreting a result, and add a chunk that the closure gains to the list. Run `npm run size --workspace @halogenhq/react`. Core's main entry joins the shell; consumer-specific framework-free rules belong in separate core entries, and renderer-specific rules with their components. The browser suite's `posts-table.spec.ts` measures the login page's JavaScript, the demo's asset modules included, against the limit in that spec and annotates the result, apart from the size-limit globs.

### Build output and CI

A checkout can serve the panel without Node because each published crate or Go module carries the files it embeds. Copy the bundle as real files and the catalog from core.

| Source | Rust copy | Go copy |
|---|---|---|
| `packages/react/dist/panel` | `rust/halogen-react/dist` | `go/react/dist` |
| `packages/core/lang/en.json` | `rust/halogen/resources/lang/en.json` | `go/lang/en.json` |

The fifth path is `rust/examples/demo/public/build`. It holds only `halogen/theme.css` from `build:theme` and the asset module, `halogen-extensions.js` and `halogen/*.js`, from `build:halogen`. CI alone commits these five outputs. Keep them out of agent branches and pull requests. Commit the contract copies in `rust/halogen-schema/contract/v1` and `go/schema/contract/v1` with each change to `contract/v1`.

#### Verify a local build

Run these commands from the repository root after `npm ci`.

```shell
npm run build
rm -rf rust/halogen-react/dist go/react/dist
cp -R packages/react/dist/panel rust/halogen-react/dist
cp -R packages/react/dist/panel go/react/dist
cp packages/core/lang/en.json rust/halogen/resources/lang/en.json
cp packages/core/lang/en.json go/lang/en.json
rm -rf rust/examples/demo/public/build
npm --prefix rust/examples/demo run build:theme
npm --prefix rust/examples/demo run build:halogen
npm run check
```

Rebuild the demo binary to embed the bundle or set `APP_DEBUG=true` to read it from disk. Keep the local build through the tests and browser suite. Follow the order in `.claude/workflows/halogen-phase.js` and restore the output and remove added hashed chunks just before committing.

```shell
git restore --source=HEAD --staged --worktree -- rust/halogen-react/dist rust/halogen/resources/lang/en.json rust/examples/demo/public/build go/react/dist go/lang/en.json
git clean -fdq -- rust/halogen-react/dist rust/examples/demo/public/build go/react/dist go/lang/en.json
```

#### Check a pull request

Both `.github/workflows/tests.yml` and `.github/workflows/bench.yml` build from the commit under test. Their `frontend` jobs run `npm ci` and `npm run build`, copy the bundle and catalog into both backends, then clear `rust/examples/demo/public/build` before running `build:theme` and `build:halogen`. The demo's Vite config preserves the output directory so the theme survives the asset build. Starting with an empty directory keeps obsolete chunks out.

| Artifact | Contents | Jobs that replace the committed output |
|---|---|---|
| `frontend-build` | Rust bundle and catalog copies and The Forge's theme and asset module | `tests` runs `rust`, `databases`, `plugin-template`, `skeleton`, `e2e` and `mcp-authorization-server`. The Rust benchmark runs in `bench`. |
| `go-copies` | Go bundle and catalog copies | `tests` runs `go` and `go-databases`. The Go benchmark runs in `go-bench`. |

The `tests` workflow checks every bundle, catalog and contract copy against its source. The `bench` workflow runs on pushes to `main` and on pull requests that change `rust/halogen*/**`, `rust/examples/demo/**`, `go/**`, `packages/core/**`, `packages/react/**`, `package.json`, `package-lock.json`, `.node-version`, `rust/Cargo.toml`, `rust/Cargo.lock` or `.github/workflows/bench.yml`.

The `assets` workflow runs `npm audit`, then builds before `npm run check`, `npm run types:check`, `npm test` and size-limit. Its `extension` job type-checks and builds the demo's components in a separate project against the packed core and renderer.

#### Build and deploy from main

A push to `main` starts `build` when it changes a watched path. These include the inputs to The Forge's binary, so a Rust change can trigger a deploy even when the bundle and catalog stay the same.

- The contract and frontend live under `contract/**`, `packages/core/**` and `packages/react/**`.
- The root files are `package.json`, `package-lock.json` and `.node-version`.
- The Rust workspace files are `rust/Cargo.toml` and `rust/Cargo.lock`. The crates are `rust/halogen/**`, `rust/halogen-macros/**`, `rust/halogen-react/**` and `rust/halogen-schema/**`.
- The workflow also watches all of `rust/examples/demo/**` and its own file, `.github/workflows/build.yml`.

With the `halogen-bot` GitHub App token, `build` checks out the latest commit on `main`. It builds the workspaces, copies the bundle and catalog into both backends, checks those copies and the contract copies, then builds the theme and asset module in an empty `public/build`. If any of the five outputs changed, it commits as `halogen-bot[bot]` and pushes with the same token. The commit message includes `[skip ci]`, so the push starts no workflow.

The `demo` workflow in `.github/workflows/demo.yml` runs when `build` completes on `main`. A successful run deploys The Forge from the latest commit on `main` to [demo.halogenhq.dev](https://demo.halogenhq.dev), even if there was nothing to commit. Any other build result skips the deployment. Both workflows also accept manual runs on `main`.

### Checks

After a core or renderer change, rebuild the full hashed bundle and the demo's theme, and review the visual baselines for appearance changes. The root check covers neutrality, Knip, the props types and each workspace's check. The renderer's check covers formatting and lint, the `cn` import included, strings, UI SDK's agent attributes in the binary-marked bundle, replaced-library names across the maintained paths, unsupported data-selected variants, registry output and arbitrary values. `ui:check` compares the files with shadcn's live registry output and can fail without a local change when the registry moves: regenerate with the pinned CLI and review, without hand-editing the output or reverting generated fixes. Its exclusions cover historical roadmap research, changelogs, fonts and screenshots. The browser suite's oxlint enforces semantic selectors and its hook allowlist; types:check includes the page-map proofs.

### Tests

Follow UI SDK's installed `references/testing.md`. The renderer's Vitest defaults to Node; DOM suites declare `@vitest-environment jsdom`. Core's tests use Node. The renderer's setup stubs the top layer, focus, animation, scrolling, geometry and media, elementFromPoint, elementsFromPoint and the editor's Range bounds included, and supplies English usePage defaults. __UI_SDK_STRICT__ turns development warnings into test failures. Remove body-level announcers after each test, so delayed messages can't leak.

Await lazy content, but assert the first commit synchronously where that is the contract. app.test.tsx holds resolution until a render-hook component arrives; lib/registry.test.tsx and host-element.test.tsx verify that loaded code and defined tags draw without a fallback; render-hook.test.tsx checks renderHooksOn's scope selection. Keep these checks when changing page loading or registry caching.

Use renderHook and rerender for hooks, setPlatform for platform behavior, checkPattern for Halogen's patterns, Enter and full-date gridcells for date commits and EditorView.findFromDOM for CodeMirror. Drive IntersectionObserver in visibility tests; mock Deferred's fallback when the data is irrelevant and assert the requested props. jsdom's axe disables layout- and canvas-dependent contrast; token and browser tests cover it. Keep suites independent and order-insensitive.

Choose the verification by the behavior changed:

- **Compositions of shipped components:** check Halogen's names, values, callbacks and submissions, Space on switches and checkboxes, dialog buttons with Cancel, focus restored after dialogs and menus, required-empty submissions and absent state attributes. Check assembled patterns where useful, without repeating the library's component tests.
- **Core primitives:** mount with `@ui-sdk/core/testing`, drive the relevant keys, typing, clicks and drags, then checkPattern, checkServer and checkDirection where supported. Cover arrows, tab stops, Space and Enter and state attributes, perform the skill's break-it check and report its count. For vertical rows, prove that Left and Right do nothing in both directions instead of checkDirection's horizontal expectation. Pick up sortable items before direction tests. Test drawn pages too, with user-event where fireEvent lacks browser defaults.
- **Behavior beyond jsdom:** check top-layer placement, layout, focus-moving keys followed by typing, typeahead timing, focus rings over pinned cells and contrast in the browser suite, `conformance/browser`, under `testing-halogen`.

### Upgrade the primitive stack deliberately

Read UI SDK's release notes since the pin, P58's Gaps and the linked issues. Pin identical exact core versions in `packages/core/package.json` and `packages/react/package.json`, with the matching React package in the renderer. Run npm install to update the root lock and relink the packaged skills through prepare, and include package-lock.json and skills-lock.json with the bump. Reread the installed skill and API guides for the affected behavior.

Verify the shadcn release, inspect `add --diff`, regenerate untouched wrappers with `--overwrite`, and align the ui:check and stack commands. `info --json` must identify ui-sdk. Regenerate and review registry mismatches. Adapt callers with public APIs and remove the workarounds for resolved issues with their Gaps entries, boot refusals and workaround-only tests. Keep behavioral regression tests. Reassess the Number Input requirements and the other Gaps against the release rather than assuming coverage.

Run the root build, check, types and tests, the budgets and `testing-halogen`'s browser, axe and visual checks against the local build and copies. Inspect changed images and update the intended baselines. Keep the bundle, the copies and the demo's output through the tests and the browser suite, then restore them just before committing, as [Build output and CI](#build-output-and-ci) says. Record the measured budget reasons. Rewrite this skill whole, as `AGENTS.md` asks, and describe the upgrade in CHANGELOG.md. For TanStack Table, bump the package, run npm install, include both locks and reread the installed table-state skill.
