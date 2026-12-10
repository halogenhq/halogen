---
name: halogen-frontend
description: Develop Halogen's framework-free core, React renderer, conformance binding and docs preview frame. Covers package boundaries, generated types, registry and elements, Inertia requests, forms, lists, navigation, widgets, notifications, UI SDK (with the ui-sdk skill that @ui-sdk/core ships) and TanStack Table (with its table-state skill), tokens, themes, accessibility, CSP, localization, builds, budgets, tests and upgrades. Use for packages/, the root npm workspace and crates/halogen-react/dist.
---

# Developing Halogen's frontend

Place behavior on the correct side of D57. `packages/core` (`@halogenhq/core`) owns framework-free wire types, rules, stores, registry, custom-element contracts, colours, page cards, UI SDK primitives, tokens and pattern CSS. `packages/react` (`@halogenhq/react`) draws them through pages, layouts, components, hooks and thin bindings. `halogen-react` embeds its committed panel bundle from `crates/halogen-react/dist`. `packages/conformance` defines the framework-free corpus and element suites that every renderer runs.

Use `writing-laravel-rust-packages` for Rust renderer contracts, assets, import maps and props; `halogen-components` for a component end to end; and `testing-halogen` for verification. `inertia-frontend` governs application `resources/js`. `writing-halogen-docs` owns preview samples and alt text; this skill owns their drawing, the preview frame and its protocol with the website.

The root `prepare` script links two skills from installed dependencies into `.agents/skills`, as `AGENTS.md` describes, so their instructions match the packages:

- **`ui-sdk`**, shipped by `@ui-sdk/core`: load it before adding or changing a primitive, keyboard behavior or interactive control in core or the renderer, and when investigating a suspected UI SDK defect. Follow [UI SDK, the documented way](#ui-sdk-the-documented-way).
- **`table-state`**, shipped by `@tanstack/react-table`: load it before changing how `DataTable` reads, controls or subscribes to Table state. Apply the Halogen constraints in [Lists and tables](#lists-and-tables).

## Work from the checkout's contracts

The private root npm workspace includes `packages/*`, `examples/demo` and `examples/demo/e2e`, with one lock file. Use Node 24 from `.node-version`. Root `npm ci` runs `prepare`, which links packaged skills; CI requires `skills-lock.json` to agree. The Forge consumes workspace packages and path crates. The root's pinned `lucide-static` supplies the icon nodes against which the schema validates icons.

Root `npm run check` runs `neutrality:check`, Knip and each workspace's `check`. `knip.jsonc` scopes unused-code checks to the npm packages and excludes The Forge and its E2E. Root `types:check`, `test` and `build` run the corresponding scripts with `--workspaces --if-present`. Scope commands with `--workspace @halogenhq/react` or the relevant package. Run `npx oxfmt` inside the package to use its `.oxfmtrc.json`; format the E2E folder with `npx oxfmt -c ../../../packages/react/.oxfmtrc.json`, since it has no formatter configuration. Renderer Vite/Vitest resolves core and conformance through `@halogenhq/source`, avoiding stale library output.

For the demo development loop, set `APP_DEBUG=true` in `examples/demo/.env` and run `npm run watch --workspace @halogenhq/react`. Debug asset delivery reads `halogen_react::React::DIST` when that directory exists, so a reload receives the rebuilt files. The demo replaces `app.css` with its theme; rebuild it after renderer or demo class changes with `npm --prefix examples/demo run build:theme`.

Read the code and applicable primary references before choosing APIs. Verify external versions against their registries before adding a dependency with `npm install <pkg> --workspace <name>`. Use documented library and build mechanisms, including dynamic imports and caching, rather than custom optimization machinery.

## Keep the framework boundary enforceable

The neutral crates (`halogen`, `halogen-schema`, `halogen-macros`) and packages (core and conformance) name no UI framework, adapter or framework-specific library, including in comments, stubs and tests. React belongs in its renderer package and crate.

`neutrality:check` rejects whole-word, case-insensitive `react|tsx|jsx|vue|svelte` in its configured neutral source, test, view, message and manifest paths. Core/conformance lint configuration is exempt so it can name forbidden imports. `npm ls` must find no React, React DOM, Vue or Svelte in those packages. Restricted-import rules also reject framework icons, charts, editors and adapters; the permitted members of the Inertia, UI SDK and Table families are their framework-free core packages.

| Concern | Owner |
|---|---|
| Schema, page props and host-component wire types | Rust `halogen-schema`, generated through ts-rs into core's `schema.gen.ts` |
| Framework JSON such as paginators | Handwritten core types |
| Conditions, values, queries, patches, requests, formatting, storage, image and file rules | Core, with framework-free dependencies and tests |
| Keyboard or pointer behavior UI SDK supplies blocks for, without a suitable component | A core `definePrimitive` built on `@ui-sdk/core`, rendered by the renderer |
| Drawing, hooks, adapters and framework icons, charts, editors and tables | React renderer |
| Shared store | Core rules with a thin renderer binding |

Move framework-free code together with its dependencies. Import it directly from core and remove redundant renderer wrappers, re-exports and aliases. Do not re-export another package's names.

## Core modules and exports

Read `packages/core/src` by responsibility:

| Modules | Contract |
|---|---|
| `schema.gen.ts`, `types.ts`, `paginator.ts` | Generated schema, PageComponent, page props, SharedProps, VERSION and LUCIDE_VERSION; handwritten LayoutProps and Inertia sharedPageProps/flashDataType/layoutProps augmentation; paginator JSON |
| `components.ts`, `custom.ts`, `elements.ts` | AnyComponent, built-in/layout/presentation checks, grid placement and exhaustive `unreachable`; host-component props, element interfaces and HALOGEN_CHANGE/HALOGEN_LAYOUT |
| `form-store.ts`, `field-text.ts`, `expr.ts`, `mask.ts` | JSON decoding, defaults, repeater values, transforms and upload waits; required marks, code-point counts and blur validation; conditions and masks |
| `table-layout.ts`, `record.ts` | Persisted order, visibility, pins, widths and density; record keys/URLs, `$title`, `$cells` and breadcrumbs |
| `i18n.ts`, `format.ts`, `color-map.ts` | Translator, MessageKey and CLDR; panel-locale dates/numbers; COLOR_CLASSES and colorClass |
| `writes.ts`, `errors.ts`, `undo.ts` | Request coordination, patches and failures; error descriptions and refusedWriteToasts, including 410; undo URLs and cleanup |
| `navigation.ts`, `toast.ts`, `user-storage.ts`, `remember.ts` | Navigation placement and active groups; toaster mount requests, translation, placement and drawer opening; identity-scoped persistence and drafts |
| `cache-tags.ts`, `csp.ts`, `derive.ts`, `login.ts`, `member.ts`, `prose.ts`, `url.ts`, `width.ts` | Shared shell rules and utilities |

The main `.` entry excludes the registry and separately loaded entries. Keep shell needs such as navigation, undo and colours there. Give consumer-specific rules an entry that loads with their control or page:

- `./registry`: host components, pages, elements, icons and editor extensions.
- `./upload`, `./image`, `./rich-content`: upload targets, queue and stored names; image preparation through UI SDK; mention searches, block forms/previews and attached-image Markdown.
- `./chart`, `./import`: chart labels, empty/partial buckets, comparisons and CHART_LABELS_HOOK; file headers and mapping.
- `./sortable`, `./stepper`, `./rows`: Halogen's three primitives. Sortable uses `createReorder` with announcements. Stepper makes wizard steps one roving group, with unreachable steps `aria-disabled`. Rows uses `createRovingFocus` and `createFocusRecovery` for one tab stop keyed by record, and exports `ROW_KEYS` for the shortcut sheet.
- `./table`: query, sort, group, search, pagination, selection and saved-view modules, including RECORD_PROPS, namespaced embedded queries, debounce, totals, announced summaries, group joins, ranges, exclusions and URLs.
- `./filters`, `./date-filter`, `./query-builder`: placement, apply behavior, options, summaries, chips and trashed states; range presets/endpoints; encoded rules, Or groups, operators, inverses, limits and value types.
- `./heading`, `./record-modal`, `./page-cards`: withHeading; RECORD_MODAL, RECORD_MODAL_VISIT and `?create=1`/`?edit=<key>` URLs; standalone cards and grouped intervening components.
- `./tenant-menu`, `./number-input`: the ten-tenant search threshold and filtering; locale parsing/formatting and exact large integers.
- `./discussions`, `./collaboration`: threads, mentioned users and unread state; field-document synchronization.
- `./tokens.css`, `./preset.css`, `./fonts.css`: design variables, Tailwind/pattern utilities and Fontsource faces.

For a JavaScript entry, add its `exports` key with `@halogenhq/source`, its `vite.lib.config.ts` input and its description in the index's entry comment. The Vite/unplugin-dts library build emits each entry and ships the English catalog used by MessageKey declarations. Core peers on Inertia core and depends on framework-free UI SDK, fonts/CSS and collaboration packages. It renders nothing. Moving renderer prose or Markdown logic across this boundary includes moving any runtime dependencies it needs, such as `marked` and `dompurify`.

Change wire types in Rust and run `cargo test -p halogen-schema`. The generator rewrites stale `schema.gen.ts` and fails that run; review the output and rerun. Do not edit generated types by hand. Page-prop assertions reject unknown props, so keep both sides consistent. Core tests use Node without framework resolution; verify them independently and with `--sequence.shuffle`.

Persist browser state with `userStorageKey(name, owner, path)`, using `auth.user` and the tenant URL. Scope lists, searches, columns, dashboards, polling and discussions by user and tenant: keys resemble `halogen:list:7:/admin/posts` or `halogen:list:7@https://example.com/admin/forge:/admin/posts`. Recent records carry `storageOwnerKey` beside their data. Logout calls `forgetUserStorage`, retaining browser preferences such as `halogen:single-key-shortcuts`. Tolerate storage failures in private windows.

## Host registry and elements

Host asset modules register against the single core registry supplied by the import map. Registration itself imports no framework:

- `registerHalogenComponent(name, () => import('./map-picker'))` handles fields, columns, entries, widgets and render hooks; `registerHalogenPage(name, load)` handles pages. The renderer's `hostComponent` caches lazy components by name.
- `registerHalogenElement(name, tag, load)` loads a module that defines its tag. Tags must be lowercase custom-element names with a hyphen and must avoid the reserved `halogen-` prefix.
- `registerHalogenIcon(name, iconNode)` supplies lucide `[tag, attributes][]` nodes for `Icon::custom`.
- `registerHalogenEditorExtensions(name, load)` supplies default-exported TipTap extensions for `RichEditorPlugin::NAME`, using shared `runtime/tiptap-core.js`. Editors load a plugin combination once; a failed plugin logs its error and leaves the editor usable.

Component/page/element names share registration collision checks. Component registrations reject built-in names, page registrations reject `Halogen/`, and element registrations reject both. Icon and editor-extension names have their own duplicate checks. Read registrations through `registered*`. `loadAssetModules` remembers failed loads. `describeMissing(t, name, urls, isBroken)` describes broken registering modules, failed component loaders, unregistered names and absent asset modules through the catalog. `hostComponent` catches loader failures and draws `UnknownComponent`; missing pages draw the error page through the persistent layout.

`defineHalogenElement` loads once, checks `customElements.get(tag)` and resolves the tag or `undefined`. Do not wait on `whenDefined`: it cannot settle when the module defines nothing.

Implement core's `elements.ts` contract in every renderer. Set props as properties before connection and update them on each render; element setters rerender values. Rename field `id` to `controlId`, page `title` to `pageTitle`, and `ariaDescribedBy` to `describedBy`. Field changes bubble as `halogen-change` with `detail`; blur uses native `focusout`. Pages emit `halogen-layout` for heading and breadcrumbs, while server header actions remain renderer-owned. Use light DOM for external labels and theme utilities, mounting and unmounting on connection and disconnection. React 19 property delivery and `onhalogen-change`/`onBlur` implement this in `HostElement`; definition suspends and failures draw the fallback. Custom fields retain Halogen labels, help and errors.

## Renderer sources and installed tooling

The manifests specify React 19, Inertia 3, Vite 8 with Rolldown, and Tailwind 4 through `@tailwindcss/vite`. `components.json` selects shadcn `ui-sdk-nova`; registry commands pin CLI `4.24.1` and use the `ui-sdk` base. Both UI SDK packages are pinned to `0.1.0-beta.25`, with the same exact core version in core and the renderer (D54). TanStack React Table is pinned to `9.3.1`. Read manifests and `skills-lock.json` for the versions a change must follow.

Icons use schema-matched `lucide-react`; charts use Recharts and shadcn (D18). Editors use TipTap 3 and its declared extensions, `marked`/`dompurify` for Markdown, and CodeMirror 6 with JSON and Lezer highlighting. Fonts are self-hosted Inter and JetBrains Mono. Verification uses Vitest, jsdom, Testing Library with `user-event`, axe-core and size-limit.

Use UI SDK's primitive base and the components or blocks it supplies for the behavior. Do not introduce another headless base, toast, command or shortcut library, or compatibility wrappers. Record missing behavior in its owning phase and prepare an upstream vercel-labs/ui issue for the maintainer. Keep the UI SDK pins identical and exact. Do not directly depend on `@tanstack/react-store` or `@tanstack/store`: the Table integration must share its store instance. Keep React Compiler disabled for this integration; consult Table's issue #6677 and the installed guidance before changing that constraint.

| Source | Responsibility |
|---|---|
| `src/app.tsx` | createInertiaApp, page/layout resolution, host/missing pages, nonce, document language/direction, flash/errors and lazy toaster; no provider or CSS import |
| `src/index.ts`, `src/css/app.css` | Host API and exported stylesheet |
| `src/pages/**` | PascalCase PageComponent files: Dashboard/Error, Auth, Resources Index/Create/Edit/View/Related, Pages/Show, Activity/Index and OAuth/Authorize |
| `src/layouts/**` | Persistent application shell and auth layout |
| `src/components/fields`, `layouts`, `entries`, `widgets` | Controls, editors/uploads/image editing, layout dispatch, values, charts, stats, tables and dashboard filters |
| `src/components/actions`, `columns`, `filters` | Action runners/modals, cell dispatch/editing/writes and filter compositions |
| `src/components/form-*`, `data-table*`, `relation-managers` | Form chunks/fields/layouts; table state/grid/cells, record rows and separate lazy expansion; relation and simple-resource forms |
| `src/components/patterns`, `ui` | Shared compositions and unedited registry output |
| Other components | Loading-counted Suspense, renderers, host components/elements/hooks, navigation, toasts/drawer, palette, shortcut sheet, import/export dialogs, record modal and visibility loaders |
| `src/hooks`, `src/lib` | Renderer hooks and thin core bindings: breakpoints, list queries/scrolling, modal state, row-navigation presence, forms, localization, writes, registry, page map, table features, clipboard, passkeys and highlighting |
| `src/types/index.ts` | Core LayoutProps parameterized by framework action nodes |
| `src/corpus.test.tsx`, `src/previews.test.tsx` | Conformance binding; committed scene rendering, toast sizing/loading and frame rest detection |
| `preview/scene.tsx`, `preview/main.tsx`, `preview/rest.ts`, `preview/index.html` | Shared scene binding, standalone docs frame, protocol and `atRest` |

`lib/pages.ts` satisfies PageMap, a `Record<PageComponent, …>`; `pages.test-d.ts` proves missing loaders fail tsc. Add variants and loaders together. Registry pages and elements receive `PageHeaderActions`. Component, hook and lib filenames are kebab-case with named exports. Hooks live in `hooks/use-*` unless cohesive with a component folder; pages and layouts follow their default-export convention. Knip checks unused files, exports and dependencies, exempting the registry primitives' exports.

Split a component past about six hundred lines into cohesive siblings. A statically imported sibling shares its importer's loading path. Keep a lazy part in a separate module that eager code does not also import: importing a module statically elsewhere defeats its dynamic boundary, producing Rolldown's `INEFFECTIVE_DYNAMIC_IMPORT` warning. Any split file that draws lazy content imports `Suspense` from `@/components/suspense`.

Core's `MAX_WIDTHS` handles page widths. `lib/modal-width.ts` maps dialog and sheet widths from `sm` up. Confirmations and slide-overs default to `md`; content/field/footer-action dialogs default to `2xl`.

Content follows its container. `Responsive<T>` supplies `default` and sizes `xs` (20rem) through `7xl` (80rem). `fields/grid.tsx` turns placement into inherited custom properties for columns, span, start, order and choices, with complete classes such as `@3xl:grid-cols-(--grid-columns-3xl)`. Forms, infolists, lists (`@container/list`), cards and widget grids establish containers. Window-dependent behavior uses `useIsBelow(ScreenSize)` in `hooks/use-breakpoint.ts`, reading theme `--breakpoint-*` values through matchMedia from the first render. Mobile cards and responsive sheets use `sm`; shell navigation uses its configured breakpoint.

## UI SDK, the documented way

Follow the installed `ui-sdk` skill for every control. `.agents/skills/ui-sdk` links to `node_modules/@ui-sdk/core/skills/ui-sdk`; use that version's skill and docs before consulting GitHub or ui-sdk.dev.

- **Read only the relevant installed guides.** Start at `node_modules/@ui-sdk/react/docs/llms.txt`, then the component's Composition, API, state attributes and reasons, plus applicable topic guides for composition, events, styling, popups, forms, lists, controllers or rendering. Shortcuts and async options have hook guides. Search `docs/core.md` by heading for primitive work. Registry names and guide names differ: ToggleGroup uses `toggle.md`, RadioGroup `radio.md`, DropdownMenu `menu.md`, and OTP `otp-input.md`. Do not infer beta APIs from `dist/*.js`. If docs and declarations leave a question open, use a throwaway Vitest probe as `references/create-component.md` describes and report the documentation gap.
- **Use the shipped component before writing a role.** Follow `references/build-interface.md`: Trigger Menu for mentions, File Input for dropped/pasted/picked files, Password Input, Progress, Toolbar, Tabs and their panels, and the other documented components. A handwritten listbox, menu, dialog, tablist, switch, slider, radiogroup, toolbar or tree, focus-moving key handler, live region or measured popup alongside UI SDK needs explicit justification. The conformance research in `roadmap/research/ui-sdk-conformance-2026-12-10.md` maps the renderer's compositions. Number fields use the spinbutton over core's `./number-input`: they retain unreadable input for server validation and preserve large integers exactly. UI SDK's Number Input instead uses a number value and commit rules that revert, clamp and snap; P58's Gaps records the required behavior before adopting it.
- **Build missing behavior on the public blocks, in core.** Follow `references/create-component.md` and `references/patterns.md`: specify the WAI-ARIA pattern, define one primitive over the relevant blocks (`createRovingFocus`, `createListbox`, `createGridFocus`, `createSelection`, `createTypeahead`, `createFocusRecovery`, `createReorder`, `createPopup`, `announce`), and render it through `createParts`. Put roles on slots, expose state through ARIA and data attributes, key parts by stable value/id and supply the `agent` key. Keep custom primitive slot styling in CSS rather than inline styles. Use `sortable`, `stepper` and `rows` as models.
- **Keep registry output unedited.** Use `components.json`'s ui-sdk-nova and the pinned `npx shadcn@4.24.1` CLI from `packages/react`; `info --json` must report ui-sdk. Commit generated wrappers exactly, including client directives. `ui:check` dry-runs registry files and checks the skip report; formatting excludes them. Fix registry defects upstream and compose around them at the caller until released output supplies the fix.
- **Apply Halogen's precedence.** The agent bridge (`createAgent`, `data-agent-*` and agent testing in `references/agent-ready.md`) waits until after v1 (D53). `bundle:check` rejects `data-agent-`; primitive `agent` keys declare no actions. Keep the accessibility requirements: named controls, UI SDK parts and change callbacks. Halogen uses the registry and its own tokens rather than `web.css` and `--ui-*` (D45). Comments explain a non-obvious why, as `AGENTS.md` requires.
- **Investigate suspected defects without filing them.** Follow `references/report-a-bug.md`: reread the guide, reproduce with UI SDK parts alone, compare the pin with `npm view @ui-sdk/core version`, and search `gh issue list --repo vercel-labs/ui --state all`. Registry defects belong to shadcn-ui/ui. Agents prepare the title, body, reproduction and search results for the maintainer; they do not file or comment. Keep a caller workaround's issue link in one explanatory comment and its tracking in the phase's Gaps, so an upgrade can remove the workaround and its associated checks.

Apply the installed composition rules and shadcn's ui-sdk rules together:

- Compose with `render={<Link … />}` and preserve semantics; do not use `asChild` or `nativeButton`. Tooltip, direction, CSP and toast providers are unnecessary. Synchronize `<html dir>` in app.tsx.
- Select roots own placeholders and data-backed `items`. Keep slider scalar/range shapes and name thumbs. Use the documented string values for Halogen's Accordion/ToggleGroup compositions, `indeterminate` for mixed checked state, ISO dates, `[start, end]` or null for ranges, and `HH:MM`/`HH:MM:SS` times. Give ComboboxChip its value and inspect `onValueChange(value, details).reason` where the cause matters.
- Select-only comboboxes retain trigger focus through `virtualFocus`; keep empty content/list mounted for aria-controls. Name tablists, connect panels with `TabsPanel`, supply AlertDialogDescription and retain NavigationMenu's disclosure semantics. Use `checkPattern` when Halogen assembles a pattern; do not retest an unmodified shipped component's own behavior.
- Menus contain items, groups and separators. Searchable tenant controls use popovers of links/buttons so menu pointer focus cannot disrupt typing.
- Explicitly name controls that a surrounding label cannot name: time spinbuttons, range thumbs, searches, editable cells, CodeMirror and calendar triggers/navigation. Use catalog keys and button-triggered toggleable tooltips for touch explanations.
- Declared popups use the browser top layer without portals. Child selectors skip `[popover]`; overflow and z-index do not repair top-layer positioning. Do not add `z-*` to popup content. Keep dialog forms outside enclosing forms with `container` where required. Use `ui/sheet.tsx` for a sheet, as the discussion sheet does.
- Logical `side` start/end becomes physical `data-side` left/right. UI SDK boolean state attributes use empty strings. Shadcn's `data-selected:` matches `data-selected="true"`; use `data-[selected]:`, `in-data-[selected]:` or `group-data-[selected]/…:` for UI SDK selection. `tree:check` rejects `data-selected:` and `data-selected/` outside registry files. Presence-based open/closed/checked/unchecked/disabled/active variants work; use starting/ending-style for transitions. `data-slot` is an internal styling hook rather than a host theme or scenario API.
- Key changing lists by stable id or value, preserving focus, popovers and inputs with their item.
- ResponsiveDialog chooses a bottom sheet below `sm` and a centred dialog above it. Use the explicit breakpoint presentation rather than touch-driven automatic presentation for action, View, select-option and block dialogs and filter/View/search popovers.
- Apply P35 initial focus: a danger heading, otherwise submit or the first field. Return focus to a surviving menu trigger. Localize pending/list announcements; use `announce` after `prepareAnnouncements` for changes without focus. Danger toasts announce assertively through UI SDK.

Compose caller behavior for calendar months, named chip removal, slider thumbs, select triggers, toaster placement, sidebar controls, modal widths and colour roles. Shared patterns include PageHeader, Section, ResizeObserver priority-plus Toolbar, ActionButton, FilterTrigger, SelectionBar, EmptyState, Banner, DescriptionList, StickyActionBar, StatusBadge, ProgressBar, MentionList and ResponsiveDialog/Content, supported by core pattern CSS. Cover compositions in `patterns.test.tsx`; extract repeated parts into a shared pattern.

Use tokens, preset utilities and logical directions (`ms-`, `pe-`, `start-`, `text-start`). Add a token or utility instead of arbitrary sizing or duration. `values:check` has an explicit exception list; remove each exception when its final arbitrary value goes. Direct UI SDK imports serve parts without registry wrappers: editor toolbar/toggle/MenuCheckboxItem, cropper, async options, SelectClear, date/time parts, SliderValue, tree, colour picker, OTP, Trigger Menu, File Input, Password Input, Progress, shortcuts/announcements, `@ui-sdk/react/primitive`'s `createParts`, and the Button used by notifications outside Inertia. Prefer an available registry wrapper; a sheet uses `ui/sheet.tsx`.

## Pages and persistent shell

A layout receives the page's title, optional heading/subheading, breadcrumbs, actions and width. Browser titles use `${title} · ${panel.brandName}`. Format through core using the panel locale and `useTimeZone`, rather than browser settings. Instants follow the chosen zone; calendar dates and wall times retain their day/time.

Prefetched links use `linkCacheTags(panel.path, url)`. Writes invalidate `resourceCacheTag(slug)` so cached lists also refresh. Non-visit requests use Inertia `http`, including options, live state, uploads, mentions, blocks, expansion and undo, preserving XSRF handling and shared callbacks. UI SDK `useAsyncOptions` uses that client.

Deferred props draw skeletons. Widgets and managers use `WhenShown`, whose IntersectionObserver asks only for its prop, waiting for writes or loading eagerly when requested. It avoids visibility reload races and treats rescued props as settled. View entries retain `WhenVisible` (D33). Tab badges use deferred tabCounts; tenant choices stay optional until opening.

Error pages keep members within the panel, with breadcrumbs, Go back and panel.homeUrl/path; guests receive a standalone login offer. Core `describeError` supplies status wording, policy 403 and retained-download 410. Missing host pages provide their own description. The dashboard is home; panels without it draw navigation cards.

`app-layout.tsx` persists the sidebar. `use-shell-sidebar` shares breakpoint/openMobile state across sidebar, topbar, navigation and user controls. Dock at `panel.sidebar.breakpoint` (`lg` by default); below it use a sheet, including for noncollapsible desktop navigation. Core `navigationPlace` chooses sidebar, top navigation or withoutNavigation. Remember nav-main groups; collapsed icon groups become menus. Top navigation uses NavigationMenu above the shell breakpoint and an overlay sidebar below. Without navigation the topbar retains brand and breadcrumbs.

The sidebar header sticks at topbar height. Search opens the palette with its shortcut hint, beside the notification and user controls unless menu/notification placement puts them in the footer. withoutTopbar places toggle/breadcrumbs in content and clears the topbar offset. A panel without navigation or topbar has no sidebar toggle. Active groups use matches/hasActiveChild consistently with server first paint. Sticky content such as an editor toolbar uses `--sticky-offset`, the shell's sticky height, keeping focused controls visible (WCAG 2.4.11).

A tenant menu appears under the sidebar brand or after the topbar brand when panel.tenant includes one. It draws avatar/name/label, authorized same-page tenant links, host URL/run items, profile/billing and registration. Opening asks for optional tenants after `afterWrites`, with skeletons. At ten tenants use `isTenantSearchable` and `filterTenants`, whose normalization ignores accents, case and spaces, in a popover. withoutSwitcher retains items but skips choices; without_tenant_menu omits the menu and its hooks.

Breadcrumbs truncate, omit a lone duplicate heading, and respect withoutBreadcrumbs. Below `sm`, draw the first linked parent as Back, preserving nonlinked server crumbs. SubNavigation names its Pages landmark, uses absolute authorized URLs and aria-current, and places start/end/top with horizontal scrolling when narrow. Keep cluster breadcrumbs/navigation active.

Resource pages apply `withHeading` to title, heading, subheading and last crumb. Use `recordTitle`'s `$title` for Edit/View, recent records and toasts. Breadcrumbs include the resource, nested parent, list, record and page as applicable. List/Edit/View/record/Related pages retain SubNavigation; Related uses the manager's title once in its page heading.

Simple resources store modal state in the URL through `recordModalUrl` and RECORD_MODAL_VISIT. Reload recordModal alone while preserving the list; only updatable rows receive editInModal. Lazy record-modal and then relation-manager-form handle Precognition, conflicts, uploads and Create & create another. Closing replaces the URL and clears the prop. Respect modalAction width and slide-over, and keep its Suspense from replacing list rows.

## Coordinate requests and realtime

Overlapping session writes at completion can lose or duplicate flash (U19). Core `writes.ts` synchronously tracks router start/finish and the public http request/response/error callbacks.

| API | Meaning |
|---|---|
| isWriting | A writing visit is in flight |
| isRequesting | A visit/http request, or a released waiting write, is in flight |
| subscribeToRequests | Subscribe to request lifecycle changes, with unsubscribe |
| afterWrites | Wait for writing visits |
| afterRequests | Release queued writes one at a time, reserving the turn until they start |
| withRecordPatch | Patch a record optimistically by key |

Wait before background reloads, polling, deferred loads and write-sensitive choices. Saves wait for outstanding live state, uploads and requests. Navigation/relation-badge reloads on conflict landings finish before merged retries. Saved-view writes disable pending items; cellWrite and runOptimistic wait on afterRequests. Form actions and live changes must not race saves.

Use Inertia optimistic visits with `withRecordPatch` for records or embedded records, and send versions. Inertia restores failures; editable errors remain at the cell. withoutOptimistic opts out. Record actions apply server-read patches. `onHttpException` draws refusedWriteToasts and returns false to retain the page. An optimistic action takes no input, closes its modal on run and does not spin its trigger.

Realtime uses Inertia live props with its Pusher transport, compatible with Reverb (D28/D33). After paint, app-layout lazily imports realtime for a broadcasting panel. It loads pusher-js and configures live once; authorization uses http at the server-provided panel broadcasting auth endpoint. Events carry keys and writer ID rather than record data, and reloads retain policy/projection. Lists show an update count and Refresh rather than moving rows. autoRefresh reloads and resets infinite lists; without broadcasting its live fallback is LIVE_POLLING, 15 seconds unless overridden.

Edit's `use-live-record` waits for requests and uses mergeRecord for untouched fields. A banner reviews overlaps or deletion. Authorized presence sends field paths only and draws three avatars plus a count; core excludes inaccessible fields. Broadcast notifications become panel toasts.

## Forms, entries and repeated values

`useFormStore` binds one Inertia useForm of JSON values. Core owns decoding, defaults, transforms and upload waits; controls consume that store and expr conditions. Exclude hidden and disabled fields from submission.

Form/infolist pages use pageCards. Sections, contained tabs and flex/groups of independently carded children stand alone; intervening components share cards. A component that draws its own card, including Profile's AI access, stands alone. Section aside starts at a `3xl` container; bare column counts resolve server-side with 14rem minima. Flat sections retain spacing between description, fields and footer without card padding. The table of contents sticks below the topbar. Auth uses the same store/schema with page-specific external inputs.

Inline form labels switch at grid `@sm`: the heading occupies the first of three columns, with control/helper/error in the other two. A heading containing hints or actions spans all three as a subgrid, placing its label first and the rest above the control. Row-oriented fields retain their layout. Exclude the heading and in-place popovers from broad control selectors; preserve the heading's first-row/padding alignment. Infolist `EntryView` uses a horizontal Field with items-start, a nonflexing label (`w-32`, `sm:w-40`, `flex-none!`, `pt-0.5`) and a flexible value/helper column, aligned to the value's first line.

FormRenderer eagerly draws text, textarea, checkbox, toggle, light layouts and content. Other controls, tabs/wizard and View entries load through chunks. `form-chunks.ts` owns the map/preloading; `form-field.tsx` owns dispatch, form context, placeholders and lazy controls; `form-renderer.tsx` owns layouts, content and visibility. Preload nested loaders on mount to avoid waterfalls. FieldPlaceholder reserves label/control height, matching the registry input's `h-8` and coarse-pointer height. EditorPlaceholder reserves toolbar/body and LayoutPlaceholder row/block. Cached chunks draw immediately; Login needs basic fields only. Form-action context supplies hint, affix and row actions, with same-size lazy triggers for menus, tooltips and confirmations. Revealable passwords use Password Input with a catalog-named toggle; password autocomplete defaults to `new-password`, including Profile unless configured otherwise.

`useFocusFirstError(container, pending, failed)` focuses the first invalid field when a pending save ends with errors. Typing validation does not move focus. Wizard renders core's stepper: one tab stop, arrow movement, focusable `aria-disabled` future steps, and `aria-current="step"` on the open step. Next validates through Precognition and passes the step body to useFocusFirstError on failure.

MFA pages use fixed forms for final-digit/passkey submission, recovery, provider/resend flows, proof per factor change and the once-only recovery-code dialog. uqr produces one SVG path. `lib/passkeys.ts` uses native WebAuthn JSON parsing/toJSON and capability checks. OneTimeCodeInput is a single autocomplete input under UI SDK OTP slots; it stays outside `ui` because registry generation changes subsequent client directives when that file joins the set.

Date/time controls combine DatePicker/CalendarMonths, TimeControl/TimeInput or stepped selects; native mode uses browser inputs. usePickerParts separates and rejoins instants, wall times and dates in the chosen zone. DateRangePicker binds its two values/errors through RangeField to one range calendar. Number and money text-input modes use core's `./number-input` spinbutton: locale separators/symbols, retained invalid input, exact digit strings for large integers, and currency with a separate symbol. Follow the Number Input constraint in [UI SDK, the documented way](#ui-sdk-the-documented-way).

Selects keep plain/searchable variants in `fields/select.tsx`, relationship search and option forms in `select-relationship.tsx`, and shared trigger/chip/option parts in `select-parts.tsx`. Repeaters use cards, table rows with hidden labels or simple fields. Table-repeater columns without explicit widths retain a minimum so phones scroll horizontally; handles/actions align to input height. `fields/item-list.tsx` supplies nested-value transforms and the shared ItemList/ListItem/ItemActions used by Builder. Preserve abilities, edits, aligned add controls and grouped/icon/search/column block choices. Paths include item/block names. `fields/sortable.tsx` renders core's sortable via createParts, with stable keys, pointer and Space/arrows/Home/End/Escape handling, localized announcements, focus retention and one commit on drop. Tag handles stop keys reaching the combobox; disabling an end move must leave the chip usable.

Use `data-disabled:opacity-50` for disabled toggle options: UI SDK emits data-disabled on focusable options, where native `:disabled` does not describe the state. Column-direction choices fill columns from top to bottom as full-width flex blocks.

CodeMirror owns one EditorView and reconfigures value, name, description and read-only compartments. Its editor and code entry share lazy code-highlight and token-based HighlightStyle; unrelated pages load neither.

### Live fields and uploads

Live-field hooks send form state through http on change, blur or debounce. Apply required/hidden/disabled/options patches and untouched values, discard superseded responses, retain one waiting change and toast failures. Saves flush pending state and wait for replies; changes wait during saves.

FileUpload calls core uploadFile at `{panel}/uploads` and receives a validated token. trackUpload/uploading holds saves, autosaves and section saves until multipart requests finish; form submission remains JSON. UploadTarget identifies resource/form/record/action or page. File props carry the target and stored URLs, including the opening action for footer-action uploads. Upload nothing without a target. Share nested paths such as speakers.headshot and sections.sponsor.logo. A refused upload uses the field's label in its server message, as a save does.

`file-drop-zone.tsx` composes File Input for dropped, pasted and picked files. Its field-named trigger opens the picker. Refusals name files with the wrong type or beyond the count, and announcements count accepted files. A held single file uses a compact Replace zone, with its trigger named by the label. Hints describe size/count limits and image ratio/dimensions. Preserve list/grid/avatar layouts, square grid previews, stored names/URLs, local pending previews, download/open links, deletion permissions and shared reordering in `file-items.tsx`. Multiple files prepend unless appendFiles; enforce parallel, count and size limits before upload. Core owns queue/tokens.

Core image preparation uses UI SDK, respecting EXIF orientation for JPEG/PNG/WebP, chosen/automatic crop and width reduction. Circle crops use transparent PNG; unsupported formats pass through. Dimension/ratio validation also requires upright images because the server reads header dimensions. The lazy cropper supports pan, zoom, rotate, flip, aspect/dimension choices and free crop fallback. Closing skips that image while its row reserves loading space. Upload progress uses the ProgressBar pattern over UI SDK Progress.

### Rich content

TipTap stores HTML, optional JSON or null, with server sanitation. Match allowed nodes and marks. Build the grouped arrow-key toolbar on UI SDK Toolbar, with overflow, stickiness below `--sticky-offset` and floating controls; `tools-context.tsx` shares tool state and `toolbar-menus.tsx` contains dropdowns. The link popover focuses its named URL field. Use the registry focus ring (`ring-3 ring-ring/50`) and invalid ring. Attachments use File Input's controller, participate in upload waits and carry token data-id; stored/local sources remain distinct until save. Custom blocks carry type/id/config, edit/remove frames and lazy validated form/preview dialogs. Stored block previews load once per editor/block/config without reapplying form rules.

Trigger-character lists use Trigger Menu. Rich-editor mentions and merge tags in `fields/rich-editor/mentions.ts` connect TipTap through TextEditorAdapter; the discussion composer uses textFieldAdapter. Both draw MentionList in the top layer. Mentions insert id/label, merge tags literal named braces, and core's `./rich-content` supplies mention searches. Await registered plugin extensions before drawing.

Markdown uses registry Textarea, a selection toolbar and a DOMPurify-sanitized marked preview; tool shortcuts use matchesShortcut. Empty nullable content is null. markdownImage inserts token references; withImageSources restores permitted local previews after sanitation; saves substitute stored URLs. Core prose supplies rich/Markdown display, collapsible sections and responsive grids.

## Lists and tables

DataTable uses server-driven TanStack v9. Its base retains initial search, toolbar, headers, pins, presentations and pager, while secondary controls load separately. `data-table.tsx` owns state, columns and toolbar. `hooks/use-list-query.ts` owns visits, search, announced summaries and persistence; `hooks/use-table-scrolling.ts` owns sticky headers, shadows and pin offsets. `data-table-grid.tsx` draws the grid and statically imports RecordRows/RecordRow from `data-table-row.tsx`; these render core's `rows` primitive. `data-table-cells.tsx` owns cells and RowsContext shared with cards. `data-table-expansion.tsx` owns RowExpansion/ExpandToggle and the InfolistRenderer they need; data-table.tsx imports them lazily when shown. Keep expansion separate from the statically imported rows so its infolist and entries stay off the ordinary list loading path. Extracting the toolbar adds prop names to the list budget; measure it. Each record row uses `h-row` as its minimum density height, so comfortable and compact visibly differ even for short content.

Load `table-state` before changing Table state. Its companion skills in `@tanstack/table-core` (`core`, `table-features`, `table-state`, `custom-features`) are not linked because table-core is not a direct dependency. For its `intent load @tanstack/table-core#<name>` instructions, read `node_modules/@tanstack/table-core/skills/<name>/SKILL.md`. Halogen requires `table.Subscribe` from `@tanstack/react-table` for narrow subscriptions; never import `@tanstack/react-store`, including useSelector/useCreateAtom, and keep React Compiler disabled.

Search, priority actions, polling, Filters and View share one toolbar. Selection replaces it while preserving headers. View lazily contains sort, group, columns and saved views, and absorbs filters below list `md`. Visits preserve state/scroll, replace history and request RECORD_PROPS, query and query-dependent widgets. Schema is once; relationship-filter choices are a separate prop. Server TableQuery is authoritative. Encode search/search_columns, sort levels, group, tab, page/cursor/per_page and filter pairs through listParams. Empty `filter[]` suppresses defaults; empty `group=` clears default grouping.

Declare tableFeatures once. Use createColumnHelper/helper.columns for mixed column kinds, controlled functionalUpdate, manual sorting/paging, enableMultiSort/MAX_SORT_LEVELS and rowCount. Render table.FlexRender without destructuring prototype methods. Persist layout/query by user/tenant/list without carrying totals. Explicit URLs win, then default saved views, then remembered query; withoutQueryPersistence clears persistence.

Global and column searches coexist in tables/cards, named Search plus the column. without_global_search allows individual searches. The placeholder uses server text or locale ListFormat of column labels. Debounce is 500ms unless blur/Enter commits. Announce results and offer refinement for searchCapped. Clicking a header sorts; Shift adds up to five levels with numbered arrows, and the first sort owns aria-sort. View offers default, single and current multi-sort choices for cards too.

RecordGroup carries server order/key/title/start/count. groupRows/groupParam/joinGroups share heading, collapse, default-clearing and infinite-join behavior. Empty summaries contain no cells. Lazy tabs reserve height, choose query/default/first, draw deferred count/colour badges and reload them with visits; their content uses TabsPanel.

Selection spans pages with Shift ranges and matching-query all/except within configured limits. Search/filter changes clear it; paging retains it. Bulk export sends keys or exclusions. Cards draw below window `sm` unless opted out, or at every width with columnsLayout, sharing rows, actions, selection and grid. Split/stack/panel layouts support collapsed content. Automatic placement draws one title even when its column is also badge/description, then badge/description/meta, omitting unplaced fields. Preserve title-column alignment. Links remain tabbable; cards themselves do not receive focus.

RecordRows makes the table body the `rows` root and RecordRow keys each row by record. There is one tab stop; Up/Down/Home/End move it. Enter on the row follows its link, Space on the row or `x` inside it toggles selection through onRowToggle, and focus/click within a row updates the tab stop. Removing a focused row hands focus to its replacement or the last row. Fields and open popovers retain their keys. ROW_KEYS feeds the shortcut sheet while useHasRowNavigation reports mounted rows. Core's `css/patterns/record-row.css` draws the focus ring as inset `--color-ring` shadows on each cell, including pinned cells. recordClick handles page/simple-modal links, selection, expansion or preview, excluding interactive descendants, data-without-click and completed text selections. Tinting includes pinned cells with colour roles and striping.

Editable controls load behind small skeletons, use header names and preserve click ownership and commit/cancel behavior. Only authorized CellEdit data supplies key, version and update URL; otherwise draw values. Shared cellWrite serializes optimistic requests and draws inline alerts.

RowExpansion requests Index's optional expansion through http with the expand key and retained list URL, then draws InfolistRenderer. Embedded tables do not expand. Read-only tables omit state, selection and actions and show values. Lazy empty states use schema wording, icon, actions and host content; narrowed no-match states offer Reset.

Pagination follows framework links/cursors. The panel supplies controls for length-aware, simple and cursor paginators rather than requiring UI SDK Pagination's page count (P58). Length-aware lists support numbered/extreme pages and All within selection limits; simple/cursor lists lack totals. Container thresholds are summary `xl`, page size `lg` with its label at `3xl`, numbered pages `5xl`, and Go to page `6xl`. Narrow layouts retain previous/current/next as applicable. Hide an empty first-page pager and focus/scroll the caption on turns. withoutPagination hides size choices and numbered paging while retaining previous/next if the paginator supplies them. pageTurn carries totals; cappedTotal draws count+ without last/numbered/Go to page, and recordsTotal can be null. Do not claim totals for uncounted bulk actions or exports.

InfiniteScroll merges cursor records, abilities and groups without URL changes, resetting on independent visits. Poll only record props, pause for saves and after page one of infinite lists, and persist pause state by owner/list. Client-side lists receive all rows and lazy models: server search/sort applies until loaded, then router.replace updates local query; tabs/filters still visit. TanStack includesString folds case rather than accents and matches one string rather than server-style word splitting.

Saved views combine lazy menu, naming and delete dialogs for apply, copy, save, overwrite owned, rename, share, default and delete. Core separates ownership/sharing and compares queries without page/cursor. Serialize writes and disable pending menu items; a default redirect applies its layout.

### Filters, export and widgets

Dropdown/modal filters load behind triggers. Above/below layouts start at list `3xl` (48rem); sidebars at `4xl` (56rem), falling back to triggers below. FiltersPanel is a named, optionally collapsible group. Below window `sm` use a sheet; below list `md` move filters into View. Forms fit 14rem columns, defaulting to four, with configured width/max-height. alwaysOn includes mandatory, active and user-added filters, with lazy Add filter for others. Defer defaults behind triggers or explicit deferFilters and batch changes on Apply; live rules/fields debounce 500ms.

Dispatch known filter components and ignore unknown names. Multiple selects draw counts/checks with bracket-form data-selected styling. Searchable/server/over-seven choices use a combobox, phone sheet and virtualization beyond 100. Name triggers by label/value. Query filters encode 1; ternary filters 1/0/absent. Trashed choices describe deleted visibility. Date ranges use presets, time and from..until. QueryBuilder encodes typed constraints, operators, inverses and positioned Or rules under filter[builder], with nesting/count limits, complete submissions and stable rule ids. Custom filter forms use FormRenderer, nested keys, server errors/indicators, field clearing and Reset. Nonremovable chips have no removal button.

Import/export dialogs load on opening. Export chooses visible columns, format and list/selection scope without paging and starts as a write. Streaming downloads are one-time; queued exports notify completion. Import reads CSV/workbook headers and maps columns. Core reads the first 64 KiB, handles BOM UTF-8/UTF-16, otherwise valid UTF-8 or Windows-1252, respects headerOffset and chooses delimiters outside quotes. The server reads workbooks. Submit chosen/guessed mappings, omit unassigned columns and link the sample CSV; the server validates the whole file before import.

Dashboard filters appear above widgets or in a counted header modal. Validate before widget queries, retain the form during widget reloads, ask for choices at the dashboard URL and persist valid filters by identity/dashboard (D22); applying none clears them. Widgets use GridLayout, 14rem defaults, spans and container visibility. Data is `widget:{name}`, immediate, Deferred or WhenShown, with sized skeletons, independent retries and polling after writes. Stats/home use tile-grid. Charts draw declared Recharts types, accessible disclosure tables, formatted axes/tooltips, partial/empty/comparison states and CHART_LABELS_HOOK. Stats include value, icon, comparison, description, sparkline and link. Table widgets use resource tables with namespaced queries and own-prop reloads.

## Notifications and keyboard behavior

Core `toast.ts` coordinates mount requests, translation, panel path, placement and database-drawer opening. Lazy `toaster.tsx` owns UI SDK createToaster, its queue and ToastRegion, logical side/align stacking and the localized region name. Toasts draw status/custom icons, colours, title, text/HTML, actions, renderer buttons and close. Preserve surface/body contrast; danger maps to error, persistent duration to Infinity, and sanitized bodyHtml uses proseClass.

Renderer `lib/toast.ts` returns a promise from toast() after loading the toaster and any icon/notification-actions chunks and adding the toast. These imports sit outside Suspense. A caller that must know the toast exists awaits that promise.

Flash handlers show every toast in order. Http failures retain the page and show 429 flash or refusal wording. Notification links and runUrl buttons close first when requested, with server scheme/authorization checks. Undo uses undoUrl/UNDO_ACTION or a named inverse. On dismissal, a microtask determines whether Undo was clicked; otherwise forgetUndo DELETE waits for writes. Report changed/unauthorized records retained by undo. App mounts its toaster after hasToasts; the layout preloads it after paint and the toaster retains early messages. The region sits beside Inertia and uses UI SDK Button rather than an Inertia-dependent panel button.

Bell polling asks only for unread count and waits for writes; null hides the count on storage failure. The drawer loads optional databaseNotifications and queued-export links, with broadcast count updates. Queued-action progress sits below the topbar, supports DELETE cancellation and refreshes through live props or polling paused during writes. ProgressBar passes its value to UI SDK Progress, whose root exposes ARIA range/value and whose indicator owns fill sizing; Halogen supplies the token-based track/fill styles. Announce task changes through announce.

Shortcuts use UI SDK syntax: mod/alt/shift plus a key, space-separated alternatives and literal `?`. Gate registrations by scope and runnable state, and reread the single-key preference on press (WCAG 2.1.4). Modified shortcuts work in inputs; single keys do not. Top layers arbitrate and controls retain handled keys. Boot checks reserve the palette, `?` and form mod+s. Match shortcuts, including editor tools and row keys, through UI SDK registration or matchesShortcut rather than ad hoc modifier checks. The pinned beta supports physical punctuation with Alt/Shift, and the boot contract permits those bindings; schema Alt+Shift+Slash uses `alt+shift+/` rather than relying on the typed `?` character.

The palette uses CommandDialog, fuzzy groups and shortcut hints; server-authoritative global search uses http/useAsyncOptions with debounce/cancellation. Retain recent-record identity and simple-resource create links. The shortcut sheet reads runnable registrations on opening and formats platform hints/ariaKeyshortcuts. Row navigation leaves fields and popups alone.

## Tokens, patterns, themes and security

Core tokens define light/dark colours, surfaces, boundaries, type, radii, elevation, layers, gaps, motion, densities and sticky offsets (D45). Preset imports shadcn, tw-animate and patterns, exposes utilities/breakpoints and scans core classes. Keep registry names intact. JavaScript themes and highlighting read CSS variables.

Use colour-map roles for primary/success/warning/info/danger/gray, including solid, hover, foreground, subtle/surface and text classes as the map defines. Surface text/icons require 4.5:1; control boundaries, focus rings and state fills require 3:1. Apply roles to rows, banners/toasts, pressed/checked controls and charts; unnamed series use chart-1 through chart-5. Decorative borders differ from input's 3:1 boundary and border-strong. Read-only controls are clear/dashed, disabled controls inset/muted. Surfaces are background, inset, card and popover, with an overlay behind dialogs.

Type roles are body 14/20, small 12/16, label 14/20 medium, section 16/24 semibold, page 24/32 (20/28 on phones) and stat 30/36; use tabular numbers. Radius derives from 0.375rem and shadows from elevation. Raised/sticky/shell/overlay/toast layers do not replace browser top-layer behavior. Layout uses p-page 16/24/32px, region/section/field gaps, p-section, topbar utilities, 1280px content, 320px aside and 14rem column minima.

Shell data-halogen-density selects density. Comfortable controls/rows are 2.25/3rem; compact 2/2.5rem, with tighter padding/gaps. Use h-control, size-hit, h-row and h-nav-item; nested comfortable regions restore defaults. Coarse targets grow to 44px, with small controls using hit-area for 24px mouse/44px coarse targets. Renderer app.css makes coarse-pointer tabs at least control height in both dimensions and lets their list fit or scroll; preserve target width for short labels.

CalloutView reserves min-h-11 when control actions appear, fitting h-7 buttons within vertical insets even with a short heading. Core `css/patterns/section.css` gives a collapsed section-card's header `--section-inset` bottom padding, including within section-aside, since the hidden body supplies none. Flat/compact sections retain separation through their owning spacing rules. Change renderer/pattern code rather than registry output.

Motion uses duration/easing tokens and reduced-motion fades at most 100ms, suppressing slide/zoom/spin. Core prose styles headings, lists, quotes, code, links, images, tables, details and grids for editors/notifications. Keep fonts as files with assetsInlineLimit 0 to avoid CSP-rejected data URLs. Nonced branding styles derive contrast and override font families; components assume no fixed token values. Token tests check themes/densities, blending, sizing and layers. Fix variables rather than assertions and verify contrast in browser states, as the UI SDK skill requires.

### Stylesheets, public hooks and host API

Exported app.css is React::STYLESHEET and requires shipping source. It starts with `@import '@ui-sdk/core/layer.css'`, declaring UI SDK's layer before Tailwind and supplying its initial popup/RTL rules. Tailwind uses source(none), core preset/tokens and relative `@source '..'`. Host theme stubs import app.css and add host sources, so one Tailwind pass orders the utilities. Panel::theme replaces app.css; use explicit root/dark overrides for appearance. Keep fonts.css separate with hashed vendor URLs, since the host CLI does not copy fonts.

For core/renderer changes, rebuild dist and the demo's `public/build/halogen/theme.css` through build:theme and commit them with the change unless the task explicitly assigns generated commits elsewhere. Asset CI rejects drift. Public hooks are data-halogen-layout/navigation/page-header/table/form/chart-labels (CHART_LABELS_HOOK); data-halogen-shell marks first paint. Demo custom-component tests cover the first five; chart corpus/visuals use labels. Treat data-halogen-sub-navigation as internal until documented and tested as public.

Host entries are core, core/registry, react and react/app.css. Core exposes wire/custom/element types, formatters, translator, colours, storage and openDatabaseNotifications; registry includes editor extensions. React exports AppLayout/LayoutProps, DataTable/FormRenderer/useFormStore, Icon/UnknownComponent/toast, hooks, patterns and selected primitives. Read `src/index.ts` for the exact list and align its documentation. Do not expose internal button-group/calendar/chart/command/kbd/navigation/sidebar/slider/toast/standalone-toggle or registry useIsMobile without a host need. UI SDK requires no tooltip provider, portal or select scroll buttons.

Import maps share core, registry, Inertia core, React, JSX runtime, React DOM, Inertia React, Halogen React and TipTap core. UI SDK stays one instance without being a shared import-map module. Host extensions compose exported primitives; scaffold Vite externalizes `/^@ui-sdk\//`, so direct imports cannot bundle duplicate behavior. Add a renderer export for a host primitive that is actually needed.

The CSP nonce comes from `<meta property="csp-nonce" nonce="…">` through core cspNonce. UI SDK reads the meta tag for its style elements; its documented runtime styles remain library-owned. Pass nonce to Inertia, charts, rich editor and CodeMirror EditorView.cspNonce, and nonce other style elements. P46 permits unsafe-inline for style attributes while requiring nonces on style elements. This does not justify handwritten inline styles in primitive slots: use the library's parts and documented styling. ProgressBar delegates indicator sizing to Progress rather than duplicating it. Same-origin asset modules/elements need no additional directive. Demo csp.spec verifies page kinds and violations.

### Messages and icons

Visible renderer wording belongs in `crates/halogen/resources/lang/en.json` (D17). Core types MessageKey; components use useTranslator and layouts translator(props), with CLDR counts. Display resolved host labels unchanged. UI SDK supplies keyboard names. lint-strings rejects visible literals and unused catalog messages, excluding registry defaults that callers localize. Rust-only consumers are counted through panelModules; keep custom-validation wording on the Message::new line for its linewise scan. Tests default to English page props.

Schema icons validate against lucide-static at LUCIDE_VERSION. The renderer pins the same release and conformance checks equality. icon.tsx lazy-loads DynamicIcon or registry nodes, reserving size with a loading-counted placeholder. Local icons use named imports; replaceable icons use panel aliases, including built-in action aliases loaded with actions. Supply menu fallbacks. Hashed icon assets are immutable and the separate icon-runtime preserves caching (D13).

## Scenes, docs frame and conformance

`packages/conformance/src/scene.ts` defines Scene without a framework. React's `preview/scene.tsx` supplies scenePage and SceneView to corpus tests, preview tests and the frame. scenePage supplies `/admin`, English/UTC, translations and scene-specific props. SceneView dispatches forms, infolists, lists/relation tables, widgets, render hooks, custom pages, ActionScene, ResourcePageScene and NotificationScene.

List scenes accept partial query/paginator, groups, tabCounts, searchCapped and savedViews. listProps merges these and grants sample rows their abilities/actions. A table with header actions draws through RelationManagerTable. Form scenes bind the real store and options, errors, actions and live props. Custom-element scenes preserve layout events and server header actions. Action scenes open the named action through the real runner and reserve measured dialog height plus breathing room. ResourcePageScene uses real Index/Create/Edit/View layout and props with header actions, omitting unavailable widget/manager/sub-navigation data. Action/resource scenes omit navigation and topbar.

NotificationScene is `{ toasts: Notification[] }`. Frame Toasts calls the real toast() for each in order, forces persistent duration for inspection and dismisses on unmount. Loading remains mounted until every toast promise resolves, covering icon/actions imports outside Suspense so the frame cannot rest before the toasts exist.

The toaster region is fixed to the frame window. Its wrapper reserves document height as the tallest toast plus 12px per additional toast and 16px at each edge. Measure content scrollHeight rather than the growing toast box so the first posted height reflects its resting size. ResizeObserver watches children of `[data-slot="toast-content"]`, whose own dimensions change when fonts or frame width wrap text; the content itself fills a box whose height the toaster controls. MutationObserver hands added content parts to ResizeObserver. Initial, resize and removal reports keep the wrapper aligned with the visible stack. The scene defaults to bottom-end placement; it demonstrates persistent toasts rather than timeout or alternate-placement behavior.

runCorpus mounts every committed version and checks lucide equality, layout contracts, semantic assertions, unknown components, console errors and axe WCAG 2.2 A/AA rules. runElements checks plain custom-element fixtures for properties, events, naming, live state, values, header actions and axe. Use a fixed data-halogen hook with whole-text equality only when the hook itself is the contract. Generate corpus through `cargo test -p halogen --test corpus`; schema tests validate frozen checksums and query kinds. Do not hand-edit generated/frozen cases. Extend a frozen version through separate case files and appended checksum entries without altering existing entries. Content corpus excludes shell props; shell, tenant and navigation behavior requires renderer/E2E tests. The Rust bundle passes `assert_renderer_conforms::<React>()`.

### Preview frame, protocol and sizing

Build the independent frame with:

```shell
npm run build:preview --workspace @halogenhq/react -- --outDir <folder>
```

vite.preview.config.ts uses preview as root, a relative base, no public directory and file-based fonts. Its default output is preview/dist, outside the panel bundle and published files. The frame is intended for the separate halogenhq.dev website to build from committed sources/scenes and embed beside preview posters. Confirm website integration in that repository when changing its layout or embedding behavior. Lazy import.meta.glob loads only the selected `examples/shop/previews/<section>/<page>/<n>.json`, as `?scene=forms/text-input/3`; unknown names fail. Frames can share scripts, styles and fonts.

main.tsx imports panel CSS/fonts and initializes createInertiaApp from explicit scenePage props and SceneView, independently of production app.tsx. Rendered marks the first committed render in an effect. `?appearance=dark` sets the theme. Embed through an iframe to isolate panel styles and Inertia history. Cancel visits through router before; the http client answers only decoded fields/{field}/options requests from scene.options, with case-insensitive search. Missing options or other requests throw HttpNetworkError. Local controls work; prepared list state supplies server sort/group/filter results rather than live requests. index.html clears layout min-height and pads the scene 1.5rem so document height follows content.

Keep the website handler aligned with this frame protocol:

| Message | Direction | Meaning |
|---|---|---|
| `{ halogenPreview: { appearance: 'light' \| 'dark' } }` | Parent to frame, accepted only from window.parent | Switch theme |
| `{ halogenPreview: { height } }` | Frame to parent whenever measured height changes | Rounded-up document height from ResizeObserver on document.documentElement |
| `{ halogenPreview: { ready: true } }` | Frame to parent once | Scene is at rest |

The frame sends ready after Rendered commits and `preview/rest.ts`'s atRest() resolves. atRest first waits for a drawn frame through two animation frames, then collects:

- Running animations with finite end times from document.getAnimations(), including CSS animations and transitions.
- document.fonts.ready while fonts are loading, after layout has requested the scene's fonts.
- whenLoaded() while any Loading is mounted: Suspense fallbacks, icon placeholders or toast scenes awaiting additions.

With no pending work it resolves; otherwise Promise.allSettled waits for the set, treating cancelled animations as settled, and checks another drawn frame. A loaded field can request an icon or font, and a loaded toast can start its entry transition. Endless animations are ignored, so a spinner does not prevent rest. Anything loading outside Suspense must mount Loading until ready, as Toasts does. Anything whose size settles after appearing needs resting-state measurements and ResizeObserver on parts with independent dimensions, as toast content does.

For website integration, reserve each preview's box before loading, show its light/dark poster, and reveal the frame on ready. Determine reserved heights and responsive poster ranges from the website's actual docs layout, including sidebars, table of contents, padding, borders and scrollbars; these dimensions are not frame constants. After readiness, retain the reserved minimum and accommodate taller height messages from reader input. A height change at rest without input can shift surrounding content or leave a gap and requires investigation.

Review standalone frames at 286, 433 and 661px widths in both appearances, and at the website's measured limiting widths when its layout changes. A standalone frame posts to its own window, so a message listener there receives ready. Capture after ready, set viewport height to the posted document height, include measured dialogs/toasts and remeasure after width changes. An arbitrary tall viewport misplaces fixed overlays.

previews.test.tsx eagerly reads committed JSON, requires scenes to exist, renders each through scenePage/SceneView, waits for lazy content/nonempty text and rejects unknown components and console errors. Widget scenes disable ResizeObserver for Recharts' initial jsdom size. Toast cases stub scrollHeight/offsetHeight and ResizeObserver's initial/explicit reports, verifying resting-content height during entry and subsequent wrapping changes. atRest cases stub animation frames, fonts, getAnimations and loading counts to exercise chained loading, fonts, finite/cancelled animations and endless spinners. A mocked delayed toast import proves rest waits for toast insertion. Shop's docs_previews test owns extraction, missing values and scene drift. These checks do not establish browser appearance.

## Build, loading and verification

Renderer build writes `crates/halogen-react/dist` for `/vendor/halogen-react/`, with app.js, app.css, fonts.css, manifest.json and hashed assets. Inputs mirror Rust SHARED_MODULES: core/registry/Inertia core and the renderer's runtime contracts. Strict preserveEntrySignatures shares modules without importing app.js or unversioned runtime entries. The config's CommonJS wrappers enumerate installed React exports; app.js is the shell facade and stylesheets have independent inputs. Contract tests verify files, manifest and shared entries; E2E checks delivery. Core/conformance have library outputs, and renderer build:lib externalizes dependencies for hosts.

Use standard import()/React.lazy and documented Rolldown splitting. A lazy module must stay outside static import paths from eager consumers: dynamically importing a module that another eager module imports statically does not split it and produces INEFFECTIVE_DYNAMIC_IMPORT. The table's statically imported data-table-row and lazily imported data-table-expansion are the concrete boundary to preserve.

Load modals before their forms; defer import/export, secondary list controls, filters, saved views, selection, tooltips, tabs, groups, cards, expansion, empty states, polling/infinite/client models, top navigation, tenant menu, palette, shortcut sheet, charts, dashboard actions, nonbasic controls/layouts/editors and toaster until needed. Lists must not bring form controls into their initial load without a reason. Preserve sized placeholders and disabled triggers.

Every renderer Suspense boundary imports from `@/components/suspense`, rather than directly from react. Its fallback mounts Loading; an icon placeholder does the same. Code awaiting imports outside a boundary mounts Loading until ready, including preview Toasts until toast() finishes adding them. whenLoaded() returns a promise while something loads, or undefined when nothing does; the frame waits on it before reporting rest. Direct React boundaries and uncounted imports escape this mechanism, and lint does not detect either. Review every added lazy component and extracted file. suspense.test.tsx verifies fallback/content loading counts.

CodeMirror's shared highlighting is a substantial separate chunk, loaded only by its editor/entry. Measure its gzip output rather than assuming a fixed cost. Keep heavy core entries separate. Config groups are icon-runtime, shell app and the shared field kernel; other UI SDK parts follow their component chunks, allowing a control's dependencies to arrive with that control.

Measure gzip before adding heavy dependencies or raising limits, and record measured increases and reasons in the phase and commit. Extra chunks can add preload-list bytes (P38 T38.9). `packages/react/package.json`'s `size-limit` section is authoritative for both globs and gzipped limits:

| Budget | Limit |
|---|---|
| Shell, loaded by every page | 132.4 kB |
| Posts list page and table | 34.7 kB |
| Posts list whole first load | 346.5 kB |

Whole-load globs name the shell/layout/page and their chunks/icons; matching patterns can also count later chunks, so examine the manifest's static import closure when interpreting results. Run `npm run size --workspace @halogenhq/react`. The core main entry joins the shell: consumer-specific framework-free logic belongs in a separate core entry rather than expanding that entry, while renderer-specific logic stays with its component. The posts-table browser test measures login JavaScript, including demo asset modules, against 240 KiB and annotates the result; it is a separate measurement from the posts size-limit globs.

Rebuild the full hashed bundle and demo theme after core/renderer changes, and inspect visual baselines for appearance changes. Root check covers neutrality, Knip and workspace checks. Renderer check covers formatting/lint, strings, UI SDK agent attributes in dist, replaced-library names across the maintained tree, unsupported data-selected variants, registry output and arbitrary values. `ui:check` consults live registry output and can fail when it changes: regenerate with the pinned CLI and review rather than hand-editing files or reverting generated fixes. Historical roadmap/research, changelogs, fonts and screenshots are excluded where configured. E2E lint enforces semantic selectors and its hook allowlist. types:check includes page-map proofs.

### Tests

Use the installed UI SDK `references/testing.md`. Renderer Vitest defaults to Node; DOM suites opt into jsdom through `@vitest-environment jsdom`. Core tests use Node. Renderer setup supplies top-layer, focus, animation, scrolling, geometry and media stubs, including elementFromPoint/elementsFromPoint, Range bounds for editors and English usePage defaults. __UI_SDK_STRICT__ makes development warnings fail tests. Remove body-level announcer regions after each test so delayed messages cannot leak.

Await lazy content. Use renderHook/rerender for hooks, setPlatform for platform behavior, checkPattern for patterns Halogen builds, Enter/full-date gridcells for date commits and EditorView.findFromDOM for CodeMirror changes. Drive IntersectionObserver in visibility tests; mock Deferred fallback when data is irrelevant and assert requested props. Axe disables layout/canvas-dependent contrast in jsdom; token/browser tests own it. Keep suites independent and order-insensitive.

Choose tests by what changed:

- **A composition of shipped components:** test Halogen's names, values, callbacks and submitted data, Space on switches/checkboxes, dialog buttons including Cancel, focus after closing dialogs/menus, required-empty submission and absent state attributes. Check assembled patterns where appropriate rather than repeating the shipped component's own tests.
- **A core primitive:** use mount from `@ui-sdk/core/testing`, driving keys, type, click and drag as relevant, then checkPattern, checkServer and checkDirection where the pattern supports them. Cover arrows, tab stops, Space/Enter and state attributes, then perform the skill's break-it check and report its count. For vertical rows, verify Left/Right do nothing in both directions instead of using checkDirection's horizontal movement expectation. Sortable direction tests must pick up an item before moving it. Test the rendered page too, using user-event where fireEvent omits default browser actions.
- **Behavior jsdom cannot establish:** verify top-layer placement, layout, focus-moving keys followed by typing, typeahead timing, focus rings over pinned cells and contrast through demo E2E under testing-halogen.

### Upgrade the primitive stack deliberately

Read UI SDK release notes since the pin, P58's Gaps and linked issues. Pin identical exact core versions in `packages/core/package.json` and `packages/react/package.json`, and the matching React package in the renderer. Run npm install to update the root lock and relink packaged skills through prepare, committing package-lock.json and skills-lock.json with the dependency change. Reread the installed skill and affected API guides.

Verify the shadcn release, inspect `add --diff`, regenerate wrappers unedited with `--overwrite`, and keep ui:check and stack commands consistent. `info --json` must identify ui-sdk. A registry mismatch requires regeneration and review. Adapt callers through public APIs and remove workarounds whose linked issues are resolved, including associated Gaps tracking, boot refusals and tests that exist only for the workaround. Preserve behavioral regression tests. Reevaluate the Number Input requirements and other Gaps against the release rather than assuming availability.

Run root check/types/test/build, budgets and testing-halogen's E2E, axe and visual checks. Inspect changed images, rebuild dist/theme/baselines and record measured budget reasons. Rewrite this skill whole under AGENTS.md and document the upgrade in CHANGELOG.md. For TanStack Table, bump the package, run npm install, commit both locks and reread the installed table-state skill.
