---
name: halogen-frontend
description: Develop Halogen's framework-free core, React renderer, conformance binding and docs preview frame. Covers package boundaries, generated types, registry and custom elements, Inertia pages and requests, forms, tables, navigation, widgets, notifications, UI SDK primitives, tokens, themes, accessibility, CSP, localization, builds, code splitting, budgets, tests and upgrades. Use for packages/, the root npm workspace and crates/halogen-react/dist.
---

# Halogen's frontend

Place code by whether it knows a UI framework (D57). `@halogenhq/core` in `packages/core` owns generated wire types, framework-free rules and stores, the registry, custom-element contract, colour map, page cards, tokens and patterns' CSS. `@halogenhq/react` in `packages/react` draws that contract with React: pages, layouts, components, hooks and thin store bindings. Its panel bundle is embedded by `halogen-react` from committed `crates/halogen-react/dist`. `@halogenhq/conformance` in `packages/conformance` supplies framework-free corpus and element suites that every renderer must pass.

Use `writing-laravel-rust-packages` for the Rust renderer contract, asset routes, import map and server props; `halogen-components` for an end-to-end component; and `testing-halogen` for test workflows. The vendored `inertia-frontend` skill covers application `resources/js`, which Halogen does not have; this skill governs the renderer where their advice differs. The docs skill owns authoring a preview's sample and alt text; this skill owns drawing its scene.

## Workspace and development

The private root npm workspace includes `packages/*`, `examples/demo` and `examples/demo/e2e`, using one `package-lock.json` and Node 24 from `.node-version`. The Forge depends on the renderer workspace and path crates. Root `lucide-static` supplies icon nodes checked by `halogen-schema`.

- Install with root `npm ci`. Verify a dependency's latest version on its registry before adding it with `npm install <pkg> --workspace <name>`; keep the root lock file.
- Root `npm run check`, `types:check`, `test` and `build` run matching workspace scripts with `--workspaces --if-present`. Use `--workspace @halogenhq/core` or another name for one workspace.
- Run `npx oxfmt` inside the package so it reads that package's `.oxfmtrc.json`. Root invocation finds no package config and rewraps files at another width.
- Core and conformance exports provide `@halogenhq/source` conditions. Renderer Vite and Vitest resolve these first to compile checkout TypeScript rather than a stale library build.
- For the demo loop, set `APP_DEBUG=true` in `examples/demo/.env` and run `npm run watch --workspace @halogenhq/react`. Debug builds read the directory at `halogen_react::React::DIST` that `embed!` embeds, so reloads see rebuilt files. Rebuild the demo's theme with `npm --prefix examples/demo run build:theme` after class changes in Halogen or demo components; the demo serves that theme in place of `app.css`.

## Framework boundary

Never name a UI framework, adapter or framework-specific library in `halogen`, `halogen-schema`, `halogen-macros`, core or conformance, including comments, stubs and tests. Root `check` starts with `neutrality:check`, enforcing:

- No whole-word, case-insensitive `react|tsx|jsx|vue|svelte` in `crates/halogen/{src,tests,resources/views,resources/lang,Cargo.toml}`, `halogen-schema`, `halogen-macros`, core or conformance. The latter packages' `.oxlintrc.json` files are exceptions because they name rejected imports.
- No `react`, `react-dom`, `vue` or `svelte` in `npm ls` for core or conformance.
- `no-restricted-imports` rejects those frameworks, `lucide-react`, `@lucide/*`, `recharts`, `@tiptap/react` and `@tiptap/vue-3`. Of their adapter families, only `@inertiajs/core`, `@ui-sdk/core` and `@tanstack/table-core` are allowed.

| Code | Location |
|---|---|
| Schema, page or host-component wire type | Rust in `halogen-schema`, exported by ts-rs to core's `schema.gen.ts`; handwritten core types only for framework JSON such as paginators |
| Conditions, values, query strings, patches, requests via Inertia `router` or `http`, formatting, image preparation, file headers, storage keys | Core, with framework-free dependencies and a Vitest test |
| Rendering, hooks, framework adapters, framework-specific icons, tables, charts and editors | `packages/react/src` |
| Shared store | Core rules and a thin renderer binding, e.g. `lib/form-store.ts` binding Inertia `useForm` |

Move framework-free code and its dependencies to core. Import it there directly: leave no re-export, wrapper or alias at an old path, and do not re-export another package's names.

## Core's sources and entries

Paths below are under `packages/core`.

```text
src/index.ts         main entry, excluding the registry and separately loaded entries
src/schema.gen.ts    generated schema, PageComponent and page props, SharedProps, VERSION, LUCIDE_VERSION
src/types.ts         handwritten types, including LayoutProps; @inertiajs/core augmentation for
                     sharedPageProps: SharedProps, flashDataType: Flash and layoutProps: LayoutProps
src/paginator.ts     Laravel length-aware, simple and cursor paginator JSON (D6)
src/components.ts    AnyComponent, isBuiltin (D1), LayoutComponent, isLayout, isPresented for View values
src/custom.ts        framework-free CustomFieldProps, CustomColumnProps, CustomEntryProps,
                     CustomWidgetProps, RenderHookProps and CustomPageProps
src/elements.ts      HalogenFieldElement and peers, HALOGEN_CHANGE, HALOGEN_LAYOUT
src/form-store.ts    JSON values, decoding, create defaults including repeater items, client runTransform,
                     uploads a submission waits for (D14)
src/field-text.ts    required mark, code-point character count, blur validation
src/table-layout.ts  column order, visibility, pins, widths and density
src/mask.ts          money and pattern masks
src/expr.ts          conditions, checked against halogen-schema's expr and field-state fixture cases
src/i18n.ts          translator, MessageKey, CLDR plurals
src/format.ts        formatDate and formatNumber in the panel locale
src/color-map.ts     COLOR_CLASSES and colorClass for every schema Color role
src/writes.ts        requests and writes in flight, withRecordPatch, failed
src/errors.ts        error statuses' titles and descriptions, including expired-download 410,
                     and refusedWriteToasts for a refused write that keeps its page
src/record.ts        keys and URLs, $title through recordTitle, $cells through cellState,
                     breadcrumbItems for server breadcrumbs
src/navigation.ts    navigationPlace, matches on activePattern, hasActiveChild and nested items
src/undo.ts          undoUrl, UNDO_ACTION, forgetUndo
src/user-storage.ts  userStorageKey, storageOwnerKey, storage reads/writes and forgetUserStorage
src/remember.ts      remembered drafts
src/toast.ts         toast queue, placement and database drawer opener
src/cache-tags.ts, csp.ts, derive.ts, login.ts, member.ts, prose.ts, url.ts, width.ts

separate entries:
src/registry.ts      host components, pages, elements, icons and editor extensions
src/upload.ts        uploadFile, UploadTarget, storedFileName, maxParallelUploads queue
src/image.ts         image preparation through @ui-sdk/core/image
src/rich-content.ts  mentions, block forms/previews and attached-image Markdown
src/chart.ts         emptiness, localized bucket labels, partial buckets, comparisons, CHART_LABELS_HOOK
src/import.ts        server-compatible file header reading and mapping
src/sortable.ts      reordering over UI SDK createReorder and localized announcements
src/table.ts         table-sort, table-group, table-search, table-pagination, table-selection, saved-views:
                     sort levels, group rows and joins, search debounce, carried/capped totals,
                     shift ranges, matching-record exclusions and saved-view queries/URLs
src/filters.ts       placement, defer/apply, visible filters, form parts, query pairs, options,
                     trashed states, summaries and chips
src/date-filter.ts   presets and range endpoints
src/query-builder.ts rules and Or groups in filter[builder], limits, operators, inverses and value kinds
src/heading.ts       withHeading: title, heading, subheading, last breadcrumb
src/record-modal.ts  RECORD_MODAL, RECORD_MODAL_VISIT and recordModalUrl (?create=1, ?edit=<key>)
src/page-cards.ts    pageCards: standalone sections/tabs/flex cards and grouped intervening components
src/tenant-menu.ts   isTenantSearchable, TENANT_SEARCH_THRESHOLD (ten), filterTenants
src/number-input.ts locale-aware readNumber and numberInputText, including currency and exact large integers
src/discussions/    discussion threads, mentions and unread messages
src/collaboration/  collaborative field document sync
css/tokens.css      light/dark tokens and both densities
css/preset.css      Tailwind theme, shadcn/tw-animate imports and patterns' utilities
css/patterns/*.css   page-header, section, toolbar, filter-trigger, selection-bar, empty-state, banner,
                     description-list, sticky-action-bar, status-badge, responsive-dialog, tile-grid
css/fonts.css       Fontsource faces
```

The exports are `.`, `./registry`, `./upload`, `./image`, `./rich-content`, `./chart`, `./import`, `./sortable`, `./table`, `./filters`, `./date-filter`, `./query-builder`, `./heading`, `./record-modal`, `./page-cards`, `./tenant-menu`, `./number-input`, `./discussions`, `./collaboration`, `./tokens.css`, `./preset.css` and `./fonts.css`. Main-entry modules join the shell chunk. Put a module there only when the shell needs it, as navigation, undo and colours do. Page- or control-specific rules use separate entries so their dependencies, including UI SDK image and drag-and-drop code, load with their consumers. An entry needs an `exports` key with `@halogenhq/source`, a `vite.lib.config.ts` input and the index's entry comment.

`npm run build --workspace @halogenhq/core` uses Vite library mode with `unplugin-dts`, one output per entry, and ships the `en` catalog that types `MessageKey`. Core peers on `@inertiajs/core`; its dependencies include `@ui-sdk/core`, Fontsource and CSS packages, and the framework-free collaboration libraries. Nothing renders. Move a library with the code that uses it; Markdown logic moving to core would take `marked` and `dompurify` with it.

Generate types by changing Rust and running `cargo test -p halogen-schema`. A stale `schema.gen.ts` is rewritten and that run fails; inspect the diff and rerun. Never edit it manually. Typed page assertions deny unknown props, so a unilateral rename breaks feature tests or `tsc`. Core Vitest runs in Node without a framework in its resolution, tokens included; tests must pass independently and under `--sequence.shuffle`.

For browser persistence use `userStorageKey(name, owner, path)`, with shared props identifying `auth.user` and the current tenant URL. Keys include both identities, e.g. `halogen:list:7:/admin/posts` and `halogen:list:7@https://example.com/admin/forge:/admin/posts`. Searches, column layouts, dashboard filters, polling and discussion positions cannot cross users or tenants. Recent-record storage pairs records with `storageOwnerKey(owner)`. Logout's `forgetUserStorage` removes `halogen:` keys except browser preferences such as `halogen:single-key-shortcuts`. Reads and writes tolerate private-window storage failures.

## Registry and element contract

Host asset modules register through the panel's single core registry, resolved by the import map. Registration itself imports no framework.

- `registerHalogenComponent(name, () => import('./map-picker'))` registers a renderer component for a field, column, entry, widget or render hook; `registerHalogenPage(name, load)` registers a page. React's `hostComponent` in `lib/registry.ts` caches one lazy component per name.
- `registerHalogenElement(name, tag, load)` registers a server `COMPONENT` name and a module calling `customElements.define`. Reject tags without hyphens, the `halogen-` prefix and duplicate names.
- `registerHalogenIcon(name, iconNode)` takes a lucide node (`[tag, attributes][]`, as in `lucide-static`'s `icon-nodes.json`) for `Icon::custom`.
- `registerHalogenEditorExtensions(name, load)` takes a module default-exporting TipTap extensions for `RichEditorPlugin::NAME`. Its `@tiptap/core` resolves through shared `runtime/tiptap-core.js`. Editors load plugins alongside their own extensions once per plugin combination; missing or failed plugins log an error and leave the editor usable.
- Registration rejects built-in names, applicable `Halogen/` names and duplicates. Reads use `registeredComponent`, `registeredPage`, `registeredElement`, `registeredIcon` and `registeredEditorExtensions`. `loadAssetModules` remembers failed modules.
- `describeMissing(t, name, urls, isBroken)` distinguishes a broken component loader, failed registering module, unregistered name and panel with no asset module, naming modules through `errors.descriptions.*`. Components render `UnknownComponent`; pages use `missingPage` and the error page inside the persistent panel layout. `hostComponent(name, broken)` catches a failing loader and draws its fallback.
- `defineHalogenElement(name)` imports once and then checks `customElements.get(tag)`. It resolves to the tag or `undefined` for failure or no definition, letting the renderer show `UnknownComponent`. Do not wait on `whenDefined`, which never settles for a module that defines nothing.

Every renderer implements `src/elements.ts`:

- Set props as element properties before connection and update them in place on every render. Element setters rerender what they read. Rename field `id` to `controlId`, page `title` to `pageTitle`, and field `ariaDescribedBy` to `describedBy` to avoid native properties and DOM ARIA checks.
- A field emits bubbling `halogen-change` with the value in `detail`; native `focusout` carries blur. A page emits `halogen-layout` for title and breadcrumbs. Header actions come from server props and are drawn by the renderer's layout.
- Use light DOM so external labels/descriptions can name controls and theme utilities reach them. Mount on `connectedCallback` and unmount on `disconnectedCallback`.

## Renderer stack and source layout

| Concern | Stack |
|---|---|
| Pages | React 19, `@inertiajs/react` 3.x |
| Build | Stock Vite 8/Rolldown and Tailwind 4 through `@tailwindcss/vite` |
| Primitives | shadcn `ui-sdk-nova`, CLI `4.24.1`, base `ui-sdk`; `@ui-sdk/react` and `@ui-sdk/core` exactly `0.1.0-beta.24` (D54) |
| Tables | `@tanstack/react-table` exactly `9.3.1` |
| Icons | `lucide-react` pinned to the schema's lucide release |
| Editors | TipTap 3: core, react, pm, starter-kit, extensions, image, table, details, highlight, mention, suggestion, bubble menu, text-align, subscript and superscript; Markdown uses `marked` and `dompurify`; CodeMirror 6 uses `codemirror`, view, state, language, lang-json and `@lezer/highlight` |
| Charts | Recharts through shadcn `chart.tsx` (D18) |
| Fonts | Self-hosted Fontsource Inter and JetBrains Mono via core `fonts.css` |
| Tests and budgets | Vitest/jsdom, Testing Library, axe-core, size-limit, conformance |

UI SDK supplies every primitive, including calendars, pickers, time inputs, sliders, menus, navigation menus and cropping. Add no other headless base, toast, command or shortcut library, and no compatibility wrapper for replaced APIs. Record gaps and decisions in the owning phase and an upstream vercel-labs/ui issue; correct stale phase specifications when implementing them. Both UI SDK packages use the same exact beta, without a caret; upgrade only through the workflow below. Never directly depend on `@tanstack/react-store` or `@tanstack/store`: duplicate stores stop table updates (TanStack #6677). Build without React Compiler while Table v9's integration issues remain.

```text
src/app.tsx         createInertiaApp, page/layout resolution, host pages, missingPage, CSP nonce,
                    html lang/dir, flash/error toasts and lazy Toasts; no provider and no CSS import
src/index.ts        host library entry
src/css/app.css     exported stylesheet
src/pages/**        PascalCase PageComponent files: Dashboard, Error, Auth/*, Resources/{Index,Create,
                    Edit,View,Related}, Pages/Show for schema and record pages
src/layouts/        app-layout.tsx persistent shell, breadcrumbs, navigationPlace and density;
                    auth-layout.tsx
src/components/     kebab-case files and families:
  fields/           controls; rich-editor/{index,toolbar,tools,extensions,custom-block,block-dialog,
                    suggestions}; file-upload and image-editor; shared ToggleSwitch; repeater,
                    builder and sortable list parts
  layouts/          light layouts, table of contents, wizard
  entries/, widgets/ widget dispatch, chart, stats-overview, table, dashboard-filters
  relation-managers/ table and relation-manager-form, reused by simple-resource modals
  columns/          column-cell dispatch, presentations, toggle/checkbox/select/text-input columns,
                    editable-cell and cell-write
  actions/          action-runner/runOptimistic, action-modal, record-actions, builtin-actions,
                    header-actions, page-header-actions
  filters/          table-filters, filters-button, filters-popup, select-filter, filter-select,
                    filter-combobox, ternary/query/date/query-builder/form filters, add-filter-menu,
                    filter-indicators
  data-table*       table, cards, row, tabs, group-row, pagination, bulk-bar, view, empty,
                    header-tooltip, polling, scroll; column-manager, saved-views-menu
  other parts       form-renderer, infolist-renderer, record-modal, sub-navigation, export-dialog,
                    import-dialog, when-shown, host-component, host-element, render-hook, icon,
                    toaster, notification-actions, command-palette, shortcut-sheet
  shell             app-sidebar, nav-main, tenant-menu, app-sidebar-header, top-navigation, nav-user
  patterns/         composed page parts
  ui/               unedited shadcn registry output
src/hooks/          use-bulk-selection, use-live-field, use-key-bindings, use-row-navigation,
                    use-list-announcement, use-filter-labels, use-query-key, use-recent-records,
                    use-shell-sidebar and peers; registry use-mobile belongs to ui/sidebar alone
src/lib/            core bindings: form-store/useFormStore, i18n/useTranslator, format/useTimeZone,
                    toast, writes/useIsWriting/useIsRequesting, registry/hostComponent;
                    pages map, table-features, client-table-features, modal-width, clipboard,
                    code-highlight shared by editor and entry
src/types/index.ts  core LayoutProps with React header-action nodes
src/corpus.test.tsx conformance binding through scenePage and SceneView
src/previews.test.tsx every committed docs sample scene rendered without unknown components or console errors
preview/scene.tsx   shared scenePage and SceneView, using the actual page components without a server
preview/main.tsx    docs frame entry; preview/index.html supplies its document
vite.preview.config.ts separate relative-path frame build
```

`lib/pages.ts` must satisfy `Record<PageComponent, …>` and `pages.test-d.ts` proves a missing loader fails `tsc` with `@ts-expect-error`. Add a Rust variant and its loader together. Non-map pages come from the registry; both renderer and element pages get `PageHeaderActions`. `HostElement` suspends on definition, lets React 19 assign properties, applies the three renamed props, listens through `onhalogen-change` and React `onBlur`/`focusout`, and falls back when no element is defined. Custom fields retain the panel's label, helper text and error.

Core `MAX_WIDTHS` handles page width; `lib/modal-width.ts` handles modal width, overriding dialog/sheet defaults from `sm`. Server defaults are medium for confirmations and slide-overs and twice extra large for modals with fields, content or footer actions.

Lay out content by its own container, never the window. Schema `Responsive<T>` has `default` and named sizes `xs` (20rem) through `7xl` (80rem). `fields/grid.tsx` emits inherited custom-property values for columns, span, start, order and choice columns, referenced by complete classes such as `@3xl:grid-cols-(--grid-columns-3xl)` for Tailwind scanning. Forms, infolists, lists (`@container/list`), cards and widget grids are containers. Only screen behavior uses `useIsBelow(ScreenSize)` from `patterns/use-breakpoint.ts`, reading theme `--breakpoint-*` through `matchMedia` from first render: sheets and mobile list cards below `sm`, and shell navigation at its configured breakpoint.

## UI SDK primitives and compositions

`components.json` selects `ui-sdk-nova`; `npx shadcn@4.24.1 info --json` reports `ui-sdk`. Files in `src/components/ui` are the CLI's thin styled wrappers, including their `"use client"` directives. Add them in `packages/react` with `npx shadcn@4.24.1 add <name>` and commit unedited. `ui:check` dry-runs the pinned CLI over every file and requires an identical skip. Formatting these files also breaks that check; `.oxfmtrc.json` excludes them. Fix registry bugs upstream and take released output.

Compose missing behavior at callers with props, parts and classes: `patterns/calendar-months.tsx`, named chip removal, named slider thumbs and select triggers, toaster placement, sidebar toggles, modal widths, `ResponsiveDialog` and colour-map roles. `components/patterns` contains shared compositions with utilities from core `css/patterns/`: `PageHeader`, `Section`, priority-plus `Toolbar` measured by `ResizeObserver`, `ActionButton` (filled/outlined/text with schema colour), `FilterTrigger`, `SelectionBar`, `EmptyState`, `Banner`, `DescriptionList`, `StickyActionBar`, `StatusBadge`, `ResponsiveDialog` and `ResponsiveDialogContent`. Cover these in `patterns.test.tsx`. A part repeated in two places becomes a pattern and shared CSS utility rather than copied classes.

Use tokens instead of arbitrary values such as `w-[13rem]` or `top-14`. `values:check` excludes registry files and a short explicit source list; remove a file from that list when its last arbitrary value goes. Add a missing token and utility instead of another hard-coded value.

Direct UI SDK imports serve parts not supplied by registry wrappers: toolbar/toggle for editors and `MenuCheckboxItem` for rich-editor menus; image-cropper; async-options; `SelectClear`; date-picker/time-input; `SliderValue`; tree; color-picker; shortcuts; core `announce`/`prepareAnnouncements`; and UI SDK `Button` in notification actions that render outside Inertia context. Prefer `components/ui` wherever it supplies the part.

### Read the installed documentation

After `npm ci`, use `node_modules/@ui-sdk/react/docs` at the repository root, matching the pinned beta:

| File | Read for |
|---|---|
| `llms.txt` | Index, rendering and shared conventions |
| `components/<name>.md` | Parts, props, state attributes and keys |
| `hooks/shortcuts.md`, `hooks/async-options.md` | Shortcut registration/hints and async options |
| `parts-and-composition.md`, `state-and-events.md`, `styling-and-animation.md`, `popups.md`, `forms.md`, `lists-and-menus.md`, `rendering.md` | Topic guides |
| `core.md` | Building from UI SDK behaviors |

Registry names can differ: ToggleGroup uses `toggle.md`, RadioGroup `radio.md`, DropdownMenu `menu.md`. The testing guide is `node_modules/@ui-sdk/core/skills/ui-sdk/references/testing.md`. Read documentation before using a part or prop absent from a wrapper; do not infer beta APIs from `dist/` or memory. Apply shadcn's `skills/shadcn/rules/ui-sdk.md` conventions:

- Compose with `render={<Link … />}`, never `asChild` or `nativeButton`. Preserve the rendered element's semantics.
- Mount no tooltip, direction, CSP or toast providers. Direction is document `<html dir>`, synchronized in `app.tsx` with locale.
- Put a Select placeholder on the root and provide `items` for data-backed options so its value labels work before opening. Sliders keep a scalar or range array shape and have a named thumb per end. Accordion/ToggleGroup values are strings, select-all uses `checked="indeterminate"`, dates are ISO strings, ranges `[start, end]` or `null`, time `HH:MM` or `HH:MM:SS`, and ComboboxChip carries its value. `onValueChange(value, details)` exposes the change reason.
- Test compositions with `checkPattern` from `@ui-sdk/core/testing`. The form select is a select-only combobox with trigger focus via `virtualFocus`. Keep ComboboxContent/List mounted without options for valid `aria-controls`; name each tablist, connect each tab to TabsContent, and include AlertDialogDescription. Top navigation uses NavigationMenu's disclosure pattern.
- Menus contain only items, groups and separators; pointer-driven item focus disrupts text inputs. Use a popover of links/buttons for a searchable tenant menu, as the menu guide prescribes.
- Supply `aria-label` where a label cannot name a control: time spinbutton groups, slider ranges, per-column searches (Search plus column label), editable cells (header), CodeMirror content, calendar trigger and navigation buttons. Catalog messages name them.
- Use a button and UI SDK's `toggleable` tooltip for explanatory text needed on touch, as table-header tooltips do.
- Popovers, menus, selects, tooltips and dialogs open in the browser top layer where declared, without portals. Child-wide CSS must skip `[popover]`, e.g. `*:not-[:where([popover])]:w-full`. Do not add `overflow-hidden` to clip a popup or `z-*` to stack it. Keep dialog forms outside enclosing forms, using `container` when needed.
- `side` accepts top/bottom/left/right/start/end, but `data-side` is physical: style `data-[side=left]`/right. Elsewhere use logical utilities.
- Style boolean presence states: `data-open`, `data-closed`, `data-starting-style`, `data-ending-style`, `data-checked`, `data-unchecked`, `data-indeterminate`, `data-pressed`, `data-disabled`, `data-highlighted`, `data-selected`. Both `data-pressed:` and `data-[selected]:` test presence; never `=true`. Animate entry/exit with starting/ending-style because closed does not preserve mounting. `data-slot` is internal and neither themes nor scenarios target it.
- `ResponsiveDialog` uses `presentation` from `useIsBelow('sm')` on opening: bottom sheet below `sm`, centred dialog above. Do not use touch-driven `auto`. Action/view modals, select-option forms and custom-block dialogs share it; filter, View and searching-filter popovers choose their sheet the same way.
- A modal makes the page inert. Follow P35 initial focus: danger confirmation heading, otherwise submit button or first field. A dialog opened by a menu returns final focus to its trigger, or the nearest surviving element.
- Localize every announcement. Wrappers pass `pendingAnnouncement={t('controls.pending')}`; combobox/command use `use-list-announcement.ts`. Announce changes not followed by focus, such as search results and wizard steps, through core `announce()` after layout `prepareAnnouncements`. Toasts announce themselves; danger is assertive.

## Pages, shell and navigation

A page's `layout` supplies title, optional distinct heading, subheading, breadcrumbs, header actions and content width. Titles follow the server's `${title} · ${panel.brandName}`. Format dates and numbers through core `formatDate`/`formatNumber`; `useTimeZone()` reads `panel.timezone`, not the browser. Instants use that zone, while calendar dates and wall times retain their named day and time.

Prefetched resource links use `linkCacheTags(panel.path, url)` and writes invalidate `resourceCacheTag(slug)` from core `cache-tags.ts`. Landing invalidation alone leaves prefetched lists stale. Use Inertia `http` rather than `fetch` for non-visit requests: options, live state, uploads, mentions, blocks, expansions and undo cleanup. It supplies XSRF and app handlers. Server-backed options use UI SDK `useAsyncOptions` on that client.

Deferred props show skeletons through `<Deferred>`. Visibility-loaded widgets and relation tables use `WhenShown`: `IntersectionObserver`, `router.reload({ only: [prop] })`, or immediate loading with `eager`, after any save. It avoids `<WhenVisible>` racing a write or repeatedly fetching a rescued prop; View lazy entries retain `<WhenVisible>` (D33). Tab badges show deferred `tabCounts`; tenant lists are optional props loaded when the menu opens.

`pages/Error.tsx` puts a member's failed visit inside the panel layout with breadcrumbs to the relevant navigation item, Go back and panel home (`panel.homeUrl` or path). Guests get a standalone page offering login. Core `describeError` supplies status titles/descriptions; 403 uses the policy message and 410 explains expiry, such as a retained export download. Missing host pages pass their own description. The home page is `pages/Dashboard.tsx`; without a dashboard, navigation pages appear as cards.

### Persistent shell

`layouts/app-layout.tsx` keeps the sidebar mounted through visits. `use-shell-sidebar.ts` reads theme breakpoints through `useIsBelow` and uses the primitive's `openMobile`; all sidebar, topbar, navigation and user-menu consumers share it. Dock at `panel.sidebar.breakpoint`, `lg` by default through `Sidebar::breakpoint`, and open as a sheet below it even for a sidebar that never collapses. The registry's own fixed `md` rule is insufficient.

Core `navigationPlace(panel)` chooses:

- Sidebar by default: `nav-main.tsx` draws remembered collapsible groups, items and nested children. Icon-collapsed groups become menus with parent children following their parent. The topbar has toggle and breadcrumbs.
- `topNavigation`: lazy `top-navigation.tsx` uses NavigationMenu for grouped items and children, links for Dashboard and ungrouped items, and marks the current group. Below the shell breakpoint it becomes an overlay sidebar; breadcrumbs move above the page heading.
- `withoutNavigation`: no sidebar; topbar brand and breadcrumbs.

`app-sidebar-header.tsx` sticks at `--topbar-height`. Search looks like a field but opens the command palette, with a `useShortcutHint` hint, followed by bell and user avatar (`nav-user.tsx`). User-menu and notification positions can move them to the sidebar footer. `withoutTopbar` places toggle and breadcrumbs above content and marks the layout so sticky parts consume no topbar height. `matches` uses `activePattern`; `hasActiveChild` marks a parent with an active descendant. Server first paint uses the same props.

The lazy tenant menu (`components/tenant-menu.tsx`, after shadcn's team switcher) renders only for `panel.tenant` with a menu: below the sidebar brand or after the topbar brand. Its trigger shows avatar/initials, label, name and chevron. The `tenancy.menu.label` popover offers links to the same page under another tenant, host `items` (links or action-runner posts to `{tenant}/tenant-menu/actions/{name}`), profile/billing, and separate registration, as supplied. On opening, request optional `tenants` through `router.reload({ only: ['tenants'] })` after `afterWrites()`, showing skeleton rows. Ten or more tenants enable core's accent-, case- and space-insensitive `filterTenants` search; use a popover instead of a menu. `withoutSwitcher` keeps items without requesting tenants. `without_tenant_menu()` omits the menu; neither surrounding `tenantMenuBefore` nor `tenantMenuAfter` hooks renders without it.

Breadcrumbs truncate. Omit a lone heading duplicate and all breadcrumbs under `withoutBreadcrumbs`. Below `sm`, show a Back to Posts-style link to the first linked crumb. The last crumb is current; core `breadcrumbItems` keeps server crumbs without URLs as text. `sub-navigation.tsx` draws record and cluster pages in a named “Pages” nav (`layout.sub_navigation`) with absolute server-authorized URLs and `aria-current="page"`. Position follows `subNavigationPosition`: start by default, end on wide screens or top; narrow layouts scroll horizontally. Cluster members begin with the cluster crumb and keep its navigation item active.

### Resource pages

Pass `heading` through core `withHeading` in each layout: supplied title, heading, subheading and last breadcrumb override defaults individually. Use record `$title` via `recordTitle` on Edit/View, toasts and recent records. Breadcrumbs begin with resource schema breadcrumbs, then nested parent list/record, list, record and page.

List, Edit, View, record pages (`Pages/Show`) and relation pages (`Resources/Related`) wrap content in SubNavigation. Related draws one RelationManagerTable: manager URLs for actions, table-only reloads, and its label in the page heading rather than a second table heading.

A simple resource's Index opens `record-modal.tsx` through URL state. New, editable rows and command-palette creation link via core `recordModalUrl` and `RECORD_MODAL_VISIT`, reloading `recordModal` alone and preserving list query/state. Only an updatable record uses `editInModal`. The modal reuses `relation-manager-form.tsx` for Precognition, conflicts, uploads and Create & create another, posts to the resource URL, and reloads records after saving. `modalAction` reads Create/Edit width and slide-over. Closing replaces the URL without modal state and clears the prop. Index lazy-loads modal, which lazy-loads form, so neither list chunk nor preload list contains form code and rows never become its Suspense fallback.

## Requests, writes and realtime

Laravel for Rust writes the whole session at request end. Overlapping requests can lose or duplicate flashed errors/toasts (U19). Core `writes.ts` serializes the relevant work using synchronous router start/finish tracking (non-GET visits are writes) and documented `http` onRequest/onResponse/onError handlers.

| API | Meaning |
|---|---|
| `isWriting()` | A writing visit is in flight |
| `isRequesting()` | Any visit/http request, or a released waiting write about to send, is in flight |
| `subscribeToRequests(listener)` | Subscribe to request starts/ends; returns unsubscribe |
| `afterWrites()` | Resolve after the last writing visit, or immediately if none |
| `afterRequests()` | Release waiting writes one at a time after all requests; reserve each turn until its request starts |
| `withRecordPatch(records, keyName, key, patch)` | Show an optimistic patch on one row |
| `failed(page)` | Detect a failed write from a flashed danger toast |

Renderer `lib/writes.ts` uses `useSyncExternalStore` for `useIsWriting` and `useIsRequesting`; the latter is exported for host writes. Follow both directions:

- Background work waits for saves. `WhenShown`, sidebar badges, notification counts, widget/list polls and chart filtering defer. Options, filter options, tenants, uploads, mentions, block previews and forgotten undo await `afterWrites()`. Apply this to added background requests too.
- Writes wait for every request. `useFormStore.send` waits while requesting, validating or live changes are pending, then sends after answers render. This includes navigation/relation badge reloads on a conflict landing before a merged retry. Saved-view writes wait and disable pending menu items. `cellWrite` and `runOptimistic` await `afterRequests()`.
- Optimistic cells/actions use Inertia optimistic visits with `withRecordPatch` over `props.records` or the embedded table's records. Send record versions; Inertia restores failed rows. Cells display values optimistically unless `withoutOptimistic`; record actions use the server-read row patch. Keep errors at the cell. Action `onHttpException` shows `refusedWriteToasts` and returns false to stay on the page. An optimistic action takes no input, closes its modal when running and does not spin its trigger. Do not invent another optimistic path.
- Form actions cannot run during a save, and live changes also wait for it.

Broadcasting uses Inertia 3 live props with its Pusher transport (`@inertiajs/core/pusher`), compatible with Reverb, rather than a separate client (D28, D33). `panel.broadcasting` carries key/host/port/scheme. After paint, app-layout imports `lib/realtime.ts`; `connectRealtime` lazy-loads `pusher-js` and calls `configureLive` once. Private-channel authorization posts through Inertia `http` to `{panel}/broadcasting/auth`. Non-broadcast panels download none of it.

Resource records and user unread counts are live props. Events contain keys and writer ID, never record data; reloads retain the viewer's policy and projection. `data-table-live.tsx` holds record updates as “3 updated · Refresh” rather than shifting rows. `autoRefresh` reloads immediately; infinite lists reset to first page. Without broadcasting, autoRefresh uses `LIVE_POLLING` (15 seconds) unless pollingInterval overrides it.

`use-live-record.ts` reloads Edit's record after requests finish; core `mergeRecord` merges untouched fields. `record-changed-banner.tsx` offers review for overlapping changes or reports deletion. `use-field-focus.ts` joins authorized record presence and sends only field paths in client events. `presence-avatars.tsx` shows three avatars plus count above the form and beside focused fields; core `fieldFocus` excludes fields some users cannot see. Broadcast notifications become toasts in each open panel.

## Forms and controls

`useFormStore` binds one Inertia `useForm` of JSON values. Core `form-store.ts` owns decoding, submission, defaults and upload waits. Controls read/write the store; `expr.ts` conditions determine state, and submissions omit hidden/disabled fields. Saves follow request serialization above.

On pages, form and infolist renderers use core `pageCards`: sections, contained tabs and flex/groups whose children each own a card stand alone; intervening components share a card. Section `aside` places headings beside fields from a form's `3xl` container. Bare column counts resolve server-side where each column retains 14rem. The table of contents sticks below the topbar and marks the section in view. Auth forms use the same schema/store: Login and reset types supply fields and `Auth/*` adds external inputs such as reset tokens.

Multi-factor pages use fixed forms. `MultiFactorChallenge.tsx` submits the final code digit or passkey result, offers recovery codes/provider switching/resending email. `multi-factor-authentication.tsx` manages factors on Profile and required-setup pages with proof per change. `lib/qr-code.ts` draws `uqr` output as one SVG path; `recovery-codes-dialog.tsx` shows codes once. Passkeys use browser parseCreationOptionsFromJSON, parseRequestOptionsFromJSON and toJSON, gated by `isPasskeySupported`, with no WebAuthn library. `fields/one-time-code-input.tsx` uses UI SDK's single native autocomplete input under slots styled like shadcn input-otp; its registry file stays out of `ui/` because adding it changes following files' client directives.

`FormRenderer` directly draws text, textarea, checkbox, toggle, light section/grid/group/flex/fieldset/fused-group layouts and content. Other controls, tabs, wizard, entries and View values use lazy `chunks` loaders. Start every schema loader, nested components included, on mount to avoid lazy-layout waterfalls. Pending fields use `FieldPlaceholder` (label plus control-height box), editors `EditorPlaceholder` (label, toolbar, body), and tabs/wizards `LayoutPlaceholder` (row plus block). Loaded chunks render immediately later; login fetches only its basic controls.

`fields/form-actions.tsx` supplies context and decides visible hint/affix/row actions. Lazy `form-action-trigger.tsx` carries menus, tooltips and confirmations, with a same-size trigger skeleton. Revealable passwords add a toggle, default autocomplete to `new-password`, and share that behavior on Profile unless `panel.withoutRevealablePasswords`.

Date/time fields combine UI SDK DatePicker/CalendarMonths with TimeControl/TimeInput or stepped-time selects when hours/minutes steps exist without a seconds step. `native` uses browser inputs. `usePickerParts` splits and rejoins UTC instants, wall times or dates in the selected zone; TimePicker and ranges share it. DateRangePicker is a core layout with two child pickers, bound by RangeField to separate values/errors and drawn on one range calendar.

Number inputs use separate core `number-input`: parse formatting-locale decimal/group separators and currency symbols, retain invalid text for server errors, and preserve integers beyond safe doubles as exact digit strings. Display plain numbers without grouping and currency with grouping/decimal precision, with its symbol beside the input.

### Repeated values and code

`repeater.tsx` supports grid cards, table rows with hidden field labels, or simple single-field items. `itemStore` writes changes back and extra-item actions use core `runTransform`. Paths include list and builder-block names for uploads/options. Builder reuses ItemList/ListItem/ItemActions, listAbilities/listEdits, alignment-aware AddButton and AddBetween. Actions include up/down, clone and optional AlertDialog delete confirmation; block choices carry labels/icons/groups, search and columns.

All list fields use `fields/sortable.tsx` over core UI SDK reordering: SortableList shares displayed order, SortableItem uses `--drag-x/y`, `data-dragging` and `data-moving`, SortableHandle supports pointer, Space, arrows, Home, End and Escape, and SortableInstructions explains keys. Announce each step assertively through localized sortableMessage, retain handle focus and commit once on drop. Upload lists and tags chips share it; tag handles stop their keys reaching the combobox.

Code editor creates one CodeMirror EditorView, replaces externally changed text and reconfigures name/description/read-only compartments. `entries/code-entry.tsx` and the editor share `lib/code-highlight.ts`, a HighlightStyle on token `-text` colours. Load the heavy code separately; only code pages download CodeMirror.

### Live state and uploads

`after_state_updated` puts `live` in the schema. `useLiveField` writes the control value then invokes store updateState on change, blur or debounce as configured. Inertia `http` posts form state to `{resource}/form-state`. Apply hidden/required/disabled/options patches, omit patched hidden/disabled fields on save, and merge values only if untouched since request. Drop responses overtaken by another change or save; toast failed requests. Keep at most one waiting change. Save first sends waiting state and waits for all answers; state changes also wait for a save.

FileUpload uploads each dropped, pasted or browsed file through core uploadFile to `{panel}/uploads`, receiving a validated token in place of the file. `trackUpload`/`uploading` holds Save, autosave and section saves; each multipart upload is its own tracked http request, leaving saves JSON.

- `UploadTarget` names resource/form (with edit record), record/resource action modal, schema-page form or page-header action. `FormRenderer.files` includes target and stored URLs from resource-form, Pages/Show and simple modal fileUrls. `actionUploadTarget` preserves the opening action for footer actions. A form without a target uploads nothing. Nested fields use shared paths such as `speakers.headshot` and `sections.sponsor.logo`.
- Display files as list, panelLayout grid or avatar, with storedFileName from fileNamesField and previews unless withoutPreviews. Stored files preview from URLs; pending ones from local files. Download/open links follow downloadable/openable; removal follows withoutDeleting. Reordering uses shared handles or reorderableWithButtons.
- Multiple uploads prepend unless appendFiles. Enforce maxParallelUploads through createUploadQueue, maxFiles and minSize/maxSize before uploading.
- Core prepareImage on UI SDK writes JPEG/PNG/WebP upright by EXIF, crops to editor choice or centered automaticallyCropTo, and scales down to automaticallyResizeToWidth. Circle corners stay transparent PNG. Other files, including GIF/SVG, pass through. Dimension/shape validation also requires upright images because the server reads header dimensions.
- Lazy image-editor opens chosen images in UI SDK's cropper with pan/zoom for circleCropper, rotate/flip and crop resizing. Shape follows imageEditorAspectRatios or imageAspectRatio, else free, with imageDimensions minima. Closing skips the image; its row holds space while the editor chunk loads.

### Rich text and Markdown

TipTap rich-editor holds HTML, optional JSON, or null for empty nullable fields; the server sanitizes it. `index.tsx` renders, `extensions.ts` matches server-allowed nodes/marks, and tools/toolbar implement grouped dropdown controls as one arrow-key tab stop, priority overflow, sticky positioning unless withoutStickyToolbar, and configured floatingToolbars. Core prose styles collapsible sections and grids alongside other rich content.

Attachments upload like file fields and insert token-bearing `data-id`; saves wait. Stored images use URLs and pending ones local previews. Custom blocks use `<div data-type="customBlock" data-id data-config>` inside named edit/remove frames. Lazy block-dialog requests blockForm and previewBlock validates through that form, returning config/preview or BlockInvalid field errors. Existing blocks call storedBlockPreview at `{resource}/fields/{name}/blocks/{block}/preview` once per editor/block/config without replaying form rules, so older records remain displayable.

Suggestions are controlled listboxes beneath typed text: arrows move, Enter/Tab choose, Escape closes. `@` inserts a mention span with data-type/id/label from searchMentions; `{{` inserts mergeTag spans with data-id name and visible braces for application substitution. Editors suspend for registered plugin extensions before rendering.

Markdown editor is a textarea, selection-wrapping toolbar and marked preview sanitized by DOMPurify; the server stores Markdown. Empty nullable values are null. Attaching an image inserts core markdownImage's `![name](token)`. After sanitation drops local URLs, withImageSources restores preview sources; save replaces tokens with stored URLs.

## Tables and list behavior

`components/data-table.tsx` uses server-driven TanStack Table v9 and initially loads only posts-list essentials. Other parts have separate chunks.

The toolbar keeps search, priority-plus actions, polling, Filters and View in one row. Lazy View holds Sort by, Group by, column manager and saved views; below the list's `md` container it absorbs filters and replaces their trigger. SelectionBar replaces the toolbar row while selected, retaining table headers.

State changes are Inertia visits preserving state/scroll and replacing history. `only` includes RECORD_PROPS (`records`, `groups`, `can`, `recordUrls`, `recordActions`, `bulkActions`, `recordVersions`, `filterIndicators`, `searchCapped`), `query` and query-dependent widget props (`queryProps`). Resource schema is a `once` prop. Relationship-filter options have a separate `filters` prop omitted by record reloads.

The server-applied TableQuery is authoritative: search, searchColumns, sort levels, group, page/cursor, perPage and filters including tab. Encode as `search`, `search_columns[email]`, `sort=-stage,published_at`, `group=stage` or `-stage`, `tab`, `page`/`cursor`, `per_page` and filterParams pairs. Clearing all filters sends empty `filter[]` to suppress defaults; empty `group=` suppresses default grouping.

Declare tableFeatures once at module scope in `lib/table-features.ts`. Define columns through `createColumnHelper<typeof features, Row>()` and helper.columns: bare mixed accessor/display arrays fail types. `useTable` takes features/columns/data, manualSorting/manualPagination, enableMultiSort, MAX_SORT_LEVELS, rowCount, controlled state and callbacks applying functionalUpdate before visits. Render via `<table.FlexRender header|cell />`. Do not destructure row/column/cell prototype methods such as getValue.

Core table-layout persists column order/visibility/pins/widths/density per user, tenant and list. Remember list query under the same owner without carried total (`withoutCarriedTotal`): sidebar/after-save visits restore it, explicit addresses win, and withoutQueryPersistence forgets it. A default saved view precedes remembered query via server redirect.

### Search, sort, groups and tabs

List and individual-column searches sit together above rows in table/card modes, named Search plus column label. without_global_search excludes a column from list search but allows its own. Placeholder uses server searchPlaceholder or core's locale Intl.ListFormat disjunction over searchLabels/searchable columns. Default debounce SEARCH_DEBOUNCE is 500 ms; searchOnBlur commits on blur or Enter. Announce result summaries (WCAG 2.2 SC 4.1.3). Engine search overflow supplies searchCapped and a status asking to refine; other server search modes do not change browser logic.

Header click sorts, shift-click adds up to five MAX_SORT_LEVELS. sortParam/sortLevels round-trip `sort=-a,b`; show arrows and level numbers for multi-sort, with aria-sort only on the first level. View's sortChoices includes default, each column/direction and the current multi-sort choice, also making cards sortable.

RecordGroup includes key/title/first row index/count in server page order (D55). groupRows drives lazy DataTableGroupRow across columns or DataTableGroupHeading above cards; collapsible groups toggle records. groupParam and joinGroups handle choice/default clearing and infinite-page joins. Typed summaries have no cells while empty. Lazy data-table-tabs keeps a row-height placeholder; active tab is query tab, defaultTab or first. badgeCount uses deferred tabCounts and badgeColor, reloaded with each list visit.

### Selection, cards and cells

`use-bulk-selection` keeps page-spanning selection; rangeKeys handles shift-toggle from the last clicked row. SelectionBar has count, Select all, Clear and bulk toolbar. Extend to every record matching list/column searches, filters and tab within selection limits. Exclusions travel as `{ all: true, except }` through exceptAfter, with the matching query. Search/filter changes clear selection; page turns preserve it. Bulk export opens the dialog with keys or all-match exclusions.

DataTableCards renders below window sm unless withoutStackedOnMobile, or at all widths with columnsLayout. It reuses TanStack rows, selection, actions and RowsContext in GridLayout/contentGrid. Checkbox and actions flank the first line. split/stack/panel (collapsible through ui/collapsible) arrange explicit layouts; otherwise Placed uses card title (fallback to record-link column), badge, one-line description and wrapping label/value meta, omitting unplaced columns. Cards are containers; title links retain tab order because rows take no focus.

recordClick page gives row links, including simple modal links only with update ability. forwardToRowLink ignores interactive controls, data-without-click and completed text selections. select/expand/preview toggle selection, expansion or lazy ViewModal. rowTint includes pinned cells and combines `$color` via tint roles or striped bg-inset.

Editable toggle/checkbox/select/text-input columns lazy-load editable-cell behind small-control skeletons. Name controls by header; toggle shares ToggleSwitch, select shows disabled choices and nullable clearing, text commits changed content on blur/Enter and restores on Escape. Editable cells own clicks and no row link. DataTable supplies CellEdit with key/version/update URL only when authorized; without it, show the value. cellWrite uses the shared request/optimistic path and shows field errors as alerts beneath the cell; landing props supply saved rows and versions.

Expansion adds a pinned ExpandToggle column. RowExpansion asks via http for Index's optional expansion prop with `expand=<key>`, retaining page URL/other props, then renders InfolistRenderer. Embedded widgets/managers do not expand. Read-only tables lack action/state/selection props and render editable columns as values; server enforcement remains decisive. Lazy empty state shows schema heading/description/icon/create/actions or host content; a narrowed empty search/filter instead offers no-match and Reset.

### Paging, counts, polling and views

Render the pager from paginator links/cursors in data-table-pagination, since simple/cursor paginators lack a count for UI SDK Pagination. Length-aware lists show numbered pages, optional first/last and Go to page under extremePaginationLinks, and All capped by maxSelectableRecords. Container thresholds are summary xl, page-size lg with label 3xl, numbered pages 5xl, Go to page 6xl; smaller lists retain previous/current/next. Hide on an empty first page; scroll to table top and focus its caption on a page turn. withoutPagination uses one page.

Core pageTurn carries total on numbered page changes to avoid recounting. cappedTotal handles countLimit and capped engine searches: capped_range (“Showing :from to :to of :count+ results”), previous/current/next only, no last/numbered/Go to page. Bulk/export read recordsTotal, null past countLimit, and cannot claim an uncounted total.

InfiniteScroll loads cursor pages of merged records and abilities when the end enters view, joining groups and leaving the URL alone. An independent list visit resets merged rows. Polling uses data-table-polling/usePoll over record props only, preserving query/selection, pausing for saves and past the first infinite page. pollingToggle adds Pause/Resume, persisted per user/tenant/list.

Client-side lists receive all records. Until lazy client-table-features loads sorted/filtered row models, the server sorts/searches; afterwards router.replace changes query/URL without a request. Tabs and filters still visit. TanStack includesString folds case but not accents and matches the input as one string, unlike server word splitting/accent folding.

Lazy saved-views-menu combines DropdownMenu, naming Dialog and delete AlertDialog. Apply own/shared views with query and column layout; save, overwrite an owned view, rename, share if policy permits, default or delete; shared views can be applied/copied. Core saved-views in the table entry builds URLs, splits own/shared, and matches active query without paging. Writes serialize and disable pending menu items. A default view redirect applies its layout on a visit without query.

### Filters

Core filters drives lazy table-filters and filter-indicators. Dropdown is default; modal also stays behind its trigger. Other layouts sit above/below from the list's 3xl, or before/after in a sidebar from 4xl through besideFrom/sidebarSide, falling behind the trigger below. FiltersPanel is a named group; isCollapsible adds Show/Hide filters. Filters button counts applied filters and lazy-loads popup with a disabled trigger until ready. Below window sm it becomes a bottom sheet; below list md filters move into View with a heading and Reset.

FiltersForm uses filtersFormSchema parts/sections/grids, columns fitting 14rem each up to default four, width and max height. With alwaysOn, show mandatory, active and user-added filters; lazy Add filter offers the rest. defersFilters follows deferFilters or defaults behind the button: Apply counts changedFilters and batches one visit. Live filter forms apply after 500 ms inactivity for rules/fields.

filterControl dispatches string component names and ignores unknown ones. Core supplies options/summaries. Multiple selects show checks and choice count. Searchable/server relationship selects and lists over SEARCH_THRESHOLD (seven) use lazy filter-combobox with search, fullscreen phone sheet and visible-row virtualization past VIRTUALIZE_THRESHOLD (100). Name trigger by label and choice. Ternary uses `1`, `0` or absent; trashed variants are Without deleted records, With deleted records, Only deleted records. Query filters are checkbox or toggle switch sending `1`.

Lazy date-filter picks one calendar range with core presets, optional DateFilter::time endpoints and `from..until` encoding via toDateRange; fields stack on phones. Query-builder uses constraints, operators/inverses and typed inputs, Or groups encoded under filter[builder][0][constraint] through readGroup/writeGroup, enforces canAddRule/canNest limits, submits complete rules only and shows a label-only chip. Custom QueryFilter::schema uses FormRenderer with filter[name][field], server validation and server filterIndicators: field-specific chips clear one field; nonremovable chips have no button. filter-indicators uses indicatorOf and server-searched labels from use-filter-labels, plus Reset.

### Export, import and dashboard widgets

Header-actions lazy-loads export/import dialogs when opened. Export offers visible columns checked, format choices and count, and uses list search/filter/tab/sort without paging, selected keys or all-match exclusions. It starts as a write to prevent cross-site triggers. Streaming files use one-time download links; queued exports finish with toast and notification.

Import offers CSV/workbook and column mapping. Core importHeaders reads first 64 KiB for CSV like the server: BOM-selected UTF-8/UTF-16, valid UTF-8 otherwise Windows-1252, nonblank headerOffset, and most frequent comma/semicolon/tab/bar outside quotes. guessHeader uses label/name/guesses. Server reads workbook headers. importMapping sends choices/guesses and omits unmapped columns so server matching applies. Link example CSV; server validates the whole file before writing.

Dashboard draws filters above widgets or in a counted header modal. Query uses filters[from]; validate before widgets, reload widget props while keeping form, search options at dashboard URL. Persist valid filters per user/tenant/dashboard (D22); no-filter visits restore them, applying none forgets them. Header actions load only when present.

Widgets use fields GridLayout: default two columns resolved to 14rem minima, spans, visibleFrom container hiding. Stats/home cards use tile-grid. Data lives in widget:{name}, immediate Deferred or whenVisible/WhenShown; a hidden chart need not load. Skeleton height follows placeholderHeight or drawing/disclosure; failed widgets offer retry independently. Poll only own prop and pause for saves.

Lazy charts use Recharts/shadcn for line, bar, area, pie, doughnut, polar area, radar, scatter and bubble. Include filter/collapse and an accessible disclosure table, hiding the drawing from assistive technology. Core chart formats short axis/long tooltip/table bucket labels, partial hollow final points and empty state. Category labels carry CHART_LABELS_HOOK. Format tooltip values by chart number format and reload only chart prop on filter.

Stats-overview shows icon/label/value, direction-coloured comparison (“+12% vs the previous 30 days”), description, sparkline and record link. Empty stats/charts use empty state. Table widgets run resource tables with offered record actions and namespaced query such as latest-posts[page]=2, reloading only their widget prop.

## Toasts, notifications and keyboard controls

Core toast.ts tells the renderer when to mount (requestToaster/hasToasts), follows page translations through toastTranslator and notificationsPosition through toastPlacement, and opens the subscribed database drawer through openDatabaseNotifications. It contains no rendering.

Lazy toaster.tsx owns `createToaster<ReactNode>()` and shadcn ToastRegion. Supply side/align classes with logical insets to stack away from the chosen edge; the registry default stacks at the bottom. The catalog's notifications.heading names the region. Each toast has status or custom icon/colour, title, text/HTML body, notification actions, optional renderer button such as Retry, and close. Colour-map surface tints and text-foreground/80 preserve body contrast.

Exported lib toast takes schema Notification plus optional button. Map danger to UI SDK error and persistent to infinite duration. Server-rendered sanitized bodyHtml uses proseClass unchanged, as in the drawer. Router flash events display all flash.toasts in order; httpException displays 429 flashed toasts or the refusal's toast. Writes staying on the page use core refusedWriteToasts with response messages or localized error-page title/message. Core failed reads danger toasts and preserves unsaved form values.

notification-actions renders URL links or router.post(runUrl, {}, { preserveScroll: true }) buttons, closing first when shouldClose. The server checks allowed schemes and returns toast/redirect. Undo reads undoUrl/UNDO_ACTION, or a named inverse such as Restore. OnDismiss invokes forgetUndo's background DELETE after writes, unless the user chose undo; wait one microtask for click identity. Undo replies “Undone.” and counts records retained because they changed or authorization was lost.

App mounts Toasts only after hasToasts, preloading toaster after layout paint so offline messages can appear; the queue holds early toasts until the region mounts. The region sits beside Inertia, using toastTranslator and UI SDK Button with buttonVariants rather than Inertia-dependent panel Button.

The bell polls unreadDatabaseNotificationsCount alone and never during writes; null means failed storage and hides the bell without failing the page. Drawer lazily requests optional databaseNotifications, including queued-export links. Broadcasting also updates the live count. action-progress renders queued runs under the topbar with progress and DELETE `{panel}/queued-runs/{id}` cancellation until the summary notification; live props refresh chunks, or usePoll refreshes during active runs while no write is in flight.

### Shortcuts and command palette

Use UI SDK shortcut syntax: mod, alt, shift in that order then key, e.g. mod+shift+p. Separate alternatives with spaces (`p mod+shift+p`); `?` is literal. Schema KeyBinding serializes this directly. `use-key-bindings.ts` registers while mounted, gives row actions a scope enabled on focus, and gates disabled/running actions through when. availableKeys is reevaluated per press so halogen:single-key-shortcuts removes single keys immediately (WCAG 2.1.4).

Keep default allowInInput modifier: modified keys work in fields, single keys do not. Topmost layers resolve collisions; controls retain handled keys. Reserved isPanel bindings are palette mod+k (or global_search_key_bindings), shortcut-sheet `?`, and resource-form mod+s. Boot checks reserve them.

Command palette uses shadcn command/UI SDK CommandDialog with fuzzy label/keyword groups and screen-reader shortcut hints. Creation opens recordModalUrl for simple resources or Create otherwise. Recent records use storageOwnerKey so identities and tenants stay apart. Global search follows recent records grouped by resource, with details and URL actions. use-global-search calls GET `{panel}/global-search` through http/useAsyncOptions: configured debounce, cancellation of replaced requests and retained prior groups. Since server matching is authoritative, palette filtering retains those results and a status counts them. Read palette bindings from panel.globalSearch.keyBindings.

Shortcut sheet lists runnable shortcuts.list at opening, including focused-row actions, and formats through useShortcutHint/formatShortcut (`⌥⇧P` or Alt+Shift+P), including ariaKeyshortcuts. Keys never come from messages. use-row-navigation matches ROW_KEYS through matchesShortcut, ignoring fields and open popups whose events bubble through rows. UI SDK #1974 matches comma/dot/slash as typed characters changed by Alt/Shift; boot refuses Alt with those and Shift with comma/dot. use-key-bindings tests cover platforms/layouts so a fixed release exposes and removes the refusal.

## Tokens, themes, hooks and CSP

Core `css/tokens.css` defines D45 light :root and dark .dark variables for colours, surfaces, lines, type, radii, elevation, layers, gaps, motion and densities. Shared base includes focus, hit-area and reduced motion. `preset.css` imports tw-animate-css/shadcn CSS and patterns, exports Tailwind utilities, emits --breakpoint-* and scans core src for classes. fonts.css declares self-hosted faces. Registry primitives use shadcn names unchanged; add tokens for roles shadcn lacks.

Use utilities alone: no hard-coded size, colour or duration. Add missing values to tokens and utilities to preset so host theme builds receive them. Use logical ms-/pe-/start-/text-start. The cross-renderer theme contract is Tailwind 4, tokens, pattern utilities and fixed data-halogen hooks; data-slot stays internal. JavaScript styling such as CodeMirror EditorView.theme/HighlightStyle reads CSS variables (`--color-foreground`, `--color-success-text`, `--font-mono`).

- Colours retain shadcn primary/secondary/accent/muted/destructive roles. Each primary/success/warning/info/danger/gray has solid bg-{c}, text-{c}-foreground, bg-{c}-hover, bg-{c}-subtle and text-{c}-text. Text/icons on surfaces always use -text for 4.5:1; solids target 3:1 boundaries/fills. COLOR_CLASSES/colorClass covers text, subtle badges, row tint, banner/toast surface, solid/outline controls, pressed toggles, checked tracks and chart marks; unnamed series use chart-1 through chart-5.
- Surfaces are background chrome, inset (muted), card and popover. border-border is decorative; border-input is the sole control boundary at 3:1 on every surface, border-border-strong marks stronger boundaries, bg-overlay backs modals. Sidebar tones use the same neutrals. Read-only controls are clear with dashed edges; disabled controls are inset with muted text.
- Body is text-sm 14/20. Roles are text-small 12/16, text-label 14/20 medium, text-section-title 16/24 semibold, text-page-title 24/32 semibold (20/28 on phones via PageHeader), text-stat 30/36 semibold. Use tabular-nums for numbers.
- Radius starts at shadcn --radius 0.375rem, deriving rounded-sm through rounded-4xl. shadow-xs through shadow-lg read elevation tokens; dark elevation uses lightness with outline/deep drop. z-raised/sticky/shell/overlay/toast order elements outside the browser top layer; top-layer popups/dialogs need none.
- Layout utilities include p-page (16px, 24px at screen sm, 32px at xl), gap-region, gap-sections, p-section, gap-y-field, gap-x-field-x, h-topbar/top-topbar, max-w-content (1280px), w-aside (320px) and min-w-column (14rem).
- Density uses --control-h/-sm/-lg, --hit, --row-h, --nav-item-h via h-control/size-hit/h-row/h-nav-item. Shell data-halogen-density comes from Panel::density. Comfortable controls/rows are 2.25/3rem, compact 2/2.5rem with narrower padding/gaps; a region can opt back to comfortable. Coarse pointers grow controls/hits/navigation to 44px. Small controls use hit-area for 24px mouse/44px coarse targets. Toolbars/pagers/tabs fit narrow containers and preserve target widths.
- Motion uses duration-fast/base/slow and ease-out/in. Reduced motion keeps fades at most 100ms, stops tw-animate slides/zooms/spins, and needs motion-reduce variants on custom transitions.
- Fonts are Inter sans, JetBrains Mono mono, system serif. assetsInlineLimit: 0 emits separate asset files because font-src self rejects data URLs.
- Core prose covers rendered/edited HTML in rich/Markdown editors, toast and drawer: headings, paragraphs/lead, lists, quotes, code, links, highlights, small print, images, rules, tables, collapsible sections and column grids side by side from sm.
- branding.rs emits a nonced style after the stylesheet. Panel::colors derives all brand slots in both modes by adjusting lightness to contrast targets; font/mono_font/serif_font override families. Components assume no token values. Server app.html first paint uses core tokens.
- tokens.test reads CSS and measures culori wcagContrast in both themes/densities: 4.5:1 text, 3:1 boundaries/rings/chart marks. Fix token failures by changing values, never lowering assertions.

### Stylesheets and host themes

`@halogenhq/react/app.css` is React::STYLESHEET and requires shipping src. Declare `@layer ui-sdk;` first so injected UI SDK behavior CSS ranks below theme utilities. Then import tailwindcss source(none), core preset/tokens and `@source '..'` relative to the stylesheet for renderer scanning wherever npm installs it.

`make:halogen-theme` uses the renderer's theme.css stub and STYLESHEET. Host themes begin with that app.css import and add source paths for host components. Panel::theme serves compiled theme instead of app.css. One Tailwind pass orders all classes so host border cannot override data-checked:border-4 through concatenation. Appearance changes only through explicit token overrides under :root/.dark. Keep fonts.css separate: panel links it before the stylesheet and preserves hashed `/vendor/halogen-react/assets/` URLs that a host Tailwind CLI does not copy.

Each core/renderer change rebuilds and commits `crates/halogen-react/dist` and the demo's `examples/demo/public/build/halogen/theme.css` from `resources/css/halogen/theme.css`; run `npm --prefix examples/demo run build:theme` after the bundle. Assets CI detects drift.

Fixed hooks are API and cannot move or be renamed: data-halogen-layout (layout root), data-halogen-navigation (sidebar/topbar landmark), data-halogen-page-header (heading/actions), data-halogen-table, data-halogen-form and data-halogen-chart-labels (category-axis labels, CHART_LABELS_HOOK). data-halogen-shell marks server first paint. Demo custom-components E2E checks the first five in each renderer; chart-widgets corpus checks labels; visual.css hides labels through the hook. docs/panels/index.md lists them. data-halogen-sub-navigation with its position remains an internal wrapper until both the public list and a scenario name it.

### Host API and shared modules

Stable host entries are `@halogenhq/core`, `@halogenhq/core/registry`, `@halogenhq/react` and `@halogenhq/react/app.css`, including patterns/tokens. Their contracts are documented under panels/index, actions/index, forms/rich-editor, extending/asset-modules and extending/renderers. Other core entries serve renderers and have no host import-map entry.

Core exports schema types (including ContainerSize, ScreenSize, Responsive), custom props, element types, formatters, translator, colours, storage keys and openDatabaseNotifications; registry includes editor-extension registration. React index exports AppLayout/LayoutProps, DataTable, FormRenderer/useFormStore, Icon, UnknownComponent, toast, hooks including useTimeZone/useTranslator/useAppearance/useBulkSelection/useIsRequesting/useIsBelow, and all patterns listed above. Exported ui parts are alert/dialog, avatar, badge, breadcrumb, button, card, checkbox, collapsible, combobox/chips/useComboboxAnchor, dialog, dropdown menu, field, input, input group, label, popover, radio group, select, separator, sheet, skeleton, switch, table, tabs, textarea, toggle group and tooltip. UI SDK needs no tooltip provider, portal or select scroll button. Button-group/calendar/chart/command/kbd/navigation-menu/sidebar/slider/toast/toggle primitives and registry useIsMobile remain internal. Export only what host code needs; its props become stable API and the public documentation list changes with index.ts.

Import maps share core, registry and @inertiajs/core plus React, jsx-runtime, react-dom, @inertiajs/react, @halogenhq/react and @tiptap/core. UI SDK core must have one instance for layers/modals/shortcuts/toasts, so neither UI SDK package is in SHARED_MODULES/import maps. Host components compose exported primitives. Scaffold extension Vite config externalizes /^@ui-sdk\//; direct UI SDK imports fail at load instead of bundling another core. A needed primitive becomes an explicit export, as the plugin guide describes.

### Content Security Policy

The document publishes `<meta property="csp-nonce" nonce="…">`; core csp.ts exposes cspNonce. style-src-elem requires it for every style element. UI SDK reads the meta itself and uses CSSOM inline styles. Pass cspNonce to createInertiaApp nonce for progress/error dialogs, charts, rich editor and CodeMirror EditorView.cspNonce. Other style elements use nonce={cspNonce}; injected-CSS libraries receive it or import CSS into app.css. style props need no nonce under style-src-attr unsafe-inline (P46). Same-origin asset modules/customElements.define need no extra directive. Demo csp.spec.ts visits all page kinds including custom elements and rejects violations.

## Messages and icons

All renderer-visible text lives in `crates/halogen/resources/lang/en.json` (D17). Core translator(props) types keys as MessageKey; components call useTranslator and layouts translator(props), e.g. t('table.empty', { label }). Counts use CLDR plural forms, such as pagination one/other. Host catalog labels arrive resolved in schema, including tenant menu links/labels, and display unchanged. Keyboard names use UI SDK hints, never catalog text.

Renderer lint-strings rejects hard-coded strings and unused messages. It skips registry ui and use-mobile defaults, which callers replace with localized props such as close/toggle aria-label. Rust-only lookups count when included in panelModules; add messages with first consumers. The script reads Rust linewise, so keep custom-validation text on the Message::new( line. Vitest mocks usePage with en by default.

Schema Icon names are verified against lucide-static icon-nodes at LUCIDE_VERSION; lucide-react pins that version and runCorpus verifies it. icon.tsx lazy-loads lucide DynamicIcon; custom names use registered nodes via lucide Icon or same-size placeholders. Renderer icons import lucide by name. Replaceable icons use AliasedIcon reading panel.icons; add missing IconAlias variants in schema. Built-in action aliases, including restoreAction/forceDeleteAction, live with builtin-actions and load with actions. Server menu items lacking icons use place-appropriate fallbacks.

Each icon becomes `assets/icons/<name>-<hash>.js` served immutable. A separate icon-runtime chunk keeps hashes/cache stable across panel-code changes (D13).

## Scenes, conformance and docs frame

Conformance peers on Vitest, Testing Library DOM and axe-core, following Refine's ui-tests model without any framework. Supply mount(scene, container) over real renderer components for form, infolist, list (query/groups/paginator/tabCounts/searchCapped), widget, render-hook and custom-page scenes.

- runCorpus({ mount, lucide }) registers each case across all corpus versions, retaining N-1 rendering. It drives fireEvent, checks role/label/text including panel messages, and allows data-halogen hooks only when the hook itself is tested alongside whole text. It rejects console errors, unknown components and WCAG 2.2 A/AA axe violations, and requires lucide equal LUCIDE_VERSION.
- runElements({ mount }) registers one plain element fixture per kind. It verifies naming/property delivery, halogen-change and focusout, column/entry values, widget/hook props, and page halogen-layout plus server header-action modal/run, with axe.
- Generate corpus through `cargo test -p halogen --test corpus` from real builders. halogen-schema corpus.rs verifies frozen version checksums and query kinds. Never hand-edit cases or frozen files. Additional cases for a frozen version go in separate files, as table-query, filter-forms, filter-layouts, table-pagination, saved-views, editable-columns, soft-deletes and table-counts do. Add their v{N}.sha256 lines with `shasum -a 256 *.json > ../v{N}.sha256` from that version directory, preserving frozen lines.
- Corpus covers page content, not shell shared props. Navigation/user/tenant menus need app-layout/tenant-menu renderer tests and demo E2E with axe.

React binds both suites in src/corpus.test.tsx. Its mount uses preview/scene.tsx: scenePage supplies usePage props (en/UTC panel context and scene data), and SceneView renders FormRenderer, DataTable or relation-manager table, InfolistRenderer, Widgets, RenderHook and custom-page layout/PageHeaderActions. Tests mock visits and visibility/deferred/head handling rather than run a server; chart scenes disable ResizeObserver so Recharts uses an initial size in jsdom. Rust `crates/halogen-react/tests/conforms.rs` separately calls assert_renderer_conforms::<React>() on the bundle.

### Preview entry and protocol

The docs frame uses this same scenePage/SceneView. Its sources are preview/index.html and preview/main.tsx, built by vite.preview.config.ts:

```shell
npm run build:preview --workspace @halogenhq/react -- --outDir <folder>
```

This is a separate Vite root with relative base `./`, no public directory and separate font assets. Default output is preview/dist; the frame is outside the panel bundle and published package. The website builds it from committed sources/scenes, embeds one frame under each previewed docs sample and makes light/dark PNGs without running Rust. Every frame on a page is the same document, so the browser fetches its scripts, stylesheet and fonts once and each frame adds only its scene's chunk; keep scenes as lazy glob imports so that stays true.

The entry imports panel CSS and core fonts, loads `examples/shop/previews/<section>/<page>/<n>.json` (the page's `n`th fenced block) through import.meta.glob using `?scene=forms/text-input/3`, and errors for an unknown scene. Initialize dark mode from `?appearance=dark`. Boot createInertiaApp with an explicit page over scenePage, resolving to SceneView; it does not use the production app entry.

Inertia owns document history, so embed in an iframe, isolating the site's router and Tailwind from the panel. Cancel every visit with router's before listener. Set Inertia http's client to answer only `fields/{field}/options` from scene.options by decoded path, filtering labels case-insensitively by search; missing options and all other requests throw HttpNetworkError. Local controls can change, but no server-backed saves, sorts or hooks can be demonstrated.

Listen only to the parent window for `{ halogenPreview: { appearance: 'light' | 'dark' } }`. ResizeObserver posts `{ halogenPreview: { height } }` to the parent as document height changes. Keep these message shapes aligned with the website embed. src/previews.test.tsx eagerly loads all committed scenes, checks at least one exists, and renders each through SceneView/scenePage with lazy content awaited, failing on an unknown component or console error. Scene generation and missing-record checks belong to Shop's docs_previews test, described by the testing skill.

## Build outputs and loading budgets

`npm run build --workspace @halogenhq/react` (also root build) writes committed crates/halogen-react/dist at base `/vendor/halogen-react/`: app.js, app.css, fonts.css, manifest.json (`build.manifest`) and hashed assets. Runtime inputs mirror Rust SHARED_MODULES: halogen-core, halogen-core-registry and inertia-core from halogen/plugin.rs, plus React/jsx-runtime/react-dom, inertia-react, halogen-react and tiptap-core from React's contract.

Use preserveEntrySignatures strict so entries/chunks share modules without importing app.js or runtime/*.js, which could load another instance at an unversioned URL. React CommonJS entry wrappers are the config's only generated modules, spelling installed export names. app.js is the shell-chunk facade; stylesheets are independent named inputs so scripts do not load them. assert_renderer_conforms validates files/manifest/shared entries; asset-delivery E2E validates browser delivery.

Commit the whole hashed set and demo theme after rebuilding. Content and import hashes propagate names, including to the shell. Assets CI rebuilds and compares both. Core/conformance library builds write their own dist; React build:lib uses vite.lib.config.ts and keeps React, Inertia, core and dependencies external for host code. A visible change also regenerates and inspects demo visual baselines under __screenshots__/react as testing-halogen describes.

### Splitting policy

Use standard import()/React.lazy, each naming a single module; let Rolldown split shared code without custom machinery. Load only when needed:

- Action/view modals and simple-resource modal then form; export/import dialogs.
- List editable controls, filter panel/chips/popup/combobox/date/query-builder/custom-form/Add-filter, View/column-manager/Views, selection bar, header tooltip, tabs/groups, cards, expansion, empty state, polling, infinite scroll and client row models.
- Top navigation, tenant menu, palette, shortcut sheet, chart and dashboard actions.
- Nonbasic controls/layouts, form-action triggers, image editor, block dialog, code entry and toaster.

A list loads no form controls before an editable cell/custom filter needs them. Login needs text/checkbox only. Pages each have a map loader. CodeMirror is roughly 103kB gzipped in shared code-highlight, fetched only for editor/entry. Heavy core entries stay apart from the main shell entry, including number-input for input-only parsing, and sortable/table/filters shared by consumers. vite.config's documented codeSplitting.groups are icon-runtime, app (src/app.tsx and imports) and field (UI SDK input/context/text-control, core input/forms and panel field/input with their kernel); other UI SDK entries split per component.

All budgets measure gzipped JavaScript. Measure a heavy dependency in build output before adoption. Increase a budget only by the measured amount, with reason in the phase spec and commit. Features absent from the posts list's first render need separate chunks and sized placeholders or disabled triggers while loading.

The browser first-load test in posts-table.spec.ts includes demo asset modules, annotates measured size and requires login below 240 KB. `npm run size --workspace @halogenhq/react` checks package.json's three size-limit entries in assets CI:

| Bundle | Current limit |
|---|---|
| Shell app.js plus app, Rolldown and icon-runtime | 131.7 kB |
| Posts Index and data-table chunks | 34.6 kB |
| Posts whole first load including imports and icons | 344.13 kB |

The main table chunk holds initial toolbar/search, sticky header/pins, column groups, cell presentation, sort levels, row clicks/tints and pager/recordsTotal. Index holds sub-navigation and modal loaders. Extra splitting can cost more preload-list bytes than it saves (P38 T38.9); measure changes rather than assuming savings. The whole-load entry explicitly names imported chunks/icons, sometimes counting later dialog/select chunks sharing a glob name. Keep globs aligned with manifest static imports for app, app-layout and Resources/Index. Read package.json for authoritative limits before changing them.

## Checks, tests and upgrades

Root check begins with neutrality, then workspace checks. Core/conformance run oxfmt/oxlint (D4) and restricted imports. React runs:

- oxfmt/oxlint, refusing static/dynamic imports of replaced libraries with replacement guidance.
- lint-strings as above.
- bundle:check, text-grepping binary-marked dist for data-agent- from UI SDK agent/observe/history code. Agent bridge stays outside v1 (D54).
- tree:check, checking tracked/untracked renderer src/package.json, core, dist, E2E, docs, skills/bundled skill, READMEs and SECURITY for replaced-library names. Bracketed patterns avoid self-matches. Skip fonts/screenshots, CHANGELOG, docs/project/changelog and roadmap/research history.
- ui:check for exact pinned registry output; values:check for arbitrary values outside registry/use-mobile/tests and its explicit shrinking exception list.

E2E check runs oxlint's JS plugin eslint-plugin-playwright/no-raw-locators with only allowed data-halogen hooks; see testing-halogen. types:check runs tsc for every workspace including page-map type tests.

Render tests declare jsdom; core runs Node. vitest.setup fills jsdom's missing top layer, focus, animation, layout, scroll and media APIs from UI SDK's testing guide: show/hidePopover, getAnimations, scrollIntoView, checkVisibility, getClientRects, ResizeObserver, desktop matchMedia and visible popover content. It supplies Range bounds for ProseMirror scrolling, mocks usePage with en/no user, and enables __UI_SDK_STRICT__ so warnings fail tests. Override page props through vi.mocked(usePage).mockReturnValue. After each test remove body-level data-ui-sdk-announcer regions outside cleanup; delayed messages otherwise leak into later tests, while removed regions safely receive their pending messages.

For renderer tests:

- Use setPlatform apple/other for keyboard and checkPattern for compositions.
- Commit date input with Enter, or select a calendar gridcell by full date. Dispatch CodeMirror changes through EditorView.findFromDOM; jsdom cannot type contenteditable.
- Await lazy components with findBy or an async render helper before synchronous reads so cold and warm chunks both pass.
- Axe uses WCAG 2.2 A/AA tags with color-contrast off in jsdom (no canvas); token tests own contrast. See tenant-menu/discussion tests.
- Use renderHook/rerender for hooks; stub IntersectionObserver with vi.stubGlobal and drive its callback for visibility tests. Mock Deferred to fallback if no data is needed. Spy on router.reload/only for requested props. Keep every test independent and order-insensitive.

### Upgrade UI SDK deliberately

1. Read vercel-labs/ui release notes for both packages since the pinned beta, and revisit P58 Gaps and issue #1974.
2. Set the same exact version in renderer/core manifests and run root npm install for the lock file; do not use ranges.
3. Read installed docs for every affected API, including menus and cropper.
4. With the latest verified shadcn CLI, inspect `npx shadcn@<version> add <components> --diff` in packages/react, then regenerate with --overwrite unedited. Update ui:check and this skill's stack/commands together. Confirm info --json still reports ui-sdk and adapt callers.
5. Run testing-halogen's full checks: root check/test/types:check/build, budgets and E2E with axe/visual baselines. Inspect changed images; rebuild and commit dist, demo theme and changed baselines.
6. Record measured budget changes with reasons. Rewrite this skill whole under AGENTS.md and record the upgrade in CHANGELOG.md.
