---
name: halogen-frontend
description: Develop Halogen's framework-free core, React renderer, conformance binding and docs preview frame. Covers package boundaries, generated types, registry and elements, Inertia requests, forms, lists, navigation, widgets, notifications, UI SDK (with the ui-sdk skill that @ui-sdk/core ships) and TanStack Table (with its table-state skill), tokens, themes, accessibility, CSP, localization, builds, budgets, tests and upgrades. Use for packages/, the root npm workspace and crates/halogen-react/dist.
---

# Developing Halogen's frontend

Start by placing the behavior on the correct side of D57. `packages/core` (`@halogenhq/core`) holds framework-free wire types, rules, stores, registry, custom-element contract, colours, page cards, UI SDK primitives, tokens and pattern CSS. `packages/react` (`@halogenhq/react`) draws them with React pages, layouts, components, hooks and thin bindings. Its panel build in `crates/halogen-react/dist` is embedded by `halogen-react`; the repository keeps that build, which CI alone commits (see "Build output and CI"). `packages/conformance` defines framework-free corpus and element suites for every renderer.

Use `writing-laravel-rust-packages` for Rust renderer contracts, assets, import maps and props; `halogen-components` for a component end to end; `testing-halogen` for verification. `inertia-frontend` governs application `resources/js`, not this renderer. `writing-halogen-docs` owns preview samples and alt text; this skill owns the scene's drawing, the frame and its protocol with the website.

Two skills come from the packages themselves, linked into `.agents/skills` by the root `prepare` script (`AGENTS.md`, Skills), so each matches the installed version:

- **`ui-sdk`**, from `@ui-sdk/core`: load it before any new or changed primitive, keyboard behaviour or interactive control in `packages/react` or `packages/core`, and whenever UI SDK may be at fault. [UI SDK, the documented way](#ui-sdk-the-documented-way) says how it applies here.
- **`table-state`**, from `@tanstack/react-table`: load it before changing how `DataTable` reads, controls or subscribes to TanStack Table's state. [Lists and tables](#lists-and-tables) says where Halogen's rules override it.

## Work from the checkout's contracts

The private root npm workspace includes `packages/*`, `examples/demo` and `examples/demo/e2e` with one lock file. Use Node 24 (`.node-version`) and root `npm ci`, whose `prepare` also links the packaged skills and fails in CI when `skills-lock.json` is stale. The Forge consumes workspace packages and path crates. Root `lucide-static` supplies the schema's verified icon nodes.

Root `npm run check`, `types:check`, `test` and `build` run workspace scripts with `--workspaces --if-present`. Scope a command with `--workspace @halogenhq/react` or another package. Run `npx oxfmt` inside the package so its `.oxfmtrc.json` supplies the width. Resolve core/conformance through their `@halogenhq/source` export condition in renderer Vite/Vitest to avoid stale library output.

For a demo loop, set `APP_DEBUG=true` in `examples/demo/.env` and run `npm run watch --workspace @halogenhq/react`. Debug asset delivery reads the directory identified by `halogen_react::React::DIST` from disk, so a reload sees rebuilt files without rebuilding the demo binary. The demo serves its theme in place of `app.css`; rebuild it after renderer or demo class changes with `npm --prefix examples/demo run build:theme`, and its asset module after demo component changes with `npm --prefix examples/demo run build:halogen`. These builds exist to test; restore their output before committing.

Read current code and the relevant primary references before choosing an API. Verify external versions on their registries before adding dependencies with `npm install <pkg> --workspace <name>`. Prefer the documented library/build mechanisms; use standard dynamic imports and caching rather than custom optimization machinery.

## Keep the framework boundary enforceable

Neutral crates (`halogen`, `halogen-schema`, `halogen-macros`) and packages (core, conformance) may not name a UI framework, adapter or framework-specific library, even in comments, stubs or tests. React belongs only in its renderer package/crate.

Root `check` begins with `neutrality:check`: whole-word, case-insensitive `react|tsx|jsx|vue|svelte` is rejected in the configured neutral source/test/view/message/manifest paths. Core/conformance lint configuration is exempt so it can spell rejected imports. `npm ls` must find no React, React DOM, Vue or Svelte there. Restricted imports also reject framework icons/charts/editors and adapters; only `@inertiajs/core`, `@ui-sdk/core` and `@tanstack/table-core` from their adapter families are allowed.

| Concern | Owner |
|---|---|
| Schema, page props, host-component wire types | Rust `halogen-schema`, ts-rs output in core `schema.gen.ts` |
| Framework JSON such as paginators | Handwritten core types |
| Conditions, values, query strings, patches, requests, formatting, storage and image/file logic | Core with framework-free dependencies and tests |
| A keyboard or pointer behaviour UI SDK ships no component for | A core primitive (`definePrimitive` over `@ui-sdk/core`'s blocks) that the renderer only renders |
| Rendering, hooks, adapters, framework icons/charts/editors/tables | React renderer |
| Shared store | Core rules with a thin renderer binding |

Move framework-free code and its dependencies together. Import from core directly; delete old re-exports, wrappers and aliases. Do not re-export another package's names.

## Core modules and exports

Read `packages/core/src` by responsibility:

| Modules | Contract |
|---|---|
| `schema.gen.ts`, `types.ts`, `paginator.ts` | Generated schema/PageComponent/props/SharedProps/VERSION/LUCIDE_VERSION; handwritten LayoutProps and Inertia sharedPageProps/flashDataType/layoutProps augmentation; framework paginator JSON |
| `components.ts`, `custom.ts`, `elements.ts` | AnyComponent/isBuiltin/isLayout/isPresented, custom host props, element interfaces and HALOGEN_CHANGE/HALOGEN_LAYOUT |
| `form-store.ts`, `field-text.ts`, `expr.ts`, `mask.ts` | JSON decoding, create/repeater defaults, transforms/upload waits, required mark/code-point count/blur validation, schema-fixture conditions and masks |
| `table-layout.ts`, `record.ts` | Persisted order/visibility/pins/widths/density; keys/URLs, recordTitle `$title`, cellState `$cells`, breadcrumbs |
| `i18n.ts`, `format.ts`, `color-map.ts` | Translator/MessageKey/CLDR, panel-locale dates/numbers, COLOR_CLASSES/colorClass |
| `writes.ts`, `errors.ts`, `undo.ts` | Request coordination/patches/failures, error descriptions and refusedWriteToasts including 410, undo URLs and cleanup |
| `navigation.ts`, `toast.ts`, `user-storage.ts`, `remember.ts` | Navigation placement/active groups, toast queue/placement/drawer opening, identity-scoped persistence and drafts |
| `cache-tags.ts`, `csp.ts`, `derive.ts`, `login.ts`, `member.ts`, `prose.ts`, `url.ts`, `width.ts` | Shared shell rules and utilities |

The main `.` entry excludes the registry and separately loaded entries. Keep shell needs such as navigation, undo and colours there. Give consumer-specific logic its own entry so its dependency loads with the control/page:

- `./registry`: host components/pages/elements/icons/editor extensions.
- `./upload`, `./image`, `./rich-content`: upload queue/targets/stored names; UI SDK image preparation; mentions/block forms/previews/attached-image Markdown.
- `./chart`, `./import`, `./sortable`: chart labels/empty and partial buckets/comparisons/CHART_LABELS_HOOK; file headers/mapping; the `sortable` primitive on UI SDK's `createReorder`, with its announcements.
- `./table`: sort/group/search/pagination/selection/saved-view modules, including debounce, totals, group joins, ranges/exclusions and URLs.
- `./filters`, `./date-filter`, `./query-builder`: placement/apply/options/summaries/chips/trashed states; range presets/endpoints; encoded rules/Or groups/operators/inverses/limits/value types.
- `./heading`, `./record-modal`, `./page-cards`: withHeading; RECORD_MODAL/RECORD_MODAL_VISIT and `?create=1`/`?edit=<key>` URLs; standalone cards versus grouped intervening components.
- `./tenant-menu`, `./number-input`: ten-tenant search threshold and filtering; locale parsing/formatting and exact large integers.
- `./discussions`, `./collaboration`: threads/mentions/unread state and field document synchronization.
- `./tokens.css`, `./preset.css`, `./fonts.css`: design variables, Tailwind/pattern utilities and Fontsource faces.

An entry needs an `exports` key with `@halogenhq/source`, a `vite.lib.config.ts` input and the index's entry comment. Core's library build uses Vite and `unplugin-dts`, emitting one output per entry plus the English catalog typing MessageKey. It peers on Inertia core; its dependencies include UI SDK core, fonts/CSS and framework-free collaboration. Nothing renders. Moving Markdown rules here also moves their `marked`/`dompurify` dependencies.

Change wire types in Rust and run `cargo test -p halogen-schema`. A stale `schema.gen.ts` is rewritten and fails that run; review and rerun. Never edit generated types by hand. Typed page assertions deny unknown props, so update both sides together. Core tests run in Node, with no framework resolution, and must pass independently and under `--sequence.shuffle`.

Persist browser state through `userStorageKey(name, owner, path)` using `auth.user` and the tenant URL. List, search, column, dashboard, polling and discussion state cannot cross users or tenants: keys resemble `halogen:list:7:/admin/posts` or `halogen:list:7@https://example.com/admin/forge:/admin/posts`. Recent records pair their data with `storageOwnerKey`. Logout calls `forgetUserStorage`, retaining browser preferences such as `halogen:single-key-shortcuts`. Tolerate private-window storage errors.

## Host registry and elements

Host modules register against the single core registry supplied by the import map. Registration imports no framework:

- `registerHalogenComponent(name, () => import('./map-picker'))` handles fields, columns, entries, widgets and render hooks; `registerHalogenPage(name, load)` handles pages. React's `hostComponent` caches a lazy component per name.
- `registerHalogenElement(name, tag, load)` loads a module defining the tag. Reject names/tags that collide, tags without hyphens and the reserved `halogen-` prefix.
- `registerHalogenIcon(name, iconNode)` takes lucide `[tag, attributes][]` nodes for `Icon::custom`.
- `registerHalogenEditorExtensions(name, load)` loads default-exported TipTap extensions for `RichEditorPlugin::NAME`; shared `runtime/tiptap-core.js` supplies their core. Editors load each plugin combination once; a failed plugin logs and leaves the editor usable.

Reject built-in names, applicable `Halogen/` names and duplicates. Read through the registry's `registered*` functions. `loadAssetModules` remembers failures. `describeMissing(t, name, urls, isBroken)` distinguishes failed component loaders, broken registering modules, missing names and absent asset modules through catalog descriptions. Components fall back to `UnknownComponent`; missing pages render the error page inside the persistent layout. `hostComponent` catches loader failures.

`defineHalogenElement` imports once, then checks `customElements.get(tag)` and resolves the tag or `undefined`. Never wait on `whenDefined`, which cannot settle for a module that defines nothing.

Implement core's `elements.ts` in every renderer. Assign props as properties before connection and update them on each render; setters rerender their values. Rename field `id` to `controlId`, page `title` to `pageTitle`, and `ariaDescribedBy` to `describedBy`. Field changes bubble as `halogen-change` with `detail`, blur as native `focusout`; pages emit `halogen-layout` for heading/breadcrumbs while server header actions stay renderer-owned. Use light DOM for external labels and theme utilities, mounting/unmounting on connection/disconnection. React 19 property delivery and `onhalogen-change`/`onBlur` handle this in `HostElement`; definition suspends and failures render the fallback. Custom fields keep Halogen labels/help/errors.

## Renderer sources and installed tooling

The checkout uses React 19, Inertia 3, stock Vite 8/Rolldown and Tailwind 4 through `@tailwindcss/vite`. Registry primitives are shadcn `ui-sdk-nova`, CLI `4.24.1`, base `ui-sdk`; both `@ui-sdk/core` and `@ui-sdk/react` are pinned exactly to the same beta (D54). TanStack React Table is pinned to `9.3.1`. Read manifests for exact dependency versions, and `skills-lock.json` for the versions the packaged skills describe.

Icons use schema-matched `lucide-react`; charts use Recharts/shadcn (D18). Editors use TipTap 3 and its declared extensions, with `marked`/`dompurify` for Markdown, and CodeMirror 6 with JSON/Lezer highlighting. Fonts are self-hosted Inter and JetBrains Mono. Tests/budgets use Vitest, jsdom, Testing Library, axe-core and size-limit.

UI SDK supplies the primitive base and every behaviour Halogen needs that it ships a component or block for. Do not add another headless base, toast, command or shortcut library, or compatibility wrappers. Record missing behavior in its phase and offer an upstream vercel-labs/ui issue; correct stale specs during implementation. Keep both UI SDK versions identical and exact. Never depend directly on `@tanstack/react-store` or `@tanstack/store`: duplicate stores stop table updates (#6677). Leave React Compiler off while Table v9 integration issues remain.

| Source | Responsibility |
|---|---|
| `src/app.tsx` | createInertiaApp, page/layout resolution, host/missing pages, nonce, html language/direction, flash/errors and lazy Toasts; no provider or CSS import |
| `src/index.ts`, `src/css/app.css` | Host API and exported stylesheet |
| `src/pages/**` | PascalCase PageComponent files: Dashboard/Error/Auth, Resources Index/Create/Edit/View/Related, Pages/Show |
| `src/layouts/**` | Persistent app shell and auth layout |
| `src/components/fields`, `layouts`, `entries`, `widgets` | Schema controls, rich editor/upload/image editor, layout dispatch, values, charts/stats/tables/dashboard filters |
| `src/components/actions`, `columns`, `filters` | Action runner/modals, cell dispatch/editing/writes, filter compositions |
| `src/components/data-table*`, `relation-managers` | List parts and relation/simple-resource forms |
| `src/components/patterns`, `ui` | Shared compositions and unedited registry output |
| Other components | The loading-counted Suspense boundary and `Loading`, renderers, host components/elements/hooks, navigation, toast/drawer, command palette, shortcut sheet, import/export dialogs, record modal and visibility loaders |
| `src/hooks`, `src/lib` | Renderer hooks and core bindings: forms/i18n/timezone/toast/writes/registry; pages map, table features, modal width, clipboard and shared code highlighting |
| `src/types/index.ts` | Core LayoutProps extended with framework action nodes |
| `src/corpus.test.tsx`, `src/previews.test.tsx` | Conformance binding; committed docs scene rendering, toast scene sizing and loading, and the frame's rest detection |
| `preview/scene.tsx`, `preview/main.tsx`, `preview/rest.ts`, `preview/index.html` | Shared scene binding, the standalone docs frame and its protocol, and `atRest` |

`lib/pages.ts` satisfies `Record<PageComponent, …>`; `pages.test-d.ts` proves missing loaders fail tsc. Add variants/loaders together. Registry pages and elements also get `PageHeaderActions`. Component/hook/lib filenames are kebab-case with named exports; page/layout files follow their default-export convention.

`MAX_WIDTHS` in core handles page widths, `lib/modal-width.ts` handles dialog/sheet widths from `sm`. Confirmations and slide-overs default to medium; modals with fields, content or footer actions default to twice extra large.

Content layout follows its container. `Responsive<T>` has `default` and sizes `xs` (20rem) through `7xl` (80rem). `fields/grid.tsx` emits inherited custom properties for columns/span/start/order/choices, with complete Tailwind classes such as `@3xl:grid-cols-(--grid-columns-3xl)`. Forms, infolists, lists (`@container/list`), cards and widget grids establish containers. Window behavior uses `patterns/use-breakpoint.ts`'s `useIsBelow(ScreenSize)`, reading theme `--breakpoint-*` with matchMedia from first render: mobile cards/sheets below `sm` and shell navigation at its configured breakpoint.

## UI SDK, the documented way

The `ui-sdk` skill is the rule for every control. `.agents/skills/ui-sdk` links to `node_modules/@ui-sdk/core/skills/ui-sdk`, so it is the copy for the installed beta; never read UI SDK's skill or docs from GitHub or ui-sdk.dev while the installed copy answers. Its paths, as Halogen applies them:

- **Read the installed docs, then only what the task needs.** `node_modules/@ui-sdk/react/docs/llms.txt` is the index; then `components/<name>.md` (Composition, API, state attributes, reasons) and the topic guides (parts and composition, state and events, styling and animation, popups, forms, lists and menus, controllers, rendering). Shortcuts and async options have hook guides. `docs/core.md` is for building a primitive and is searched by heading, never read whole. Registry names differ from UI SDK's pages: ToggleGroup is `toggle.md`, RadioGroup `radio.md`, DropdownMenu `menu.md`, the OTP input `otp-input.md`. Never infer a beta API from `dist/*.js`; when the docs and `.d.ts` don't answer, probe it in a throwaway Vitest test, as the skill's `references/create-component.md` shows, and say in the report what the docs left out.
- **Use what UI SDK ships before writing a `role`.** The skill's `references/build-interface.md` maps each job to a component: Trigger Menu for `@` mentions, File Input for choosing, dropping or pasting files, Number Input, Password Input, Progress, Toolbar, Tabs with their panels, and the rest. A hand-written `role="listbox"`, `"menu"`, `"dialog"`, `"tablist"`, `"switch"`, `"slider"`, `"radiogroup"`, `"toolbar"` or `"tree"`, a key handler that moves focus, a live region or a measured popup position beside UI SDK is almost always a bug. What the renderer still draws by hand, with the component that replaces each, is `roadmap/research/ui-sdk-conformance-2026-12-10.md`, folded into P68.
- **Build the rest on its blocks, in core.** A behaviour UI SDK has no component for follows `references/create-component.md` and `references/patterns.md`: a written spec of its WAI-ARIA pattern, then one `definePrimitive` in a core entry on `createRovingFocus`, `createListbox`, `createGridFocus`, `createSelection`, `createTypeahead`, `createFocusRecovery`, `createReorder`, `createPopup`, `announce` and the rest; roles on slots, state as ARIA and `data-*`, never an inline style; parts keyed by value or id; the `agent` key; and a renderer that only renders it through `createParts`. `sortable` is the model.
- **Never fork a registry file.** `components.json` selects ui-sdk-nova and `npx shadcn@4.24.1 info --json` reports ui-sdk. Add components from `packages/react` with the pinned CLI and commit wrappers unedited, including client directives. `ui:check` dry-runs every registry file against the registry and requires identical skips; formatter configuration excludes these files. Fix registry defects upstream and consume released output; until then compose around them at the caller.
- **Precedence.** Where the skill and Halogen's decisions differ, the decisions win, and the skill page says so:
  - the agent bridge (`references/agent-ready.md`, `createAgent`, `data-agent-*`, the agent test) waits for after v1 (D53), and `bundle:check` refuses `data-agent-` in the bundle; the rest of that checklist applies, since it is also what a screen reader needs: every control named, UI SDK's parts rather than bare `<button>`, `<input>` or `<textarea>`, state through change callbacks;
  - `web.css` and its `--ui-*` tokens are not used: Halogen draws with shadcn's registry and its own tokens (D45);
  - styling, colour checks and comments follow this page and `AGENTS.md`, which agree with the skill: a comment says a non-obvious why.
- **A suspected UI SDK bug** follows `references/report-a-bug.md` up to the point of filing: re-read the docs page, reproduce it in one test file of UI SDK's parts only, compare the pinned beta with `npm view @ui-sdk/core version`, and search `gh issue list --repo vercel-labs/ui --state all`. A registry file's bug goes to shadcn-ui/ui instead. Agents never file or comment: the report carries the issue's title, body, reproduction and the search for the maintainer. The workaround stays at the caller with one comment line linking the issue, and the phase spec's Gaps records it, so the upgrade that ships the fix removes it.

Composition rules that hold across components (shadcn's ui-sdk rules, [shadcn-ui/ui `skills/shadcn/rules/ui-sdk.md`](https://github.com/shadcn-ui/ui/blob/main/skills/shadcn/rules/ui-sdk.md), and UI SDK's pages agree on them):

- Use `render={<Link … />}` and retain semantics; no `asChild`/`nativeButton`. No tooltip, direction, CSP or toast providers; sync `<html dir>` in app.tsx.
- Select roots own placeholders and data-backed `items`. Slider scalars/ranges retain their shape and named thumbs. Accordion/ToggleGroup values are strings; mixed checked is `indeterminate`; dates are ISO, ranges `[start, end]` or null, times `HH:MM`/`HH:MM:SS`. ComboboxChip gets its value. Read the reason from `onValueChange(value, details)`.
- Test compositions with `checkPattern`. Select-only comboboxes retain trigger focus through `virtualFocus`; keep empty content/list mounted for aria-controls. Name tablists, connect panels through `TabsPanel` rather than hand-written ids, and supply AlertDialogDescription. NavigationMenu uses disclosure semantics.
- Menus hold items/groups/separators. Searchable tenant controls are popovers of links/buttons, because menu pointer focus disrupts text entry.
- Label controls the surrounding label cannot name: time spinbuttons, range thumbs, searches, editable cells, CodeMirror, calendar triggers/navigation. Use catalog keys. Touch explanations use a button with toggleable tooltip.
- Popups open in the browser top layer where declared, without portals. Child selectors skip `[popover]`; neither overflow clipping nor z-index fixes top-layer placement, so no `z-*` on popup content. Keep dialog forms outside enclosing forms, using `container` where needed.
- `side` accepts logical start/end but data-side is physical left/right. UI SDK writes boolean states as empty strings. shadcn's `tailwind.css` defines `data-selected:` to match only `data-selected="true"`, so it never matches UI SDK's selection: write the bracket form, `data-[selected]:`, `in-data-[selected]:`, `group-data-[selected]/…:`. shadcn's other state variants (`data-open:`, `data-closed:`, `data-checked:`, `data-unchecked:`, `data-disabled:`, `data-active:`) match the attribute's presence, and Tailwind's own `data-highlighted:` does too, so they work as written. Animate entry/exit through starting/ending-style. `data-slot` is internal styling, not a host theme or scenario API.
- ResponsiveDialog chooses bottom sheet below `sm`, centred dialog above, at opening through `useIsBelow`; avoid touch-driven auto presentation. Action/View/select-option/block dialogs and filter/View/search popovers follow this choice.
- Modal initial focus follows P35: danger heading, otherwise submit/first field. Return final focus to a menu's surviving trigger. Localize pending and list announcements, calling core announce after prepareAnnouncements for changes without focus; danger toasts announce assertively themselves.

Build compositions at callers: calendar-months, named chip removal/slider thumbs/select triggers, toaster placement, sidebar controls, modal widths and colour roles. Shared patterns include PageHeader, Section, ResizeObserver priority-plus Toolbar, ActionButton, FilterTrigger, SelectionBar, EmptyState, Banner, DescriptionList, StickyActionBar, StatusBadge and ResponsiveDialog/Content, using core pattern CSS. Cover them in `patterns.test.tsx`. Repeated parts become a shared pattern rather than copied classes.

Use tokens/utilities and logical directions (`ms-`, `pe-`, `start-`, `text-start`). Add a token/preset utility instead of arbitrary sizes or durations. `values:check` has an explicit shrinking exception list; remove a source when its final arbitrary value goes. Direct UI SDK imports are for parts the registry has no wrapper for, such as the editor toolbar/toggle/MenuCheckboxItem, cropper, async options, SelectClear, date/time parts, SliderValue, tree, colour picker, OTP input, shortcuts/announcements, the Button used outside Inertia in notifications, and every component the conformance research moves onto UI SDK (Trigger Menu, File Input, Number Input, Password Input, Progress). Prefer registry wrappers when available: a `Sheet` is `ui/sheet.tsx`, never a hand-positioned `DialogContent`.

## Pages and persistent shell

A page layout supplies title, optional heading/subheading, breadcrumbs, actions and width. Browser titles follow `${title} · ${panel.brandName}`. Format through core with panel locale/timezone (`useTimeZone`), not browser settings. Instants use the chosen zone; calendar dates/wall times retain their day/time.

Prefetched links use `linkCacheTags(panel.path, url)` and writes invalidate `resourceCacheTag(slug)`; invalidating only the landing leaves cached lists stale. Non-visit work uses Inertia `http`, including options, live state, uploads, mentions, blocks, expansion and undo, for XSRF and shared handlers. UI SDK `useAsyncOptions` uses that client.

Deferred props show skeletons. Widgets/managers use `WhenShown`: IntersectionObserver requests only their prop through reload, after saves, or eager loading; it avoids visibility reload races. View entries retain WhenVisible (D33). Tab badges use deferred tabCounts; tenant choices are optional until opened.

Error pages keep members inside the panel with breadcrumbs, Go back and panel.homeUrl/path. Guests get a standalone login offer. Core describeError supplies status text, policy 403 and retained-download 410; missing pages supply their description. Dashboard is home; without a dashboard, navigation cards fill home.

`app-layout.tsx` persists the sidebar. `use-shell-sidebar` shares breakpoint/openMobile state with sidebar/topbar/navigation/user consumers. Dock at panel.sidebar.breakpoint (`lg` by default), using a sheet below it even for noncollapsible desktop navigation; the registry's fixed md behavior is insufficient. Core navigationPlace chooses sidebar, top navigation or withoutNavigation. nav-main remembers groups, icon-collapsed groups become menus, and top-navigation uses NavigationMenu until the shell breakpoint, then overlay sidebar. Without navigation the topbar retains brand/breadcrumbs.

Sidebar header sticks at topbar height. Search opens the palette with a shortcut hint, beside bell/user avatar; menu/notification placement may move them to the footer. withoutTopbar moves toggle/breadcrumbs into content and clears the topbar offset; a panel without navigation/topbar has no sidebar toggle. Active groups use matches/hasActiveChild and server first paint agrees.

Tenant menu appears under the sidebar brand or after the topbar brand only for panel.tenant with a menu. It shows avatar/name/label, authorized same-page tenant links, host URL/run items, profile/billing and registration. On opening request optional tenants after afterWrites, with skeletons. At ten tenants enable isTenantSearchable/filterTenants (accent/case/space-insensitive) in a popover. withoutSwitcher keeps items and skips choices. without_tenant_menu omits the menu and its surrounding hooks.

Breadcrumbs truncate, omit a lone heading duplicate or all crumbs under withoutBreadcrumbs, and below sm show the first linked parent as a Back link. Preserve nonlinked server crumbs. SubNavigation names its landmark Pages, uses absolute authorized URLs and aria-current, places start/end/top with horizontal scrolling when narrow; cluster crumbs/navigation remain active.

Resource pages apply withHeading individually to title/heading/subheading/last crumb. Use recordTitle's `$title` on Edit/View, recent records and toasts. Crumbs include resource, nested parent, list, record and page. List/Edit/View/record/Related pages wrap SubNavigation; Related titles the manager once in the page heading.

Simple resources keep modal state in the URL through recordModalUrl/RECORD_MODAL_VISIT, reload recordModal alone and preserve list state. Only updatable rows get editInModal. Lazy record-modal then lazy relation-manager-form handle Precognition, conflicts, uploads and Create & create another. Closing replaces the URL and clears its prop. Respect modalAction width/slide-over; a modal's Suspense must not replace list rows.

## Coordinate requests and realtime

Session writes at request completion can lose or duplicate flash under overlap (U19). Core writes.ts tracks router start/finish synchronously and documented http request/response/error callbacks.

| API | Meaning |
|---|---|
| isWriting | Writing visit in flight |
| isRequesting | Any visit/http request or a released waiting write |
| subscribeToRequests | Request lifecycle subscription with unsubscribe |
| afterWrites | Wait for writing visits |
| afterRequests | Release queued writes one at a time, reserving until they start |
| withRecordPatch | Optimistic row patch by key |

Wait before background reloads, polling, deferred loads and write-sensitive choices. Saves wait for outstanding live state/uploads and requests; navigation/relation badge reloads on a conflict landing finish before merged retries. Saved-view writes disable pending items; cellWrite and runOptimistic wait afterRequests. Form actions and live changes cannot race a save.

Use Inertia optimistic visits with withRecordPatch on records or embedded records and send versions. Inertia restores failures; editable errors stay at the cell. withoutOptimistic opts out. Record actions use the server-read patch; onHttpException shows refusedWriteToasts and returns false to retain the page. An optimistic action takes no input, closes its modal on run and doesn't spin its trigger.

Broadcasting uses Inertia live props and its Pusher transport compatible with Reverb (D28/D33). After paint, app-layout lazy-loads realtime, which imports pusher-js/configureLive once only for broadcasting panels. Authorization uses http at `{panel}/broadcasting/auth`. Events carry keys/writer ID, never record data; reloads retain policy/projection. List updates appear as an update count and Refresh rather than shifting rows. autoRefresh reloads and resets infinite lists; without broadcasting its fallback is LIVE_POLLING (15 seconds) unless overridden.

Edit's use-live-record waits for requests and mergeRecord updates untouched fields. The banner reviews overlaps or deletion. Authorized field presence sends only paths, with three avatars plus a count; core excludes inaccessible fields. Broadcast notifications become panel toasts.

## Forms, entries and repeated values

useFormStore binds one Inertia useForm of JSON values. Core handles decoding/defaults/transforms/upload waits; controls use that store and expr conditions. Omit hidden/disabled fields on submit.

Form/infolist pages use pageCards: sections, contained tabs and flex/groups of independently carded children stand alone, with intervening components grouped. Section aside begins at a 3xl container; bare column counts resolve server-side with 14rem minima. Table of contents sticks below the topbar. Auth uses the same store/schema with page-specific external inputs.

Inline form labels switch at the grid's `@sm`: heading in the first of three columns, control/helper/error in the other two. Exclude the heading and in-place popovers from the broad control selector so equal-specificity rules cannot move the heading. Its first row/padding aligns it with the control. Infolist EntryView uses horizontal Field with items-start, a fixed nonflexing label (`w-32`, `sm:w-40`, `flex-none!`, `pt-0.5`) and flexible value/helper column, aligning labels with the first value line. Preserve both layouts when changing registry compositions.

FormRenderer eagerly handles basic text/textarea/checkbox/toggle, light layouts and content; other controls, tabs/wizard and View entries use chunks. Start nested loaders on mount to avoid waterfalls. FieldPlaceholder holds label/control height, EditorPlaceholder holds toolbar/body and LayoutPlaceholder holds row/block. Cached chunks draw immediately; Login needs only basic fields. Form actions context chooses hint/affix/row actions, with a same-size lazy trigger for menus/tooltips/confirmations. Revealable passwords default autocomplete to new-password, including Profile unless opted out.

MFA pages are fixed forms: final digit/passkey submission, recovery/provider/resend flows, proof per factor change and once-only recovery-code dialog. uqr supplies one SVG path. Native WebAuthn JSON parsing/toJSON and capability checks avoid another library. OneTimeCodeInput is one autocomplete input under UI SDK's OTP slots; its file stays outside ui because registry generation changes following client directives.

Date/time controls combine DatePicker/CalendarMonths, TimeControl/TimeInput or stepped selects; native uses browser inputs. usePickerParts splits/rejoins instants, wall times and dates in the chosen zone. DateRangePicker is a core layout bound through RangeField to two values/errors on one range calendar. Number-input's separate core entry reads locale separators/symbols, retains invalid server input, preserves large integers as digit strings and formats currency with a separate symbol; whether UI SDK's Number Input can carry those rules is P68's decision.

Repeaters use cards, table rows with hidden field labels or simple fields. itemStore transforms nested values; builder shares ItemList/ListItem/ItemActions, abilities/edits and aligned add controls, with grouped/icon/search/column block choices. Paths include item/block names. Shared sortable parts render core's `sortable` primitive on UI SDK's `createReorder`: drag/move attributes, handles with pointer/Space/arrows/Home/End/Escape, localized announcements and focus retention, committing once on drop. Tags stop handle keys reaching their combobox; disabling an end move button must leave the chip usable.

Toggle buttons dim disabled options through `data-disabled:opacity-50`: UI SDK keeps them focusable and emits data-disabled, so :disabled cannot supply that appearance. Column-direction choices flow as full-width flex blocks, filling columns top to bottom.

CodeMirror creates one EditorView and reconfigures value/name/description/read-only compartments. The editor and code entry share lazy code-highlight and token-based HighlightStyle; unrelated pages load none of it.

### Live fields and uploads

Live hooks send form state through http on change/blur/debounce. Apply required/hidden/disabled/options patches and untouched values only, discard superseded responses, retain one waiting change and toast failures. Save flushes pending state and waits for answers; changes wait during save.

FileUpload sends each file via core uploadFile to `{panel}/uploads`, receiving a validated token. trackUpload/uploading holds saves/autosave/section saves while multipart requests finish; the form stays JSON. UploadTarget identifies resource/form/record/action or page; form file props supply target and stored URLs, and action footer uploads preserve the opening action. Without a target nothing uploads. Nested paths such as speakers.headshot and sections.sponsor.logo stay shared.

Support list/grid/avatar layouts, stored names/URLs and local pending previews, downloadable/openable links, deletion permissions and shared reorder controls. Multiple files prepend unless appendFiles; enforce parallel/max-file/size limits before sending. Choosing, dropping and pasting files is UI SDK's File Input job; the field's own drop and paste handlers move onto it in P68, with core keeping the upload queue and tokens. Core UI SDK image preparation respects EXIF, JPEG/PNG/WebP, chosen/automatic crop and width reduction; circle corners use transparent PNG, other formats pass through. Server header dimensions also require upright images. Lazy cropper supports pan/zoom/rotate/flip, aspect choices/dimensions and free crop fallback; close skips the image while its row reserves loading space.

### Rich content

TipTap stores HTML, optional JSON or null and the server sanitizes it. Match allowed nodes/marks; implement grouped arrow-key toolbar on UI SDK's Toolbar, overflow/stickiness/floating controls. Attachments participate in upload waits and use token data-id; stored/local sources differ until save. Custom blocks carry type/id/config, edit/remove frames and a lazy validated block-form/preview dialog. Existing stored block previews load once per editor/block/config without reapplying form rules. Suggestions support arrows/Enter/Tab/Escape; mentions insert id/label and merge tags insert named literal braces. A trigger character's list is UI SDK's Trigger Menu job, whose `editor` adapter takes TipTap: `suggestions.tsx` and the discussion composer's picker draw by hand until P68 moves them. Await registered plugin extensions before drawing.

Markdown is textarea plus selection toolbar and DOMPurify-sanitized marked preview. Empty nullable content is null. markdownImage inserts token references and withImageSources restores permitted local previews after sanitation; saves replace tokens with stored URLs. Core prose handles rich/Markdown display, collapsible sections and responsive grids.

## Lists and tables

DataTable uses server-driven TanStack v9. Keep initial search/toolbar/header/pins/presentations/pager in its base and load secondary parts separately. Each record's table row uses `h-row`, establishing at least the density's row height even for short content; comfortable/compact must visibly change row height.

The `table-state` skill covers reading and controlling Table v9's state in React. Its companions in `@tanstack/table-core` (`core`, `table-features`, `table-state`, `custom-features`) aren't linked, since core isn't a declared dependency: where it says `intent load @tanstack/table-core#<name>`, read `node_modules/@tanstack/table-core/skills/<name>/SKILL.md` instead, which is the same version. Halogen's rules win over it: never import `@tanstack/react-store` (its `useSelector` and `useCreateAtom` included), narrowing renders with `table.Subscribe` from `@tanstack/react-table`, and React Compiler stays off.

Search, priority actions, polling, Filters and View share one toolbar; selection replaces it while preserving headers. View lazily holds sort/group/columns/saved views and absorbs filters below list md. Visits preserve state/scroll, replace history and request RECORD_PROPS, query and query-dependent widgets; schema is once, relationship filter choices a separate prop. Server TableQuery is authoritative. Encode search/search_columns, sort levels, group, tab, page/cursor/per_page and filter pairs. Empty filter[] suppresses defaults and empty group= clears default grouping.

Declare tableFeatures once. Use createColumnHelper with helper.columns for mixed column kinds, controlled functionalUpdate and manual sort/paging, enableMultiSort/MAX_SORT_LEVELS and rowCount. Render table.FlexRender; don't destructure prototype methods. Persist layout/query per user/tenant/list without carried totals; explicit URLs win and default saved views precede remembered query. withoutQueryPersistence clears it.

List/column searches coexist in table and cards, labelled Search plus column. without_global_search permits individual search. Placeholder uses server text or locale ListFormat of labels; debounce is 500ms unless blur/Enter. Announce results and show refinement for searchCapped. Header click sorts; shift adds up to five levels with numbered arrows and aria-sort on the first. View exposes default/single/current multi-sort choices for cards too.

RecordGroup carries server order/key/title/start/count. Shared groupRows/groupParam/joinGroups handle headings, collapsible records, default clearing and infinite joins. Empty summaries have no cells. Lazy list tabs reserve height, choose query/default/first and show deferred badge counts/colours reloaded with visits.

Selection spans pages with shift ranges and matching-query all/except within limits. Search/filter changes clear it, page turns retain it; bulk export carries keys or exclusions. Cards render below window sm unless opted out, or at all widths with columnsLayout, reusing rows/actions/selection/grid. Split/stack/panel layouts support collapsible content. Automatic placement draws one title even when its only column is also badge/description, then badge/description/meta and omits unplaced fields. Preserve column alignment for title cells. Card links remain tabbable; rows themselves don't take focus.

Table rows are one tab stop with arrow keys (`use-row-navigation`): today a roving tab index by hand with `matchesShortcut`, which P68 moves onto a core primitive over `createRovingFocus` and `createFocusRecovery`, keyed by record. recordClick supports page/simple-modal links, select/expand/preview. Ignore interactive descendants, data-without-click and completed text selection. Row tint includes pinned cells with colour-map roles/striping. Editable controls lazy-load behind small skeletons, use header names, preserve click ownership and commit/cancel behavior. Only authorized CellEdit provides key/version/update URL; otherwise show values. Shared cellWrite serializes optimistic requests and renders inline alerts.

Expansion requests Index's optional expansion via http with expand key and retained URL, then draws InfolistRenderer. Embedded tables don't expand. Read-only tables omit state/selection/actions and render values. Lazy empty states use schema wording/icon/actions/host content; narrowed no-match offers Reset.

Paging follows framework paginator links/cursors; UI SDK's Pagination needs a page count that simple and cursor paginators lack, so the panel keeps its own controls (P58). Length-aware lists offer numbered/extreme/All within selection limits; simple/cursor lack totals. Container thresholds are summary xl, page-size lg (label 3xl), numbered 5xl and Go to page 6xl. Narrow lists retain previous/current/next. Hide empty-first-page pager and focus/scroll caption on turns. withoutPagination is one page. pageTurn carries totals; cappedTotal shows count+ with no last/numbered/Go to page and recordsTotal may be null. Never claim uncounted bulk/export totals.

InfiniteScroll merges cursor records/abilities/groups without URL changes and resets on independent visits. Poll only record props, pause for saves and after page one of infinite lists; persist pause toggle by owner/list. Client-side lists receive all rows and lazy models; server sorts/searches until loaded, then router.replace changes local query. Tabs/filters still visit. TanStack includesString folds case, not accents, and matches a single string rather than server word splitting.

Saved views combine lazy menu/naming/delete dialogs: apply, copy, save, overwrite owned, rename, share, default and delete. Core splits ownership/sharing and matches query without page. Serialize writes and disable pending menu items; a default redirect applies layout.

### Filters, export and widgets

Dropdown/modal filters stay behind triggers. Above/below begins at list 3xl (48rem); sidebars at 4xl (56rem), falling back to the trigger below. FiltersPanel is a named group, optionally collapsible. Below window sm use a sheet; below list md move filters into View. Forms fit 14rem columns up to default four, with width/max-height. alwaysOn includes mandatory/active/user-added filters and lazy Add filter for others. Defer defaults behind the trigger or explicit deferFilters, batching changed filters on Apply; live rules/fields debounce 500ms.

Dispatch known filter components, ignoring unknown names. Multiple selects show counts/checks, whose checked look reads UI SDK's `data-selected` in the bracket form; searchable/server/over-seven choices use combobox, phone sheet and virtualization past 100. Name triggers by label/value. Query filters encode 1, ternary 1/0/absent; trashed choices name deleted visibility. Date ranges use presets/time/from..until. QueryBuilder uses constraints/operators/inverses/typed inputs and positioned Or rules under filter[builder], respecting nesting/count limits and submitting complete rules, each keyed by a stable id rather than its position. Custom filter schemas use FormRenderer, nested field keys, server errors/indicators, field-level clearing and Reset; nonremovable chips lack a button.

Export/import dialogs load on opening. Export chooses visible columns, format and list/selection scope without paging, starting as a write. Streaming downloads are one-time; queued exports notify completion. Import reads CSV/workbook headers and maps columns; core reads first 64 KiB with BOM UTF-8/UTF-16, valid UTF-8 else Windows-1252, headerOffset and delimiter frequency outside quotes. Server reads workbooks. Send chosen/guessed mappings, omit unassigned columns and link the sample CSV; server validates the whole file first.

Dashboard filters live above widgets or in a counted header modal. Validate filters before widget queries, reload widget props while retaining form, request choices at dashboard URL and persist valid filters per identity/dashboard (D22); applying none clears them. Widgets use GridLayout/14rem defaults/spans/container visibility. Data is widget:{name}, immediate Deferred or WhenShown, with sized skeletons and independent retry/polling after writes. Stats/home use tile-grid. Charts use Recharts for declared types with accessible disclosure tables, formatted axes/tooltips, partial/empty/comparison handling and CHART_LABELS_HOOK. Stats show value/icon/comparison/description/sparkline/link. Table widgets use resource tables with namespaced query and own-prop reloads.

## Notifications and keyboard behavior

Core toast.ts owns queue, mount request, translator, placement and database-drawer opening. Lazy toaster.tsx owns createToaster and ToastRegion, logical side/align stacking and localized region name. Toasts draw status/custom icons, colour, title, text/HTML, actions, optional renderer buttons and close. Surface tints/body foreground preserve contrast. Map danger to error and persistent to infinite duration. Sanitized bodyHtml uses proseClass.

The renderer's `toast()` in `lib/toast.ts` returns a promise that resolves once it has added its toast to the queue, after it has loaded the toaster and, for a toast with an icon or actions, the icon and notification-actions chunks. Those imports run outside any Suspense boundary, so a caller that has to know when the toast exists awaits that promise.

Flash events show all toasts in order; http failures show 429 flash or refusal text while retaining the page. Notification links or post runUrl buttons close first if requested, with server scheme/authorization checks. Undo uses undoUrl/UNDO_ACTION or a named inverse. OnDismiss waits a microtask for click identity, then forgetUndo DELETE after writes unless undo was chosen. Undo reports changed/unauthorized records it retained. App mounts Toasts after hasToasts and preloads after paint; queue early messages. The region is beside Inertia and uses UI SDK Button rather than an Inertia-dependent panel button.

Bell polling requests unread count only and waits for writes; null hides it on storage failure. Drawer loads optional databaseNotifications and queued-export links, with broadcast count updates. Queued action progress appears below the topbar, supports DELETE cancellation and refreshes through live props or paused-during-write polling; its bar is UI SDK's Progress job, with changes said through `announce`.

Shortcuts use UI SDK syntax (mod+alt+shift then key, space-separated alternatives, literal ?). Gate registrations by scope/runnable state; reread the single-key preference on press (WCAG 2.1.4). Modified keys work in inputs; single keys do not. Top layers arbitrate; controls retain handled keys. Reserve panel palette, ?, and form mod+s in boot checks. Any key match in renderer code, the Markdown editor's tools included, goes through UI SDK's shortcuts or `matchesShortcut`, never `event.metaKey || event.ctrlKey`. Palette uses CommandDialog/fuzzy groups/shortcut hints, server-authoritative global search through http/useAsyncOptions with debounce/cancellation, recent-record identity and simple-resource create links. Shortcut sheet reads runnable registrations at opening and formats platform hints/ariaKeyshortcuts. Row navigation ignores fields/popups. vercel-labs/ui#1974 motivates boot refusal of Alt with comma/dot/slash and Shift with comma/dot on the pinned beta; the fix shipped in a later beta, and the upgrade that takes it removes the refusal once the platform/layout tests pass.

## Tokens, patterns, themes and security

Core tokens define light/dark colours, surfaces, boundaries, type, radii, elevation, layers, gaps, motion and densities (D45). Preset imports shadcn/tw-animate/patterns, exports utilities/breakpoints and scans core classes. Registry names remain unchanged. JavaScript themes/highlighting read CSS variables.

Use colour-map roles: primary/success/warning/info/danger/gray solid, hover, foreground, subtle and text variants. Text/icons on surfaces use -text at 4.5:1; boundaries/fills target 3:1. Map row tint, banners/toasts, pressed/checked controls and charts; unnamed series use chart-1 through chart-5. Decorative border differs from input's 3:1 boundary and border-strong. Read-only is clear/dashed, disabled inset/muted. Surfaces are background/inset/card/popover with overlay behind dialogs.

Type roles are body 14/20, small 12/16, label 14/20 medium, section 16/24 semibold, page 24/32 (20/28 phone), stat 30/36, with tabular numbers. Radius derives from 0.375rem; shadows use elevation; raised/sticky/shell/overlay/toast layers sit outside the top layer. Layout uses p-page 16/24/32px, region/section/field gaps, p-section, topbar utilities, 1280px content, 320px aside and 14rem column minimum.

Density comes from shell data-halogen-density. Comfortable controls/rows are 2.25/3rem; compact 2/2.5rem with smaller padding/gaps. Use h-control, size-hit, h-row and h-nav-item; nested comfortable regions restore defaults. Coarse targets grow to 44px, small controls use hit-area for 24px mouse/44px coarse. In renderer app.css a coarse-pointer tab is at least control height in both height and width, and its list fits the taller tabs. Preserve short-label target width.

CalloutView reserves min-h-11 when control actions are present, allowing h-7 buttons between vertical insets even with only a short heading. Core section-card CSS gives a collapsed section's header bottom padding of --section-inset, including the section-aside wrapper, because the hidden body supplies none. Flat/compact variants retain their own inset. Keep these rules in their owning renderer/pattern rather than editing registry primitives.

Motion uses duration/easing tokens and reduced-motion fades of at most 100ms with slide/zoom/spin suppressed. Core prose covers headings/lists/quotes/code/links/images/tables/details/grids in editors and notifications. Fonts remain separate files (`assetsInlineLimit: 0`), avoiding CSP-rejected data URLs. Nonced branding styles derive colour contrast and override chosen font families; components assume no token values. Token tests verify contrast across themes/densities, blending opacity, and sizing/layers; fix variables rather than assertions. The ui-sdk skill's contrast rule (text 4.5:1, control edges, focus rings and state fills 3:1, measured in a real browser in every state) is the same bar.

### Stylesheets, public hooks and host API

Exported app.css is React::STYLESHEET and requires shipping source. Declare `@layer ui-sdk` first, before imports, as the registry writes it (UI SDK's styling guide prefers `@import "@ui-sdk/core/layer.css"` there, which also carries the right-to-left mirror rules; P68 decides), then Tailwind source(none), core preset/tokens and relative `@source '..'`. Host theme stubs import app.css and add host sources so one Tailwind pass orders classes. Panel::theme replaces app.css; appearance changes use explicit root/dark token overrides. Keep fonts.css separate with hashed vendor URLs, since the host CLI doesn't copy fonts.

The demo's theme, `examples/demo/public/build/halogen/theme.css` from its `build:theme`, is such a host theme: it compiles the renderer's app.css with the demo's components, so a core, renderer or demo class change alters it. It is build output, kept and committed like dist (see "Build output and CI").

Public hooks are fixed: data-halogen-layout/navigation/page-header/table/form/chart-labels (CHART_LABELS_HOOK); data-halogen-shell marks first paint. Demo custom-components tests the first five, chart corpus/visuals use labels. data-halogen-sub-navigation is internal until documented and tested as public.

Stable host entries are core, core/registry, react and react/app.css. Core exposes wire/custom/element types, formatters/translator/colours/storage and openDatabaseNotifications; registry includes editor extensions. React exposes AppLayout/LayoutProps, DataTable/FormRenderer/useFormStore, Icon/UnknownComponent/toast, documented hooks and patterns. Read src/index.ts for the exact primitive export list and keep its docs aligned; do not expose internal button-group/calendar/chart/command/kbd/navigation/sidebar/slider/toast/toggle or registry useIsMobile without a host need. UI SDK needs no tooltip provider, portal or select scroll button.

Import maps share core/registry/Inertia core plus React/jsx-runtime/react-dom, Inertia React, Halogen React and TipTap core. UI SDK must stay one instance and isn't a shared import-map module. Host extensions compose exported primitives; scaffold Vite externalizes /^@ui-sdk\// so direct imports fail rather than bundle duplicate behavior. Add an explicit renderer export for a needed host primitive.

CSP nonce comes from `<meta property="csp-nonce" nonce="…">` through core cspNonce. UI SDK reads it and uses CSSOM inline styles. Pass nonce to Inertia, charts, rich editor and CodeMirror EditorView.cspNonce; other style elements need it too. style attributes follow P46 unsafe-inline, which is why a primitive's slot never writes a `style` attribute. Same-origin asset modules/elements need no extra directive. Demo csp.spec checks every page kind and violations.

### Messages and icons

All visible renderer text belongs in `crates/halogen/resources/lang/en.json` (D17). Core translator types MessageKey, components use useTranslator and layouts use translator(props), with CLDR counts. Resolved host labels display unchanged. Keyboard names come from UI SDK. lint-strings rejects literals/unused messages, excluding registry defaults that callers localize. Rust-only catalog consumers count through panelModules; keep custom-validation messages on the Message::new line for its linewise scan. Tests default to English page props.

Schema icons validate against lucide-static at LUCIDE_VERSION; renderer pins the same release and conformance checks equality. icon.tsx lazy-loads DynamicIcon and registry nodes, reserving size while loading with a placeholder that counts as loading. Local icons use named imports; replaceable ones use panel aliases, including built-in action aliases loaded with actions. Supply suitable menu fallbacks. Hashed per-icon assets are immutable and a separate icon-runtime preserves caching (D13).

## Scenes, docs frame and conformance

`packages/conformance/src/scene.ts` is the framework-free Scene contract. React's `preview/scene.tsx` supplies scenePage and SceneView to corpus.test.tsx, previews.test.tsx and the frame. scenePage supplies `/admin`, English/UTC, translations and scene-specific props. SceneView dispatches forms, infolists, lists/relation tables, widgets, render hooks and custom pages, plus ActionScene, ResourcePageScene and NotificationScene.

Lists accept query/groups/paginator/tabCounts/searchCapped/savedViews. listProps merges the scene's partial query/paginator, gives sample rows abilities/actions and chooses RelationManagerTable when header actions require it. Form scenes bind the real store and pass options/errors/action/live props. Custom elements keep layout events and header actions. Action scenes open the named action with the actual runner and reserve measured dialog height plus breathing room. ResourcePageScene uses real Index/Create/Edit/View layout and props with header actions, excluding unavailable widget/manager/sub-navigation data. Action/resource pages omit shell navigation and topbar.

NotificationScene is `{ toasts: Notification[] }`. The frame's `Toasts` adds them in order through the real `toast()` and toaster, forcing persistent duration for inspection and dismissing on unmount. It mounts `Loading` until every toast's `toast()` promise has resolved, so the scene counts as loading while a toast still waits for its icon or actions chunk and the frame can't rest on a scene whose toasts don't exist yet.

The toaster's region is fixed to the frame's window, so a wrapper box gives the stack its document height: the tallest toast, 12px per further toast and the 16px insets at both edges. The box takes each toast's height from its content's `scrollHeight`, not from the toast's box, which grows to that height over its entry transition, so the first height it posts is final. A ResizeObserver watches the parts of each toast's content, the children of `[data-slot="toast-content"]`, and measures whenever one reports. The content itself fills the toast's box, whose height the toaster sets, so it would report only once the toaster resized the toast; its parts keep their own size and report any change in how the text wraps, whether from the frame's width or a font that loads after the first measure. An observer reports a part as soon as it starts watching it and once the part leaves the page, so the box follows toasts as they show and as the reader closes them. A MutationObserver on the box only hands each part the toaster adds to that ResizeObserver. The scene's default panel placement is bottom-end. A timeout or alternate panel placement isn't demonstrated by this frame.

runCorpus mounts every version, checks lucide equality, semantic assertions, console/unknown components and WCAG 2.2 A/AA axe. runElements verifies each plain custom-element fixture's properties/events/naming/live state/value/header-action behavior and axe. Only test a fixed data-halogen hook with whole text when the hook itself is the contract. Generate corpus via `cargo test -p halogen --test corpus`; schema checks frozen checksums/query kinds. Never edit generated or frozen cases by hand. Add cases for frozen versions as separate files and append their checksum entries, preserving existing lines. Content corpus excludes shell props; shell/tenant/navigation need renderer and E2E coverage. Rust's real bundle also passes assert_renderer_conforms::<React>().

### Preview frame, protocol and sizing

Build the separate frame with:

```shell
npm run build:preview --workspace @halogenhq/react -- --outDir <folder>
```

vite.preview.config.ts uses preview as root, relative base, no public directory and separate fonts. Default output is preview/dist, outside the panel bundle/published package. The website (halogenhq.dev, a separate repository) builds the frame from committed sources/scenes without Rust and embeds one frame per marked sample over light/dark PNG posters. Lazy import.meta.glob loads only `examples/shop/previews/<section>/<page>/<n>.json` selected by `?scene=forms/text-input/3`; reject unknown names. Every frame shares the same scripts/styles/fonts.

main.tsx imports panel CSS/fonts and boots createInertiaApp with explicit scenePage props and SceneView, independently of production app.tsx. SceneView sits inside `Rendered`, whose effect marks the scene's first committed render. `?appearance=dark` initializes theme. Embed in an iframe because Inertia owns document history and panel styles need isolation. Cancel visits with router before; http.setClient answers only fields/{field}/options from decoded scene.options and case-insensitive search. Missing options and all other requests throw HttpNetworkError. Local controls can change; prepared list state supplies server sort/group/filter results rather than interactive requests. index.html clears the layout's min-height and pads the scene 1.5rem; the document fits its content rather than filling an arbitrary window.

The frame and its page exchange these `postMessage` messages; keep the website's handler aligned with them:

| Message | Direction | Meaning |
|---|---|---|
| `{ halogenPreview: { appearance: 'light' \| 'dark' } }` | Page to frame, accepted only from `window.parent` | Switch theme |
| `{ halogenPreview: { height } }` | Frame to page, on every change | The document's height, rounded up, from a ResizeObserver on `document.documentElement` |
| `{ halogenPreview: { ready: true } }` | Frame to page, once | The scene is at rest |

The frame posts `ready` once `Rendered`'s effect has run and `atRest()` in `preview/rest.ts` resolves. `atRest()` waits for a drawn frame (two animation frames, so the first one's paint has happened), then gathers what is still pending:

- every running animation that ends, from `document.getAnimations()`, which includes CSS transitions and animations such as a toast's entry;
- `document.fonts.ready` while `document.fonts.status` is `loading`, since layout has by then asked for every font the scene's text uses;
- `whenLoaded()`, while any `Loading` is mounted: a Suspense fallback, an icon's placeholder, or a toast scene whose toasts `toast()` hasn't added yet.

With nothing pending it resolves. Otherwise it awaits them all with `Promise.allSettled`, so a cancelled animation's rejected `finished` counts as stopped, and checks the next drawn frame again, because one wait can start another: a field's chunk draws an icon, a toast's chunk adds a toast that enters, or text shows in a font that then loads. Endless animations, such as a spinner's, are ignored, so a scene that shows one rests around it. A scene therefore reaches its final height by the time it is at rest, provided two things hold for what it draws. Anything that loads outside a Suspense boundary mounts `Loading` until it has loaded, as `Toasts` does until its toasts exist. Anything whose size settles after it shows is measured from its resting state and followed with a ResizeObserver on the elements whose size is its own, as `Toasts` measures its toasts.

The website reserves each preview's box before anything loads and swaps the frame in over the poster on `ready`. It takes the reserved height and the posters at the narrowest docs column of each of Fumadocs' notebook layout ranges, choosing the poster per range with `<picture>` and `<source media>`:

| Viewport range | Narrowest column | Derivation |
|---|---|---|
| Below `md` (48rem) | 286px | A 320px viewport |
| `md` to `xl` (80rem) | 433px | A 768px viewport, less the 268px sidebar, 1.5rem padding a side, the figure's borders and up to 17px for a desktop browser's classic scrollbar |
| From `xl` | 661px | A 1280px viewport, less the 268px sidebar and 268px table of contents, 2rem padding a side, the borders and the scrollbar |

The column is at most 898px wide, at a 1279px viewport. After `ready` the box grows only when the frame posts a taller height, which comes from the reader's input, and never shrinks below its reserved height. A scene whose height changes at rest without input either shifts the page or leaves a gap under the frame.

For screenshot review, load the frame at 286, 433 and 661px wide in both appearances. Loaded on its own, the frame's parent is its own window, so a `message` listener there receives `ready`; capture after it. Size the viewport height to the posted document height, including measured dialogs/toasts, and measure again after each width change; a tall arbitrary viewport puts fixed overlays in the wrong place.

previews.test.tsx eagerly loads committed JSON, requires at least one scene, renders each with scenePage/SceneView, waits for lazy content and nonempty text, then rejects unknown components/console errors. Widget scenes disable ResizeObserver in jsdom for Recharts' initial size. Its toast cases stub `scrollHeight`/`offsetHeight` and replace ResizeObserver with one that reports each target as soon as it watches it and again when the test asks: they prove a toast scene takes its content's height while the toast still grows in, and follows the content when it changes size after the first measure. Its `atRest` cases stub animation frames, fonts, `getAnimations` and the loading count to prove rest waits for what loads, for fonts and for ending animations as each starts the next, and ignores an endless spinner. Another holds back the `toast()` that a toast scene awaits, through a `vi.mock` of `@/lib/toast`, to prove the scene doesn't rest before its toast shows. Shop's docs_previews test owns extraction, missing values and scene drift; these renderer checks don't validate real browser appearance.

## Build, loading and verification

Renderer build writes `crates/halogen-react/dist`, served at `/vendor/halogen-react/`: app.js, app.css, fonts.css, manifest.json and hashed assets. Inputs mirror Rust SHARED_MODULES (core/registry/Inertia core and the React contract runtime entries). preserveEntrySignatures strict shares modules without imports of app.js or unversioned runtime entries. Config's generated CommonJS wrappers spell installed React exports; app.js is the shell facade and stylesheets have independent inputs. Contract tests check manifest/files/shared entries; E2E checks asset delivery. Core/conformance have library outputs; renderer build:lib externalizes dependencies for hosts.

Use standard import()/React.lazy with a single module per import and documented Rolldown splitting. Lazy-load modals then forms, import/export, secondary list controls/filters/views/selection/tooltips/tabs/groups/cards/expansion/empty/polling/infinite/client models, top navigation/tenant/palette/shortcuts/charts/dashboard actions and nonbasic controls/layouts/editors/toaster. Lists load no form controls before needed. Keep sized placeholders/disabled triggers.

Every Suspense boundary imports `Suspense` from `@/components/suspense`, never from `react`. Its fallback also mounts `Loading`, which counts as loading while it is mounted, and so does an icon's placeholder while lucide's DynamicIcon loads its drawing. Code that waits for a chunk outside a boundary mounts `Loading` itself until the chunk is in, as the docs frame's `Toasts` does until `toast()` has added its toasts. `whenLoaded()` returns a promise that resolves once nothing is loading, or `undefined` when nothing is; the docs frame waits on it before it reports rest. A boundary taken from `react`, or a dynamic import nobody counts, escapes that count, and no lint rule catches either, so check every lazy component you add. `suspense.test.tsx` proves a boundary counts as loading while its fallback shows and stops when its content shows. CodeMirror's shared highlighting is about 103kB gzip and loads only with editor/entry. Heavy core entries stay separate. Config's groups are icon-runtime, shell app and the shared field kernel; UI SDK parts otherwise split by component, so a UI SDK component a control gains loads with that control's chunk.

Measure gzipped output before adding heavy dependencies or raising budgets. Record measured increases/reasons in phase and commit. Extra chunks can cost preload-list bytes (P38 T38.9); measure. Authoritative size-limit globs/limits live in package.json: shell 131.9kB, Index/table 34.7kB, posts whole first load 344.13kB. Whole-load globs track manifest static imports/icons and may also count matching later chunks. Run `npm run size --workspace @halogenhq/react`. Browser posts-table checks login under 240KB including demo modules and annotates measurements.

### Build output and CI

The repository keeps two build outputs so that a clone builds with no Node and the crates.io package of `halogen-react` carries its bundle: `crates/halogen-react/dist`, and The Forge's `examples/demo/public/build`, which holds its theme `halogen/theme.css` from `build:theme` and its asset module, `halogen-extensions.js` and `halogen/*.js`, from `build:halogen`. CI alone commits them; pull requests and agent branches never contain build output.

Build locally only to test a change: root `npm run build`, which writes dist, then `npm --prefix examples/demo run build:theme` and `npm --prefix examples/demo run build:halogen`. Rebuild the demo binary to embed the fresh dist, or run with `APP_DEBUG=true`, under which the panel reads dist from disk. Before committing, put the output back as HEAD has it; the clean removes the hashed chunks that a build adds:

```shell
git restore --source=HEAD --staged --worktree -- crates/halogen-react/dist examples/demo/public/build
git clean -fdq -- crates/halogen-react/dist examples/demo/public/build
```

After a push to main that changes what the output is built from (`packages/core/**`, `packages/react/**`, the demo's `resources/css/**`, `resources/js/**`, `vite.halogen.config.ts` and `package.json`, the root `package.json`, `package-lock.json` and `.node-version`), `.github/workflows/build.yml` builds it from main's latest commit and commits it as `github-actions[bot]`. Its push uses the GITHUB_TOKEN, whose events start no workflow run, so the commit triggers neither this workflow nor another.

CI tests a change against the frontend built from its own sources, since the committed output lags until after the merge. A `frontend` job in `.github/workflows/tests.yml`, and one in `bench.yml`, runs `npm ci`, `npm run build` and the demo's `build:theme` and `build:halogen` and uploads the `frontend-build` artifact; the Rust, database, skeleton, E2E and MCP jobs replace the committed output with it. The `assets` workflow runs `npm run build` before `npm run check`, whose renderer bundle and tree checks read `crates/halogen-react/dist`, then `types:check`, `npm test` and size-limit. Nothing compares the committed dist, theme or asset module with the sources; build before running `check` locally so those checks read the change's own dist.

### Checks

Inspect every changed visual baseline when appearance changes. Root check runs neutrality and workspace checks; renderer checks formatting/lint, strings, absence of UI SDK agent attributes in binary-marked dist, replaced-library names across the maintained tree, pinned registry output and arbitrary values. `ui:check` compares the registry files with what shadcn's registry serves when it runs, so it can fail with no local change when the registry moves: regenerate and review, never revert. Historical roadmap/research, changelogs, fonts and screenshots are excluded where configured. E2E lint enforces semantic selectors and its explicit hook allowlist. types:check includes page-map proofs.

### Tests

Vitest setup follows the `ui-sdk` skill's `references/testing.md`: the jsdom stubs for the top layer, focus, animation, scrolling, layout and media (`elementFromPoint` and `elementsFromPoint` belong among them), `__UI_SDK_STRICT__` on so a development warning fails the test, Range bounds for editors and English usePage defaults. Remove body-level announcer regions after each test so delayed announcements don't leak. Renderer tests use jsdom; core uses Node. Await lazy components, use renderHook/rerender for hooks, setPlatform/checkPattern for compositions, Enter/full-date gridcells for date commits and EditorView.findFromDOM for CodeMirror changes. Stub/drive IntersectionObserver for visibility tests; mock Deferred fallback if data isn't needed and assert requested reload props. Axe disables canvas-dependent contrast in jsdom; token/browser tests own it. Keep tests independent and order-insensitive.

What to test, by what was built, as the skill's table says:

- **A composition of UI SDK's components:** what Halogen wired, not UI SDK's own behaviour: names in the page's own markup, values, callbacks and what submits, Space on every switch and checkbox, every dialog button with Cancel, focus after a dialog or menu closes, required fields submitted empty, and absent state attributes. `checkPattern` where Halogen assembles the pattern.
- **A core primitive:** `mount` from `@ui-sdk/core/testing` with `keys`, `type`, `click` and `drag`, then `checkPattern`, `checkServer` and `checkDirection`; both arrow directions, one tabbable item, Space and Enter, every state attribute; then the break-it check, with the count in the report. `@testing-library/user-event` drives a real key sequence where `fireEvent` would skip the browser's default actions.
- **What jsdom can't see:** top-layer placement, layout, a key that moves focus so the next character lands elsewhere, typeahead timing and contrast belong to the demo's E2E (`testing-halogen`).

### Upgrade the primitive stack deliberately

Read the GitHub release notes of `@ui-sdk/core` and `@ui-sdk/react` since the pin, P58's Gaps and every issue this page and the code link. Set identical exact versions of `@ui-sdk/core` in `packages/core/package.json` and of `@ui-sdk/core` and `@ui-sdk/react` in `packages/react/package.json`, so one instance of core runs, and run `npm install`, which updates the root lock file and, through `prepare`, relinks the `ui-sdk` skill and rewrites its entry in `skills-lock.json`; commit both. Read the skill again for what changed in it, and the affected installed API guides. With a verified shadcn release inspect `add --diff`, regenerate wrappers with `--overwrite` unedited and update ui:check/stack commands together; info --json must still identify ui-sdk. Adapt callers using public APIs, and remove each workaround whose issue the release closes, with its Gaps entry and boot refusal.

Run root build/check/types/test, budgets and the testing skill's E2E/axe/visual checks against a local build. Inspect every changed image and update the visual baselines; restore dist and the demo's build output before committing. Record measured budget reasons, rewrite this skill whole under AGENTS.md and document the upgrade in CHANGELOG.md. TanStack Table upgrades the same way: bump, `npm install`, commit the lock and `skills-lock.json`, and read `table-state` again.
