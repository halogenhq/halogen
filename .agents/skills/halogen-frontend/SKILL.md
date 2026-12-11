---
name: halogen-frontend
description: Develop Halogen's framework-free core, React renderer, conformance binding and docs preview frame. Covers package boundaries, types generated from the contract, registry and elements, Inertia requests, forms, lists, navigation, widgets, notifications, UI SDK (with the ui-sdk skill that @ui-sdk/core ships) and TanStack Table (with its table-state skill), tokens, themes, accessibility, CSP, localization, builds, budgets, tests and upgrades. Use for packages/, the root npm workspace and rust/halogen-react/dist.
---

# Developing Halogen's frontend

Follow D57 when placing behavior. `packages/core` (`@halogenhq/core`) holds framework-free wire types, rules, stores, registry, custom-element contracts, colours, page cards, UI SDK primitives, tokens and pattern CSS. `packages/react` (`@halogenhq/react`) draws them through pages, layouts, components, hooks and thin bindings. The `halogen-react` crate, in the Cargo workspace under `rust/`, embeds the panel bundle in `rust/halogen-react/dist`; CI alone commits that output. `packages/conformance` supplies the framework-free corpus and element suites that each renderer binds.

Load `writing-laravel-rust-packages` for Rust renderer contracts, assets, import maps and props, `halogen-components` for components end to end, and `testing-halogen` for verification. Application `resources/js` belongs to `inertia-frontend`. `writing-halogen-docs` governs preview samples and alt text; this skill governs their drawing, the preview frame and its protocol with the website.

Root `prepare` links dependency-owned skills into `.agents/skills` under the installation rules in `AGENTS.md`. Read the installed versions so the guidance matches the packages:

- **`ui-sdk`**, from `@ui-sdk/core`: load before adding or changing a primitive, keyboard behavior or interactive control in core or the renderer, or investigating a suspected UI SDK defect. Follow [UI SDK, the documented way](#ui-sdk-the-documented-way).
- **`table-state`**, from `@tanstack/react-table`: load before changing Table state reads, control or subscriptions in `DataTable`. Follow Halogen's constraints in [Lists and tables](#lists-and-tables).

## Work from the checkout's contracts

The private root npm workspace, at the repository's root, covers `packages/*`, `rust/examples/demo` and `rust/examples/demo/e2e` under one lock file. `.node-version` selects Node 24. Root `npm ci` runs the skill-linking `prepare`; CI requires a matching `skills-lock.json`. The Forge uses workspace packages and path crates. The root pins `lucide-static`, whose icon nodes are the schema's validation source.

Root `npm run check` runs `neutrality:check`, Knip and workspace checks, in that order, and needs no Cargo tool. `knip.jsonc` checks unused code in the npm packages while excluding The Forge and its E2E. The crates' unused dependencies are cargo-machete's, run as `cargo machete` in `rust/` (`testing-halogen`). Build before `check`: its bundle and tree checks inspect dist. Root `types:check`, `test` and `build` dispatch through `--workspaces --if-present`; scope a command with `--workspace @halogenhq/react` or another package name. Run `npx oxfmt` from the package to select its `.oxfmtrc.json`. The E2E folder has none: use `npx oxfmt -c ../../../../packages/react/.oxfmtrc.json` in `rust/examples/demo/e2e`. Renderer Vite/Vitest resolves core and conformance through `@halogenhq/source` so stale library output cannot hide source changes.

For demo development, set `APP_DEBUG=true` in `rust/examples/demo/.env` and run `npm run watch --workspace @halogenhq/react`. Debug asset delivery reads `halogen_react::React::DIST` when the directory exists; reloading receives the rebuilt files. The demo theme at `public/build/halogen/theme.css` replaces `app.css`. Rebuild it after renderer or demo class changes with `npm --prefix rust/examples/demo run build:theme`, and rebuild demo components with `npm --prefix rust/examples/demo run build:halogen`. Keep these local builds through tests and restore them immediately before committing.

Choose APIs from code and applicable primary references. Verify external versions against registries before adding dependencies with `npm install <pkg> --workspace <name>`. Use documented imports, caching and build facilities rather than custom optimization machinery.

## Keep the framework boundary enforceable

The neutral crates (`halogen`, `halogen-schema`, `halogen-macros`) and packages (core and conformance) name no UI framework, adapter or framework-specific library in source, comments, stubs or tests. React stays in the renderer package and crate.

`neutrality:check` searches its configured neutral source, test, view, message and manifest paths for whole-word, case-insensitive `react|tsx|jsx|vue|svelte`. Core/conformance lint configuration is exempt so it can name forbidden imports. `npm ls` must find no React, React DOM, Vue or Svelte in either package. Restricted imports also cover framework icons, charts, editors and adapters; only the framework-free core members of the Inertia, UI SDK and Table families belong there.

| Concern | Owner |
|---|---|
| Schema, page props, shared props, paginators, flash, query string, uploads and broadcasts | The contract, `contract/v1`, generated by json2ts into core's `contract.gen.ts` |
| A host's or plugin's component props | The `<name>.schema.json` beside the component, which the generators write and json2ts types |
| Conditions, values, queries, patches, requests, formatting, storage, image and file rules | Core, with framework-free dependencies and tests |
| Keyboard or pointer behavior built from UI SDK blocks when no suitable component exists | A core `definePrimitive` over `@ui-sdk/core`, drawn by the renderer |
| Drawing, hooks, adapters and framework icons, charts, editors and tables | React renderer |
| Shared store | Core rules and a thin renderer binding |

Move framework-free behavior with the dependencies it needs. Consumers import directly from core; remove redundant renderer wrappers, aliases and re-exports. Do not re-export another package's names. Core's main entry joins the shell; framework-free logic used by only one lazy chunk stays beside its renderer component unless a separate core entry fits it.

## Core modules and exports

Use the responsibilities in `packages/core/src` to locate rules:

| Modules | Contract |
|---|---|
| `contract.gen.ts`, `types.ts`, `version.ts`, `realtime.ts` | Generated schema, PageComponent, page props, SharedProps, the paginators, the flash and the broadcasts' payloads; VERSION and LUCIDE_VERSION typed by the contract's constants; handwritten LayoutProps and Inertia sharedPageProps (`SharedProps & PageProps`, since a generated interface has no index signature)/flashDataType/layoutProps augmentation; the broadcast event names, each checked against the contract's `BroadcastEvent` |
| `components.ts`, `custom.ts`, `elements.ts` | AnyComponent, isBuiltin/isLayout/isPresented, built-in grid placement and the exhaustive `unreachable` end of every renderer switch; host props, element interfaces and HALOGEN_CHANGE/HALOGEN_LAYOUT |
| `form-store.ts`, `field-text.ts`, `expr.ts`, `mask.ts` | JSON decoding, defaults, repeater values, transforms and upload waits; required marks, code-point counts and blur validation; conditions and masks |
| `table-layout.ts`, `record.ts` | Persisted order, visibility, pins, widths and density; record keys/URLs, recordTitle `$title`, cellState `$cells` and breadcrumbs |
| `i18n.ts`, `format.ts`, `color-map.ts` | Translator, MessageKey and CLDR; panel-locale dates/numbers; COLOR_CLASSES and colorClass |
| `writes.ts`, `errors.ts`, `undo.ts` | Request coordination, patches and failures; error descriptions and refusedWriteToasts, including 410; undo URLs and cleanup |
| `navigation.ts`, `toast.ts`, `user-storage.ts`, `remember.ts` | Navigation placement and active groups; toaster mounting, translation, placement and drawer opening; identity-scoped persistence and drafts |
| `cache-tags.ts`, `csp.ts`, `derive.ts`, `login.ts`, `member.ts`, `prose.ts`, `url.ts`, `width.ts` | Shell rules and shared utilities |

The main `.` entry keeps shell needs such as navigation, undo and colours together. Registry and consumer-specific rules use separate entries that arrive with their page or control:

- `./registry`: host components, pages, elements, icons and editor extensions.
- `./upload`, `./image`, `./rich-content`: upload targets, queue and stored names; UI SDK image preparation; mention searches, block forms/previews and attached-image Markdown.
- `./chart`, `./import`: chart labels, empty/partial buckets, comparisons and CHART_LABELS_HOOK; file headers and mapping.
- `./sortable`, `./stepper`, `./rows`: Halogen's three primitives. Sortable combines `createReorder` and announcements. Stepper provides one roving wizard-step group with unreachable steps `aria-disabled`. Rows combines `createRovingFocus` and `createFocusRecovery` into one tab stop keyed by record; `ROW_KEYS` feeds the shortcut sheet.
- `./table`: query, sort, group, search, pagination, selection and saved views, including a visit's RECORD_PROPS and parameters, namespaced embedded queries, debounce, totals, the announced page summary, group joins, ranges, exclusions and URLs.
- `./filters`, `./date-filter`, `./query-builder`: placement, apply behavior, options, summaries, chips and trashed states; range presets/endpoints; encoded rules, Or groups, operators, inverses, limits and value types.
- `./heading`, `./record-modal`, `./page-cards`: withHeading; RECORD_MODAL, RECORD_MODAL_VISIT and `?create=1`/`?edit=<key>` URLs; standalone cards and grouped intervening components.
- `./tenant-menu`, `./number-input`: ten-tenant search and filtering; locale parsing/formatting with exact large integers.
- `./discussions`, `./collaboration`: threads, mentions and unread state; field-document synchronization.
- `./tokens.css`, `./preset.css`, `./fonts.css`: variables, Tailwind/pattern utilities and Fontsource faces.

A JavaScript entry needs an `exports` key with `@halogenhq/source`, a `vite.lib.config.ts` input and a description in the index's entry comment. The Vite/unplugin-dts library build emits entries and ships the English catalog used by MessageKey declarations. Core peers on Inertia core, depends on framework-free UI SDK, fonts/CSS and collaboration packages, and renders nothing. Moving Markdown or prose logic into core also requires moving its runtime dependencies, such as `marked` and `dompurify`, if that logic uses them.

Change the wire in the contract, `contract/v1`, by its README's rules, then run `npm run contract:types --workspace @halogenhq/core`, which runs json2ts over the contract's files and writes `contract.gen.ts`; core's `check` regenerates it and fails on a difference. Never edit generated types directly. Each definition is a named type (its `title`); a definition that is an object of open values reads as `unknown`, and a tuple as a fixed-length array. The Rust types change in the same commit: `rust/halogen-schema/tests/contract.rs` validates and round-trips the corpus and the presence cases, and page-prop assertions reject unknown props, so update every side together. Run core's Node tests independently and with `--sequence.shuffle`; they need no framework resolution.

Use `userStorageKey(name, owner, path)` for browser state, taking the owner from `auth.user` and the tenant URL. Lists, searches, columns, dashboards, polling and discussions are user/tenant scoped: `halogen:list:7:/admin/posts` or `halogen:list:7@https://example.com/admin/forge:/admin/posts`. Recent records store `storageOwnerKey` with their data. Logout uses `forgetUserStorage` while retaining browser preferences such as `halogen:single-key-shortcuts`. Storage refusal in private windows must remain harmless.

## Host registry and elements

Asset modules register into the single core registry shared by the import map. Their registration code imports no framework:

- `registerHalogenComponent(name, () => import('./map-picker'))` registers fields, columns, entries, widgets and render hooks. `registerHalogenPage(name, load)` registers pages.
- `registerHalogenElement(name, tag, load)` registers a module that defines its tag. Use a lowercase custom-element name with a hyphen, outside the reserved `halogen-` prefix.
- `registerHalogenIcon(name, iconNode)` registers lucide `[tag, attributes][]` nodes for `Icon::custom`.
- `registerHalogenEditorExtensions(name, load)` registers default-exported TipTap extensions for `RichEditorPlugin::NAME`, sharing `runtime/tiptap-core.js`. Editors load each plugin combination once; a failed plugin logs its error and leaves the editor usable.

Components, pages and elements share collision checks. Component names cannot be built-ins; page names cannot start with `Halogen/`; element names obey both restrictions. Icons and editor extensions have separate duplicate checks. Read entries through `registered*`. `loadAssetModules` imports each URL once and remembers failures. `describeMissing(t, name, urls, isBroken)` localizes failed registering modules, failed component code, unregistered names and absent asset modules. Missing host pages use the error page within the persistent layout.

Renderer `lib/registry.ts` keeps each host component's loading promise and chosen rendering component by name. `loadHostComponent(name)` starts the registered loader once and returns its promise, or `undefined` for an unregistered name. Rejection logs the error, marks the load failed and settles the promise so page resolution can finish. On first use, `hostComponent(name, broken)` chooses the loaded component itself, `broken` after failure, or one `React.lazy` over that same promise while loading. It retains that choice per name to preserve state. `HostComponent` supplies `UnknownComponent` with `isBroken` as `broken`.

A settled import promise alone does not make a first `React.lazy` render synchronous: lazy has no preload and still suspends once. Await `loadHostComponent` before the first `hostComponent` lookup when the component must paint with its page. For render hooks, Inertia resolution owns that wait as described in [Pages and persistent shell](#pages-and-persistent-shell).

Core `defineHalogenElement(name)` caches its promise, loads the definition module once, checks `customElements.get(tag)` and resolves to the tag or `undefined`. Failed loads and modules that define no registered tag log errors. Do not use `whenDefined`, which cannot settle when a module defines nothing. Renderer `HostElement` uses the registered tag directly when the platform defines it and no `onLayout` callback is supplied, rendering in the first commit without a fallback. Otherwise it uses the definition promise and suspends. A page element with `onLayout` still suspends once: its connection announces layout, which the layout accepts after mounting. Failure draws `UnknownComponent`.

Every renderer implements core's `elements.ts` contract. Assign props as properties before connection and on subsequent renders; setters redraw values. Map field `id` to `controlId`, page `title` to `pageTitle`, and `ariaDescribedBy` to `describedBy`. Fields bubble `halogen-change` with the value in `detail`; blur is native `focusout`. Pages emit `halogen-layout` for title and breadcrumbs; server header actions stay renderer-owned. Use light DOM for external labels and theme utilities, mounting/unmounting on connection/disconnection. `HostElement` uses React 19 property delivery, `onhalogen-change` and `onBlur`. Halogen retains the custom field's labels, help and errors.

## Renderer sources and installed tooling

Manifests select React 19, Inertia 3, Vite 8/Rolldown and Tailwind 4 with `@tailwindcss/vite`. `components.json` selects shadcn `ui-sdk-nova`; registry commands use CLI `4.24.1` with the `ui-sdk` base. UI SDK core and React are pinned to `0.1.0-beta.25`, with identical exact core pins in core and the renderer (D54). TanStack React Table is pinned to `9.3.1`. Use manifests and `skills-lock.json` as the checkout's version authority.

The renderer uses schema-matched `lucide-react`, Recharts with shadcn (D18), TipTap 3 and declared extensions, `marked`/`dompurify` for Markdown, and CodeMirror 6 with JSON and Lezer highlighting. Inter and JetBrains Mono are self-hosted. Vitest, jsdom, Testing Library/user-event, axe-core and size-limit provide verification. Knip checks unused npm code; cargo-machete, run in `rust/`, is the Rust crates' unused-dependency gate.

Use UI SDK's primitive base and supplied components or blocks. Do not add another headless base, toast, command or shortcut library or compatibility wrappers. Track missing behavior in its owning phase, correct stale specs during implementation and prepare an upstream vercel-labs/ui issue for the maintainer. Preserve identical exact UI SDK pins. Do not depend directly on `@tanstack/react-store` or `@tanstack/store`; Table must share its store instance. Keep React Compiler disabled for this integration; read Table issue #6677 and installed guidance before changing the constraint.

| Source | Responsibility |
|---|---|
| `src/app.tsx` | createInertiaApp; page/layout resolution awaiting asset modules and immediate render-hook definitions/code; host/missing pages, nonce, document language/direction, flash/errors and lazy toaster; no provider or CSS import |
| `src/index.ts`, `src/css/app.css` | Host API and exported stylesheet |
| `src/pages/**` | PascalCase PageComponent files: Dashboard/Error, Auth, Resources Index/Create/Edit/View/Related, Pages/Show, Activity/Index and OAuth/Authorize |
| `src/layouts/**` | Persistent application shell and auth layout |
| `src/components/fields`, `layouts`, `entries`, `widgets` | Controls, editors/uploads/image editing, layout dispatch, values, charts, stats, tables and dashboard filters |
| `src/components/actions`, `columns`, `filters` | Action runners/modals, cell dispatch/editing/writes and filter compositions |
| `src/components/form-*`, `data-table*`, `relation-managers` | Form chunks/fields/layouts; table state/grid/cells, record rows and separate lazy expansion; relation and simple-resource forms |
| `src/components/patterns`, `ui` | Shared compositions and unedited registry output |
| Other components | Loading-counted Suspense, renderers, host components/elements/hooks, navigation, toasts/drawer, palette, shortcut sheet, import/export dialogs, record modal and visibility loaders |
| `src/hooks` | Renderer hooks: breakpoints, list queries/scrolling, record-modal state, row-navigation presence, live fields/records, shell sidebar, key bindings and the rest of `use-*` |
| `src/lib` | Thin core bindings and renderer helpers: forms, i18n, timezone, toast, writes, registry loading, page map, table features, modal width, clipboard, passkeys, realtime and shared code highlighting |
| `src/types/index.ts` | Core LayoutProps parameterized by framework action nodes |
| `src/corpus.test.tsx`, `src/previews.test.tsx` | Conformance binding; committed scene rendering, toast sizing/loading and frame rest detection |
| `preview/scene.tsx`, `preview/main.tsx`, `preview/rest.ts`, `preview/index.html` | Shared scene binding, standalone docs frame, protocol and `atRest` |

`lib/pages.ts` satisfies PageMap, a `Record<PageComponent, ...>`; `pages.test-d.ts` proves missing loaders fail tsc. Add variants with their loaders. Registry pages and elements receive `PageHeaderActions`. Use kebab-case filenames and named exports for components, hooks and lib. Hooks use `use-*` filenames in `hooks/` unless cohesive with a component folder; pages and layouts use default exports. Knip checks unused files, exports and dependencies, with registry primitive exports exempted.

Split components beyond about six hundred lines into cohesive siblings. Static imports share the importer's loading path, so a sibling split alone retains the chunk and budget. Keep lazy parts in modules that eager code does not import statically; mixing paths defeats splitting and raises Rolldown's `INEFFECTIVE_DYNAMIC_IMPORT` warning. Extracted files that draw lazy content use `Suspense` from `@/components/suspense`.

Core `MAX_WIDTHS` maps page widths; `lib/modal-width.ts` maps dialog/sheet widths from `sm`. Confirmations and slide-overs default to `md`, while content, field and footer-action dialogs default to `2xl`.

Make content follow its container. The responsive settings (`ResponsiveCount`, `ResponsiveColumnSpan`, `ResponsiveOrder`) have `default` and sizes `xs` (20rem) through `7xl` (80rem). `fields/grid.tsx` maps placement to inherited custom properties for columns, span, start, order and choices, with complete classes such as `@3xl:grid-cols-(--grid-columns-3xl)`. Forms, infolists, lists (`@container/list`), cards and widget grids establish containers. For window-dependent behavior, `hooks/use-breakpoint.ts` supplies `useIsBelow(ScreenSize)` from theme `--breakpoint-*` values and matchMedia, starting at the first render. Mobile cards and responsive sheets use `sm`; shell navigation uses its configured breakpoint.

## UI SDK, the documented way

Load the installed `ui-sdk` skill for control work. `.agents/skills/ui-sdk` links to `node_modules/@ui-sdk/core/skills/ui-sdk`; consult that version's skill and documentation before GitHub or ui-sdk.dev.

- **Read the relevant installed guides.** Start with `node_modules/@ui-sdk/react/docs/llms.txt`, then Composition, API, state attributes and reasons for the component, plus applicable composition, events, styling, popups, forms, lists, controllers or rendering topics. Shortcuts and async options have hook guides. Search `docs/core.md` headings for primitives. Guide names differ from registry names: ToggleGroup uses `toggle.md`, RadioGroup `radio.md`, DropdownMenu `menu.md`, OTP `otp-input.md`. Do not infer beta APIs from `dist/*.js`. Where docs and declarations leave uncertainty, use the throwaway Vitest probe in `references/create-component.md` and report the documentation gap.
- **Choose a shipped component before writing a role.** Follow `references/build-interface.md`: Trigger Menu for mentions; File Input for drops, pastes and picking; Password Input, Progress, Toolbar, Tabs/panels and other documented components. Handwritten listboxes, menus, dialogs, tablists, switches, sliders, radiogroups, toolbars, trees, focus-moving handlers, live regions or measured popups alongside UI SDK require explicit justification. `roadmap/research/ui-sdk-conformance-2026-12-10.md` maps the compositions. Number fields use the spinbutton over core `./number-input` to retain unreadable input for server validation and exact large integers. UI SDK Number Input uses number values and reverts, clamps and snaps on commit; P58's Gaps records the behavior required for adoption.
- **Build missing behavior in core from public blocks.** Follow `references/create-component.md` and `references/patterns.md`: specify the WAI-ARIA pattern and define one primitive using the relevant blocks (`createRovingFocus`, `createListbox`, `createGridFocus`, `createSelection`, `createTypeahead`, `createFocusRecovery`, `createReorder`, `createPopup`, `announce`). Draw it with `createParts`. Slots own roles; ARIA and data attributes expose state; stable value/id keys identify parts. Supply the `agent` key and style primitive slots in CSS rather than inline. Follow `sortable`, `stepper` and `rows`.
- **Preserve registry output verbatim.** Run the pinned `npx shadcn@4.24.1` in `packages/react` with `components.json`'s ui-sdk-nova; `info --json` must identify ui-sdk. Commit wrappers exactly, including client directives. Formatting excludes them; `ui:check` dry-runs the registry and checks the skip report. Fix registry defects upstream, composing around them in callers until released output contains the fix.
- **Apply Halogen's precedence.** D53 defers the agent bridge (`createAgent`, `data-agent-*` and `references/agent-ready.md` testing) until after v1. `bundle:check` rejects `data-agent-`; primitive `agent` keys declare no actions. Retain named controls, UI SDK parts and change callbacks. D45 selects the registry and Halogen tokens instead of `web.css` and `--ui-*`. Comments explain only a non-obvious why under `AGENTS.md`.
- **Investigate defects and prepare reports for the maintainer.** Follow `references/report-a-bug.md`: reread the guide, reproduce with UI SDK parts alone, compare the pin with `npm view @ui-sdk/core version`, and search `gh issue list --repo vercel-labs/ui --state all`. Registry defects belong to shadcn-ui/ui. Prepare title, body, reproduction and search results; do not file or comment. Put a caller workaround's issue link in one explanatory comment and track it in the phase's Gaps so upgrades can remove it with its associated checks.

Apply the installed composition guidance together with shadcn's ui-sdk rules:

- Use `render={<Link ... />}` composition and preserve semantics. Avoid `asChild` and `nativeButton`. Tooltip, direction, CSP and toast providers are unnecessary; app.tsx synchronizes `<html dir>`.
- Select roots own placeholders and data-backed `items`. Preserve slider scalar/range shapes and name thumbs. Accordion/ToggleGroup compositions use documented string values, mixed checked state uses `indeterminate`, dates use ISO, ranges use `[start, end]` or null, and times use `HH:MM`/`HH:MM:SS`. Set ComboboxChip value; inspect `onValueChange(value, details).reason` when the cause matters.
- Select-only comboboxes use `virtualFocus` to retain trigger focus and keep empty content/list mounted for aria-controls. Name tablists, connect `TabsPanel`, include AlertDialogDescription and preserve NavigationMenu disclosure semantics. Check assembled patterns with `checkPattern` without duplicating shipped component tests.
- Restrict menus to items, groups and separators. Searchable tenant controls are popovers of links/buttons so pointer focus cannot interrupt typing.
- Name controls that surrounding labels cannot name: time spinbuttons, range thumbs, searches, editable cells, CodeMirror and calendar triggers/navigation. Use catalog keys and button-triggered toggleable tooltips for touch explanations.
- Declared popups occupy the browser top layer without portals. Exclude `[popover]` from child selectors; overflow and z-index cannot fix popup positioning. Do not add `z-*` to popup content. Keep dialog forms outside parent forms through `container` where needed. Sheets use `ui/sheet.tsx`, as the discussion sheet does.
- Logical `side` start/end yields physical `data-side` left/right. UI SDK boolean attributes are empty strings. Shadcn `data-selected:` matches `data-selected="true"`; use `data-[selected]:`, `in-data-[selected]:` or `group-data-[selected]/...:` for UI SDK selection. `tree:check` rejects `data-selected:` and `data-selected/` outside registry output. Presence-based open/closed/checked/unchecked/disabled/active variants work; use starting/ending-style for transitions. Treat `data-slot` as an internal styling hook, not a host theme or scenario API.
- Key changing lists by stable id/value so focus, popovers and inputs stay with their item.
- ResponsiveDialog uses a bottom sheet below `sm` and a centred dialog above. Select breakpoint-based presentation explicitly for action, View, select-option and block dialogs and filter/View/search popovers rather than touch-driven automatic presentation.
- Follow P35 initial focus: danger heading, otherwise submit or first field. Restore focus to a surviving menu trigger. Localize pending/list announcements and use `announce` after `prepareAnnouncements` for changes without focus. UI SDK announces danger toasts assertively.

Compose caller behavior for calendar months, chip removal names, slider thumbs, select triggers, toaster placement, sidebar controls, modal widths and colour roles. Shared patterns are PageHeader, Section, ResizeObserver priority-plus Toolbar, ActionButton, FilterTrigger, SelectionBar, EmptyState, Banner, DescriptionList, StickyActionBar, StatusBadge, ProgressBar, MentionList and ResponsiveDialog/Content, backed by core pattern CSS. Test compositions in `patterns.test.tsx` and extract repeated parts into patterns.

Use tokens, preset utilities and logical directions (`ms-`, `pe-`, `start-`, `text-start`). Add tokens/utilities instead of arbitrary sizing or durations; remove a `values:check` exception when its final arbitrary value disappears. Direct UI SDK imports cover parts without registry wrappers: editor toolbar/toggle/MenuCheckboxItem, cropper, async options, SelectClear, date/time parts, SliderValue, tree, colour picker, OTP, Trigger Menu, File Input, Password Input, Progress, shortcuts/announcements, `@ui-sdk/react/primitive`'s `createParts`, and notifications' Button outside Inertia. Prefer an existing wrapper; use `ui/sheet.tsx` for sheets.

## Pages and persistent shell

Inertia `resolve` in `app.tsx` loads the page and persistent layout alongside the panel's asset modules. App-layout pages await those modules; auth-layout pages await them when the panel supplies render hooks. After registration, `renderHooksOn(page)` selects all hook components whose page/resource scopes match. Resolution awaits `defineHalogenElement` for registered elements or `loadHostComponent` for renderer components, excluding entries with `propsKey`. Their definitions/code arrive before the page paints, keeping immediate hook content with the page. Host-page resolution follows the module wait; built-in pages and layouts load alongside it.

`components/render-hook.tsx` shares that selection: `useRenderHook(hook)` filters `renderHooksOn(usePage())` by hook, preserving registration order. Immediate entries receive `{ props: item.props }`. Entries with `propsKey` wait through `WhenVisible` for optional `renderHookProps`, then receive the matching value; resolution leaves their code loading to that later render. Keep scope selection and rendering aligned.

Layouts take title, optional heading/subheading, breadcrumbs, actions and width. Browser titles join title and panel.brandName with a spaced middle dot (U+00B7). Format through core with the panel locale and `useTimeZone`, rather than browser defaults. Instants follow the chosen zone; calendar dates and wall times preserve their day/time.

Use `linkCacheTags(panel.path, url)` for prefetched links and invalidate `resourceCacheTag(slug)` on writes so cached lists refresh. Send non-visit options, live state, uploads, mentions, blocks, expansion and undo through Inertia `http`, preserving XSRF and shared callbacks. UI SDK `useAsyncOptions` uses this client too.

Deferred props use skeletons. Widgets/managers use `WhenShown`: its IntersectionObserver requests only the missing prop, waits for writes or loads eagerly when asked, avoids visibility reload races and considers rescued props settled. View entries retain `WhenVisible` (D33). Tab badges defer tabCounts; tenant choices stay optional until the menu opens.

Member error pages retain the panel layout, breadcrumbs, Go back and panel.homeUrl/path; guests receive a standalone login offer. Core `describeError` covers status wording, policy 403 and retained-download 410. Missing host pages supply their own descriptions. The dashboard is home; panels without a dashboard draw navigation cards.

`app-layout.tsx` keeps the sidebar mounted. `hooks/use-shell-sidebar.ts` shares breakpoint/openMobile state across sidebar, topbar, navigation and user controls. Dock at `panel.sidebar.breakpoint` (default `lg`); use a sheet below, including for noncollapsible navigation. Registry fixed-`md` behavior cannot implement this. Core `navigationPlace` selects sidebar, top navigation or withoutNavigation. Persist nav-main groups; collapsed icon groups become menus. Top navigation uses NavigationMenu above the shell breakpoint and an overlay sidebar below. The topbar retains brand/breadcrumbs without navigation.

The sidebar header sticks at topbar height. Palette search carries its shortcut hint beside notification/user controls unless their placement puts them in the footer. withoutTopbar moves toggle/breadcrumbs into content and clears the offset; a panel without navigation has no sidebar toggle. Active groups share matches/hasActiveChild with server first paint. Sticky content, including editor toolbars, uses `--sticky-offset`, the shell's sticky height, to keep focus visible (WCAG 2.4.11).

When panel.tenant includes a menu, place it under the sidebar brand or after the topbar brand. Show avatar/name/label, authorized same-page tenant links, host URL/run items, profile/billing and registration. Opening requests optional tenants after `afterWrites` with skeletons. At ten tenants, `isTenantSearchable` and `filterTenants` provide popover search ignoring accents, case and spaces. withoutSwitcher keeps items but omits choices; without_tenant_menu omits the menu and its hooks.

Breadcrumbs truncate, drop a lone duplicate heading and obey withoutBreadcrumbs. Below `sm`, the first linked parent becomes Back while nonlinked server crumbs remain. SubNavigation names its Pages landmark, uses absolute authorized URLs and aria-current, supports start/end/top, and scrolls horizontally when narrow. Preserve active cluster breadcrumbs/navigation.

Resource pages use `withHeading` for title, heading, subheading and final crumb. `recordTitle` reads `$title` for Edit/View, recent records and toasts. Breadcrumbs represent the resource, nested parent, list, record and page where applicable. List/Edit/View/record/Related retain SubNavigation; Related uses the manager title once as its heading.

Simple-resource modal state lives in the URL through `recordModalUrl` and RECORD_MODAL_VISIT in `hooks/use-record-modal.ts`. Reload recordModal alone, retaining the list; editInModal is offered only on updatable rows. Lazy record-modal then relation-manager-form handle Precognition, conflicts, uploads and Create & create another. Closing replaces the URL and clears the prop. Honor modalAction width/slide-over and isolate its Suspense from list rows.

## Coordinate requests and realtime

The server's session lock runs one request of a session at a time (U19, D38), so none writes back a session that another changed meanwhile, but a flashed toast or errors still reach whichever request of the session comes next. Core `writes.ts` keeps the browser's requests apart as well: it tracks router start/finish and public http request/response/error callbacks synchronously.

| API | Meaning |
|---|---|
| isWriting | A writing visit is in flight |
| isRequesting | A visit/http request or released waiting write is in flight |
| subscribeToRequests | Observe request lifecycle changes; returns unsubscribe |
| afterWrites | Wait for writing visits |
| afterRequests | Release queued writes serially, reserving the turn until they start |
| withRecordPatch | Optimistically patch a record by key |
| retryingLockedSession | The `http` client that `createInertiaApp` gets: sends a request once more after the `Retry-After` of a session lock's `423`; a `423` without it, a password confirmation's, fails as it is |

A visit whose retry is refused again shows `errors.locked` as a refusal toast (`refusalToast`, with `405`, `413` and `503`), and the page stays. Precognition runs on its own client and gets no retry.

Wait before background reloads, polling, deferred loads and write-sensitive choices. Saves follow outstanding live state, uploads and requests. Navigation/relation-badge reloads on conflict landings must finish before merged retries. Disable pending saved-view items; cellWrite and runOptimistic wait on afterRequests. Keep form actions and live changes from racing saves.

Use Inertia optimistic visits with `withRecordPatch` for records and embedded records, sending versions. Inertia restores failures and editable errors stay at the cell. withoutOptimistic opts out. Record actions apply server-read patches. `onHttpException` displays refusedWriteToasts and returns false to retain the page. Optimistic actions take no input, close their modal on run and leave the trigger without a spinner.

Realtime uses Inertia live props through its Pusher transport, compatible with Reverb (D28/D33). After paint, app-layout lazily imports realtime for broadcasting panels. It loads pusher-js and configures live once; authorization uses http at the panel-provided broadcasting auth endpoint. Core's `realtime.ts` names the events (`RECORDS_CHANGED`, `NOTIFICATION`, `COLLABORATION_UPDATED`, `FIELD_FOCUS`, `CARET_AWARENESS`) and the contract types their payloads; the renderer's `lib/realtime.ts` only connects. Events carry record keys and writer ID rather than record data, so reloads retain policy/projection. Lists offer an update count and Refresh without moving rows. autoRefresh reloads and resets infinite lists. Without broadcasting, live falls back to LIVE_POLLING at 15 seconds unless overridden.

Edit's `use-live-record` waits for requests and merges untouched fields through mergeRecord. A banner reviews overlaps or deletion. Authorized presence sends field paths only, showing three avatars plus a count; core excludes inaccessible fields. Broadcast notifications become panel toasts.

## Forms, entries and repeated values

`useFormStore` binds one Inertia useForm of JSON values. Core handles decoding, defaults, transforms and upload waits; controls use the store and expr conditions. Submission excludes locked/disabled fields and fields hidden by live patches. Condition-hidden fields are omitted unless `dehydratedWhenHidden` retains their values.

Form/infolist pages use pageCards. Sections, contained tabs and flex/groups of independently carded children stand alone; intervening components share cards. Components that draw their own card, including Profile AI access, stand alone too. Section aside starts at container `3xl`; the server resolves bare column counts with 14rem minima. Flat sections space description, fields and footer without card padding. The table of contents sticks below the topbar. Auth shares the store/schema with page-specific external inputs.

Inline form labels change at grid `@sm`: heading uses one of three columns, control/helper/error the other two. A heading with hints/actions spans three as a subgrid, placing its label first and the rest above the control. Row fields keep their layout. Broad control selectors exclude headings and in-place popovers; preserve heading first-row/padding alignment. Infolist `EntryView` uses horizontal Field with items-start, a nonflexing label (`w-32`, `sm:w-40`, `flex-none!`, `pt-0.5`) and flexible value/helper column, aligning first lines.

FormRenderer draws text, textarea, checkbox, toggle, light layouts and content eagerly. Other controls, tabs/wizard and View entries use chunks. `form-chunks.ts` maps/preloads them; `form-field.tsx` dispatches controls, form context and placeholders; `form-renderer.tsx` handles layouts, content and visibility. Preload nested loaders on mount to avoid waterfalls. FieldPlaceholder reserves label/control space matching registry input `h-8` and coarse-pointer height. EditorPlaceholder reserves toolbar/body; LayoutPlaceholder reserves row/block. Cached chunks draw immediately; Login uses basic fields only. Form-action context supplies hint, affix and row actions with equally sized lazy menu, tooltip and confirmation triggers. Revealable passwords use Password Input with a catalog-named toggle; password autocomplete defaults to `new-password`, including Profile unless configured otherwise.

`useFocusFirstError(container, pending, failed)` focuses the first invalid field after a pending save fails. Typing validation leaves focus alone. Wizard draws core stepper: one tab stop, arrows, focusable `aria-disabled` future steps and `aria-current="step"` on the open step. Next validates with Precognition, passing the step body to useFocusFirstError on failure.

MFA pages use fixed forms for final-digit/passkey submission, recovery, provider/resend flows, proof per factor change and a once-only recovery-code dialog. uqr emits one SVG path. `lib/passkeys.ts` uses native WebAuthn JSON parsing/toJSON and capability checks. OneTimeCodeInput puts one autocomplete input under UI SDK OTP slots. Keep it outside `ui`, where registry generation would change subsequent client directives if it joined the set.

Date/time controls compose DatePicker/CalendarMonths, TimeControl/TimeInput or stepped selects; native mode uses browser inputs. usePickerParts splits/rejoins instants, wall times and dates in the selected zone. DateRangePicker is a core layout connecting both values/errors through RangeField to one range calendar. Number/money text modes use the spinbutton over core `./number-input` for locale separators/symbols, retained invalid input and exact digit strings for large integers; currency has a separate symbol. Apply the Number Input constraint in [UI SDK, the documented way](#ui-sdk-the-documented-way).

`fields/select.tsx` owns plain/searchable selects, `select-relationship.tsx` relationship search/option forms, and `select-parts.tsx` shared trigger/chip/option parts. Repeaters draw cards, table rows with hidden labels or simple fields. Table-repeater columns without explicit widths retain a minimum for horizontal phone scrolling; handles/actions match input height. `fields/item-list.tsx` supplies itemStore nested transforms and Builder's shared ItemList/ListItem/ItemActions. Preserve abilities, edits, aligned add controls and grouped/icon/search/column block choices, with item/block names in paths. `fields/sortable.tsx` binds core sortable through createParts: stable keys, drag/move attributes, pointer and Space/arrows/Home/End/Escape, localized announcements, retained focus and one commit on drop. Tag handles stop propagation to the combobox; disabling an end move must leave its chip usable.

Disabled toggle options use `data-disabled:opacity-50`: UI SDK marks focusable options with data-disabled, where native `:disabled` does not apply. Column-direction choices fill top to bottom as full-width flex blocks.

CodeMirror holds one EditorView and reconfigures value, name, description and read-only compartments. Editor and code entry share lazy code-highlight and token-based HighlightStyle; unrelated pages load neither.

### Live fields and uploads

Live fields send form state through http on change, blur or debounce. Apply required/hidden/disabled/options patches and untouched values, discard superseded responses, retain one waiting change and toast failures. Saves flush waiting state and await replies; changes wait during saves.

FileUpload calls core uploadFile at `{panel}/uploads` for a validated token. trackUpload/uploading holds saves, autosaves and section saves until multipart completion; forms submit JSON. UploadTarget identifies resource/form/record/action or page. File props include target and stored URLs, carrying the opening action for footer-action uploads. A missing target permits no upload. Preserve nested paths such as speakers.headshot and sections.sponsor.logo. Server refusals name the field's label as save errors do.

`file-drop-zone.tsx` composes File Input for dropping, pasting and picking. Its field-named trigger opens the picker. Refusals identify wrong-type/over-count files; announcements count accepted files. A held single file uses a compact Replace zone named by the label. Hints give size/count and image ratio/dimension limits. Keep list/grid/avatar layouts, square grid previews, stored names/URLs, local pending previews, download/open links, deletion permissions and `file-items.tsx` reordering. Multiple files prepend unless appendFiles; enforce parallel, count and size limits before uploading. Core owns queue/tokens.

Core uses UI SDK to prepare images with EXIF orientation for JPEG/PNG/WebP, chosen/automatic crop and width reduction. Circle crops use transparent PNG; unsupported formats pass through. Dimension/ratio validation requires upright images because the server reads headers. The lazy cropper offers pan, zoom, rotate, flip, aspect/dimension choices and free-crop fallback. Closing skips the image while its row reserves loading space. Upload progress uses the ProgressBar pattern over UI SDK Progress.

### Rich content

TipTap stores HTML, optional JSON or null, with server sanitation. Match its allowed nodes/marks. Build the grouped arrow-key toolbar on UI SDK Toolbar, with overflow, stickiness under `--sticky-offset` and floating controls. `tools-context.tsx` shares tool state; `toolbar-menus.tsx` owns dropdowns. The link popover focuses its named URL input. Use registry focus (`ring-3 ring-ring/50`) and invalid rings. File Input's attachment controller participates in upload waits and uses token data-id; stored/local sources stay distinct until save. Custom blocks carry type/id/config, edit/remove frames and lazy validated form/preview dialogs. Stored previews load once per editor/block/config without reapplying form rules.

Use Trigger Menu for trigger-character lists. Rich-editor mentions/merge tags in `fields/rich-editor/mentions.ts` connect TipTap through TextEditorAdapter; discussions use textFieldAdapter. Both draw MentionList in the top layer. Mentions insert id/label, merge tags literal named braces; core `./rich-content` supplies searches. Await registered plugin extensions before drawing the editor.

Markdown uses registry Textarea, selection toolbar and DOMPurify-sanitized marked preview; shortcuts use matchesShortcut. Empty nullable content is null. markdownImage inserts token references and withImageSources restores permitted local previews after sanitation; saving substitutes stored URLs. Core prose styles rich/Markdown display, collapsible sections and responsive grids.

## Lists and tables

DataTable uses server-driven TanStack v9. Its base includes initial search, toolbar, headers, pins, presentations and pager; secondary controls load separately. `data-table.tsx` owns state, columns and toolbar; `hooks/use-list-query.ts` owns visits, search, announcements and persistence; `hooks/use-table-scrolling.ts` owns sticky headers, shadows and pin offsets. `data-table-grid.tsx` draws the grid and statically imports RecordRows/RecordRow from `data-table-row.tsx`, drawing core rows. `data-table-cells.tsx` holds cells and the RowsContext shared with cards. `data-table-expansion.tsx` holds RowExpansion/ExpandToggle and their InfolistRenderer; data-table.tsx imports them lazily when shown. Keep expansion off the static rows path so ordinary lists avoid infolist/entries. Toolbar extraction adds prop names to the list budget; measure it. Each record row uses `h-row` as minimum density height, distinguishing comfortable/compact even with short content.

Load `table-state` for state changes. Its `@tanstack/table-core` companions (`core`, `table-features`, `table-state`, `custom-features`) are not linked because table-core is not direct. Resolve `intent load @tanstack/table-core#<name>` at `node_modules/@tanstack/table-core/skills/<name>/SKILL.md`. Halogen requires `table.Subscribe` from `@tanstack/react-table` for narrow subscriptions, forbids `@tanstack/react-store` including useSelector/useCreateAtom, and keeps React Compiler disabled.

One toolbar combines search, priority actions, polling, Filters and View. Selection replaces the toolbar but keeps headers. View lazily contains sort, group, columns and saved views, absorbing filters below list `md`. Visits preserve state/scroll, replace history and request RECORD_PROPS, query and query-dependent widgets. Schema is once; relationship-filter choices use their own prop. Treat server TableQuery as authoritative. listParams encodes search/search_columns, sort levels, group, tab, page/cursor/per_page and filter pairs. Empty `filter[]` suppresses defaults; `group=` clears default grouping.

Declare tableFeatures once. Use createColumnHelper/helper.columns for mixed column kinds, controlled functionalUpdate, manual sorting/paging, enableMultiSort/MAX_SORT_LEVELS and rowCount. Draw table.FlexRender without destructuring prototype methods. Persist layout/query by user/tenant/list without totals. Explicit URLs take precedence, followed by default saved views and remembered query; withoutQueryPersistence clears persisted query.

Global/column search coexist in tables/cards, named Search plus column. without_global_search still allows column searches. Placeholder text comes from the server or locale ListFormat of column labels. Default debounce is 500ms; blur/Enter commits. Announce results and offer refinement for searchCapped. Header clicks sort; Shift adds up to five levels with numbered arrows, and only the first owns aria-sort. View provides default, single and current multi-sort choices for cards too.

RecordGroup supplies server order/key/title/start/count. groupRows/groupParam/joinGroups share headings, collapse, default-clearing and infinite joins. Empty summaries have no cells. Lazy tabs reserve height, select query/default/first, show deferred count/colour badges and reload them on visits; content uses TabsPanel.

Selection spans pages with Shift ranges and matching-query all/except within limits. Search/filter changes clear selection; paging retains it. Bulk export sends keys or exclusions. Cards appear below window `sm` unless opted out, or at all widths for columnsLayout, sharing rows, actions, selection and grid. Split/stack/panel support collapsed content. Automatic placement draws title once even if its column is badge/description, followed by badge/description/meta, omitting unplaced fields. Align title columns. Links stay tabbable; cards have no focus stop.

RecordRows sets the table body's rows root; RecordRow keys rows by record. Up/Down/Home/End move one tab stop. Enter on the row follows its link; Space on the row or `x` inside selects through onRowToggle. Focus/click within a row updates the stop. Removing the focused row recovers focus to its replacement or last row. Inputs/open popovers retain their keys. ROW_KEYS feeds shortcuts and `hooks/use-row-navigation.ts` supplies useHasRowNavigation to report mounted rows. Core `css/patterns/record-row.css` draws inset `--color-ring` shadows on cells, including pinned cells. recordClick handles page/simple-modal links, selection, expansion or preview while excluding interactive descendants, data-without-click and completed text selections. Row tint/striping includes pinned cells through colour roles.

Editable controls load behind small skeletons, use header names and retain click ownership and commit/cancel behavior. Only authorized CellEdit supplies key, version and update URL; other cells draw values. Shared cellWrite serializes optimistic requests and displays inline alerts.

RowExpansion fetches Index's optional expansion through http with the expand key and retained list URL, then draws InfolistRenderer. Embedded tables cannot expand. Read-only tables omit state, selection and actions and draw values. Lazy empty states use schema wording, icon, actions and host content; narrowed no-match states offer Reset.

Follow framework pagination links/cursors. Panel controls support length-aware, simple and cursor paginators without requiring UI SDK Pagination's page count (P58). Length-aware lists offer numbered/extreme pages and All within selection limits; simple/cursor paginators have no total. Container thresholds: summary `xl`, page size `lg`, its label `3xl`, numbered pages `5xl`, Go to page `6xl`. Narrow layouts retain previous/current/next where applicable. Hide an empty first-page pager; focus/scroll the caption on page turns. withoutPagination hides size/numbered controls but keeps supplied previous/next links. pageTurn carries totals; cappedTotal draws count+ without last/numbered/Go to page. recordsTotal may be null; never claim totals for uncounted bulk actions/exports.

InfiniteScroll merges cursor records, abilities and groups without changing URLs, resetting on independent visits. Poll record props only, pause during saves and after page one of infinite lists, and persist pause by owner/list. Client-side lists receive all rows and lazy models: server search/sort remains until loaded, then router.replace updates local query; tabs/filters still visit. TanStack includesString folds case, not accents, and matches one string rather than server word splitting.

Saved views use lazy menu, naming and deletion dialogs for apply, copy, save, overwrite owned, rename, share, default and delete. Core handles ownership/sharing and compares queries excluding page/cursor. Serialize writes, disable pending items and apply a default redirect's layout.

### Filters, export and widgets

Dropdown/modal filters load behind triggers. Above/below layouts start at list `3xl` (48rem), sidebars at `4xl` (56rem); narrower containers use triggers. FiltersPanel is a named optionally collapsible group. Window widths below `sm` use a sheet; list widths below `md` move filters into View. Forms fit 14rem columns, default four, with configured width/max-height. alwaysOn includes mandatory, active and user-added filters, with lazy Add filter for the rest. Defer defaults behind triggers or explicit deferFilters; Apply batches changes and live rules/fields debounce 500ms.

Dispatch recognized filter components and ignore unknown names. Multiple selects use counts/checks and bracket-form data-selected styling. Searchable/server/over-seven choices use a combobox, phone sheet and virtualization beyond 100. Name triggers by label/value. Query filters encode 1; ternary filters encode 1/0/absent. Trashed choices describe deleted visibility; date ranges use presets, time and from..until. QueryBuilder writes typed constraints, operators, inverses and positioned Or rules under filter[builder], respecting nesting/count limits, complete submissions and stable ids. Custom filter forms use FormRenderer, nested keys, server errors/indicators, field clearing and Reset. Nonremovable chips omit removal buttons.

Load import/export dialogs on opening. Export chooses visible columns, format and list/selection scope without paging, starting as a write. Streaming downloads are one-time; queued exports notify when complete. Import reads CSV/workbook headers for mapping. Core examines the first 64 KiB, handles BOM UTF-8/UTF-16, otherwise valid UTF-8 or Windows-1252, respects headerOffset and selects delimiters outside quotes. Workbooks are read server-side. Submit chosen/guessed mappings, omit unassigned columns and link sample CSV; the server validates the entire file before importing.

Dashboard filters sit above widgets or in a counted header modal. Validate before widget queries, keep the form during reloads, request choices at the dashboard URL and persist valid filters by identity/dashboard (D22); applying none clears them. Widgets use GridLayout, 14rem defaults, spans and container visibility. `widget:{name}` data is immediate, Deferred or WhenShown, with sized skeletons, independent retry and polling after writes. Stats/home use tile-grid. Charts draw declared Recharts types, accessible disclosure tables, formatted axes/tooltips, partial/empty/comparison states and CHART_LABELS_HOOK. Stats include value, icon, comparison, description, sparkline and link. Table widgets use namespaced resource tables and own-prop reloads.

## Notifications and keyboard behavior

Core `toast.ts` coordinates mounting, translation, panel path, placement and database-drawer opening. Lazy `toaster.tsx` owns UI SDK createToaster, queue, ToastRegion, logical side/align stacking and translated region name. Draw status/custom icons, colours, title, text/HTML, actions, renderer buttons and close. Preserve surface/body contrast, map danger to error and persistent duration to Infinity, and apply proseClass to server-sanitized bodyHtml.

Renderer `lib/toast.ts` returns a promise after importing toaster and any icon/notification-actions chunks and inserting the toast. Those imports run outside Suspense. Await toast() when the caller must know insertion has finished.

Flash handlers display every toast in order. Http failures keep the page and show 429 flash or refusal wording. Notification links/runUrl buttons close first when configured; retain server scheme/authorization checks. Undo uses undoUrl/UNDO_ACTION or a named inverse. Dismissal checks in a microtask whether Undo was clicked; otherwise forgetUndo DELETE waits for writes. Report changed/unauthorized records retained by undo. App mounts the toaster after hasToasts; the layout preloads it after paint, and early messages stay queued. Its region sits beside Inertia, using UI SDK Button rather than the Inertia-dependent panel button.

Bell polling requests only unread count and waits for writes; null hides the count on storage failure. The drawer loads optional databaseNotifications and queued-export links, with broadcast count updates. Queued-action progress sits below topbar, offers DELETE cancellation and refreshes through live props or write-paused polling. ProgressBar passes value to UI SDK Progress; the root owns ARIA range/value and the indicator owns fill size, with token-based track/fill styling from Halogen. Use announce for task changes.

Shortcuts use UI SDK syntax: mod/alt/shift plus key, space-separated alternatives and literal `?`. Scope and runnable state gate registration; reread the single-key preference on press (WCAG 2.1.4). Modified shortcuts work inside inputs, single keys outside. Top layers arbitrate and controls retain handled keys. Boot reserves the palette, `?` and form mod+s. Use UI SDK registration/matchesShortcut for editor tools and row keys rather than modifier handlers. The pinned beta supports physical punctuation with Alt/Shift and boot permits it; schema Alt+Shift+Slash becomes `alt+shift+/` rather than depending on typed `?`.

CommandDialog supplies the palette, fuzzy groups and shortcut hints. Server-authoritative global search uses http/useAsyncOptions with debounce/cancellation. Keep identity on recent records and simple-resource create links. The shortcut sheet reads runnable registrations when opened, formatting platform hints/ariaKeyshortcuts. Row navigation leaves fields and popups their keys.

## Tokens, patterns, themes and security

Core tokens define light/dark colours, surfaces, boundaries, type, radii, elevation, layers, gaps, motion, densities and sticky offsets (D45). Preset imports shadcn, tw-animate and patterns, supplies utilities/breakpoints and scans core classes. Preserve registry names. JavaScript themes and highlighting read CSS variables.

Use colour-map roles for primary/success/warning/info/danger/gray: solid, hover, foreground, subtle/surface and text as defined. Surface text/icons require 4.5:1; control boundaries, focus rings and state fills require 3:1. Apply roles to rows, banners/toasts, pressed/checked controls and charts; unnamed series use chart-1 through chart-5. Decorative borders differ from input's 3:1 boundary and border-strong. Read-only controls are clear/dashed; disabled controls inset/muted. Background, inset, card and popover surfaces sit with dialog overlays.

Type roles: body 14/20, small 12/16, label 14/20 medium, section 16/24 semibold, page 24/32 (20/28 on phones), stat 30/36. Use tabular figures. Radius derives from 0.375rem, shadows from elevation. Raised/sticky/shell/overlay/toast layers cannot replace the browser top layer. Layout uses p-page 16/24/32px, region/section/field gaps, p-section, topbar utilities, 1280px content, 320px aside and 14rem column minima.

Shell data-halogen-density selects density. Comfortable control/row heights are 2.25/3rem; compact 2/2.5rem with tighter padding/gaps. Use h-control, size-hit, h-row and h-nav-item; nested comfortable regions restore defaults. Coarse targets grow to 44px; hit-area gives small controls 24px mouse/44px coarse targets. Renderer app.css gives coarse-pointer tabs at least control height in both dimensions and lets the list fit/scroll. Preserve target width for short labels.

CalloutView reserves min-h-11 for control actions, fitting h-7 buttons and vertical insets even with a short heading. In core `css/patterns/section.css`, collapsed section-card headers retain `--section-inset` bottom padding, including within section-aside, because the hidden body supplies none. Flat/compact sections use their owning spacing rules. Fix renderer/pattern code, leaving registry output intact.

Use motion duration/easing tokens and reduced-motion fades of at most 100ms with slide/zoom/spin suppressed. Core prose covers editor/notification headings, lists, quotes, code, links, images, tables, details and grids. Keep fonts as files with assetsInlineLimit 0 to avoid CSP-rejected data URLs. Nonced branding styles derive contrast and override font families; components cannot assume token values. Token tests cover themes/densities, blending, sizing and layers. Fix variables rather than assertions, and check contrast in browser states under the UI SDK skill.

### Stylesheets, public hooks and host API

The exported app.css is React::STYLESHEET, so its source ships. Its first import, `@import '@ui-sdk/core/layer.css'`, places the UI SDK layer before Tailwind and provides initial popup/RTL rules. Tailwind uses source(none), core preset/tokens and relative `@source '..'`. Host themes import app.css and add sources for one ordered Tailwind pass. Panel::theme replaces app.css; appearance uses explicit root/dark overrides. Keep fonts.css separate with hashed vendor URLs because the host CLI does not copy fonts.

The Forge's `build:theme` compiles renderer `app.css` and demo components into `rust/examples/demo/public/build/halogen/theme.css`. Core, renderer and demo class changes affect it. Follow [Build output and CI](#build-output-and-ci) for verification and restoration. Public hooks: data-halogen-layout/navigation/page-header/table/form/chart-labels (CHART_LABELS_HOOK); data-halogen-shell marks first paint. Demo custom-component tests cover the first five; chart corpus/visuals cover labels. data-halogen-sub-navigation stays internal until documented/tested as public.

Host entries are core, core/registry, react and react/app.css. Core exposes wire/custom/element types, formatters, translator, colours, storage and openDatabaseNotifications; registry includes editor extensions. React exposes AppLayout/LayoutProps, DataTable/FormRenderer/useFormStore, Icon/UnknownComponent/toast, hooks, patterns and selected primitives. Follow `src/index.ts` for exact exports and align their documentation. Keep internal button-group/calendar/chart/command/kbd/navigation/sidebar/slider/toast/standalone-toggle and registry useIsMobile private without a host need. UI SDK needs no tooltip provider, portal or select scroll buttons.

Import maps share core, registry, Inertia core, React, JSX runtime, React DOM, Inertia React, Halogen React and TipTap core. UI SDK remains one instance without an import-map entry. Hosts compose exported primitives; scaffold Vite externalizes `/^@ui-sdk\//` so direct imports cannot duplicate behavior. Add renderer exports for primitives a host actually needs.

Core cspNonce reads `<meta property="csp-nonce" nonce="...">`. UI SDK reads that meta tag for library-owned runtime style elements. Pass nonce to Inertia, charts, rich editor and CodeMirror EditorView.cspNonce, and nonce other style elements. P46 permits unsafe-inline style attributes but requires nonces on style elements. Use documented parts/styling rather than handwritten inline primitive-slot styles. ProgressBar delegates indicator sizing to Progress. Same-origin asset modules/elements need no extra directive. Demo csp.spec checks page kinds and violations.

### Messages and icons

Put visible renderer wording in `rust/halogen/resources/lang/en.json` (D17). Core types MessageKey; components use useTranslator and layouts translator(props), including CLDR counts. Show resolved host labels unchanged; UI SDK supplies keyboard names. lint-strings rejects visible literals and unused messages, excluding registry defaults localized by callers. Rust-only consumers are counted through panelModules; leave custom-validation wording on the Message::new line for its linewise scanner. Tests default to English page props.

Schema icons validate against lucide-static at LUCIDE_VERSION. Pin the same renderer release; conformance checks equality. icon.tsx lazily loads DynamicIcon or registry nodes with a sized, loading-counted placeholder. Use named imports for local icons and panel aliases for replaceable icons, including built-in action aliases loaded with actions. Supply menu fallbacks. Hashed icon assets are immutable; separate icon-runtime preserves their caching (D13).

## Scenes, docs frame and conformance

Framework-free Scene lives in `packages/conformance/src/scene.ts`. React `preview/scene.tsx` supplies scenePage/SceneView for corpus tests, preview tests and frame. scenePage supplies `/admin`, English/UTC, translations and scene-specific props. SceneView dispatches forms, infolists, lists/relation tables, widgets, render hooks, custom pages, ActionScene, ResourcePageScene and NotificationScene.

List scenes accept query/paginator overrides, groups, tabCounts, searchCapped and savedViews. listProps merges them and grants sample rows their abilities/actions. Header-action tables use RelationManagerTable. Forms bind the real store, options, errors, actions and live props. Element scenes retain layout events and server header actions. Action scenes use the real runner to open the named action and reserve measured dialog height plus breathing room. ResourcePageScene draws Index/Create/Edit/View with real layout/props/header actions, omitting unavailable widgets/managers/sub-navigation. Action/resource scenes omit navigation/topbar.

NotificationScene is `{ toasts: Notification[] }`. Frame Toasts invokes real toast() in order, forces persistent duration for inspection and dismisses on unmount. Loading stays mounted until every insertion promise resolves, covering icon/actions imports outside Suspense before the frame reports rest.

The toaster is fixed to the frame window. Its wrapper reserves tallest-toast height plus 12px per additional toast and 16px at each edge. Read content scrollHeight instead of the growing toast box for a correct first resting height. ResizeObserver watches children of `[data-slot="toast-content"]`, whose own sizes change with font/width wrapping; content fills a box sized by the toaster. MutationObserver passes added content parts to ResizeObserver. Initial, resize and removal reports maintain stack height. Scenes default to bottom-end and demonstrate persistent toasts, without timeout or alternate-placement behavior.

runCorpus mounts all committed versions and checks lucide equality, layout contracts, semantic assertions, unknown components, console errors and axe WCAG 2.2 A/AA. runElements checks plain element fixtures for properties, events, naming, live state, values, header actions and axe. Use a fixed data-halogen hook with whole-text equality only when that hook is the contract. Generate corpus with `cargo test -p halogen --test corpus` in `rust/`; schema tests check frozen checksums and query kinds. Never hand-edit generated/frozen cases. Extend frozen versions in separate cases with appended checksum entries, leaving existing entries intact. Corpus content omits shell props; test shell, tenant and navigation in renderer/E2E. The Rust bundle passes `assert_renderer_conforms::<React>()`.

### Preview frame, protocol and sizing

Build the independent frame with:

```shell
npm run build:preview --workspace @halogenhq/react -- --outDir <folder>
```

vite.preview.config.ts sets preview root, relative base, no public directory and file-based fonts. Default output preview/dist is outside the panel bundle and published package. The separate halogenhq.dev website repository builds committed sources/scenes without Rust and embeds one frame per marked sample over light/dark PNG posters. Check integration there when changing embedding/layout. Lazy import.meta.glob selects only `rust/examples/shop/previews/<section>/<page>/<n>.json`, addressed as `?scene=forms/text-input/3`; unknown names fail. Frames can share scripts/styles/fonts.

main.tsx imports panel CSS/fonts and initializes createInertiaApp from explicit scenePage props and SceneView independently of production app.tsx. Rendered marks the first committed render through an effect. `?appearance=dark` selects dark theme. Iframes isolate styles and Inertia history. Cancel router visits in before; http.setClient answers only decoded fields/{field}/options requests from scene.options with case-insensitive search. Missing options/other requests throw HttpNetworkError. Local controls work; prepared list state supplies server sort/group/filter results instead of requests. index.html clears layout min-height and adds 1.5rem scene padding so document height tracks content.

Keep the website handler consistent with the frame protocol:

| Message | Direction | Meaning |
|---|---|---|
| `{ halogenPreview: { appearance: 'light' \| 'dark' } }` | Parent to frame; accepted only from window.parent | Select theme |
| `{ halogenPreview: { height } }` | Frame to parent on measured height changes | Rounded-up document height from ResizeObserver on document.documentElement |
| `{ halogenPreview: { ready: true } }` | Frame to parent once | Scene is at rest |

Ready follows Rendered's commit and `preview/rest.ts` atRest(). After two animation frames establish a drawn frame, atRest collects:

- Running animations whose end times are finite from document.getAnimations(), including CSS animations/transitions.
- document.fonts.ready while fonts load, after layout requests the scene's fonts.
- whenLoaded() while Loading is mounted for a Suspense fallback, icon placeholder or toast insertion.

An empty set resolves. Otherwise Promise.allSettled accepts cancelled animations as settled and checks another drawn frame. Fields can request icons/fonts after loading; inserted toasts can start entry transitions. Ignore endless animations so spinners allow rest. Imports outside Suspense must keep Loading mounted until ready, as Toasts does. Content whose size settles after appearance needs resting measurements and ResizeObserver on independently sized parts, as toast content does.

Website integration reserves preview boxes, displays light/dark posters and reveals frames on ready. Derive reserved heights and responsive poster ranges from the website's actual docs layout, including sidebars, table of contents, padding, borders and scrollbars; these are not frame constants. Keep the reserved minimum after ready and accommodate taller height messages from reader input. Investigate height changes at rest without input that shift surrounding content or leave gaps.

Inspect standalone frames at 286, 433 and 661px in both appearances, plus website-measured limiting widths when its layout changes. Standalone frames post to their own window, allowing a listener there to receive ready. Capture after ready with viewport height set to posted document height; include measured dialogs/toasts and remeasure after width changes. Arbitrarily tall viewports misplace fixed overlays.

previews.test.tsx eagerly reads committed JSON, requires scenes, draws through scenePage/SceneView, awaits lazy content/nonempty text and rejects unknown components/console errors. Widget cases disable ResizeObserver for Recharts initial jsdom size. Toast cases stub scrollHeight/offsetHeight and initial/explicit ResizeObserver reports to verify resting height during entry and subsequent wrapping. atRest tests stub frames, fonts, getAnimations and loading counts for chained loads/fonts, finite/cancelled animations and endless spinners. A delayed toast-import mock proves rest waits for insertion. Shop docs_previews owns extraction, missing values and scene drift. Browser appearance requires separate checks.

## Build, loading and verification

The renderer build writes `rust/halogen-react/dist` for `/vendor/halogen-react/`, containing app.js, app.css, fonts.css, manifest.json and hashed assets. Inputs mirror Rust SHARED_MODULES: core/registry/Inertia core and renderer runtime contracts. Strict preserveEntrySignatures shares modules without importing app.js or unversioned runtime entries. CommonJS wrappers list installed React exports; app.js is the shell facade, stylesheets independent inputs. Contract tests check files, manifest/shared entries; E2E checks delivery. Core/conformance build libraries; renderer build:lib externalizes dependencies for hosts.

Use standard import()/React.lazy, one module per import and documented Rolldown splitting. A dynamic module must avoid static imports from eager consumers or splitting fails with INEFFECTIVE_DYNAMIC_IMPORT. Preserve the concrete boundary between static data-table-row and lazy data-table-expansion. For immediate host render hooks, page resolution awaits shared registry promises/definitions; preserve direct rendering of loaded components and defined non-page elements rather than introducing a lazy suspension after that wait.

Load modals before forms. Defer import/export, secondary list controls, filters, saved views, selection, tooltips, tabs, groups, cards, expansion, empty states, polling/infinite/client models, top navigation, tenant menu, palette, shortcut sheet, charts, dashboard actions, nonbasic controls/layouts/editors and toaster until needed. Lists should load form controls initially only for a concrete need. Retain sized placeholders and disabled triggers.

Every renderer Suspense boundary comes from `@/components/suspense`; its fallback mounts Loading. Icon placeholders also mount Loading. Imports awaited outside boundaries keep Loading mounted until completion, including preview Toasts until toast() inserts them. whenLoaded() returns a promise while anything loads, otherwise undefined; the frame awaits it before reporting rest. Direct React boundaries and uncounted imports bypass this mechanism, without lint detection. Review added lazy components/extracted files; suspense.test.tsx covers fallback/content loading counts.

CodeMirror's shared highlighting is a substantial separate chunk loaded only by editor/entry. Measure gzip rather than assuming a fixed cost. Keep heavy core entries separate. Build groups are icon-runtime, shell app and shared field kernel; other UI SDK parts travel with their component chunks so controls bring their own dependencies.

Measure gzip before heavy dependencies or budget increases; record measured increases/reasons in phase and commit. Additional chunks can enlarge preload lists (P38 T38.9). `packages/react/package.json` owns size-limit globs and gzip limits:

| Budget | Limit |
|---|---|
| Shell, loaded on every page | 132.4 kB |
| Posts list page/table | 34.7 kB |
| Posts list whole first load | 346.5 kB |

Whole-load globs cover shell/layout/page and chunks/icons, sometimes matching later chunks too. Inspect the manifest's static import closure when interpreting results. Run `npm run size --workspace @halogenhq/react`. Core's main entry joins the shell; consumer-specific framework-free rules belong in separate core entries and renderer-specific rules with their components. The posts-table browser test measures login JavaScript, including demo asset modules, against 240 KiB and annotates the result, separately from posts size-limit globs.

### Build output and CI

CI alone commits two outputs, allowing a clone to build without Node and the crates.io `halogen-react` package to carry its bundle. They are `rust/halogen-react/dist` and `rust/examples/demo/public/build`. The latter holds only `halogen/theme.css` from `build:theme`, and `halogen-extensions.js` plus `halogen/*.js` from `build:halogen`. Pull requests and agent branches contain no output changes.

Build locally for verification, in this order, at the repository's root:

```shell
npm run build
npm --prefix rust/examples/demo run build:theme
npm --prefix rust/examples/demo run build:halogen
npm run check
```

Rebuild the demo binary to embed fresh dist, or use APP_DEBUG=true for disk reads. Keep the build through tests and E2E. The phase integrator in `.claude/workflows/halogen-phase.js` keeps it for E2E and restores it only afterward, immediately before committing. Restore HEAD's output and remove added hashed chunks at that final step:

```shell
git restore --source=HEAD --staged --worktree -- rust/halogen-react/dist rust/examples/demo/public/build
git clean -fdq -- rust/halogen-react/dist rust/examples/demo/public/build
```

The `frontend` jobs in `.github/workflows/tests.yml` and `.github/workflows/bench.yml` run npm ci and `npm run build`, clear rust/examples/demo/public/build, then run build:theme/build:halogen into the empty directory. Clearing matters because demo Vite preserves outDir and otherwise keeps chunks the sources cease producing. They upload `frontend-build`. The `rust`, `databases`, `skeleton`, `e2e` and `mcp-authorization-server` jobs and bench replace committed output with it.

The `assets` workflow builds before `npm run check`, `npm run types:check`, `npm test` and size-limit. No workflow compares committed dist/theme/asset module against sources. The bench is triggered by pull requests changing the crates or the demo under `rust/`, the workspace's `rust/Cargo.toml` or `rust/Cargo.lock`, `packages/core/**`, `packages/react/**`, root `package.json`, `package-lock.json`, `.node-version` or its workflow.

On pushes to main affecting build sources, `.github/workflows/build.yml` builds main's latest commit into the demo's cleared public/build and commits as github-actions[bot]. Watched sources are `packages/core/**`, `packages/react/**`, the demo's `resources/css/**`, `resources/js/**`, `vite.halogen.config.ts` and `package.json` under `rust/examples/demo`, and root `package.json`, `package-lock.json`, `.node-version`. Its GITHUB_TOKEN push starts no workflow run, including its own.

### Checks

After core/renderer changes, rebuild full hashed dist and demo theme, reviewing visual baselines for appearance changes. Root check covers neutrality, Knip and workspace checks. Renderer check covers format/lint, strings, UI SDK agent-attribute absence in binary-marked dist, replaced-library names across maintained paths, unsupported data-selected variants, registry output and arbitrary values. `ui:check` compares files with live shadcn registry output and can fail without local changes when the registry moves: regenerate with the pinned CLI and review, without hand-editing output or reverting generated fixes. Configured exclusions cover historical roadmap/research, changelogs, fonts and screenshots. E2E lint enforces semantic selectors and its hook allowlist; types:check includes page-map proofs.

### Tests

Follow installed UI SDK `references/testing.md`. Renderer Vitest defaults to Node; DOM suites declare `@vitest-environment jsdom`. Core tests use Node. Renderer setup stubs top layer, focus, animation, scrolling, geometry and media, including elementFromPoint/elementsFromPoint and editor Range bounds, and supplies English usePage defaults. __UI_SDK_STRICT__ turns development warnings into test failures. Remove body-level announcers after each test so delayed messages cannot leak.

Await lazy content, but assert the first commit synchronously where that is the contract. app.test.tsx holds resolution until a render-hook component arrives; lib/registry.test.tsx and host-element.test.tsx verify loaded code/defined tags draw without fallback; render-hook.test.tsx checks renderHooksOn scope selection. Preserve these checks when changing page loading or registry caching.

Use renderHook/rerender for hooks, setPlatform for platform behavior, checkPattern for Halogen patterns, Enter/full-date gridcells for date commits and EditorView.findFromDOM for CodeMirror. Drive IntersectionObserver in visibility tests; mock Deferred fallback when data is irrelevant and assert requested props. jsdom axe disables layout/canvas-dependent contrast; token/browser tests cover it. Keep suites independent and order-insensitive.

Select verification by the behavior changed:

- **Compositions of shipped components:** check Halogen names, values, callbacks/submissions, Space on switches/checkboxes, dialog buttons including Cancel, restored focus after dialogs/menus, required-empty submissions and absent state attributes. Check assembled patterns where useful without repeating library component tests.
- **Core primitives:** mount with `@ui-sdk/core/testing`, drive relevant keys/type/click/drag, then checkPattern/checkServer/checkDirection where supported. Cover arrows, tab stops, Space/Enter and state attributes, perform the skill's break-it check and report its count. For vertical rows, prove Left/Right do nothing in both directions instead of checkDirection's horizontal expectation. Pick up sortable items before direction tests. Test drawn pages too, using user-event where fireEvent lacks browser defaults.
- **Behavior beyond jsdom:** check top-layer placement, layout, focus-moving keys followed by typing, typeahead timing, focus rings over pinned cells and contrast in demo E2E under testing-halogen.

### Upgrade the primitive stack deliberately

Read UI SDK release notes since the pin, P58 Gaps and linked issues. Pin identical exact core versions in `packages/core/package.json` and `packages/react/package.json` with the matching React package in the renderer. Run npm install to update the root lock and relink packaged skills through prepare; include package-lock.json and skills-lock.json with the bump. Reread installed skill/API guides for affected behavior.

Verify the shadcn release, inspect `add --diff`, regenerate untouched wrappers with `--overwrite`, and align ui:check/stack commands. `info --json` must identify ui-sdk. Regenerate/review registry mismatches. Use public APIs to adapt callers and remove workarounds for resolved issues with their Gaps entries, boot refusals and workaround-only tests. Retain behavioral regression tests. Reassess Number Input requirements and other Gaps against the release rather than assuming coverage.

Run root build/check/types/test, budgets and testing-halogen E2E/axe/visual checks against the local build. Inspect changed images and update intended baselines. Keep dist/theme/asset output through tests and E2E, then restore it immediately before committing under Build output and CI. Record measured budget reasons. Rewrite this skill in full under AGENTS.md and describe the upgrade in CHANGELOG.md. For TanStack Table, bump the package, run npm install, include both locks and reread the installed table-state skill.
