---
name: halogen-frontend
description: Develop Halogen's framework-free core, React renderer, conformance binding and docs preview frame. Covers package boundaries, generated types, registry and elements, Inertia requests, forms, lists, navigation, widgets, notifications, UI SDK (with the ui-sdk skill that @ui-sdk/core ships) and TanStack Table (with its table-state skill), tokens, themes, accessibility, CSP, localization, builds, budgets, tests and upgrades. Use for packages/, the root npm workspace and crates/halogen-react/dist.
---

# Developing Halogen's frontend

Halogen separates shared behavior from drawing (D57). Put wire types, rules, stores, the registry, custom-element contracts, colours, page cards, UI SDK primitives, tokens and pattern CSS in `packages/core` (`@halogenhq/core`). Put React pages, layouts, controls, hooks and thin bindings in `packages/react` (`@halogenhq/react`). Framework-free corpus and element suites live in `packages/conformance`. The renderer builds `crates/halogen-react/dist`, which `halogen-react` embeds; CI alone commits that output.

Load `writing-laravel-rust-packages` for Rust renderer contracts, `assets`, import maps and props, `halogen-components` for work across a component's layers, and `testing-halogen` for verification. Application `resources/js` follows `inertia-frontend`. Preview samples and alt text follow `writing-halogen-docs`; this skill covers scene drawing, the frame and its website protocol.

Root `prepare` links two package-owned skills into `.agents/skills`, matching their installed versions (`AGENTS.md`, Skills):

- Load **`ui-sdk`**, shipped by `@ui-sdk/core`, before changing any primitive, keyboard behavior or interactive control in core or the renderer, and when investigating a suspected UI SDK defect. Follow [UI SDK, the documented way](#ui-sdk-the-documented-way).
- Load **`table-state`**, shipped by `@tanstack/react-table`, before changing `DataTable`'s reads, subscriptions or controlled state. Apply the overrides in [Lists and tables](#lists-and-tables).

## Work from the checkout's contracts

Use Node 24 from `.node-version` and run `npm ci` at the private workspace root. One lock covers `packages/*`, `examples/demo` and `examples/demo/e2e`. The install's `prepare` links packaged skills and rejects stale `skills-lock.json` in CI. The Forge uses workspace packages and path crates. Root `lucide-static` provides verified schema icon nodes. Install cargo-machete once with `cargo install cargo-machete --locked`, since the root check runs it.

Root `npm run check` runs the neutrality gate, then Knip over the npm packages (`knip.jsonc`, which leaves out The Forge and its E2E), then cargo-machete over the Rust workspace, which refuses a crate's unused dependencies and reads the root `Cargo.toml`'s `[workspace.metadata.cargo-machete.renamed]` for `laravel-rust`'s library name, then each workspace's `check`. Root `types:check`, `test` and `build` dispatch with `--workspaces --if-present`. Scope with `--workspace @halogenhq/react` or another package. Build before `check`: its bundle and tree checks inspect dist. Run `npx oxfmt` within the package to use its `.oxfmtrc.json` width. Renderer Vite/Vitest resolve core/conformance using `@halogenhq/source`, avoiding stale library output.

For a watch loop, set `APP_DEBUG=true` in `examples/demo/.env` and run `npm run watch --workspace @halogenhq/react`. Debug delivery reads `halogen_react::React::DIST` from disk, so reloads see the build without recompiling the demo. The demo replaces `app.css` with its theme: run `npm --prefix examples/demo run build:theme` after renderer/demo class changes and `npm --prefix examples/demo run build:halogen` after demo component changes. Keep these local builds for tests and restore them immediately before committing.

Read checkout code and primary references before choosing APIs. Verify dependency versions against registries before `npm install <pkg> --workspace <name>`. Use documented build options, dynamic imports and caching; custom optimization machinery doesn't replace standard mechanisms.

## Keep the framework boundary enforceable

Neutral crates (`halogen`, `halogen-schema`, `halogen-macros`) and packages (core, conformance) can't name UI frameworks, adapters or framework-specific libraries in code, comments, stubs or tests. React belongs in its renderer package and crate.

Root `check` begins with `neutrality:check`, rejecting whole-word, case-insensitive `react|tsx|jsx|vue|svelte` in configured neutral source/test/view/message/manifest paths. Core/conformance lint configs are exempt so they can identify forbidden imports. `npm ls` must find no React, React DOM, Vue or Svelte there. Restricted imports reject framework icons/charts/editors/adapters; the allowed adapter-family entries are `@inertiajs/core`, `@ui-sdk/core` and `@tanstack/table-core`.

| Concern | Owner |
|---|---|
| Schema, page props, host-component wire types | Rust `halogen-schema`, ts-rs output in core `schema.gen.ts` |
| Framework JSON such as paginators | Handwritten core types |
| Conditions, values, query strings, patches, requests, formatting, storage and image/file logic | Core with framework-free dependencies and tests |
| A keyboard or pointer behaviour UI SDK ships no component for | A core primitive (`definePrimitive` over `@ui-sdk/core`'s blocks) that the renderer only renders |
| Rendering, hooks, adapters, framework icons/charts/editors/tables | React renderer |
| Shared store | Core rules with a thin renderer binding |

Move framework-free code together with its dependencies. Consumers import it directly from core. Delete superseded wrappers, aliases and re-exports; don't re-export another package's names. Core's main entry joins the shell, so framework-free logic that only one lazy chunk runs stays beside its component in the renderer unless a separate core entry fits it.

## Core modules and exports

Use the responsibility map for `packages/core/src` to locate shared rules and their tests:

| Modules | Contract |
|---|---|
| `schema.gen.ts`, `types.ts`, `paginator.ts` | Generated schema/PageComponent/props/SharedProps/VERSION/LUCIDE_VERSION; handwritten LayoutProps and Inertia sharedPageProps/flashDataType/layoutProps augmentation; framework paginator JSON |
| `components.ts`, `custom.ts`, `elements.ts` | AnyComponent/isBuiltin/isLayout/isPresented, a built-in's grid placement and the `unreachable` end of every renderer's switch, custom host props, element interfaces and HALOGEN_CHANGE/HALOGEN_LAYOUT |
| `form-store.ts`, `field-text.ts`, `expr.ts`, `mask.ts` | JSON decoding, create/repeater defaults, transforms/upload waits, required mark/code-point count/blur validation, schema-fixture conditions and masks |
| `table-layout.ts`, `record.ts` | Persisted order/visibility/pins/widths/density; keys/URLs, recordTitle `$title`, cellState `$cells`, breadcrumbs |
| `i18n.ts`, `format.ts`, `color-map.ts` | Translator/MessageKey/CLDR, panel-locale dates/numbers, COLOR_CLASSES/colorClass |
| `writes.ts`, `errors.ts`, `undo.ts` | Request coordination/patches/failures, error descriptions and refusedWriteToasts including 410, undo URLs and cleanup |
| `navigation.ts`, `toast.ts`, `user-storage.ts`, `remember.ts` | Navigation placement/active groups, toast queue/placement/drawer opening, identity-scoped persistence and drafts |
| `cache-tags.ts`, `csp.ts`, `derive.ts`, `login.ts`, `member.ts`, `prose.ts`, `url.ts`, `width.ts` | Shared shell rules and utilities |

The `.` entry contains shell needs such as navigation, undo and colours. It excludes the registry and control/page-specific entries, whose dependencies load with their consumers:

- `./registry` holds host components, pages, elements, icons and `editor` extensions.
- `./upload`, `./image` and `./rich-content` hold upload queues/targets/stored names, UI SDK image preparation, and mentions/block forms/previews/attached-image Markdown.
- `./chart`, `./import` and `./sortable` hold chart labels/empty and partial buckets/comparisons/CHART_LABELS_HOOK, file headers/mapping, and the `sortable` primitive over UI SDK `createReorder` with announcements.
- `./table` combines query/sort/group/search/pagination/selection/saved-view rules, including a visit's RECORD_PROPS and parameters, namespaced embedded queries, debounce, totals, the announced page summary, group joins, ranges/exclusions and URLs.
- `./filters`, `./date-filter` and `./query-builder` hold placement/apply/options/summaries/chips/trashed states, range presets/endpoints, and encoded rules/Or groups/operators/inverses/limits/value types.
- `./heading`, `./record-modal` and `./page-cards` hold withHeading, RECORD_MODAL/RECORD_MODAL_VISIT with `?create=1`/`?edit=<key>` URLs, and standalone cards versus grouped intervening components.
- `./tenant-menu` and `./number-input` hold the ten-tenant search threshold/filtering and locale parsing/formatting with exact large integers.
- `./discussions` and `./collaboration` hold threads/mentions/unread state and field-document synchronization.
- `./tokens.css`, `./preset.css` and `./fonts.css` provide design variables, Tailwind/pattern utilities and Fontsource faces.

Register each entry in package `exports` with `@halogenhq/source`, in `vite.lib.config.ts` inputs and in the index entry comment. Vite and `unplugin-dts` emit one library output per entry plus English catalog MessageKey typing. Core peers on Inertia core and depends on UI SDK core, fonts/CSS and framework-free collaboration. It renders nothing. Moving Markdown rules also moves `marked`/`dompurify` dependencies.

Change wire types in Rust, then run `cargo test -p halogen-schema`. A stale `schema.gen.ts` is rewritten and fails that run: review and rerun rather than edit it manually. Typed page assertions deny unknown props, so keep server and generated types aligned. Core's Node tests resolve no framework and pass independently and with `--sequence.shuffle`.

Scope persistence with `userStorageKey(name, owner, path)`, `auth.user` and the tenant URL. Lists, searches, columns, dashboards, polling and discussions can't cross identities or tenants. Keys resemble `halogen:list:7:/admin/posts` or `halogen:list:7@https://example.com/admin/forge:/admin/posts`. Recent records pair data with `storageOwnerKey`. Logout calls `forgetUserStorage`, keeping browser preferences such as `halogen:single-key-shortcuts`. Handle private-window storage failures.

## Host registry and elements

Asset modules use the import map's single core registry without importing a framework for registration:

- `registerHalogenComponent(name, () => import('./map-picker'))` registers fields/columns/entries/widgets/hooks; `registerHalogenPage(name, load)` registers pages. React's `hostComponent` caches lazy components by name.
- `registerHalogenElement(name, tag, load)` loads a tag-defining module. Reject colliding names/tags, tags without hyphens and the reserved `halogen-` prefix.
- `registerHalogenIcon(name, iconNode)` supplies lucide `[tag, attributes][]` nodes to `Icon::custom`.
- `registerHalogenEditorExtensions(name, load)` supplies default-exported TipTap extensions for `RichEditorPlugin::NAME`, sharing `runtime/tiptap-core.js`. Load each plugin combination once; log failures without disabling the editor.

Reject built-in names, applicable `Halogen/` names and duplicate registrations. Read via `registered*` functions. `loadAssetModules` keeps failures; `describeMissing(t, name, urls, isBroken)` distinguishes broken component loaders, registering modules, missing names and absent modules through catalog descriptions. `UnknownComponent` supplies the component fallback. Missing pages use the error page within the persistent layout. `hostComponent` catches loader failures.

`defineHalogenElement` imports once, checks `customElements.get(tag)` and resolves the tag or `undefined`. Don't wait for `whenDefined`: a module defining nothing would never settle.

Every renderer implements core `elements.ts`. Assign properties before connection and refresh them each render; setters rerender values. Rename field `id` to `controlId`, `ariaDescribedBy` to `describedBy`, and page `title` to `pageTitle`. Fields emit bubbling `halogen-change` with `detail` and native `focusout`; pages emit `halogen-layout` for heading/breadcrumbs. Header actions stay server/renderer-owned. Use light DOM for external labels/theme utilities and mount/unmount on connection/disconnection. `HostElement` uses React 19 properties and `onhalogen-change`/`onBlur`; definition suspends and failures show the fallback. Custom fields keep Halogen labels/help/errors.

## Renderer sources and installed tooling

Read manifests for exact versions and `skills-lock.json` for packaged-skill versions. The stack is React 19, Inertia 3, stock Vite 8/Rolldown and Tailwind 4 via `@tailwindcss/vite`. shadcn uses `ui-sdk-nova`, CLI `4.24.1`, base `ui-sdk`. Pin `@ui-sdk/core` and `@ui-sdk/react` exactly to the same beta (D54). TanStack React Table is pinned to `9.3.1`.

Use schema-matched `lucide-react` for icons and Recharts/shadcn for charts (D18). Editors use TipTap 3 and declared extensions, `marked`/`dompurify` for Markdown, and CodeMirror 6 with JSON/Lezer highlighting. Self-host Inter/JetBrains Mono. Vitest, jsdom, Testing Library, axe-core, size-limit and Knip supply tests, budgets and the unused-code gate, which cargo-machete extends to the crates.

UI SDK provides the primitive base wherever it ships a component or behavior block. Add no other headless, toast, command or shortcut library, and no compatibility wrappers. Record missing behavior in its phase and propose an upstream vercel-labs/ui issue; correct stale specs during implementation. Keep exact UI SDK pins identical. Don't depend directly on `@tanstack/react-store` or `@tanstack/store`: duplicate stores prevent updates (#6677). Keep React Compiler off while Table v9 integration issues remain.

| Source | Responsibility |
|---|---|
| `src/app.tsx` | createInertiaApp, page/layout resolution, host/missing pages, nonce, html language/direction, flash/errors and lazy Toasts; no provider or CSS import |
| `src/index.ts`, `src/css/app.css` | Host API and exported stylesheet |
| `src/pages/**` | PascalCase PageComponent files: Dashboard/Error/Auth, Resources Index/Create/Edit/View/Related, Pages/Show |
| `src/layouts/**` | Persistent app shell and auth layout |
| `src/components/fields`, `layouts`, `entries`, `widgets` | Schema controls, rich editor/upload/image editor, layout dispatch, values, charts/stats/tables/dashboard filters |
| `src/components/actions`, `columns`, `filters` | Action runner/modals, cell dispatch/editing/writes, filter compositions |
| `src/components/form-*`, `data-table*`, `relation-managers` | Form chunks/fields/layouts, list parts and relation/simple-resource forms |
| `src/components/patterns`, `ui` | Shared compositions and unedited registry output |
| Other components | The loading-counted Suspense boundary and `Loading`, renderers, host components/elements/hooks, navigation, toast/drawer, command palette, shortcut sheet, import/export dialogs, record modal and visibility loaders |
| `src/hooks` | Renderer hooks: breakpoints, list query and scrolling, record modal, row navigation, live fields and records, shell sidebar, key bindings and the rest of `use-*` |
| `src/lib` | Core bindings and renderer helpers: forms, i18n, timezone, toast, writes, registry, pages map, table features, modal width, clipboard, passkeys, realtime and shared code highlighting |
| `src/types/index.ts` | Core LayoutProps extended with framework action nodes |
| `src/corpus.test.tsx`, `src/previews.test.tsx` | Conformance binding; committed docs scene rendering, toast scene sizing and loading, and the frame's rest detection |
| `preview/scene.tsx`, `preview/main.tsx`, `preview/rest.ts`, `preview/index.html` | Shared scene binding, the standalone docs frame and its protocol, and `atRest` |

Add PageComponent variants and `lib/pages.ts` loaders together. The map satisfies `Record<PageComponent, …>`; `pages.test-d.ts` proves missing loaders fail tsc. Registered pages/elements also receive `PageHeaderActions`. Use kebab-case and named exports for components/hooks/lib; hooks are `use-*` files in `hooks/` unless they belong to one component's folder. Pages/layouts follow default-export conventions.

Knip refuses unused files, exports and dependencies, ignoring only the registry primitives' exports. A component past about six hundred lines splits by concern into sibling files that it imports, so its chunk and budget stay the same; a split file that draws a lazy part takes `Suspense` from `@/components/suspense` like every other boundary.

Core `MAX_WIDTHS` handles page widths. `lib/modal-width.ts` handles dialogs/sheets from `sm`. Confirmations/slide-overs default to medium, while modals with fields, content or footer actions default to twice extra large.

Use container widths for content. `Responsive<T>` carries `default` and `xs` (20rem) through `7xl` (80rem). `fields/grid.tsx` emits inherited column/span/start/order/choice properties from core's placement, with complete Tailwind classes such as `@3xl:grid-cols-(--grid-columns-3xl)`. Forms, infolists, lists (`@container/list`), cards and widget grids establish containers. Window decisions use `hooks/use-breakpoint.ts`'s `useIsBelow(ScreenSize)`, reading theme `--breakpoint-*` with matchMedia from first render. Cards/sheets switch below `sm`; navigation switches at its configured shell breakpoint.

## UI SDK, the documented way

Read the installed `ui-sdk` skill before working on a control. `.agents/skills/ui-sdk` links to `node_modules/@ui-sdk/core/skills/ui-sdk`; use that beta's documentation before GitHub or ui-sdk.dev. Apply these paths and rules:

- **Read the installed docs, then only what the task needs.** `node_modules/@ui-sdk/react/docs/llms.txt` is the index; then `components/<name>.md` (Composition, API, state attributes, reasons) and the topic guides (parts and composition, state and events, styling and animation, popups, forms, lists and menus, controllers, rendering). Shortcuts and async options have hook guides. `docs/core.md` is for building a primitive and is searched by heading, never read whole. Registry names differ from UI SDK's pages: ToggleGroup is `toggle.md`, RadioGroup `radio.md`, DropdownMenu `menu.md`, the OTP input `otp-input.md`. Never infer a beta API from `dist/*.js`; when the docs and `.d.ts` don't answer, probe it in a throwaway Vitest test, as the skill's `references/create-component.md` shows, and say in the report what the docs left out.
- **Use what UI SDK ships before writing a `role`.** The skill's `references/build-interface.md` maps each job to a component: Trigger Menu for `@` mentions, File Input for choosing, dropping or pasting files, Number Input, Password Input, Progress, Toolbar, Tabs with their panels, and the rest. A hand-written `role="listbox"`, `"menu"`, `"dialog"`, `"tablist"`, `"switch"`, `"slider"`, `"radiogroup"`, `"toolbar"` or `"tree"`, a key handler that moves focus, a live region or a measured popup position beside UI SDK is almost always a bug. What the renderer still draws by hand, with the component that replaces each, is `roadmap/research/ui-sdk-conformance-2026-12-10.md`, folded into P68.
- **Build the rest on its blocks, in core.** A behaviour UI SDK has no component for follows `references/create-component.md` and `references/patterns.md`: a written spec of its WAI-ARIA pattern, then one `definePrimitive` in a core entry on `createRovingFocus`, `createListbox`, `createGridFocus`, `createSelection`, `createTypeahead`, `createFocusRecovery`, `createReorder`, `createPopup`, `announce` and the rest; roles on slots, state as ARIA and `data-*`, never an inline `style`; parts keyed by value or id; the `agent` key; and a renderer that only renders it through `createParts`. `sortable` is the model.
- **Never fork a registry file.** `components.json` selects ui-sdk-nova and `npx shadcn@4.24.1 info --json` reports ui-sdk. Add components from `packages/react` with the pinned CLI and commit wrappers unedited, including client directives. `ui:check` dry-runs every registry file against the registry and requires identical skips; formatter configuration excludes these files. Fix registry defects upstream and consume released output; until then compose around them at the caller.
- **Precedence.** Where the skill and Halogen's decisions differ, the decisions win, and the skill page says so:
  - the agent bridge (`references/agent-ready.md`, `createAgent`, `data-agent-*`, the agent test) waits for after v1 (D53), and `bundle:check` refuses `data-agent-` in the bundle; the rest of that checklist applies, since it is also what a screen reader needs: every control named, UI SDK's parts rather than bare `<button>`, `<input>` or `<textarea>`, state through change callbacks;
  - `web.css` and its `--ui-*` tokens are not used: Halogen draws with shadcn's registry and its own tokens (D45);
  - styling, colour checks and comments follow this page and `AGENTS.md`, which agree with the skill: a comment says a non-obvious why.
- **A suspected UI SDK bug** follows `references/report-a-bug.md` up to the point of filing: re-read the docs page, reproduce it in one test file of UI SDK's parts only, compare the pinned beta with `npm view @ui-sdk/core version`, and search `gh issue list --repo vercel-labs/ui --state all`. A registry file's bug goes to shadcn-ui/ui instead. Agents never file or comment: the report carries the issue's title, body, reproduction and the search for the maintainer. The workaround stays at the caller with one comment line linking the issue, and the phase spec's Gaps records it, so the upgrade that ships the fix removes it.

Use the composition rules documented by [shadcn-ui/ui `skills/shadcn/rules/ui-sdk.md`](https://github.com/shadcn-ui/ui/blob/main/skills/shadcn/rules/ui-sdk.md) and UI SDK's component pages:

- Use `render={<Link … />}` and keep semantics; no `asChild`/`nativeButton`. No tooltip, direction, CSP or toast providers; sync `<html dir>` in app.tsx.
- Select roots own placeholders and data-backed `items`. Slider scalars/ranges keep their shape and named thumbs. Accordion/ToggleGroup values are strings; mixed checked is `indeterminate`; dates are ISO, ranges `[start, end]` or null, times `HH:MM`/`HH:MM:SS`. ComboboxChip gets its value. Read the reason from `onValueChange(value, details)`.
- Test compositions with `checkPattern`. Select-only comboboxes keep trigger focus through `virtualFocus`; keep empty content/list mounted for aria-controls. Name tablists, connect panels through `TabsPanel` rather than hand-written ids, and supply AlertDialogDescription. NavigationMenu uses disclosure semantics.
- Menus hold items/groups/separators. Searchable tenant controls are popovers of links/buttons, because menu pointer focus disrupts text entry.
- Label controls the surrounding label can't name: time spinbuttons, range thumbs, searches, editable cells, CodeMirror, calendar triggers/navigation. Use catalog keys. Touch explanations use a button with toggleable tooltip.
- Popups open in the browser top layer where declared, without portals. Child selectors skip `[popover]`; neither overflow clipping nor z-index fixes top-layer placement, so no `z-*` on popup content. Keep dialog forms outside enclosing forms, using `container` where needed.
- `side` accepts logical start/end but data-side is physical left/right. UI SDK writes boolean states as empty strings. shadcn's `tailwind.css` defines `data-selected:` to match only `data-selected="true"`, so it never matches UI SDK's selection: write the bracket form, `data-[selected]:`, `in-data-[selected]:`, `group-data-[selected]/…:`. shadcn's other state variants (`data-open:`, `data-closed:`, `data-checked:`, `data-unchecked:`, `data-disabled:`, `data-active:`) match the attribute's presence, and Tailwind's own `data-highlighted:` does too, so they work as written. Animate entry/exit through starting/ending-style. `data-slot` is internal styling, not a host theme or scenario API.
- ResponsiveDialog chooses bottom sheet below `sm`, centred dialog above, at opening through `useIsBelow`; avoid touch-driven auto presentation. Action/View/select-option/block dialogs and filter/View/search popovers follow this choice.
- Modal initial focus follows P35: danger heading, otherwise submit/first field. Return final focus to a menu's surviving trigger. Localize pending and list announcements, calling core announce after prepareAnnouncements for changes without focus; danger toasts announce assertively themselves.

Compose at callers: calendar-months, named chip removals/slider thumbs/select triggers, toaster placement, sidebar controls, modal widths and colour roles. Share PageHeader, Section, ResizeObserver priority-plus Toolbar, ActionButton, FilterTrigger, SelectionBar, EmptyState, Banner, DescriptionList, StickyActionBar, StatusBadge and ResponsiveDialog/Content on core pattern CSS. `patterns.test.tsx` covers these compositions. Extract repeated parts into patterns rather than copying classes.

Style through tokens/utilities and logical `ms-`, `pe-`, `start-`, `text-start`. Add token/preset utilities instead of arbitrary dimensions/durations. Remove a source from `values:check`'s shrinking exception list when its final arbitrary value disappears. Direct UI SDK imports cover parts without registry wrappers: `editor` toolbar/toggle/MenuCheckboxItem, cropper, async options, SelectClear, date/time parts, SliderValue, tree, colour picker, OTP, shortcuts/announcements, notification Button outside Inertia, and conformance work on Trigger Menu/File Input/Number Input/Password Input/Progress. Use available registry wrappers: `Sheet` comes from `ui/sheet.tsx`, not positioned DialogContent.

## Pages and persistent shell

Supply title, optional heading/subheading, breadcrumbs, actions and width through page layout. Browser titles are `${title} · ${panel.brandName}`. Core formatters and `useTimeZone` use panel locale/zone. Convert instants to that zone; keep calendar dates and wall times.

Prefetch with `linkCacheTags(panel.path, url)` and invalidate `resourceCacheTag(slug)` on writes. Landing-only invalidation leaves cached lists stale. Options, live state, uploads, mentions, blocks, expansion and undo use Inertia `http` for XSRF/shared handling, including UI SDK `useAsyncOptions`.

Use skeletons for deferred props. `WhenShown` observes widgets/managers, requests only their prop after saves or eagerly, and prevents visibility reload races. View entries use WhenVisible (D33). Tab badges use deferred tabCounts, and tenant choices stay optional until opening.

Keep member errors inside the panel with breadcrumbs, Go back and panel.homeUrl/path; give guests a standalone login offer. Core describeError handles status text, policy 403 and kept-download 410; missing pages supply descriptions. Dashboard is home when present; otherwise home shows navigation cards.

Persist the sidebar through `app-layout.tsx`. `hooks/use-shell-sidebar.ts` shares breakpoint/openMobile state with sidebar/topbar/navigation/user consumers. Dock at panel.sidebar.breakpoint (`lg` default); use a sheet below it even with noncollapsible desktop navigation. Registry fixed-md behavior can't implement this. Core navigationPlace chooses sidebar/top navigation/withoutNavigation. nav-main remembers groups, collapsed-icon groups become menus, and NavigationMenu gives way to overlay sidebar below the shell breakpoint. A topbar without navigation keeps brand/breadcrumbs.

The sidebar header sticks at topbar height. Search opens the palette with its hint beside bell/avatar; menu/notification placement can move them to the footer. withoutTopbar moves toggle/breadcrumbs into content and clears offset. Without navigation and topbar there is no toggle. matches/hasActiveChild establish active groups consistently with server first paint.

Show the tenant menu beneath sidebar brand or after topbar brand only when panel.tenant supplies a menu. Include avatar/name/label, authorized same-page tenant links, host URL/run items, profile/billing and registration. Opening requests optional tenants after afterWrites with skeletons. Ten or more choices use isTenantSearchable/filterTenants in a popover with accent/case/space-insensitive filtering. withoutSwitcher keeps items without requesting choices; without_tenant_menu removes menu and surrounding hooks.

Truncate breadcrumbs, preserve nonlinked server crumbs, omit a lone heading duplicate and honor withoutBreadcrumbs. Below sm, show the first linked parent as Back. SubNavigation uses the Pages landmark, absolute authorized URLs, aria-current and start/end/top placement, scrolling horizontally when narrow. Keep cluster crumbs/navigation active.

Each resource page applies withHeading to title/heading/subheading/last crumb. Edit/View, recent records and toasts use recordTitle's `$title`. Crumbs cover resource, nested parent, list, record and page. List/Edit/View/record/Related pages wrap SubNavigation; Related names its manager once in the page heading.

Simple resources use recordModalUrl/RECORD_MODAL_VISIT through `hooks/use-record-modal.ts`, reloading recordModal alone while keeping list state. Only updatable rows receive editInModal. Lazy record-modal loads lazy relation-manager-form for Precognition, conflicts, uploads and Create & create another. Closing replaces URL and clears the prop. Honor modalAction width/slide-over; modal `Suspense` can't replace list rows.

## Coordinate requests and realtime

Overlapping requests can lose or duplicate flash when sessions write at completion (U19). Core writes.ts tracks router start/finish synchronously and uses documented http request/response/error callbacks:

| API | Meaning |
|---|---|
| isWriting | Writing visit in flight |
| isRequesting | Any visit/http request or a released waiting write |
| subscribeToRequests | Request lifecycle subscription with unsubscribe |
| afterWrites | Wait for writing visits |
| afterRequests | Release queued writes one at a time, reserving until they start |
| withRecordPatch | Optimistic row patch by key |

Background reloads, polls, deferred loads and write-sensitive choices wait. Saves wait for live state, uploads and requests; navigation/relation badge reloads on conflict landings complete before merged retries. Saved-view writes disable pending items. cellWrite/runOptimistic wait for afterRequests. Form actions/live changes can't race saves.

Optimistic writes use Inertia visits and withRecordPatch on records or embedded records, carrying versions. Inertia restores failures; cell errors stay inline. withoutOptimistic opts out. Record actions use server-read patches. onHttpException shows refusedWriteToasts and returns false to keep the page. An optimistic action takes no input, closes its modal on run and doesn't spin its trigger.

Use Inertia live props with the Reverb-compatible Pusher transport (D28/D33). After paint, app-layout lazy-loads realtime for broadcasting panels, importing pusher-js/configureLive once. Authorize through http at `{panel}/broadcasting/auth`. Events carry keys/writer ID rather than record data, keeping reloads under policy/projection. List changes wait behind count/Refresh; autoRefresh reloads and resets infinite lists. Without broadcasting, LIVE_POLLING defaults to 15 seconds unless overridden.

On Edit, use-live-record waits for requests, and mergeRecord updates the fields the user hasn't touched; a banner reviews overlapping changes or a deletion. Field presence, for authorized users, sends paths alone and shows three avatars plus a count; core excludes the fields a user can't reach. Broadcast notifications become panel toasts.

## Forms, entries and repeated values

Bind one Inertia useForm of JSON through useFormStore. Core owns decoding/defaults/transforms/upload waits; controls share the store and expr conditions. Submission omits hidden/disabled fields.

Use pageCards for forms/infolists. Sections, contained tabs and flex/groups of independently carded children stand alone; intervening components share cards. Section aside starts at a 3xl container. Server-resolved bare column counts keep 14rem minima. Keep contents below the sticky topbar. Auth uses this store/schema with page-specific external inputs.

At grid `@sm`, inline form labels occupy the first of three columns, leaving two for control/helper/error. Exclude headings/in-place popovers from the broad control selector so equal-specificity rules can't move headings; align first row/padding with controls. Infolist EntryView uses horizontal Field with items-start, fixed nonflexing `w-32`, `sm:w-40`, `flex-none!`, `pt-0.5` labels and a flexible value/helper column. Align labels with the first value line and preserve both compositions during registry changes.

Eager FormRenderer imports cover text/textarea/checkbox/toggle, light layouts and content. Other controls, tabs/wizard and View entries load by chunk; start nested loaders on mount. `form-chunks.ts` holds the chunk map and preloading, `form-field.tsx` the field dispatch, form context, placeholders and lazy controls, and `form-renderer.tsx` the layouts, content and their visibility. FieldPlaceholder reserves label/control, EditorPlaceholder toolbar/body, LayoutPlaceholder row/block. Cached chunks draw immediately; Login loads only basics. Form-action context places hint/affix/row actions with same-size lazy menu/tooltip/confirmation triggers. Revealable passwords default autocomplete to `new-password`, including Profile unless opted out.

MFA pages use fixed forms: final-digit/passkey submit, recovery/provider/resend, proof per factor change and a once-only recovery-code dialog. uqr supplies one SVG path. Native WebAuthn JSON parsing/toJSON/capability checks in `lib/passkeys.ts` avoid another dependency. OneTimeCodeInput is one autocomplete input under UI SDK OTP slots; keep its file outside ui because registry generation changes following client directives.

Date/time controls compose DatePicker/CalendarMonths and TimeControl/TimeInput or stepped selects; native mode uses browser inputs. usePickerParts splits/rejoins zoned instants, wall times and dates. DateRangePicker is a core layout binding two values/errors through RangeField to one range calendar. Separate core number-input reads locale separators/symbols, keeps invalid server input, preserves large integers as digit strings and formats currency with a separate symbol. P68 determines whether UI SDK Number Input carries those rules.

Selects keep their plain and searchable kinds in `fields/select.tsx`, relationship search and option forms in `select-relationship.tsx` and shared trigger/chips/options in `select-parts.tsx`.

Repeaters draw cards, table rows with hidden field labels or simple fields. `fields/item-list.tsx`'s itemStore transforms nested values. Builder shares its ItemList/ListItem/ItemActions, abilities/edits, aligned add controls and grouped/icon/search/column block choices. Paths include item/block names. Shared sortable parts in `fields/sortable.tsx` render core's primitive over UI SDK createReorder, with drag/move attributes, pointer/Space/arrows/Home/End/Escape handles, localized announcements, kept focus and one commit on drop. Stop tag-handle `keys` reaching the combobox; disabling an end move button must leave its chip usable.

Disabled toggle choices use `data-disabled:opacity-50`; UI SDK leaves them focusable and emits data-disabled, so :disabled can't `style` them. Column choices are full-width flex blocks filling top to bottom.

Keep one CodeMirror EditorView and reconfigure value/name/description/read-only compartments. Code editor/entry share lazy code-highlight and token-based HighlightStyle; unrelated pages load neither.

### Live fields and uploads

Send live state via http on change/blur/debounce. Apply required/hidden/disabled/options patches and untouched values, discard superseded replies, keep one waiting change and toast failures. Saves flush pending state and await replies; live changes wait during saves.

FileUpload calls core uploadFile at `{panel}/uploads` and receives validated tokens. trackUpload/uploading holds ordinary/autosave/section saves until multipart requests finish, keeping JSON form submission. UploadTarget identifies resource/form/record/action or page. File props supply targets/stored URLs; footer uploads keep the opening action. No target means no upload. Keep nested speakers.headshot/sections.sponsor.logo paths shared.

Support list/grid/avatar layouts, stored names/URLs, pending local previews, download/open links, deletion permissions and common reorder controls; the drop zone and items sit beside the field in `file-drop-zone.tsx` and `file-items.tsx`. Multiple uploads prepend unless appendFiles. Enforce parallel/max-file/size limits before sending. UI SDK File Input owns choosing/dropping/pasting; P68 moves the field's handlers onto it while core keeps queues/tokens. Core image preparation uses UI SDK for EXIF, JPEG/PNG/WebP, selected/automatic crop and width reduction. Circle corners use transparent PNG; other formats pass through. Server dimensions require upright headers. Lazy cropper supports pan/zoom/rotate/flip, aspect/dimension choices and free-crop fallback. Closing skips the image; its row reserves loading space.

### Rich content

TipTap stores HTML, optional JSON or null, sanitized by the server. Match allowed nodes/marks. Compose grouped arrow-key toolbar, overflow, stickiness and floating controls on UI SDK Toolbar, with the tools' shared state in `tools-context.tsx` and the dropdowns in `toolbar-menus.tsx`. Attachments join upload waits with token data-id; local/stored sources differ until save. Custom blocks carry type/id/config, edit/remove frames and a lazy validated form/preview dialog. Stored previews load once per editor/block/config without rerunning form rules. Suggestions support arrows/Enter/Tab/Escape; mentions insert id/label and merge tags insert literal named braces. UI SDK Trigger Menu's `editor` adapter accepts TipTap; P68 moves `suggestions.tsx` and the discussion composer's hand-drawn pickers onto it. Await registered plugin extensions before drawing.

Markdown combines textarea, selection toolbar and DOMPurify-sanitized marked preview. Empty nullable content is null. markdownImage inserts token references; withImageSources restores allowed local previews after sanitation, and saves replace tokens with stored URLs. Core prose supplies rich/Markdown display, collapsible sections and responsive grids.

## Lists and tables

Keep initial search/toolbar/header/pins/presentations/pager in DataTable's base, with secondary parts lazy. TanStack v9 is server-driven. `data-table.tsx` keeps the table's state, columns and toolbar; `hooks/use-list-query.ts` owns visits, searches, the announced summary and persistence, `hooks/use-table-scrolling.ts` the sticky header, shadows and pin offsets, `data-table-grid.tsx` the rows, and `data-table-cells.tsx` the cells and the RowsContext they share with cards. Moving the toolbar into a component of its own costs its prop names against the list budget. Rows use `h-row` to keep density minimums even with short cells; comfortable/compact visibly change their height.

Load `table-state` for React state reads/control. Its `@tanstack/table-core` companions (`core`, `table-features`, `table-state`, `custom-features`) are not linked because core is not a declared dependency. Resolve its `intent load @tanstack/table-core#<name>` instructions through `node_modules/@tanstack/table-core/skills/<name>/SKILL.md` at the installed version. Halogen overrides prohibit `@tanstack/react-store`, including useSelector/useCreateAtom. Narrow renders with `table.Subscribe` from `@tanstack/react-table`; keep React Compiler off.

Search, priority actions, polling, Filters and View share a toolbar, replaced by selection without shifting headers. Lazy View contains sort/group/columns/saved views and absorbs filters below list md. Visits preserve state/scroll, replace history and request RECORD_PROPS, query and query-dependent widgets. Schema is once; relationship filter choices are a separate prop. Trust server TableQuery. Encode search/search_columns, sort levels, group, tab, page/cursor/per_page and filter pairs through core's listParams. Empty filter[] suppresses defaults; empty group= clears default grouping.

Declare tableFeatures once. Use createColumnHelper/helper.columns for mixed kinds, controlled functionalUpdate, manual sort/paging, enableMultiSort/MAX_SORT_LEVELS and rowCount. Render table.FlexRender without destructuring prototype methods. Persist layout/query by user/tenant/list without carried totals. Explicit URLs win; default saved views precede remembered query. withoutQueryPersistence clears it.

List/column searches work in tables/cards and are labelled Search plus column. without_global_search permits individual search. Placeholder uses server text or locale ListFormat labels. Debounce is 500ms unless blur/Enter. Announce results and offer refinement for searchCapped. Header `click` sorts; Shift adds up to five levels with numbered arrows and aria-sort on the first. View exposes default/single/current multi-sort for cards too.

RecordGroup carries server order/key/title/start/count. Core groupRows/groupParam/joinGroups supply headings, collapsing, default clearing and infinite joins. Empty summaries omit cells. Lazy tabs reserve height, select query/default/first and display deferred counts/colours refreshed with visits.

Selection spans pages, supports shift ranges and all/except matching queries within caps. Searches/filters clear it; page turns keep it. Bulk export includes keys/exclusions. Cards appear below window sm unless opted out, or everywhere with columnsLayout, sharing rows/actions/selection/grid. Split/stack/panel support collapsing. Automatic placement draws one title even if its only column is also badge/description, then badge/description/meta, omitting unplaced fields. Keep title-cell alignment. Card links are tabbable; card rows don't take focus.

Table rows share one tab stop through `hooks/use-row-navigation.ts`. Its hand-written roving index with `matchesShortcut` moves to a core createRovingFocus/createFocusRecovery primitive keyed by record in P68. recordClick supports page/simple-modal/select/expand/preview. Ignore interactive descendants, data-without-click and completed text selections. Row tint includes pinned cells and colour-map roles/striping. Lazy editable cells reserve small skeletons, use header names, own clicks and commit/cancel. Only authorized CellEdit supplies key/version/update URL; other cells show values. Shared cellWrite serializes optimistic requests and inline errors.

Expansion requests Index's optional expansion via http with expand key and kept URL, drawing InfolistRenderer. Embedded tables can't expand. Read-only tables omit state/selection/actions and show values. Lazy empty states use schema wording/icon/actions/host content; narrowed no-match offers Reset.

Follow framework paginator links/cursors. UI SDK Pagination requires counts absent from simple/cursor pagination, so Halogen keeps controls of its own (P58). Length-aware lists offer numbered/extreme/All within selection caps; simple/cursor have no totals. Container thresholds: summary xl, page-size lg with label 3xl, numbered 5xl, Go to page 6xl. Narrow lists keep previous/current/next. Hide empty-first-page pagers and focus/scroll captions on turns. withoutPagination is one page. pageTurn carries totals; cappedTotal shows count+ without last/numbered/Go to page. recordsTotal may be null: don't claim uncounted bulk/export totals.

InfiniteScroll merges cursor records/abilities/groups without URL changes and resets on independent visits. Poll record props only, pause during saves and after infinite page one, and persist the pause by owner/list. Client-side lists receive all rows and lazy models. Until loaded, sorting/searching stays server-side; afterward router.replace updates local query. Tabs/filters still visit. TanStack includesString folds case without accents and matches one string rather than splitting server search words.

Saved views combine lazy menu/naming/delete dialogs for apply/copy/save/owned overwrite/rename/share/default/delete. Core distinguishes ownership/sharing and compares queries without page. Serialize writes, disable pending items and apply layout on default redirects.

### Filters, export and widgets

Keep dropdown/modal filters behind triggers. Above/below filters begin at list 3xl (48rem); sidebars at 4xl (56rem), otherwise use triggers. FiltersPanel is a named, optionally collapsible group. Use sheets below window sm and View below list md. Forms keep 14rem columns up to four by default, with width/max-height. alwaysOn includes mandatory/active/user-added filters; lazy Add filter supplies others. Defer defaults behind triggers or explicit deferFilters and batch through Apply; live fields/rules debounce 500ms.

Dispatch known filter components and ignore unknown ones. Multiple selects show counts/checks, with bracket-form UI SDK `data-selected` styling. Searchable/server/over-seven choices use combobox and phone sheet; virtualize beyond 100. Trigger names include label/value. Query filters encode 1, ternary 1/0/absent and trashed choices describe deletion visibility. Date ranges supply presets/time/from..until. QueryBuilder encodes constraints/operators/inverses/typed inputs/positioned Or under filter[builder], respects nesting/count caps and submits complete rules keyed by stable id rather than position. Custom schemas use FormRenderer, nested `keys`, server errors/indicators, individual clearing and Reset. Nonremovable chips have no button.

Load export/import dialogs on opening. Export chooses visible columns, format and unpaged list/selection scope, starting with a write. Streaming links are one-time; queued completion notifies. Import maps CSV/workbook headers. Core reads the first 64 KiB, recognizing BOM UTF-8/UTF-16, valid UTF-8 then Windows-1252, headerOffset and delimiter counts outside quotes. Server reads workbooks. Send chosen/guessed mappings, omit unassigned columns and link sample CSV. The server validates the complete file first.

Dashboard filters sit above widgets or in a counted header modal. Validate before queries, reload widget props while keeping form, fetch choices at dashboard URL and remember valid filters by identity/dashboard (D22). Applying none clears them. Widgets use GridLayout/14rem defaults/spans/container visibility. widget:{name} arrives through immediate Deferred or WhenShown, with sized skeletons, independent retry and polling after writes. Stats/home use tile-grid. Recharts draws declared charts with disclosure tables, formatted axes/tooltips, partial/empty/comparison handling and CHART_LABELS_HOOK. Stats show value/icon/comparison/description/sparkline/link. Table widgets use resource tables, namespaced query and own-prop reloads.

## Notifications and keyboard behavior

Core toast.ts owns queue, mount request, translator, placement and database-drawer opening. Lazy toaster.tsx owns createToaster/ToastRegion, logical side/align stacking and a localized region name. Draw status/custom icons, colour, title, text/HTML, actions, optional renderer buttons and close. Keep surface-tint/body contrast; map danger to error and persistent to infinite duration. Sanitized bodyHtml uses proseClass.

`lib/toast.ts` returns a promise after toaster and any icon/notification-actions chunks load and the toast enters the queue. These imports sit outside Suspense. Await the promise when the caller needs proof that the toast exists.

Flash shows every toast in order. http failures show 429 flash or refusal text while keeping the page. Links/post runUrl buttons close first when requested and follow server scheme/authorization checks. Undo uses undoUrl/UNDO_ACTION or a named inverse. OnDismiss waits a microtask for `click` identity, then forgetUndo DELETE after writes unless undo was selected. Undo reports changed/unauthorized records kept. App mounts Toasts after hasToasts, preloads after paint and keeps early messages. Its region sits beside Inertia and uses UI SDK Button rather than an Inertia-dependent panel button.

Bell polling requests unread count only after writes; storage failure yields null and hides it. Drawer loads optional databaseNotifications/queued-export links with broadcast count updates. Queued-action progress sits below topbar, supports DELETE cancellation and refreshes via live props or paused-during-write polling. Use UI SDK Progress and announce its changes.

Use UI SDK shortcut syntax: mod+alt+shift then key, space-separated alternatives and literal ?. Register by scope/runnable state; reread the single-key preference on press (WCAG 2.1.4). Modified `keys` work in inputs; single `keys` don't. Top layers arbitrate and controls keep handled keys. Boot reserves palette, ? and form mod+s. Match `keys`, including Markdown tools, through UI SDK shortcuts/matchesShortcut rather than `event.metaKey || event.ctrlKey`. Palette uses CommandDialog, fuzzy groups, hints, authoritative http/useAsyncOptions search with debounce/cancellation, identity-scoped recents and simple-resource create links. Shortcut sheet reads runnable bindings on opening and formats platform hints/ariaKeyshortcuts. Row navigation ignores fields/popups. The pinned beta's vercel-labs/ui#1974 requires boot refusal of Alt comma/dot/slash and Shift comma/dot. A later beta contains the fix; the consuming upgrade removes refusals after platform/layout tests pass.

## Tokens, patterns, themes and security

Core D45 tokens define themes' colours, surfaces, boundaries, `type`, radii, elevation, layers, gaps, motion and densities. Preset imports shadcn/tw-animate/patterns, exports utilities/breakpoints and scans core classes. Keep registry names intact. JavaScript themes/highlighting read CSS variables.

Use primary/success/warning/info/danger/gray colour-map roles for solid/hover/foreground/subtle/text. Surface text/icons use -text with 4.5:1 contrast; boundaries/fills meet 3:1. Map row tints, banners/toasts, pressed/checked states and charts. Unnamed series use chart-1 through chart-5. Decorative borders differ from input's 3:1 boundary and border-strong. Read-only styling is clear/dashed, disabled inset/muted. Surfaces are background/inset/card/popover, with dialog overlays.

Type roles: body 14/20, small 12/16, medium label 14/20, semibold section 16/24, page 24/32 or phone 20/28, stat 30/36, with tabular figures. Radius derives from 0.375rem; use elevation shadows and raised/sticky/shell/overlay/toast layers outside the top layer. Layout uses p-page 16/24/32px, region/section/field gaps, p-section, topbar utilities, 1280px content, 320px aside and 14rem columns.

Read density from shell data-halogen-density. Comfortable control/row heights are 2.25/3rem; compact 2/2.5rem with reduced padding/gaps. Use h-control, size-hit, h-row and h-nav-item. Nested comfortable regions restore defaults. Coarse targets reach 44px; small controls use hit-area for 24px mouse/44px coarse. Renderer `app.css` makes coarse tabs at least control height in both dimensions and fits their list; short labels keep target width.

CalloutView reserves min-h-11 for control actions, fitting h-7 buttons between vertical insets even with short headings. A collapsed section's header receives --section-inset bottom padding from core section-card CSS, including section-aside wrappers, because hidden bodies contribute none. Flat/compact variants keep their insets. Change owning renderer/pattern rules, not registry primitives.

Use motion duration/easing tokens. Reduced motion limits fades to 100ms and suppresses slide/zoom/spin. Core prose styles headings/lists/quotes/code/links/images/tables/details/grids in editors/notifications. Keep font files separate (`assetsInlineLimit: 0`) to avoid CSP-rejected data URLs. Nonced brand styles derive contrast and override font families; components assume no token values. Test theme/density contrast after opacity blending and sizes/layers; fix variables. UI SDK requires the same text 4.5:1 and edges/focus/state-fill 3:1 measured in real browsers for every state.

### Stylesheets, public hooks and host API

Export `app.css` as React::STYLESHEET and ship source. As registry output specifies, declare `@layer ui-sdk` before imports, followed by Tailwind source(none), core preset/tokens and relative `@source '..'`. UI SDK's guide prefers `@import "@ui-sdk/core/layer.css"`, including RTL mirroring; P68 decides that choice. Host stubs import `app.css` and add sources for one ordered Tailwind pass. Panel::theme replaces app.css. Appearance changes use explicit root/dark overrides. Keep fonts.css separate with hashed vendor URLs; host CLI doesn't copy fonts.

The Forge's `build:theme` compiles renderer `app.css` and demo components into `examples/demo/public/build/halogen/theme.css`. Core/renderer/demo class changes affect it. Treat it under [Build output and CI](#build-output-and-ci).

Keep public data-halogen-layout/navigation/page-header/table/form/chart-labels (CHART_LABELS_HOOK) stable. data-halogen-shell marks first paint. Demo custom-components checks the first five; chart corpus/visuals use labels. data-halogen-sub-navigation stays internal until documented/tested as public.

Stable host entries are core, core/registry, `react` and react/app.css. Core exposes wire/custom/element types, formatters/translator/colours/storage and openDatabaseNotifications. Registry includes `editor` extensions. React exposes AppLayout/LayoutProps, DataTable/FormRenderer/useFormStore, Icon/UnknownComponent/toast, documented hooks/patterns. Read src/index.ts for exact primitive exports and align docs. Expose no internal button-group/calendar/chart/command/kbd/navigation/sidebar/slider/toast/toggle or registry useIsMobile without a host need. UI SDK needs no tooltip provider, portal or select scroll button.

Import maps share core/registry/Inertia core and React/jsx-runtime/react-dom, Inertia React, Halogen React and TipTap core. UI SDK stays one instance outside the shared import map. Host extensions compose exported primitives; scaffold Vite externalizes /^@ui-sdk\//, making direct imports fail instead of bundling duplicate behavior. Export a needed host primitive explicitly from the renderer.

Read CSP nonce from `<meta property="csp-nonce" nonce="…">` with core cspNonce. UI SDK reads it and uses CSSOM inline styles. Pass nonce to Inertia, charts, rich `editor` and CodeMirror EditorView.cspNonce, and every other `style` element. P46 allows unsafe-inline for `style` attributes; primitive slots still never write `style` attributes. Same-origin modules/elements need no extra directive. Demo csp.spec covers page kinds/violations.

### Messages and icons

All visible renderer text belongs in `crates/halogen/resources/lang/en.json` (D17). Core translator types MessageKey, components use useTranslator and layouts use translator(props), with CLDR counts. Resolved host labels display unchanged. Keyboard names come from UI SDK. lint-strings rejects literals/unused messages, excluding registry defaults that callers localize. Rust-only catalog consumers count through panelModules; keep custom-validation messages on the Message::new line for its linewise scan. Tests default to English page props.

Schema icons validate against lucide-static at LUCIDE_VERSION; renderer pins the same release and conformance checks equality. icon.tsx lazy-loads DynamicIcon and registry nodes, reserving size while loading with a placeholder that counts as loading. Local icons use named imports; replaceable ones use panel aliases, including built-in action aliases loaded with actions. Supply suitable menu fallbacks. Hashed per-icon `assets` are immutable and a separate icon-runtime preserves caching (D13).

## Scenes, docs frame and conformance

Define scene data through framework-free `packages/conformance/src/scene.ts`. React binds it in `preview/scene.tsx` with scenePage and SceneView, shared by corpus.test.tsx, previews.test.tsx and the frame. scenePage supplies `/admin`, English/UTC, translations and scene-specific props. SceneView draws forms, infolists, lists/relation tables, widgets, hooks and custom pages, including ActionScene, ResourcePageScene and NotificationScene.

List scenes accept query/groups/paginator/tabCounts/searchCapped/savedViews. listProps merges partial query/paginator data, supplies sample-row abilities/actions and selects RelationManagerTable when header actions need it. Form scenes bind the real store with options/errors/action/live props. Elements keep layout events and header actions. Action scenes use the actual runner to open the named action and reserve measured dialog height with breathing room. ResourcePageScene uses real Index/Create/Edit/View layout, props and header actions, excluding unavailable widgets/managers/sub-navigation. Actions/resource pages omit shell navigation and topbar.

NotificationScene holds `{ toasts: Notification[] }`. Its `Toasts` calls the real `toast()`/toaster in order, forces persistent duration for inspection and dismisses on unmount. Keep `Loading` mounted until all toast() promises resolve, including icon/actions-chunk waits. Rest can't be reported before those toasts exist.

Because ToastRegion is fixed to the frame window, a wrapper reserves the stack's document height: the tallest toast plus 12px per additional toast and 16px insets at both ends. Measure content `scrollHeight` rather than the toast box growing during entry, so the first posted height is final. Observe each child of `[data-slot="toast-content"]` with ResizeObserver and remeasure on reports. The content fills the toaster-controlled box; observing that box would delay reports until the toaster resized it. Its child parts keep independent dimensions, reporting text wrapping after width changes or late fonts. Observers report when a part enters observation and leaves the page, keeping height aligned with appearances/dismissals. A MutationObserver only connects added parts to ResizeObserver. Default placement is bottom-end; this scene doesn't demonstrate timeouts or alternate placement.

runCorpus mounts every version and checks lucide equality, semantic assertions, unknown components, console errors and WCAG 2.2 A/AA axe. runElements covers each plain element fixture's properties/events/naming/live state/values/header actions and axe. Use a fixed data-halogen hook with whole text only when testing that hook's contract. Generate cases with `cargo test -p halogen --test corpus`; schema tests enforce frozen checksums/query kinds. Never edit generated/frozen cases manually. Extend frozen versions with separate files and appended checksums, keeping existing lines. Content corpus excludes shell props: cover shell/tenancy/navigation in renderer tests and E2E. Rust checks the real bundle with assert_renderer_conforms::<React>().

### Preview frame, protocol and sizing

Build the frame independently of the panel:

```shell
npm run build:preview --workspace @halogenhq/react -- --outDir <folder>
```

vite.preview.config.ts uses preview as root, relative base, no public directory and separate fonts. Output defaults to preview/dist outside the panel bundle and published package. The separate halogenhq.dev repository builds committed sources/scenes without Rust and embeds one frame per marked sample over light/dark PNG posters. A lazy import.meta.glob loads only the `examples/shop/previews/<section>/<page>/<n>.json` selected by `?scene=forms/text-input/3`; reject unknown names. Scripts/styles/fonts are shared across frames.

main.tsx imports panel CSS/fonts and starts createInertiaApp with explicit scenePage props and SceneView, independently of production app.tsx. `Rendered` wraps SceneView; its effect marks the first committed render. `?appearance=dark` initializes appearance. Use iframe isolation for Inertia's document history and panel styles. Cancel visits with router before. http.setClient answers only fields/{field}/options from decoded scene.options with case-insensitive search; missing options and every other request throw HttpNetworkError. Controls can change locally; prepared list state supplies sorted/grouped/filtered server results rather than visits. index.html clears layout min-height and pads content 1.5rem so document height follows the scene.

Keep the website handler aligned with these `postMessage` messages:

| Message | Direction | Meaning |
|---|---|---|
| `{ halogenPreview: { appearance: 'light' \| 'dark' } }` | Page to frame, accepted only from `window.parent` | Switch theme |
| `{ halogenPreview: { height } }` | Frame to page, on every change | The document's height, rounded up, from a ResizeObserver on `document.documentElement` |
| `{ halogenPreview: { ready: true } }` | Frame to page, once | The scene is at rest |

Report `ready` after `Rendered` commits and `atRest()` in `preview/rest.ts` resolves. It first waits two animation frames, allowing the first to paint, then collects pending work:

- Finite running animations from `document.getAnimations()`, including CSS transitions and toast entry.
- `document.fonts.ready` while `document.fonts.status` is `loading`, after layout has requested the fonts used by scene text.
- `whenLoaded()` while any `Loading` remains, including `Suspense` fallbacks, icon placeholders and toast() calls awaiting chunks.

Resolve if nothing remains. Otherwise await all with `Promise.allSettled`, treating cancelled animations' rejected `finished` promises as stopped, then inspect the next drawn frame. One completion can start another: field code draws an icon, toast code starts entry animation, or rendered text requests a font. Ignore endless animations such as spinners. Final height therefore depends on two contracts: loaders outside `Suspense` mount Loading until completion, as Toasts does, and elements settling after appearance measure resting content and observe independently sized parts, as toast measurement does.

The website reserves preview space before loading and swaps the frame over its poster on ready. Poster sizes and reserved heights use the narrowest docs column in each Fumadocs notebook-layout range, selected by `<picture>`/`<source media>`:

| Viewport range | Narrowest column | Derivation |
|---|---|---|
| Below `md` (48rem) | 286px | A 320px viewport |
| `md` to `xl` (80rem) | 433px | A 768px viewport, less the 268px sidebar, 1.5rem padding a side, the figure's borders and up to 17px for a desktop browser's classic scrollbar |
| From `xl` | 661px | A 1280px viewport, less the 268px sidebar and 268px table of contents, 2rem padding a side, the borders and the scrollbar |

The maximum column width is 898px at a 1279px viewport. After ready, the box grows for taller heights caused by reader input and never shrinks below its reservation. Resting height changes without input shift the page or leave gaps.

Inspect both appearances at 286, 433 and 661px. A standalone frame is its own parent, allowing a window `message` listener to receive ready. Capture afterward, sizing viewport height to the posted document height, including dialogs/toasts. Measure again after changing width: arbitrarily tall viewports misplace fixed overlays.

previews.test.tsx eagerly loads committed JSON, requires at least one scene and renders through scenePage/SceneView. Wait for lazy content/nonempty text before rejecting console errors/unknown components. Widget scenes disable jsdom ResizeObserver for Recharts' initial size. Toast tests stub scrollHeight/offsetHeight and use a ResizeObserver reporting on observation and test request. They prove that scene height follows content during entry and after later size changes.

atRest tests stub frames, fonts, `getAnimations` and loading count. They exercise successive loading/font/finite-animation waits and ignore endless spinners. Another mounted scene delays toast() with `vi.mock` of `@/lib/toast`, proving rest waits for toast creation. Shop's docs_previews test owns extraction, missing values and drift. Renderer tests don't establish browser appearance.

## Build, loading and verification

Build the renderer into `crates/halogen-react/dist`, served as `/vendor/halogen-react/`: app.js, `app.css`, fonts.css, manifest.json and hashed assets. Inputs mirror Rust SHARED_MODULES, including core/registry/Inertia core and React runtime-contract entries. preserveEntrySignatures strict shares modules without app.js or unversioned-runtime imports. Generated CommonJS wrappers in config name installed React exports. app.js is the shell facade; stylesheets are independent inputs. Contract tests cover manifests/files/shared entries; E2E covers delivery. Core/conformance produce libraries, and renderer build:lib externalizes host dependencies.

Use standard import()/React.lazy, one module per import and documented Rolldown splitting. Load modals then forms, import/export, secondary list filters/views/selection/tooltips/tabs/groups/cards/expansion/empty/polling/infinite/client models, top navigation/tenant/palette/shortcuts/charts/dashboard actions and nonbasic controls/layouts/editors/toaster lazily. Lists load no form controls until needed. Reserve sized placeholders and disable unavailable triggers.

Import every `Suspense` from `@/components/suspense`. Its fallback mounts Loading; icon placeholders also count while DynamicIcon loads. Imports outside boundaries must mount Loading themselves, as frame Toasts does until toast() adds each toast. whenLoaded() returns a promise until loading ends, or undefined if idle. The frame awaits it before rest. React's boundary or uncounted imports escape this tracking without lint detection: inspect each lazy addition and every file a split creates. `suspense.test.tsx` proves fallback/content counting. CodeMirror's shared highlighting is about 103kB gzip, loaded only with editor/entry. Heavy core entries stay separate. Config groups are icon-runtime, shell app and shared field kernel; other UI SDK parts split by component so they load with consumers.

Measure gzip before adding dependencies or raising budgets. Record increases/reasons in phase and commit. Additional chunks can enlarge preload lists (P38 T38.9). package.json owns size-limit globs/limits: shell 131.9kB, Index/table 34.7kB, posts whole first load 344.13kB. Whole-load globs follow static manifest imports/icons and can count matching later chunks too. Run `npm run size --workspace @halogenhq/react`. Browser posts-table checks login below 240KB including demo modules and annotates measurements.

### Build output and CI

CI alone commits two outputs, allowing a clone to build without Node and the crates.io `halogen-react` package to carry its bundle. They are `crates/halogen-react/dist` and `examples/demo/public/build`. The latter holds only `halogen/theme.css` from `build:theme`, and `halogen-extensions.js` plus `halogen/*.js` from `build:halogen`. Pull requests and agent branches contain no output changes.

Build locally for verification, in this order:

```shell
npm run build
npm --prefix examples/demo run build:theme
npm --prefix examples/demo run build:halogen
npm run check
```

Rebuild the demo binary to embed fresh dist, or use APP_DEBUG=true for disk reads. Keep the build through tests and E2E. The phase integrator in `.claude/workflows/halogen-phase.js` keeps it for E2E and restores it only afterward, immediately before committing. Restore HEAD's output and remove added hashed chunks at that final step:

```shell
git restore --source=HEAD --staged --worktree -- crates/halogen-react/dist examples/demo/public/build
git clean -fdq -- crates/halogen-react/dist examples/demo/public/build
```

The `frontend` jobs in `.github/workflows/tests.yml` and `.github/workflows/bench.yml` run npm ci and `npm run build`, clear examples/demo/public/build, then run build:theme/build:halogen into the empty directory. Clearing matters because demo Vite preserves outDir and otherwise keeps chunks the sources cease producing. They upload `frontend-build`. The `rust`, `databases`, `skeleton`, `e2e` and `mcp-authorization-server` jobs and bench replace committed output with it.

The `assets` workflow builds, then installs cargo-machete at a pinned version, before npm run `check`, types:`check`, `npm test` and size-limit. No workflow compares committed dist/theme/asset module against sources. The bench is triggered by pull requests changing `crates/**`, `examples/demo/**`, `packages/core/**`, `packages/react/**`, root `package.json`, `package-lock.json`, `.node-version`, `Cargo.lock`, `Cargo.toml` or its workflow.

On pushes to main affecting build sources, `.github/workflows/build.yml` builds main's latest commit into cleared public/build and commits as github-actions[bot]. Watched sources are `packages/core/**`, `packages/react/**`, demo `resources/css/**`, `resources/js/**`, `vite.halogen.config.ts`, `package.json`, and root `package.json`, `package-lock.json`, `.node-version`. Its GITHUB_TOKEN push starts no workflow run, including its own.

### Checks

Review every changed visual baseline after appearance changes. Root `check` runs neutrality, Knip, cargo-machete and workspace gates. Renderer checks cover formatting/lint, strings, UI SDK agent-attribute absence in binary-marked dist, replaced-library names, pinned registry output and arbitrary values. ui:`check` compares files with the live shadcn registry and can fail without local changes when that registry moves. Regenerate/review rather than revert. Configured exclusions cover historical roadmap/research, changelogs, fonts and screenshots. E2E lint enforces semantic selectors/public-hook allowlist. types:`check` includes page-map proofs.

### Tests

Use `ui-sdk`'s `references/testing.md`: jsdom stubs for top layer, focus, animation, scrolling, layout, media, elementFromPoint/elementsFromPoint, strict `__UI_SDK_STRICT__` so warnings fail, Range bounds for editors and English usePage defaults. Remove body announcers after each test to prevent delayed leaks. Renderer uses jsdom; core uses Node. Await lazy drawing, renderHook/rerender hooks, setPlatform/checkPattern compositions, Enter/full-date gridcells for date commits, and EditorView.findFromDOM for CodeMirror. Drive/stub IntersectionObserver for visibility. Mock Deferred fallback where data is irrelevant and assert reload props. Axe disables canvas-dependent jsdom contrast; token/browser tests cover it. Keep tests independent/order-insensitive.

Choose assertions by the work:

- UI SDK compositions test Halogen's wiring: page control names, values, callbacks/submission, Space for switches/checkboxes, all dialog buttons including Cancel, return focus, empty required submits and absent state attributes. Run checkPattern when Halogen assembles a pattern; UI SDK tests its own behaviors.
- Core primitives use `mount` from `@ui-sdk/core/testing`, keys/type/click/drag, checkPattern/checkServer/checkDirection, both arrow directions, one tabbable item, Space/Enter and all state attributes. Perform the break-it `check` and report its count. Use `@testing-library/user-event` for sequences where `fireEvent` omits browser defaults.
- Browser E2E covers top-layer placement, layout, focus moves affecting the next typed character, typeahead timing and contrast (`testing-halogen`).

### Upgrade the primitive stack deliberately

Read UI SDK core/react release notes since the pin, P58 Gaps and linked issues. Pin identical exact core versions in `packages/core/package.json` and `packages/react/package.json`, and the matching React version in the latter. `npm install` updates root lock and prepare relinks ui-sdk/skills-lock.json; commit both locks. Re-read the installed skill and affected API guides. Verify the shadcn release, inspect `add --diff`, regenerate unedited wrappers with `--overwrite`, update ui:check/stack commands together and confirm info --json still says ui-sdk. Adapt public-API callers and remove workarounds, Gaps entries and boot refusals for resolved issues.

Run root build/check/types/test, budgets and testing-halogen's E2E/axe/visual checks against the local build. Inspect changed images and update intended baselines. After tests/E2E, restore dist/demo output before committing. Record budget reasons, rewrite this skill whole under AGENTS.md and document the upgrade in CHANGELOG.md. TanStack upgrades likewise: bump, `npm install`, commit root/skills-lock.json and re-read table-state.
