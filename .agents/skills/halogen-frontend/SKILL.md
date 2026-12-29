---
name: halogen-frontend
description: Develops Halogen's npm packages. Covers the framework-free core, the React, Vue and Svelte renderers and the conformance package, the boundary between them, the types generated from the contract, core's entries, the host registry and custom elements, the persistent shell, the side panel, the assistant, its shared context and the screens, Inertia requests and their order, optimistic writes, realtime, forms, suggestions, uploads and editors, lists, filters and widgets, UI SDK (with the ui-sdk skill) and TanStack Table (with table-state), tokens, themes, CSS hooks and CSP, the catalog and icons, the docs' preview frame, the bundle with its chunks and their sizes, the copies that CI commits, the lints, the tests and the upgrades. Use for any change in packages/, the root npm workspace, or the bundle's, the stubs' and the catalog's copies in rust/, go/ and php/.
---

# Developing Halogen's frontend

Start with the package that owns the change (D57).

| Package | Responsibility |
|---|---|
| `packages/core` (`@halogenhq/core`) | The wire types, shared rules, stores, sessions, registry, custom element contract, colours, tokens, pattern styles and the English and Vietnamese catalogs (D82) |
| `packages/react`, `packages/vue`, `packages/svelte` (`@halogenhq/<renderer>`) | The renderers: pages, layouts, components and hooks over core, in one framework each |
| `packages/conformance` (`@halogenhq/conformance`) | The suites every renderer passes |

Use `halogen-components` for a feature from builder to demo and `testing-halogen` to choose its tests. The backend package skills cover assets, import maps and page props.

| Read | For |
|---|---|
| [references/forms.md](references/forms.md) | The form session, fields, uploads, editors, multi-factor forms |
| [references/lists.md](references/lists.md) | Tables, queries, rows, filters, saved views, exports, widgets |
| [references/ui-sdk.md](references/ui-sdk.md) | Choosing, composing, building and upgrading UI SDK's parts |
| [references/design-system.md](references/design-system.md) | Tokens, colours, density, patterns, themes, CSS hooks, CSP |
| [references/preview-frame.md](references/preview-frame.md) | The docs' preview frame and its protocol with the website |

Two skills come with the packages that they describe, linked into `.agents/skills` by the root `prepare`. Load `ui-sdk` before you change an interactive control, a primitive or a keyboard behaviour, and `table-state` before you change how the list holds, reads or subscribes to its table's state.

## The workspace

One npm workspace with one lock file covers `packages/*`, `examples/forge/frontend`, `examples/forge/plugins/redirects` and `conformance/browser`. Node's version is in `.node-version`, a dependency's in its manifest. Check a version at its registry, then `npm install <package> --workspace <name>`.

- Vite and Vitest resolve `@halogenhq/core` through the `@halogenhq/source` condition, so the renderer sees an edit to core without a build.
- Format from inside the package, so that `npx oxfmt` reads its `.oxfmtrc.json`.
- `npm run watch --workspace @halogenhq/react` builds the panel into `packages/react/dist/panel` on each change. To see a change in The Forge, run `npm run copies`, which builds it whole and copies it into every backend, then set `APP_DEBUG=true` in `rust/examples/demo/.env`, which serves the crate's bundle from disk, or build the Go Forge again, which embeds it. `npm run copies:restore` puts the committed copies back.

## The framework boundary

The contract, the conformance data outside the browser suite, `@halogenhq/core`, `@halogenhq/conformance` and each backend's packages outside its renderers' (`rust/halogen-<renderer>`, `go/<renderer>`, `php/<renderer>`) and its examples name no UI framework, adapter or framework library, in code, comments, data, stubs or tests. Review holds the words. Two checks hold the code:

- `no-restricted-imports` in the root `.oxlintrc.json`, which refuses a framework's import outside a renderer.
- `neutrality:check` in the root `package.json`, an `npm ls` that finds no framework under core or the conformance package.

Core may depend on the core packages of Inertia and UI SDK, and on what draws nothing: `marked` and `dompurify` for Markdown, `eventsource-parser` for the assistant's stream, `libphonenumber-js` for phone numbers, `yjs` and the framework-free packages of TipTap for the rich editor. A rule that the renderers share belongs in core, with its dependency and its test. A renderer imports it from core, with no alias or re-export in between.

| Concern | Owner |
|---|---|
| Schema, page and shared props, records, flash, errors, query string, uploads, broadcasts, the assistant's stream and screens | `contract/v1`, which `npm run contract:types` writes into `contract.gen.ts` |
| A host's or a plugin's component props | The `<name>.schema.json` beside the component, typed by its project's `types:halogen`. `props:types` types those of The Forge and Shop, in `examples/*/schemas` |
| Interface messages | Core's English keys and complete `en` and `vi` translations (D17, D82) |
| Conditions, values, patches, requests, formats, storage, image and file rules, sanitizing | Core |
| A keyboard or pointer behaviour that UI SDK lacks | A core primitive over `@ui-sdk/core`, drawn by the renderer |
| What a component decides of its data: a class that depends on it, the columns that show, where a row leads, a chart's rows | A function of core, beside its test |
| The rich editor's document, extensions and tools | Core, over TipTap's own packages. The renderer binds them to TipTap's adapter for its framework |
| Markup, static classes, focus, contexts, icons, the chart, calendar, code editor and table libraries | The renderer |

Never edit `contract.gen.ts`. A definition's `title` names its type, and `testing-halogen` has the recipe for a change to the wire.

## Core

`packages/core/src/index.ts` lists the exports of the main entry, which loads with the shell. Everything that a lazy part alone needs goes in an entry of its own.

**An export is a promise** that holds until the next major, unless it has `@internal`.

- In the main entry, what a component or a plugin may use comes first and the renderers' part after it. Put `/** @internal */` above the declaration of the second kind. The build keeps it in the types.
- `/** @module @internal */` heads an entry that only renderers import. An entry with both kinds marks each declaration.
- What gets a promise is on `docs/shared/javascript-packages.md`, in the table of its section `#internal`. Add it there, or mark it.
- Export only what a renderer, a suite or a host imports. A test imports the rest from its own module.
- Nothing in a renderer's `index.ts` is internal.

| Modules | Responsibility |
|---|---|
| `contract.gen.ts`, `types.ts`, `broadcast-events.ts`, `version.ts` | The wire's types, Inertia's augmentation, the broadcasts' names |
| `components.ts`, `custom.ts`, `elements.ts`, `host-form.ts` | `isBuiltin`, `isLayout` and their like, `placement`, `unreachable`, what an operation shows, the props that a host's component or element gets, and the form that it reads and writes |
| `form-*.ts`, `field-text.ts`, `expr.ts`, `mask.ts` | [Forms](references/forms.md), the assistant's suggestions among them |
| `page-parts.ts` | Which chunks start early, of the renderer's own `import()` maps: a page's by its props (`pageStarter`) and a form's by its components (`startControls`) |
| `part-load-error.ts`, `report-failure.ts`, `focus-first-empty.ts`, `relation-managers.ts` | A part whose code didn't arrive and its retry, a host component's failure as the window's `error` event, the field that a dialog's form focuses, the prop of a related table |
| `table-*.ts`, `saved-views.ts`, `record.ts`, `rows.ts` | [Lists](references/lists.md) |
| `writes.ts`, `errors.ts`, `undo.ts`, `cache-tags.ts` | Requests, their failures and what they invalidate |
| `navigation.ts`, `slow-visits.ts`, `toast.ts`, `toast-options.ts`, `session-ended.ts`, `panel-update.ts`, `leaving.ts`, `stuck.ts`, `scroll-edges.ts`, `login.ts`, `member.ts` | The shell's rules |
| `assistant-context.ts` | What a page offers to share with the assistant's message, and the suggestions that come back to a shared form |
| `user-storage.ts`, `remember.ts`, `remembered-query.ts` | What the browser keeps, by user, tenant and path |
| `key-bindings.ts`, `breakpoint.ts` | The shortcuts that a user leaves on, and the media query of a theme's breakpoint |
| `i18n.ts`, `format.ts`, `color-map.ts`, `css-hooks.ts`, `width.ts`, `csp.ts`, `url.ts`, `search-fold.ts`, `json.ts` | Messages, values, looks and small rules |

| Entry | What it holds |
|---|---|
| `./registry` | The host's components, pages, elements, icons and editor extensions |
| `./form-session`, `./form-layout`, `./page-cards`, `./grid`, `./sortable` | A form's session, which of its layouts hide and what they count, its cards, grids and reordering |
| `./realtime` | The panel's connection, a record's presence and its live form |
| `./upload`, `./image`, `./rich-content`, `./date-time`, `./number-input`, `./phone`, `./collaboration` | What one kind of field needs |
| `./form-control`, `./choices`, `./list-fields`, `./markdown-edit` | A control's props and the focus after an error, the options of a tree, a repeater's and a builder's items, the edits of a Markdown toolbar |
| `./table`, `./rows`, `./filters`, `./date-filter`, `./query-builder`, `./import` | A list's parts, with the places of a card's columns in `./table` |
| `./rich-editor` | The rich editor's extensions, tools, triggers and value, on TipTap |
| `./rich-editor-collaboration` | A collaborative editor's shared document and carets, which load Yjs |
| `./dashboard-layout` | Where a widget goes on a dashboard that its user arranges, the widths that it offers, and the writes |
| `./board`, `./calendar` | Where a card or a record goes on a board and a calendar, and what the move writes, with a calendar's events, options and keys |
| `./record-summaries` | The summaries that a client-side table adds up over the records that it holds |
| `./action-run` | The actions of a page: their modal and their runs |
| `./password-confirmation` | The question before an action that requires a confirmation: when to ask, and what the renderer's dialog shows |
| `./action-items` | The actions that a header and a row show, their words, how a trigger and its button look, and a record's runs |
| `./action-link` | An action's modal that a page's address asks for, as `?action=publish&record=12`, which the page opens once as it shows and then drops from the address. A tool's answer links there for a run that only the page's form can finish |
| `./assistant` | The assistant's conversation: its requests, its stream and its session |
| `./assistant-context` | What a page offers to share with a message, which the shell's button, a form and a list's selection offer and the composer reads, out of the shell's entry |
| `./screens` | The data of each part of a screen. Its writes are the panel's visits |
| `./markdown` | Markdown made safe: a field's or an entry's (`renderMarkdown`), and what the model wrote (`renderAnswer`) |
| `./side-panel` | The handle that sizes the side panel |
| `./codes` | The codes of a standard by the names that `Intl` gives them, for a select of codes and for a value that shows one |
| `./chart`, `./chart-shape`, `./chart-layout` | A chart's marks, height and formats, the rows and series that its drawing gives its library, and the scale and places of a drawing without one. The last two load with the drawing |
| `./cn` | The one `cn`, over the preset's merge tables |
| `./value-look` | How a column and an entry show each value, and the entry that shows what a form's field holds |
| `./fit` | How many controls a row has room for |
| `./error-page` | What the page of a failed visit says, and the page it leads on to |
| `./formatted-value`, `./heading`, `./activity`, `./ai-access`, `./record-modal`, `./tenant-menu`, `./discussions`, `./database-notifications`, `./multi-factor-authentication` | Other parts that load on their own |
| `./lang/en.json`, `./tokens.css`, `./preset.css`, `./fonts.css`, `./plugin.css` | The catalog and the stylesheets |

A JavaScript entry is an `exports` key with its `@halogenhq/source`, `types` and `import`. `vite.lib.config.ts` reads the keys, so nothing else lists them.

Browser state is scoped by `userStorageKey(name, owner, path)`, whose owner comes from `auth.user` and the tenant. Logging out calls `forgetUserStorage`. Handle a storage that the browser refuses.

## The host's registry

An asset module registers without importing a framework, and the import map gives it the panel's own copy of the registry.

| Registration | What the loader gives |
|---|---|
| `registerHalogenComponent(name, load)` | A field, column, entry, filter, layout, widget or render hook |
| `registerHalogenPage(name, load)` | A page |
| `registerHalogenElement(name, tag, load)` | A module that defines a lowercase tag with a hyphen, outside `halogen-` |
| `registerHalogenIcon(name, iconNode)` | The nodes of an icon that the schema names `custom:<name>` |
| `registerHalogenEditorExtensions(name, load)` | The rich editor's extensions, for the plugin of that name |

- A name registers once. A built-in's name and the `Halogen/` prefix are refused.
- **What fails stays local.** A module, a component's code or an element that doesn't load is logged, and its place says why through `describeMissing`. The rest of the panel works.
- **`loadHostComponent(name)`** starts a component's code, and its promise settles on a failure too. A page's resolve awaits it for what must paint with the page, since a lazy component suspends once even when its code is there.
- **`defineHalogenElement(name)`** resolves to the tag, or to `undefined` when the module fails or defines no such tag. A renderer may suspend on the promise.
- **An element** gets its props as properties, before it connects and on each render. `elements.ts` is its contract: the property names that differ, `halogen-change`, `halogen-layout`, and a layout's `child-<n>` slots. Every renderer implements it, and `runElements` checks it.
- **A screen's `widget` part** draws a host's widget by the `component` that its part names, with `{ widget, data }`, as the dashboard does.

## The renderers

React, Vue and Svelte draw the same panel, from the same schema, with the same words, classes, focus and keys. A change to what one draws goes into all three in the same pull request, and the corpus, which each draws in its tests, holds them together. Start with React, whose files the others follow name by name.

This skill and its references name React's files and hooks. The others have them at the same path, with these differences:

| | React | Vue | Svelte |
|---|---|---|---|
| A component | `text-entry.tsx`, with named exports | `text-entry.vue`. A React file of several components is a folder of its name, with a file each and an `index.ts` | As Vue, in `.svelte` |
| A page | `pages/Resources/Index.tsx` | `pages/Resources/Index.vue` | `pages/Resources/Index.svelte` |
| A hook | `hooks/use-selection.ts` | A composable, `lib/use-selection.ts` | A rune module, `lib/use-selection.svelte.ts` |
| What a hook returns | The value | A ref or a computed | An object with `current` |
| A changing value that a hook takes | The value, on each render | A ref or a function | A function |
| Content that a component takes | A prop or `children` | A slot | A snippet |
| A page's layout | A property of the component | `defineOptions({ layout })` | `layout`, exported from `<script module>` |
| A lazy part | `lazyExport(load, 'Part')` under `suspense.tsx` | `lazyPart(load)` under `suspense.vue` | `lazyPart(load, 'Part')` under `suspense.svelte` |
| A core session | `useSnapshot`, over `useSyncExternalStore` | `useSnapshot`, a computed over a shallow ref | `useSnapshot`, a `$derived` over `$state.raw` |
| The panel's contexts | `PanelProvider` | `providePanel(app)` | `providePanel()` |
| Text that may differ as it hydrates | `suppressHydrationWarning` | `data-allow-mismatch` | Nothing to write |
| Tests | Testing Library for React, `.test.tsx` | Testing Library for Vue, `.test.ts` | Testing Library for Svelte, `.svelte.test.ts` where the test holds runes |

- **Write each in its own idiom,** and never copy React's memoization. Vue and Svelte follow what a component reads, so `memo` and `useCallback` have no counterpart, and `useMemo` is a `computed` or a `$derived`.
- **A rule of data that you would write three times** goes to core first, with its test.
- **A bug in one** is looked for in the other two.

| Path in `packages/react/src` | What it holds |
|---|---|
| `app.tsx` | The Inertia app: the page's resolve, the asset modules, the toasts, the failed visits |
| `index.ts`, `css/app.css` | The host's API and stylesheet |
| `pages/`, `layouts/` | A file per page of the contract, the panel's layout and the guests' |
| `components/shell/` | The sidebar, the bars, the palette, the user's and the tenant's menus |
| `components/form/`, `fields/`, `layouts/`, `entries/` | A form's and an infolist's parts |
| `components/table/`, `columns/`, `filters/`, `widgets/`, `relation-managers/` | Lists, dashboards and related records |
| `components/actions/`, `discussions/` | Actions with their modals, and a record's discussion |
| `components/assistant/`, `screens/` | The assistant, and the screens that it composes |
| `components/patterns/`, `components/ui/` | The shared compositions, the side panel among them, and the registry's primitives with Halogen's classes |
| `hooks/`, `lib/` | Bindings of core, `registry.ts`, `http.ts`, `toast.ts`, `pages.ts`, `page-chunks.ts`, `cn.ts` |
| `../preview/`, `../stubs/` | The docs' frame, and the source of the generators' templates |

- **Names.** Pages are PascalCase, after their page component. Everything else is kebab-case. In React it has named exports, and pages and layouts are default exports.
- **Pages.** `lib/pages.ts` has a loader for each `PageComponent`, and `tsc` fails without one. A page imports its layout and sets it as Inertia's `layout`, with the layout's props from its own.
- **Lazy parts.** `lazyExport(() => import('./part'), 'Part')` of `lib/lazy.ts`, under `@/components/suspense`, never React's own `Suspense`: that boundary's fallback counts as loading, which the preview frame and the tests wait for. Mount `Loading` beside an import that no boundary covers. `Suspense` also keeps a part whose code didn't load in its place with **Try again** (`error-boundary.tsx`), and the layouts keep a page that throws. A part that the response names also starts before it draws ([The bundle](#the-bundle)), and its fallback has its size.
- **JSON.** `getJson` and `useJson` of `lib/http.ts`, over core's `requestJson`, which sends the XSRF token. It goes out at once, beside any visit.
- **Sessions.** Core's sessions (`createListSession`, `createActionRun`, `createConversation` and their like) hold a part's state with `subscribe`, `getSnapshot`, which answers the same object until something changes, and `setOptions`, which the renderer calls after each render. `useSnapshot(session, select)` of `hooks/use-snapshot.ts` reads one.
- **Classes.** One `cn`, from `@/lib/cn`, merges every class, the registry's components included, whose `cn` package the Vite configs alias to it. It is core's (`@halogenhq/core/cn`), whose tables come from the preset: `npm run cn:tables` in `packages/core` writes `cn-tables.gen.ts`, after any change to a name in `preset.css`. `cn.config.mjs` holds only what the preset's `@theme` can't say.
- **Sizes.** Content follows its container (`@container`), never the window. `useIsBelow(screen)` is for what must switch with the window, as a popover that becomes a sheet on a phone.
- **Files** split by concern near 600 lines. A module that one side loads lazily has no static import on the eager side.
- **React Compiler** stays off.

`src/index.ts` is the host's API, with the same names in every renderer: the layout, `FormRenderer`, `useFormStore` with `useFormSelector`, `useFormContext`, `usePanel` and `useAuth`, the patterns, the primitives that a host composes, `toast` and the hooks for locale, time zone, translation and writes in flight. Export what a host needs, not what exists. A component of the list stays internal.

**`useFormContext`** gives a host's component core's `HostForm` of the store around it, never the store. The form renderer, each item of a list field, a related record and the render hooks of a form provide it, and `HostElement` passes it on as `form`.

## Pages and the shell

The layout stays mounted across visits, with the sidebar's scroll, groups and focus.

- **A page resolves** with the panel's asset modules and the code of the render hooks that paint with it. `renderHooksOn(page)` picks the hooks by page and resource. Its layout is an import of its own, so the manifest lists it and the backends preload it. Only the error page's is chosen as it resolves.
- **A hook with `propsKey`** above the page's content (`isAboveContent`) gets its props with the page, in `pageHookProps`. Any other gets them from the optional `renderHookProps`, once it scrolls into view.
- **An error page** draws in the layout for a member, and alone for a guest.
- **A slow visit** to another page shows a skeleton after `SLOW_VISIT_DELAY`, headed by the label of the navigation's item when it goes to one. The skeleton sticks over the page that the visit leaves, which turns invisible and keeps its height: in a shorter document the browser would scroll up, and Inertia would save that place for Back. `awaitsAnotherPage` leaves out prefetches, partial reloads and writes.
- **What the pages share** has contexts of its own in `lib/panel-context.tsx`: `usePanel`, `useAuth`, `useLocale` (which `useTranslator`, `useTimeZone` and `useFormattingLocale` read) and `usePlace`. `usePage` renders its component on every response, so it is for a prop that no context holds.
- **`PanelProvider`** provides them in React, in both layouts and around a page without one, and keeps the identity of what a response brings unchanged (`useKept`, over core's `keepSame`).
- **The shell's parts** are memoized, and take what they show. `app-layout-renders.test.tsx` counts their renders, with and without an assistant.
- **The focus** moves to the new page's heading, and to the same page's once it draws again without what had the focus (`use-route-focus.ts`, on core's `watchLandings`).
- **A part that goes with the focus in it** gives it to what takes its place: `focusList` and `focusNeighbour` of core's `./table`, `focusMessage` of `./discussions` and `holdFileFocus` of `./upload`.
- **The sidebar** docks at the panel's breakpoint, which `use-shell-sidebar.ts` decides, since the registry's is fixed. `navigationPlace` says where the navigation goes. `ShellSidebarProvider` collapses it below `xl` while the side panel is docked, unless the user opens it, and gives back the user's own choice as the panel closes.
- **The page's name** shows in the top bar once its heading has scrolled under it, where the sidebar is hidden (`use-scrolled-past.ts`). It is hidden from assistive technology, which has the heading.
- **A phone's page header** keeps the actions on the title's line (`useFoldsActions`): a list's main action stays, a record's share one menu, and a lone action stands by the title in its own style while it fits.
- **The palette** is in the layout's own code, never a lazy part: a letter typed after its shortcut has no field until it draws. It finds the user's and the tenant's menus once the user types. `use-user-menu.ts` and `use-tenant-menu.ts` run them for the menus and the palette alike.
- **Sticky parts** sit at `--sticky-offset`, so that the focus is never under a bar, and a table's rows scroll clear of its header by `--table-head-height`.
- **Links** are prefetched with `linkCacheTags`, and a write invalidates `resourceCacheTag(slug)`. A link of the shell to a page of the panel is a `PanelLink`, which opens a list or a dashboard on the [query that the browser remembers](references/lists.md#the-query).
- **Deferred props** have a skeleton of their size. `WhenShown` loads a widget or a relation manager in view, once, after a write in flight.
- **A simple resource's modal** is the prop `recordModal`, which a partial reload with `RECORD_MODAL_VISIT` asks for, so that the list stays. An action's modal, a row's expansion and a record's preview are JSON under the record's URL instead.

### The side panel

`components/patterns/side-panel.tsx` is the place beside the page, at its end side, which one owner takes at a time: the assistant or a record's discussion. It lives in the persistent layout, so it stays open from page to page while its owner does.

- **An owner** calls `useSidePanel(id, { title, description })`, which gives `open`, `close`, `isOpen` and a `portal` for its content, and closes the panel as the owner unmounts. `useIsSidePanelOpen(id)` is for a trigger's `aria-expanded`.
- **From the sidebar's breakpoint up it docks** as a named region, and the page, which follows its container, takes the rest. The page's element stays as it is as the panel opens and closes, so nothing of the page mounts again.
- **Below it the panel covers the page** as a non-modal dialog, with no backdrop, whose first focus is its heading.
- **The focus** goes to the panel's heading as it opens, and back to what opened it as it closes.
- **Its width** follows `sidePanelHandle` of `./side-panel`: a separator that the arrows, Home and End move, reversed right to left, and the pointer drags. `side-panel-handle.tsx` draws it in a chunk that loads with the first docked panel. The browser keeps the width by user and panel.

## The assistant

The panel's AI (P56), on when `Panel.assistant` is in the shared props. Its absence hides everything below.

- **What loads with a page** is `AssistantButton` in the top bar and `AssistantOwner` in the layout, which owns the side panel, binds `Panel.assistant.keyBindings` (`mod+j` by default) and offers the page's own reference. Nothing else of it is in a page's chunks.
- **Its code** is `components/assistant/assistant.tsx` and what it imports, a chunk that starts with the intent: the button's pointer down or focus, the shortcut, or the palette's **Ask the assistant**.
- **The conversation** is core's `createConversation` (`./assistant`). It sends the new message alone, reads the AI SDK's UI message stream with `eventsource-parser` into the message (`createMessageReader`), and rebuilds it on the stream's `start`, since every stream replays its message. It follows a run that goes on after a reload, as the network comes back and as the tab shows again, and the browser keeps the conversation's ID by user and panel.
- **An answer** is Markdown through `renderAnswer`, which draws no image and no HTML, and links only within the panel. While its stream is read, its text shows as it comes, and as Markdown once it ends: Markdown reads the whole text, so drawing it at each delta costs more as the answer grows, and a long one would hold the page. The calls between two texts are the lines of one `Trace`, and each opens, once its call ends, to its arguments and to what the provider received (`toolCall`). An action's summary offers its Undo there, once. Proposals wait in the conversation, never in a modal, each an `Item` with its answer, and the user answers each or all.
- **The earlier conversations** are core's `createConversationList` in `components/assistant/conversation-history.*`, a popover from the header that is a sheet on a phone. It pages, renames and deletes, and starts from the top again when the conversation that its cursor names is gone. A dialog that a row's menu opens names its own `finalFocus`, since the menu that opened it has closed. A `404` of an open conversation calls `onGone`, which drops it from the browser's memory.
- **The thread** is the registry's `MessageScroller`, which keeps the question in view, follows the answer until the user scrolls up and offers the way back. Its log is `aria-live="off"`, since the assistant announces a run and its finished answer itself, once.
- **What a message shares** is a chip above the composer for each offer of core's `offerContext`: the page's list, record or screen (`page-offer.ts`), on by default; a list's selection, which the bulk bar offers; a form, which `useFormOffer` in `components/form/suggestions.tsx` offers. A selection and a form are off until the user turns them on. Core keeps the user's choice (`isShared`, `shareContext`) by the offer's type, resource and key while one of them shows, so another form, or the same one after a visit, starts from the default. An offer reads what it shares as the message goes, as a reference: a key, a selection as a bulk action sends it, a form's values without its passwords and files (`sharedFormValues`).
- **Suggestions** from `suggest-edits` reach the shared form through its offer (`suggestEdits`), into the form store's `suggestions`. A field shows its own with Accept and Dismiss, in `FieldSuggestion`, a chunk that loads with the first suggestion, and the form's banner offers both for all. A suggested Markdown or rich text draws through `renderAnswer` (`AnswerText` of `entries/rich-text.tsx`), never the field's own sanitizer, since the model wrote it. Accepting writes the value as the user would, and a field that the user edited since keeps the edit.
- **Interface messages** use `assistant.*` keys in both official locales.

### Screens

A screen is a page that the assistant composed, kept as queries and resolved for each viewer (`contract/v1/screens.schema.json`).

- **`ScreenView`** (`components/screens/screen-view.tsx`) draws `ScreenView`'s parts in order, by type: figures as `StatsOverview`, a chart, a table, a record's view, a host's widget, Markdown through `renderAnswer`, and a notice where a part is closed to the viewer. Each loads its data from its own `dataUrl` (`screenPartData`). Widths are `full`, `half` and `third` on a container-first grid, so a screen in the side panel stacks.
- **A table part** pages, sorts, searches and filters in place through `EmbeddedTable.source`, the table that loads on no page's props, as a select's table does. Its rows open their records. On a page it lies on a card, as a dashboard's does, and **Open the list** ends its heading's line with the same query.
- **In a conversation,** `ScreenOutput` draws `show-screen`'s screen at the panel's width, with **Open as a page** and **Save**, and **Replace** on the page of the user's own screen.
- **The pages** are `Halogen/Screens/Index`, the user's screens and the shared ones, and `Halogen/Screens/Show`, whose `ScreenActions` refresh, save a conversation's screen, save a copy of another user's, and give its owner share, pin, rename and delete, through `./screens`. A copy is a visit, whose `303` leads to it. Another user's screen keeps the words that the model wrote for its owner, so its header's description names the owner and the day it was saved, while its figures are the viewer's.

## Rendering on the server

`src/ssr.ts` renders the panel's pages for `Panel::ssr`. `vite.ssr.config.ts` builds it into `dist/ssr/ssr.js`, one file with every package in it, which Node runs alone. Only a host that renders on the server embeds it: each renderer's crate has it behind the `ssr` feature, and Go in the renderer's package `ssr`, such as `react/ssr`. `app.tsx` and `ssr.ts` share `lib/panel-app.tsx`, so the browser takes over the tree that the server drew.

- **No DOM in a render.** A component reads `window`, `document` and storage in an effect or a handler only, and a module reads none of them as it loads. `pageAddress()` and `resolveUrl(url)` of core stand for `window.location`, and `lib/body.ts` is the container of a popup.
- **What only the browser knows** comes after hydration: `useBrowserState(rendered, read)` for a kept state, `useIsHydrated()` for anything else, both in `hooks/use-hydrated.ts`, and a server snapshot for `useSyncExternalStore`. The server draws at the width of a desk.
- **What only the browser draws**, as an editor, a chart or a host's component, goes in `BrowserSuspense` with a fallback of its size. Add its module to `browserOnly` of `vite.ssr.config.ts`, which keeps its packages out of the file.
- **A lazy part** needs nothing more than `lazyExport`, whose export names stay unique. The server loads them all as it starts, and its answer names those that it drew. `loadPage` waits for their code before React hydrates: a part without its code loses what the user does there.
- **The page's content is inert** until it has hydrated. The navigation isn't, since its links work as links.
- **A text that follows the clock**, such as "3 minutes ago", has `suppressHydrationWarning` on its element.
- **One process serves every user.** Nothing of a page stays in a module but what is the same for all: the catalogs by URL and the icons' drawings by name.
- **The log** names a failed page's component and the place in the code, never the error's message, which can quote a prop.

`ssr.test.tsx` builds the file, renders each case of the corpus and each kind of page with it in a Node process of its own, and hydrates the markup in jsdom without a difference. A new kind of page joins `PAGES` in `ssr.ts` and the test's list.

## Requests

The server saves the session for a write, a whole page and a visit that the user starts on the page, such as a filter's. The page's own reads go out side by side, take no toast and don't extend the session: polls, deferred props, live updates, JSON, uploads, channel authorizations.

`visitOptions` decides it for every visit, as Inertia's global visit options. A synchronous visit with `only`, `except` or `reset` is the user's and carries `X-Halogen-Save-Session`. So a reload that runs by itself is async, as `router.reload` is, and a visit that the user picks is not. A whole page goes without the header, since Inertia matches a click with its prefetch by their headers.

Three things still need an order, which `writes.ts` keeps for the router's visits:

- **Writes go one at a time**, after the write or the visit to another page in flight. Inertia interrupts a visit when the next one starts, and the `cookie` session driver has no lock on the server.
- **A reload of the page's props** never lands after a write that the server hadn't run when it read them.
- **A form** runs its live change, validation, action and save in the order that `form-session.ts` gives.

| Function | Use |
|---|---|
| `trackVisits` | Once, before the app: counts the visits |
| `visitOptions` | In `createInertiaApp`'s `defaults`: sends `X-Halogen-Save-Session` with the visits that save the session |
| `isWriting`, `isVisiting`, `subscribeToVisits` | What is in flight |
| `afterVisits` | Before a write. It gives one turn at a time. |
| `afterWrites` | Before a reload of the page's props |
| `yieldToWrites(options)` | A reload that its caller asks for again, which a write cancels |
| `requestJson(config)` | A JSON request, with `errorMessage`, `fieldErrors`, `isUnauthenticated` and `isConfirmationRequired` to read its failure |
| `visitConfirmation(url, data)` | A JSON write that the server refused until the user confirms who they are: asks for it again as a visit, which leads to the confirm page. A form with changes asks before it leaves |
| `confirmFirst(action, run, { onWaiting, signal })`, of `./password-confirmation` | Before the run of an action that requires a confirmation. It asks the server, opens the renderer's dialog if the user has to answer, and runs once. Leaving the page or aborting `signal`, which a modal does as it closes, ends the question with its requests, and a late answer does nothing. `postRun` and the form session call it |
| `withRecordOrder` | An optimistic visit's records in their new order. Core patches the rows of a cell and of an action itself |
| `failed(page)` | Whether a visit that succeeded flashed a refusal |

`usePolling` is the one way to poll, in every renderer: it rests between two reloads, stops during a write and yields to one. `useIsWriting` and `useIsVisiting` read the counts.

- **A failed visit** keeps its page. `refusalToast` words what a page can't explain, and a `429` shows the toast that it flashed.
- **Optimistic writes** are Inertia's optimistic visits, in three places: an editable cell (`columns/cell-write.tsx`), an action without input (`postRun` in core's `action-run.ts`) and a reorder. Inertia rolls them back, and the cell shows its own error. An action patches the list's or the embedded table's rows. A page without rows has nothing to patch.
- **Precognition** has its own client, which `form-session.ts` drives.
- **The assistant's requests** are the panel's own, with its session and CSRF token, and none is an Inertia visit but a screen's page. A running answer holds no write's turn.

### An ended session

A write and a request that only reads the session get a `401` once the session has ended. It isn't an Inertia page, so Inertia hands it to the cancelable `httpException` event, which says nothing of the visit. `followSession` (`session-ended.ts`) takes it there, once, before the app:

- **A form that isn't saved keeps the page**, under one toast with a link to the login in another tab. The login sets the session's and the `XSRF-TOKEN` cookies, which each request reads as it goes, so the next save passes.
- **Any other page visits its own URL**, which the server sends to the login and back.
- **Which forms aren't saved** comes from `useUnsavedChanges`, the hook of the prompt before leaving, through `holdUnsavedForm`. A form that calls the hook needs nothing else.
- **A poll goes on** and shows no second toast. The first visit that succeeds dismisses it.
- **An `onHttpException` of a visit** runs before the event, and `false` from it stops the event. Let a `401` through, as `keepPageOnRefusal` does.
- **A JSON request's `401`** never reaches the event. Where a refusal would show, call `endSession`, as the form session, `uploadFile`, `createActionModal` and the conversation do.

### A server that runs another version

A tab that is open over a deploy asks for chunks that are gone. `followVersion` (`panel-update.ts`) hears Vite's `vite:preloadError` and asks for the version with the smallest reload. Inertia answers a different version with its `location` event:

- **A visit of the user** goes on, and the browser loads the page in full, unless it would reload the page under a form that isn't saved.
- **A request that the page sends by itself**, such as a poll, stops there. One toast offers to reload, and `FailedNotice` offers the same in place of Try again.
- **A write's redirect** always goes on. `useUnsavedChanges` drops the browser's prompt when it leads to another page (`isLeavingForUpdate`). To the same page the prompt stays, since the answer doesn't say whether the save was refused.
- **A listener of `location`** has to look at `versionChange`, or it takes a poll for a download.

### Realtime

Inertia's live props run over the Pusher protocol, which Reverb speaks (D28, D33). Core's `createRealtime` holds the one connection, which `lib/realtime.ts` creates and the layout opens after the first paint, in a panel that broadcasts.

- **An event carries keys,** never a record, and the browser reloads the props under its user's policy.
- **A list** counts the changes and offers Refresh, so that no row moves under the user. One that refreshes by itself reloads.
- **An edit page** reloads the record alone and merges it field by field (`live-record.ts`), and the form's presence channel shares the field that a user is in, never its value (`record-presence.ts`). `use-live-record.ts` and `use-field-focus.ts` subscribe to them.
- The events' names are core's, checked against the contract's `BroadcastEvent`.

## Toasts and shortcuts

- **`toast()`** of `lib/toast.ts` mounts the toaster with the first message and resolves once it is shown. One with an `id` takes the place of the toast that shows under it, and `dismissToast(id)` closes that. `app.tsx` shows every toast that a visit flashed, in order.
- A toast that offers Undo deletes the undo on the server when it closes unused (`forgetUndo`).
- **Shortcuts** go through `useKeyBindings`, in UI SDK's syntax, so that the sheet and the palette list them. A row's binding runs for the focused row. The user can turn single keys off (WCAG 2.1.4).
- **What changes without the focus** is announced with `announce`, in the panel's locale. The assistant announces a finished answer and a waiting proposal once each, never each word. A `role="status"` that mounts with its text stays unheard, so announce that first text.

## Words and icons

Core and every official plugin maintain two complete locales, English (`en`) and Vietnamese (`vi`) (D82). Supply both translations when you change a message, including accessible names and announcements. Keep the placeholders. Vietnamese counts use `.other`.

- **Declare** core keys in `packages/core/lang/en.json`, the source of `MessageKey` and the fallback text. Hosts add other languages with `translations`, or with Laravel's `lang` files. The server resolves host labels before it sends them.
- **Isolate** a value whose direction isn't the panel's: `<bdi>` around a record's text, a name or an affix, and `dir="ltr"` on a code, a time or a counter.
- **Load** the ES module at `panel.catalogUrl`. It includes the host's overrides. Core caches the module by its hashed URL. In `resolve`, await `loadCatalog(url)` alongside the page so a language change takes effect before the render.
- **Read** messages through `useTranslator()` in a component and `translator(props)` in a layout. Replace UI SDK and registry defaults at the call site. The lint rule `i18next/no-literal-string` catches literal text.
- **Test** with `registerCatalog(url, messages)`, using `english` or `catalogOf(overrides)` from `src/test/catalog.ts` and core's `wordsOf(locale, messages)`. Backend tests check the keys they read. Both Forges check Vietnamese coverage against core's English keys. The boot check covers every locale a registered plugin catalog supplies (#821).

- **Icons** are Lucide names, in `contract/v1/icons.schema.json` with the release that they come from. The contract's test compares them with the root's pinned `lucide-static`, and `lucide-react`, `@lucide/vue` and `@lucide/svelte` are of the same release.
- **An icon's drawing comes with its name**, in the `iconNodes` or `recordIconNodes` beside it, and core's `icon-nodes.ts` keeps it by name for the session. `keepPageIconNodes(props)` reads a page's in `resolve`, and `keepIconNodes(value)` a flash's, a broadcast's and, through `requestJson`, a JSON answer's. A new prop that loads by itself and names icons needs its own map in the contract.
- `Icon` draws a kept drawing, and a host's `custom:` one, with the `<Icon>` of Lucide's package for the framework. A name without a drawing keeps its place empty, and `reportUndrawnIcon` reports it once, unless the caller gives a `missing`. On a built-in page, that report means that a prop lacks its drawings. A host's component imports its icons from Lucide's package. `AliasedIcon` lets the panel replace a built-in's.

## A screen in an AI client

`vite.mcp.config.ts` builds `mcp/screen.html` and `mcp/main` into `dist/mcp/screen.html`, the document that an AI client draws `show-screen`'s answer with. It is one file with its scripts and styles in it, since the client's sandbox loads nothing. Core's `mcp-screen` holds what the renderers share: the client's bridge, its theme and variables, the data that stands for a server and the links that open through the client.

- **A card has no server.** Each part's data comes with the answer, and a request for anything else fails as a lost network does. A component that asks for more needs a stand-in in `mcp/`, which the config's aliases put in its place, as they do for an editable cell.
- **`notDrawn`** names the modules that no card has, such as forms and filters. A module that a card's part imports for one of them adds to every card's size, so add it there and compare the size that the build prints.
- **`@modelcontextprotocol/ext-apps`** is a dev dependency of each renderer, whose `mcp/main` hands its `App` to core's `mcp-screen`. Core depends on no SDK of the protocol, and no chunk of the panel holds one.
- **The client's variables** replace the tokens of `CLIENT_TOKENS`. `tokens.test.ts` holds them to `contrast.json` under Claude's values, and `mcp-screens.spec.ts` of the browser suite draws the card under the extension's own bridge and policy.

## The bundle

Each renderer's `vite.config.ts` builds `dist/panel`, served under `/vendor/halogen-<renderer>/`: `app.js`, `app.css`, `fonts.css`, the modules under `runtime/` that the import map shares, `version.json`, `manifest.json` and hashed assets. A second config builds [`ssr.js`](#rendering-on-the-server) into `dist/ssr`, and a third [`screen.html`](#a-screen-in-an-ai-client) into `dist/mcp`. `writing-halogen-rust-packages` describes what the crate does with each.

- **The shared modules** are core, its registry, Inertia's core and its adapter for the framework, the renderer's host API, TipTap's core and the framework itself, with what its compiler imports: `react/jsx-runtime`, or Svelte's `svelte/internal/*`. A module that a host must share joins the config and both backends' lists.
- **Groups.** `codeSplitting.groups` cuts what pages share by what a page is, with no plugin of ours: the framework's (`react`, in React's), `app`, `base`, the named `icons`, `form`, `panel`, `overlays`, `records`, `lists`, `record-form`, `record` and `table`. A group takes the modules that its `test` names with all that they import, except what a group above it took, so chunks import upwards alone. Login stops at `form`, with no `icons`: `base` names the icons that the form draws, which the panel's pages draw too, and `icons` takes the rest that two chunks share. The dashboard takes `panel` beyond `base`, a list `panel`, `records`, `lists` and `table`, and Create, Edit and View `form`, `panel` and `records`, with `record-form` for Create and Edit and `record` for View. `panel` holds core's `formatted-date` and `progress`, which a stat and a column both use, so that a widget waits for no list's chunk. A record page's relation managers load with the page that has them, from a chunk of their own, since their tabs import the form's group. `overlays` holds what every modal, confirmation and dialog draws, which load together on a page's first one.
- **`base` holds the registry's input group and its textarea,** which the assistant's and a discussion's composers draw, so that neither composer loads the form's group.
- **Prefetch links carry `crossorigin`,** since a module's import is a CORS request, which reuses a prefetched file only of the same mode. Without it, each chunk that a page prefetches and then imports is fetched twice.
- **A page's module is in no group,** since the manifest must keep its key for the backends to preload it.
- **A module that moves between families** can make a page load a group that it has no other use for, as a static import of a module of `form` brings the whole `form` chunk. Name it in the `test` of the highest group whose pages all use it. The page's budget shows the miss, and the manifest says which chunk imports which.
- **Lazy parts** stay out of the groups: a control, an editor, a widget of the renderer, a table inside a page, a dialog, a confirmation, a menu, a filter, a discussion, the reorder's drag and drop, the assistant. A split must save more than its request costs, so a part that every page of a family draws belongs to the family.
- **Fonts** stay files, since the policy refuses `data:` URLs.

### When code loads

| Code | Starts |
|---|---|
| The entry, the page and its layout | With the document: both backends write a `modulepreload` for each chunk of their static closure |
| The panel's other pages | When the browser is idle, by the document's `prefetch` links |
| The controls, charts and tables that the props name, a screen's chart and table, a record's discussion button, and the links to its neighbours where a list led to it | With the page's own code: `resolve` calls `startChunks` of `lib/page-chunks.ts`, which waits for none. Core's `pageStarter` picks them from the renderer's `chunks`, there and in `form/form-chunks.ts` |
| An action's dialog | With the intent: `startsAction` of `actions/action-chunks.ts` starts it on pointer down and focus. Its data starts with the click |
| The assistant | With the intent: its button's pointer down or focus, its shortcut, or the palette's item |
| The reorder's drag and drop | As the pointer or the focus reaches **Reorder**, or with the click |
| A field's suggestion, a form's table of contents, the side panel's handle | With the first one that shows |
| The page's messages | With the document's own links: both backends preload the module first, and `resolve` waits for it |

A part that loads on use joins the map of its kind, so that one import serves both `lazyExport` and the early start.

### Compression

`vite-plugin-compression2` writes a Brotli copy beside each script and stylesheet of 1 KiB or more, `app.js.br`. Both backends send it to a browser that accepts Brotli, and any other file compressed on the request. There are no gzip copies: they would grow the crate, which crates.io caps at 10 MB, for clients that gain little.

### Sizes

CI gates no size: a page's JavaScript and The Forge's trace are measurements, never limits.

| What | Where it shows | Who measures it |
|---|---|---|
| JavaScript loaded before the first paint | See `docs/production/performance.md#where-the-time-goes` for caching and transfer checks | Trace the initial chunks in the build's Vite manifest |
| The round trips, requests and bytes of a page of The Forge, cold and repeated | The trace's summary in a run of `nightly.yml` | The trace (`testing-halogen`) |
| What a letter, a selection, a poll and a badge response render | `resource-form.test.tsx`, `data-table-renders.test.tsx` and `app-layout-renders.test.tsx` | `npm test` |

- A page's size counts the static closure of the entry, the page and its layout in the bundle's Vite manifest, each shared file once.
- To find what grew, read a build's manifest: compare each page's closure, chunk by chunk, with `main`'s committed one, and follow the `imports` of a chunk that a page shouldn't load. A build with `build.sourcemap` on a branch that never merges tells a chunk's bytes by module.
- A change that makes a page load much more says so in its pull request, with the measurement and the reason.

## The copies

Each backend embeds its own copy of the bundle, the catalogs, the stubs, the icons' drawings and the docs, so it serves a panel without Node. `scripts/copies.json` lists every copy with its source, its target in each language and who commits it. Edit the source.

- **CI's.** Halogen Bot commits them from `.github/workflows/build.yml`, each night and by hand. Leave them out of a pull request. CI and the demo's deploy build their own.
- **Yours,** such as the contract's and the generators' shared stubs. `node scripts/copies.mjs copy <source>` writes them, in the commit that changes the source.
- `npm run copies` builds and writes CI's, `npm run copies:check` compares every copy with its source, and `npm run copies:restore` puts the committed ones back.

Core's `lang/en.json` and `lang/vi.json` hold Halogen's messages. The Forge's own column names and reworded messages are in `examples/forge/lang/overrides`, which the Rust and PHP Forges read in place and CI copies for Go's. Keep application labels out of core's keys.

## Checks

The root's `npm run check` runs the neutrality check, Knip, the generated props of the demo, its plugin and Shop, then each workspace's `check`. It needs no build. CI also runs `bundle:check`, which reads the bundle that `npm run copies` builds. The local rule is D72's: the formatter and the linter of the files you changed, or one test.

| Check | What it holds |
|---|---|
| `npx oxfmt --check`, `npx oxlint --deny-warnings` | Format and lints, from the package's directory |
| `eslint-plugin-better-tailwindcss` | `data-[selected]:` rather than `data-selected:`, which never matches UI SDK's empty state attributes |
| `eslint-plugin-jsx-a11y`, the hooks' rules | The renderer's markup and effects, and no ref that a render reads |
| `no-restricted-imports` in a renderer's `.oxlintrc.json` | `cn` from `@/lib/cn`, and in React's a button, a select's trigger and an alert dialog's answers from `components/patterns`, and no `usePage` in a list's table and columns |
| Knip (`knip.jsonc`) | Unused files, exports and dependencies of every workspace |
| Core's `cn:tables` | The merge tables are what `cn` writes from the preset |
| `bundle:check` | The bundle has its Brotli copies, and no `data-agent-` |
| Core's `contract:types`, conformance's `case:types` | The generated types are current |

`bundle:check` belongs to the agent bridge's rule, which is in `halogen-components`.

## Tests

`testing-halogen` says where a test goes. For the packages:

- **Environment.** Vitest runs in Node, and a suite that needs a document starts with `// @vitest-environment jsdom`.
- **The setup** (each renderer's `vitest.setup.ts`) gives an English page, the stubs that UI SDK's testing guide asks for, and fails on UI SDK's development warnings. A media query follows `window.innerWidth`, so mock its getter to test a phone. A component without a `PanelProvider` above it reads the mocked page.
- **A count of renders** takes `PageContext` and `reload` of `src/test/page.ts` for the responses and `counted` of `src/test/commits.tsx` around each part, and unmocks `@/lib/panel-context`.
- **A request** in a test answers through a spy on `http.getClient`, or on `fetch` for a stream. Make the spy in the test's own `beforeEach`, so that `restoreAllMocks` never leaves the next test without it.
- **A shipped component** is tested for what Halogen adds: its name, value, callback and submission, the focus after it closes, and the keys that a composition changes. UI SDK tests its own parts.
- **A core primitive** is tested with `@ui-sdk/core/testing`: pointer, keys, tab stops, state attributes, server rendering and direction. A part whose focus is a tab stop carries its `tabindex`.
- **A shared pattern** has its case in `patterns/patterns.test.tsx`, and a field its own test file. The assistant's states each pass axe in `assistant.test.tsx`, and a screen's in `screens.test.tsx`.
- **The assistant's stream** has its cases in `conformance/assistant/streams/`, which core's reader runs whole and cut at every chunk.
- Layout, contrast, the top layer and the type-ahead need a browser.
- Each suite passes alone and in any order.

## Upgrade a dependency

1. Read the release notes since the version in the manifest, and the workarounds that name the dependency.
2. Bump it everywhere it is pinned. `@ui-sdk/core`, `@ui-sdk/react`, `@ui-sdk/vue` and `@ui-sdk/svelte` move together, in core and in the renderers (D54). So do Inertia's adapters and TanStack Table's, and Lucide's packages move with the contract.
3. Run `npm install`, and commit both `package-lock.json` and `skills-lock.json`.
4. Reread the skill that the package ships, and remove the workarounds that the release makes unnecessary.
5. Let CI's browser suite show what moved.
6. Write this skill again where it changed, and add the changelog entry with `npx changie new`.

[references/ui-sdk.md](references/ui-sdk.md) has the steps for UI SDK and shadcn's registry.
