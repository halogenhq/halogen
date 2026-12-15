# Halogen in the browser: where it is slow and heavy, and what to build instead

Source: `main` at fe96eb6b8. Bundle: `rust/halogen-react/dist`, built by ff6be08fc, which matches that source.
Nothing was built or run. Sizes come from the committed files; kB is 1,000 bytes.

Paths are relative to the repository. Other roots:

- `IN/` = `.claude/references/inertia/packages/`
- `TT/` = `.claude/references/table/docs/framework/react/guide/`
- `UI/` = `node_modules/@ui-sdk/react/docs/`
- `LR/` = `~/.cargo/registry/src/*/laravel-rust-0.3.0/docs/`
- `IR/` = `~/.cargo/registry/src/*/inertia-laravel-rust-0.1.2/src/`
- `LG/` = the module directory of `go.laravel.com@v0.3.0`

How sure each claim is:

- **Fact**: read in the source, or computed from the bundle.
- **Hypothesis**: the mechanism is a fact, the milliseconds are not. It needs a trace.

## 0. Summary

| # | Root cause | Grows with | Sure |
|---|---|---|---|
| 1 | A page fans out into many small requests, and the session lock runs them one at a time | widgets, badges, background props | Fact, ms unknown |
| 2 | Work that the first response already names starts late: layout, icons, field controls, charts, modals | round-trip time | Fact |
| 3 | One page-wide React context, read by every text cell and by the whole shell | rows x columns, navigation items | Fact, ms unknown |
| 4 | A keystroke renders the whole form twice and re-encrypts the whole page | fields, page JSON | Fact, ms unknown |
| 5 | The bundle is split by the bundler's default, so a page is 107 to 157 files and carries code it doesn't use | number of components | Fact |
| 6 | Icons are data on the wire by name only, so the browser needs a map of 2,169 icons to draw one | distinct icons | Fact |
| 7 | Navigation does avoidable work: a second list request, a badge request, the page's chunk after the response | visits | Fact |
| 8 | The catalog is in every document and every history entry | catalog size | Fact |
| 9 | Assets are compressed on each request, at a low level | bytes | Fact |
| 10 | Each row and cell owns observers, stores and effects that a table needs once | rows x columns | Fact, ms unknown |
| 11 | Two `cn` engines, one of which compiles its config in the browser | calls | Fact |
| 12 | The text font is found late | none | Fact, small |

Recommendation in one line: keep Inertia, React, TanStack Table, UI SDK and the server-painted shell; redesign how a page
declares and receives its data, how the startup graph is cut, and where React subscribes. Nothing here supports replacing
a framework.

## 1. First byte to usable

### Cold list, in order

1. **Document.** One round trip plus server time. It takes the session lock when the browser has a session cookie
   (`rust/halogen/src/http/middleware/block_session.rs:43-63`, `go/stack.go:96-109`).
2. **Head** (`rust/halogen/resources/views/app.html:3-62`, `go/views/app.html`). Render blocking: `fonts.css`, then `app.css`
   or the host's theme. Then the inline shell CSS, about 100 modulepreloads for the list, `app.js`.
3. **First paint: the shell.** The body holds the page JSON, then a shell the server painted: brand, navigation labels, bars.
   It needs the two stylesheets and no JavaScript. Icons are grey squares (`app.html:32`).
4. **`app.js` runs**, imports the page (already preloaded) and the layout, which is not: `layouts` is a dynamic import
   (`packages/react/src/app.tsx:33-36`) and `resolve` waits for it (`app.tsx:113-121`). The preload list follows the entry
   and the page only (`rust/halogen/src/renderer.rs:356-372`, `go/internal/bundle/bundle.go:183-201`).
   **One more round trip**: 23 files, 54.4 kB raw, 21.5 kB gzip.
5. **First render of the list.** The shell goes away. Icons from the schema are empty SVGs (`components/icon.tsx:15-17`).
6. **In parallel after that render:** lucide's map of every icon (182.8 kB raw, 36.3 kB gzip, `icon.tsx:9`), saved views,
   tabs and the bulk bar as lazy chunks, the Inter font, then the navigation badges and `tabCounts` as requests.
7. **One chunk per navigation icon**, after the map. Each icon goes through an effect, an `import()` and a `setState`
   (lucide-react 1.85.0, `DynamicIcon`).

Usable after step 5: three sequential waits (document, preloads, layout). Visually complete after step 7: five.

### The others

| Page | Serial steps to usable | Then, also serial |
|---|---|---|
| Login | document, 43 preloads (checked live), layout | The layout wave is 3 files and 1.8 kB gzip. Login waits a whole round trip for 1.8 kB |
| Create, edit | document, preloads, layout, then the chunks of the schema's controls | `preload` runs in an effect after the form mounts (`components/form/form-renderer.tsx:142`), so selects, dates and editors are placeholders for one more round trip |
| Dashboard | document, preloads, layout | One request per widget, one at a time (section 6.1), then the chart chunk (145.0 kB gzip), which starts only when a chart's data has arrived, since `ChartWidget` is lazy inside `<Deferred>` (`components/widgets/widget.tsx:29-31,97-99,213-219`) |

### Repeat load

Every file under `assets/` and every named entry at its `?id=` is `immutable` (`rust/halogen/src/http/handlers/assets.rs:15-29`,
`go/react/react.go:127-132`), so the repeat load is the document (uncached, `private, no-cache`), the badge request and the
deferred requests. On the live login document the catalog alone is 13.2 of 17.1 kB gzip.

### Live check, one look with curl at the public demo

HTTP/2, HTTP/3 advertised. Login document 72,345 bytes raw, 17,105 gzip, first byte 0.40 s. Assets first byte 0.33 to
0.39 s with no CDN cache status. These include connection setup where curl opened one. At that distance each serial step
costs about a third of a second, which is why section 6.2 ranks second.

## 2. Weight

Static graph, layout included. gzip 6, brotli 4 (what Rust sends, section 6.9), brotli 11 (what it could send).

| Page | Files | Raw | gzip | br 4 | br 11 | Not preloaded |
|---|---|---|---|---|---|---|
| Entry alone | 4 | 429.6 | 136.2 | 137.1 | 117.0 | |
| Login | 49 | 808.1 | 269.7 | 272.4 | 236.4 | 3 files, 1.8 gz |
| Dashboard | 131 | 1,210.6 | 419.2 | 423.3 | 370.9 | 18 files, 18.2 gz |
| List | 125 | 1,136.0 | 392.6 | 396.7 | 347.3 | 23 files, 21.5 gz |
| Create | 107 | 1,022.1 | 354.3 | 357.5 | 312.8 | 18 files, 18.2 gz |
| Edit | 150 | 1,268.0 | 444.4 | 448.5 | 393.5 | 15 files, 17.1 gz |
| View | 157 | 1,295.5 | 455.4 | 459.6 | 403.5 | 15 files, 17.0 gz |

47 to 50 of those files are icons (36 on create, 10 on login).

### Large chunks

| Chunk | Raw / gz | Holds | Pulled in by |
|---|---|---|---|
| `app` | 417.7 / 131.3 | react-dom about 210, Inertia core 95 and React 28, Halogen core 31, Precognition 23, page map and app 15, Vite's chunk table 6.5 (raw kB) | the entry |
| `field` | 100.5 / 37.4 | UI SDK kernel about 64, `cn`'s default engine 28, field and input | every page, login included |
| `data-table` | 116.9 / 35.3 | TanStack Table about 55, Halogen's table 43 | list; also dashboard, edit, view |
| `use-form-store` | 50.5 / 17.0 | form session, Precognition binding | forms; the dashboard through its filters; login |
| `popup`, `tooltip` | 41.8 / 15.5, 41.6 / 15.2 | UI SDK popups | every page, login included |
| `dropdown-menu` | 34.7 / 11.6 | | every panel page |
| `app-layout` | 35.5 / 11.2 | the shell | every panel page |
| `cn` | 58.8 / 11.0 | `cn/config`, 45.6 raw of JSON config | every page |
| `select` | 22.6 / 8.3 | | list, dashboard, edit, view through the table |

Lazy chunks worth knowing: Recharts 533.1 / 145.0, rich editor 682.2 / 224.8, code editor 324.2 / 104.6, Markdown
116.9 / 42.6, action modal on a list 148.1 / 56.9. They load on use, which is right.

### Loaded and not used

What leaves the page's graph if one import becomes lazy:

| Page | Import | Files | gzip |
|---|---|---|---|
| Dashboard without a table widget | `TableWidget`, static in `components/widgets/widget.tsx:23` | 29 | 76.6 |
| Edit without a relation manager | `RelationManagerTable`, static in `components/relation-managers/relation-managers.tsx:11` | 28 | 75.0 |
| View without a relation manager | the same | 25 | 70.2 |
| Dashboard without filters | `DashboardFilters`, static in `pages/Dashboard.tsx:18` | 10 | 29.7 |
| Create, edit without a wizard | `WizardActions`, static in `components/form/resource-form.tsx:30` | 1 | 2.4 |
| Edit before any conflict | `ConflictDialog`, static in `resource-form.tsx:25`, brings the radio group | 1 | 4.0 |

Unused bytes inside chunks that do run (React, UI SDK, core's exports kept by `preserveEntrySignatures: 'strict'`) can only
come from a coverage trace.

### What splitting costs

The same code, each file compressed alone against one stream, without the `app` chunk:

| Page | Files | gzip split / joined | br 11 split / joined |
|---|---|---|---|
| Login | 48 | 138.4 / 126.2 | 123.8 / 105.3 |
| List | 124 | 261.3 / 227.1 | 234.7 / 182.3 |
| Edit | 149 | 313.0 / 269.1 | 280.9 / 211.3 |
| View | 156 | 324.1 / 276.7 | 290.9 / 216.3 |

Import and export statements alone are 38 to 54 kB raw. The list's 47 icon files are 12.6 kB gzip apart and 2.9 together.
85 files are common to dashboard, list, create, edit and view.

### CSS and fonts

- `app.css`: 247.0 raw, 37.3 gzip, 28.8 br 11. One file for every page, render blocking, immutable. Used share unknown.
- `fonts.css`: 4.1 raw, 0.7 gzip. A second render-blocking request. 13 faces with `font-display: swap`.
- Inter latin: 72.9 kB. Found only after the CSS and the first text, then swaps. No font is preloaded.
- Inter latin-ext: 133.3 kB, loaded by one character of Polish, Turkish or Vietnamese. Vietnamese adds 15.3.

## 3. What the document and the responses carry

| Prop | Document | Inertia visit | Where |
|---|---|---|---|
| `translations` | 54.3 kB raw, 13.2 gzip, 1,032 strings. Login uses about ten of them directly | `once`, not repeated | `handle_inertia_requests.rs:256`, `go/share.go:92` |
| `panel.navigation`, `creatableResources`, `userMenu` | yes | `once`, but per process (section 6.7) | `handle_inertia_requests.rs:353-368`, `go/share.go:403-417` |
| rest of `panel`: brand, theme, icons, sidebar, hooks, broadcasting, about 30 fields | yes | repeated on every full visit | `handle_inertia_requests.rs:90-170` |
| `auth`, `queuedRuns`, unread count | yes | repeated, computed on every full visit | `handle_inertia_requests.rs:234-257` |
| `resource`, the whole schema: form, table and infolist | yes | `once` under a hash of its content, shared by list, create and record pages | `handlers/resources.rs:1102-1124` |
| `filters` with relationship options | yes | repeated on each full visit of the list | `handlers/resources.rs:64-192` |
| records, abilities, URLs, action states, versions | yes | yes, and alone on a page turn, sort, search or filter (`core/src/table-query.ts:10-21`) | same |

- The schema's `once` key is right: `DefaultHasher` is stable, so every instance answers the same key.
- The list receives the form and the infolist that it doesn't draw. It is what makes the record pages cheap afterwards, so
  it is a trade and not a defect. Measure it on a resource with a large form before touching it.
- Everything above is also in each history entry, cloned and encrypted on each write of it (section 6.4).

## 4. The main thread

Render triggers, all facts:

- **Every Inertia response re-renders every `usePage()` reader.** Inertia provides the whole page through one context whose
  value is the new page object (`IN/react/src/App.ts:99,125,147-151,180,245`). `memo` doesn't stop it (React,
  `reference/react/useContext`: "Skipping re-renders with memo does not prevent the children receiving fresh context
  values"). The renderer has 80 `usePage()` calls, and 148 files call `useTranslator()`, which is one of them
  (`packages/react/src/lib/i18n.ts:6-9`).
- **Per text cell:** `TextColumnCell` and each `TextItem` read the translator, the time zone and the locale, three
  `usePage()` each (`components/columns/text-column.tsx:68-70,289-291`). 25 rows of 8 text columns is 400 components
  per response, whatever the response changed.
- **Per selected row:** `RowsContext`'s value depends on `rowSelection` (`components/table/use-rows-context.tsx:122,222`) and
  every row and cell reads it (`data-table-grid.tsx:535`, `data-table-cells.tsx:72,137,141,189,220`). One checkbox renders
  the table.
- **Per navigation item:** the layout reads the page at its top (`layouts/app-layout.tsx:47`) and `useNavLinks` rebuilds every
  link, icon elements included (`components/shell/nav-main.tsx:82-125`).
- **Per keystroke in a form:** section 6.4.

Layout reads and effects before paint:

- `CutText` has a layout effect without dependencies that reads `scrollWidth` and `clientWidth` on every render of every
  truncated cell, then may set state, plus one `ResizeObserver` per cell (`text-column.tsx:242-251`).
- `usePinnedOffsets` writes a custom property and then measures, in a loop, so each pinned column forces a layout
  (`hooks/use-table-scrolling.ts:24-27`).
- Row actions run `useKeyBindings` per row: an effect on every render, a `JSON.stringify`, and on mount a `publish()` that
  flattens every registration so far, so mounting R rows is O(R²) (`hooks/use-key-bindings.ts:42-45,75-112`). A row without
  any shortcut registers an empty list and still publishes.
- The sticky header reads two rectangles per scroll frame (`use-table-scrolling.ts:51-60`). Constant cost, fine.
- Each full visit clones and encrypts the page before it shows: `set()` waits for `history.pushState`, which waits for
  `structuredClone`, `stringifyPage` and AES-GCM, and only then swaps (`IN/core/src/page.ts:105-180`, `history.ts:39-86`,
  `encryption.ts:56-67`).

What already limits it: `memo(RecordTableRow)` with stable `cells` and `cellLayout` (`data-table-grid.tsx:525`), 20 rows
first and the rest in a deferred render (`use-list-table.tsx:44,181,198`). The `memo` is defeated by the two contexts.

## 5. Interactions

| Action | Requests | Fixed waits | Remarks |
|---|---|---|---|
| Page turn, sort | 1, records only, plus 1 for lazy columns when the table has some | none | Right. Two full table renders when lazy values arrive |
| Search | 1 | 500 ms after the last key (`core/src/table-search.ts:5`, `list-toolbar.tsx:133-137`) | Configurable. Enter waits too unless `search_on_blur` |
| Filter by choice | 1 | none | Right |
| Written filter | 1 | 500 ms (`components/filters/table-filters.tsx:78,132`) | |
| Menu navigation | 1 visit, then 1 for badges, then deferred groups, then a second visit when the list remembers a query | prefetch after 75 ms of hover (`IN/core/src/config.ts:80-81`) | The page's chunks load after the response, also for a prefetched link, since Inertia resolves the component when it applies the page (`IN/core/src/response.ts:74-84`, `page.ts:109`) |
| Action modal on a list | chunk (26 files, 56.9 kB gzip the first time), then `action-modal` JSON if the action needs the record, then the controls' chunks | 160 ms open | Three in a row: `useRecordModal` runs inside the lazy modal (`action-modal.tsx:95`), and `preload` after its form mounts |
| View in a modal | chunk, then `record-view` JSON | 160 ms | Two in a row (`view-modal.tsx:32`) |
| Simple resource edit | `recordModal` reload, then the `record-modal` chunk, then `relation-manager-form` chunk, then controls | 160 ms | Four in a row: a lazy component whose only job is a second lazy component (`pages/Resources/Index.tsx:38`, `components/record-modal.tsx:9-13`) |
| Save | waits for every background request in flight, then POST, then the redirect's GET, then badges | none | `core/src/writes.ts:104-131`, `action-runner.tsx` `runAction` |

Animations are 100, 160 and 220 ms (`packages/core/css/tokens.css:22-24`) and shorten with reduced motion. Leave them.

## 6. Findings

### 6.1 Many small requests behind a lock that runs them one at a time

**Root cause.** Two designs that are each reasonable and cancel each other out. Widgets ask for their own parallel request;
the session lock makes a session's requests serial.

**Evidence.**

- Each widget is a deferred group of its own (`rust/halogen/src/widgets/widget.rs:908-912`, `go/dashboard_widgets.go:197-204`),
  and Inertia sends one reload per group (`IN/core/src/router.ts:891-896`). The framework's guide says a named group is for
  a "separate parallel request" and that by default all deferred props share one (`LR/inertia.md:289`).
- Every request with a session cookie takes an exclusive lock, reads included. A waiting one tries every 50 ms
  (`block_session.rs:19,43-63`; Go `go/stack.go:339-349`).
- P46's own spec said background reloads "that only read take no lock" (`roadmap/phases/p46-production-security-and-reliability.md:22`,
  T46.8). The shipped middleware locks all of them, because `StartSession` writes the whole session back after every request
  (`laravel-rust-http-0.3.0/src/session/middleware.rs:60-115`; Go `LG/middleware/session.go:31-62`).
- The client adds its own queue: background requests wait for writes and writes wait for background requests
  (`core/src/writes.ts:5-10,104-131`).
- Rust resolves sibling props of one request concurrently (`IR/props/resolver.rs:1,141`, `join_all`). So one request with five
  widgets would run them together, where five requests run them in turn. Go resolves in order (`LG/inertia/resolve.go:142-144`).

**Scale.** Background time is the sum over N of (server time + up to 50 ms), N = deferred widgets + charts in view + badges +
tab counts + manager badges. The Forge's home dashboard has 6 widgets, of which
5 load after the page (`rust/examples/demo/src/admin/dashboard.rs:75-92`). Each request also runs
authentication and `share()` again. The user's next click and the next save join the same queue.

**Design if built today.** A page declares what is late, and one request brings it. A request that only reads the session
neither locks nor writes it.

1. One default deferred group for widgets, badges, tab counts, manager and sub-navigation badges. `rescue()` is per prop, so
   one failing widget still fails alone. `when_visible` stays a request of its own, by viewport.
2. Read-only session for partial reloads and JSON reads: load, don't age the flash, don't save, don't lock. PHP has it as
   `session_start(['read_and_close' => true])`, documented for avoiding needless locks; Laravel makes blocking opt-in per route (Laravel docs, Session Blocking).
   `StartSession` has no such mode in either edition, so this is a small public API to ask upstream (D38).
3. With 2 in place, the client's gates go: no background request can take a save's toast.

**Incremental against target.** Step 1 alone is the incremental fix, changes a few lines in each backend, and removes most of
the queue. Step 2 is the real design. Do both, in that order. Don't turn the lock off for reads without 2: a poll that began
before a save would write the old session over the new one.

**Breaks.** With one group, quick widgets wait for the slowest. In Rust the widgets then query at the same time, each of
which can hold a connection of the pool. A host that marks a widget as slow needs a way to give it its
own group, which pays off only after step 2. With step 2, a poll no longer extends the session, so an idle tab with a live
table logs out on time. That is a change of behaviour, and the safer one.

**Size.** Step 1 small. Step 2 medium, with an upstream wait.

**Proof.** Dashboard trace before and after: time from first render to the last widget, and the gaps between requests on the
server's log. Refuted if the gaps are near zero and one slow widget dominates.

### 6.2 Known work that starts late

**Root cause.** The first response names the page, the layout, the form's controls, the chart widgets and the icons. The client
starts loading several of them only when React reaches them, so the network is serial where it could be parallel. Vite's guide
names this pattern as the round trip that its preloading exists to remove (features, "Async Chunk Loading Optimization").

**Evidence.** Section 1 and 5: layout after `app.js`; icon map then icons; controls after the form mounts; chart chunk after
its data; modal chunk, then its data, then its controls; page chunk after the visit's response.

**Scale.** One round trip per step, so it grows with distance and not with data.

**Design if built today.** Data and code for a page load from the same event, once.

1. **The layout is a static import of the page.** Inertia's `layout` callback may return `[Component, props]`
   (`IN/core/src/layout.ts`, `LayoutCallbackReturn`), so `Index.layout` can return the layout that the page imports beside the
   props it returns today. Two families exist, app and auth, and `layoutOf` already maps names to them (`app.tsx:43-46`). Then the manifest's closure holds the
   layout, and both backends preload it with no change. Only the error page, which picks at run time, stays dynamic.
2. **`resolve(name, page)` starts what the props name.** It receives the page (`IN/react/src/createInertiaApp.ts`,
   `ComponentResolver`). It calls the existing `preload(components)` (`form-chunks.ts:59-69`) for create, edit and view, and a
   matching call for charts and table widgets from `dashboard.widgets`. Not awaited: Suspense covers the rest as today.
3. **A modal's code loads with the intent, its data with the click.** `useActionRunner` starts the `import()` on pointer down or
   focus, and starts the JSON itself at `run`, then hands the promise to the modal. Merge `record-modal` into
   `relation-manager-form`.
4. **The other pages load while idle.** After the first page, prefetch the panel's other page chunks with
   `<link rel="prefetch">`. Laravel documents this for code-split SPAs as Asset Prefetching (`Vite::prefetch`). With section 6.5
   it is about five files.

**Incremental against target.** These are the target. The alternative, adding the layout to each backend's preload list, fixes
one case in two languages and needs the renderer contract to name layouts. Not recommended.

**Breaks.** Nothing visible. A host page still gets the layout through `layout(name, page)`.

**Size.** 1, 2 and 4 small, 3 medium.

**Proof.** Depth of the request chain in a throttled trace: list 5 to 4 (and to 2 with 6.6), create with selects 4 to 3, login 3 to 2,
modals 3 or 4 to 2. Refuted if the layout wave ends before the preloads do.

### 6.3 The page is one subscription

**Root cause.** The locale, the time zone, the translator, the panel and the URL are read through `usePage()`, so a component
that needs a constant re-renders on every response. The row context has the same shape: it mixes what a row shows with the
selection.

**Evidence.** Section 4.

**Scale.** Text cells x responses. A list gets at least two responses after its first render (badges, tab counts), then one per
poll, live event or lazy column batch. Selecting a row costs rows x columns.

**Design if built today.**

1. **A locale context and a panel context in the two layouts.** Each layout reads the page once and provides memoized values:
   `{ t, timeZone, locale, direction }` keyed on `translations` and three strings, and `panel` keyed on its parts. Inertia keeps
   the identity of unchanged props on a partial reload and of `once` props across pages (`IN/core/src/response.ts:442-454`), so
   the values stay. This is React's documented answer (`useContext`, "Optimizing re-renders when passing objects and
   functions"). `useTranslator`, `useTimeZone` and the rest keep their names and their callers.
2. **`usePage()` only in pages and in components that read a prop that changes.** An oxlint `no-restricted-imports` rule for
   `components/columns`, `components/table` and `components/ui` keeps it so.
3. **Selection through the table's atoms.** Rows take `table.Subscribe` or `useSelector` on `table.atoms.rowSelection` for their
   own id (`TT/table-state.md:117-184`). `RowsContext` drops `rowSelection`; an action that posts the selection reads it when it
   runs. Only an action with `selectedRecordsField` subscribes to whether anything is selected.
4. **The shell split into memoized parts** that take what they show: sidebar, header, notifications.

**Incremental against target.** Step 1 is both, and it makes the `memo` that is already there work. Do it first. No store
library and no rewrite is needed. Virtualization isn't either: TanStack's guide calls normal rendering preferable for small
tables (`TT/virtualization.md`), and pages are 10 to 100 rows. The React Compiler stays off (Table issue #6677, the skill).
TanStack notes that the compiler's gain came from stopping parent renders (`TT/react-compiler.md:26`), which 1 to 3 do by hand.

**Breaks.** Tests that mock `usePage` for a cell need a provider. A host component that reads `usePage()` still works.

**Size.** 1 and 2 medium (148 files keep their call, the hooks change), 3 medium, 4 small.

**Proof.** React Profiler on a 50 x 8 list: components rendered when the badges land, when one row is selected, on a poll.
Target: the badges, one row, and the changed rows. If today's commits are under a frame on a slow laptop at 4x throttling,
rank this lower.

### 6.4 A keystroke costs the whole form and the whole page

**Root cause.** The form session publishes one snapshot for the whole form, the component that owns it also owns a counter that
changes on each edit, and the draft is written to the history on each edit.

**Evidence.**

- `useFormStore` returns the whole snapshot (`packages/react/src/hooks/use-form-store.ts:20`), rebuilt on each change with every
  field's state resolved and a deep comparison with the defaults (`core/src/form-session.ts:662-708`).
- `FormRenderer` rebuilds its `context` on each render (`form-renderer.tsx:127-136`) and no field is memoized, so every field and
  layout renders.
- **Then it all renders again.** An effect on `store.values` calls `setChanges` whether or not the resource autosaves
  (`components/form/resource-form.tsx:191-200`); only the next effect checks `delay === undefined` (`:204`).
- **Then the page is serialized.** An effect on `store.values` calls `rememberDraft` (`resource-form.tsx:164-169`), which calls
  `router.remember` (`core/src/remember.ts:39`), which replaces the history state: `structuredClone(page.props)`, the whole
  page to JSON, AES-GCM, `history.replaceState` (`IN/core/src/history.ts:21-28,68-86,166-241`, `encryption.ts:56-67`).
  History encryption is on by default (`rust/halogen/src/panel/auth.rs:89`, `go/panel.go:112`). That page includes the 54 kB
  catalog, the schema, the navigation and the loaded managers. One typed letter costs all of it.
  WebKit also refuses more than 100 state writes in 10 seconds (`History.cpp`), which only a held key would reach.

**Scale.** Fields x 2 for rendering. Page JSON for the draft, with nothing to do with what was typed.

**Design if built today.** Core's session stays the single source (D14). What changes is the binding and the timing.

1. **The session owns autosave's timer and the draft's.** Both are framework-free behaviour and belong in core. A draft is
   remembered once typing has paused, and flushed before a visit and on `visibilitychange` to hidden, which MDN calls the last
   event a page can rely on.
2. **The session publishes per field.** `getField(name)` returns a cached object (value, state, error, patch) and
   `getStatus()` the form's (dirty, processing, uploading). React reads them with `useSyncExternalStore`, whose snapshot must be
   cached, as its reference says. `FormRenderer`'s context holds the session, which never changes; each field and each
   conditional layout subscribes to itself.
3. Repeaters and builders subscribe per item by path.

**Incremental against target.** Step 1 removes the second render and the encryption: small, and probably most of the gain. Step
2 is worth it for long forms and should follow. Adding `memo` around fields without 2 would not hold, because `context`,
`states` and the callbacks change together. Replacing the session with a form library isn't supported by anything found here.

**Breaks.** A tab that crashes within the pause loses that pause's typing. `FormStore` as a context value for plugins changes
to hooks; before 1.0 that is allowed.

**Size.** 1 small to medium. 2 large: every layout and control that reads `context.store`.

**Proof.** Type 20 characters in a 30-field edit page with one relation manager loaded, 4x throttling: event duration, commits
per key, time in `structuredClone` and `stringifyPage`. Refuted if a key stays under 16 ms.

### 6.5 The graph is cut by default rules

**Root cause.** Three `codeSplitting` groups (`packages/react/vite.config.ts:133-139`) and automatic splitting for the rest.
Rolldown's guide says automatic splitting doesn't take loading performance or cache invalidation into account.
The table is also a static import of pages that may not show one.

**Evidence.** Section 2. The `size-limit` budgets (`packages/react/package.json`) cover the entry's four files
(136.9 kB) and the list's page and table chunks (37.8 kB). The list loads 392.6 kB, so more than half of it can grow unseen.

**Scale.** Each shared module with a new set of consumers is a new file. The count grows with the component library.

**Design if built today.** Cut by what a page is, not by who imports what.

- `react`: react, react-dom, scheduler. Changes with React only.
- `app`: the entry, Inertia, core.
- `panel`: what every panel page shares, the layout, the UI SDK kernel, menus, tooltips, and the renderer's own icons. Today 81
  files, 120.7 kB br 11 joined.
- One group per family, list, record, dashboard, auth, with `entriesAware: true` and an `entriesAwareMergeThreshold`, which
  Rolldown documents for this: modules shared by the same entries go together, small groups merge.
- Lazy: `TableWidget`, `RelationManagerTable`, `DashboardFilters`, the wizard, the conflict dialog, started from `resolve`
  (section 6.2) when the schema has one.
- The controls and editors stay as they are, a chunk each.

| List | Files | Bytes sent |
|---|---|---|
| Today, Rust (br 4) | 125 | 396.7 |
| Today, Go (gzip) | 125 | 392.6 |
| Grouped, precompressed (br 11) | about 6 to 8 | about 302 |

That is 24% less without removing a feature: entry 115.7, shared 120.7, list 65.3, each compressed as one stream. Dashboard,
edit and view without a table are 254, 267 and 275 joined, against 371, 394 and 404 today.

**Incremental against target.** The lazy table is an incremental fix that stands alone. The groups are the target, in one
config file. I recommend both. A single bundle for the panel is simpler still, but login and
every page would then carry every other page.

**Breaks.** A release that changes one component replaces a larger file. A panel's assets change with a Halogen release, and
hashed import names already spread a change to its importers, so little is lost. Login must not inherit `panel`: give `auth` its
own group and a budget.

**Size.** Small in code, medium in checking.

**Not established.** Whether `entriesAware` counts dynamically imported pages as entries; its types say "entries". One CI build
answers it. If it doesn't, `test` functions by folder do the same with more config.

**Proof.** The size table above from a CI build, then a cold load at 4G and cable. The effect of 125 files on HTTP/2 itself is a
hypothesis; the bytes are not.

### 6.6 An icon's name is sent where its drawing would do

**Root cause.** The wire carries `icon: "users"`. To draw it, the browser loads a map of 2,169 imports (36.3 kB gzip) and then a
chunk, per icon, after the first render. Lucide's own page on `DynamicIcon` says it isn't recommended, for the request per icon
and the flash, and keeps it for names that a CMS stores.

**Evidence.** `components/icon.tsx:9,39-46`; D13 (`roadmap/decisions.md:213-224`). Lucide's map is also why the renderer's own
static icons are files of their own.

**Scale.** One effect, import and render per icon instance, one file per distinct icon, plus the map.

**Design if built today.** The server sends the drawing. Lucide publishes every icon as data, `lucide-static`'s
`icon-nodes.json`, which the contract already checks its names against. A median node is 193 bytes; 20 navigation icons are
4.0 kB raw, 1.4 gzip. The contract adds the nodes beside the names that a page uses, inside the `once` props that already carry
the names (navigation, schema). The renderer draws them with lucide-react's documented `<Icon iconNode={...}>`, as it already
does for a host's custom icons (`icon.tsx:35-38`).

What follows:

- Icons are there in the first render, and the server can paint them in the shell instead of grey squares.
- No map on any page, and the renderer's own icons join their chunks (12.6 to 2.9 kB gzip on the list).
- `DynamicIcon` stays as the fallback for a name that only the client knows, such as a host component's.

**Incremental.** Preload the map and the navigation's icon chunks from the server. It removes two serial steps and keeps 36 kB,
50 files and the flash. Not taken: D74 accepts the contract change.

**Breaks.** The contract, both backends' embedded data (486 kB raw, 101 kB gzip in the crate and the module), and D13's text. It is
not the sprite or generated map that D13 rejected: the file is published by Lucide and read as data. D74 takes it.

**Size.** Medium, in three codebases.

**Proof.** Filmstrip: time from first render to the last navigation icon. Request count minus the map and one per icon.

### 6.7 Navigation does work twice

**a. A remembered list query costs a second visit.** The list renders, then an effect reads the query from `localStorage` and
visits again (`hooks/use-list-query.ts:155-169`); the dashboard's filters do the same (`pages/Dashboard.tsx:45-63`). Two requests,
two renders, and the hover prefetch fetched the wrong URL. *Design:* resolve the query before the request. Sidebar links carry the
stored query in their `href`, so click and prefetch ask for the right page at once. The effect stays for a redirect that lands on
the bare list after a save. Small to medium. Behaviour: the link's address shows the query on hover.

**b. The page's code waits for its data.** Inertia resolves the component when it applies the response. *Design:* section 6.2 step 4.
Inertia 3's instant visits (`component` on a link, `IN/core/src/router.ts:351-360,658-703`) would show the target page at once, but
with shared props only, so each page would need a complete loading state. `watchSlowVisits` already covers the slow case after
300 ms (`core/src/slow-visits.ts:4`). Not recommended now.

**c. Badges are a request after every full visit.** `nav-main.tsx:68-78`, so that a save's toast isn't taken by the wrong request
(`handle_inertia_requests.rs:171-172`). *Design:* join the deferred group (6.1 step 1), and after 6.1 step 2 the reason is gone.
Until then keep the wait for a write in flight, which `<Deferred>` doesn't have: this is the risk in step 1 and needs a test.

**d. The navigation's `once` key is random per process.** `rust/halogen/src/navigation/build.rs:26`, `go/share.go:425`. Behind two
or more instances, visits that alternate send and compute the navigation again. It also includes every attribute of the user
(`build.rs:36`, `go/share.go:433`), so a host that touches `last_seen_at` sends it on each visit. *Design:* key on a hash of the
panel's declared navigation taken at boot, plus the user's id and the attributes the host names. Trade: a deploy that changes only
the code of a policy leaves an open tab's sidebar as it was until it reloads; the server still refuses the page. Small.

### 6.8 The catalog travels with the document

**Root cause.** 1,032 strings are a page prop. `once` saves the visits, not the document, and it puts the catalog in every history
entry.

**Evidence.** 54.3 of 56.3 kB of the login page's JSON, 13.2 of 14.2 gzip. On a repeat load it is most of what the network carries.

**Scale.** Catalog size x (documents + page swaps + draft writes).

**Design if built today.** The catalog is an asset: one ES module per locale and content, at a hashed immutable URL that the panel
serves, `modulepreload`ed in the head and awaited in `resolve` beside the page. `panel` carries its URL and the direction that the
root view needs (`app.html:2`). `useTranslator` reads core's store. A locale switch is an
Inertia visit, so `resolve`, which runs for each page it applies (`IN/core/src/page.ts:333`), awaits the new module before the swap. The
catalog already has a version, its `once` key.

**Incremental.** None that is good. Sending a subset per page means a list of keys per page, which is machinery.

**Breaks.** The contract (`translations` goes), hosts and plugins that read `props.translations`, and the tests that set it.

**Size.** Medium.

**Proof.** Repeat load bytes: about 17 to 4 kB gzip for login. Draft and history write time from 6.4's trace. If step 1 of 6.4
lands first, this is mostly about repeat loads: worth doing, not urgent.

### 6.9 Compression on each request

**Evidence.** Rust compresses through tower-http's layer (`http/middleware/mod.rs:44-46`, `http/routes/mod.rs:168-172`), whose default
brotli level is 4 (tower-http 0.6.11 and 0.7.1, `src/compression/body.rs:332-342`). Go sends gzip only (`go/react/react.go:114-116`). Live: the
app chunk is 132.4 kB in brotli, which is no better than gzip 6 at 131.3; level 11 gives 112.6. Neither caches the result.

**Design if built today.** A content-hashed file is compressed once, when it is made. `npm run copies` writes `.br` and `.gz` beside each
file of `dist`, and the asset route picks one by `Accept-Encoding`, with `Vary`. tower-http documents this as `precompressed_br` and
`precompressed_gzip` on `ServeDir`; an embedded bundle needs the same choice in the handler it already has.

**Breaks.** Larger crate and module: the compressed copies. Skip the 2,168 icon chunks.

**Size.** Small to medium. **Proof.** Bytes are known: list 396.7 to 347.3 in Rust and 392.6 to 347.3 in Go, before any regrouping.
A CDN that recompresses hides part of it.

Smaller, same area: Rust's named entries answer `no-cache` without an ETag when a URL has no `?id=` (`assets.rs:26-33`), so they
can't revalidate. On the demo the host's theme (249 kB raw, 41 compressed) and `extensions.js` came without `Cache-Control`; that is the
host's static route and not the panel's. Document it, or have `Panel::theme` link a versioned URL.

### 6.10 Per-row and per-cell machinery

**Root cause.** Behaviour that a table needs once is mounted in each row or cell.

| Each | Has | Evidence | Design |
|---|---|---|---|
| truncated cell | a layout read per render, a `ResizeObserver`, a render when cut | `text-column.tsx:239-266` | Measure on pointer enter. One tooltip for the table, with the cell as payload: `createTooltipController`, which UI SDK documents for a long list (`UI/components/tooltip.md:454`) |
| row | a menu and its store | `action-group-menu.tsx:114-160` | One menu per table through `createMenuController`, the row as `payload` (`UI/components/menu.md:810,1075`, "like one per table row"). Closed content is already unmounted, so the gain is the stores and triggers |
| row | a shortcut registration, O(R²) at mount | `use-key-bindings.ts:75-112` | Register once per table and find the focused row when a key fires. Register nothing for an empty list |
| cell | 4 to 8 `cn()` calls | `data-table-grid.tsx:482-508` | Compute per column in `cellLayout`, not per cell |
| pinned column | write then read | `use-table-scrolling.ts:24-27` | Read all widths, then write |

**Breaks.** A cut title's tooltip opens on the same hover. Screen readers read the full text today and still would. Focus return
from a shared menu needs a test.

**Size.** Medium. **Proof.** Mount time of 100 rows before and after, alone and after 6.3. Do it after 6.3, since fewer renders
shrink it.

### 6.11 Two `cn` engines

**Evidence.** The registry's components import `cn` with its default tables (`components/ui/dropdown-menu.tsx:5`); `lib/cn.ts` builds
another from `cn/config`, whose 45.6 kB JSON is compiled in the browser on the first call. About 28 and 59 kB raw.

**Design.** `cn/vite` next to `tailwindcss()`, which its build guide gives for an app with a custom theme, and `createCn(tables)` from
`cn/engine` for both. P64 left it out because the guide excludes published component libraries
(`p64-design-system-and-responsive-layout.md:126`). The panel's bundle is an application build, so that exclusion doesn't apply to it.
Host classes reach these components through the import map, so the tables need `full: true`, which keeps every class group.

**Breaks.** The registry's components would then know Halogen's type and tone names. That fixes a class of wrong merges, and needs the
screenshots checked. **Size.** Small. **Proof.** About 10 kB gzip from the manifest; the compile time from a trace.

### 6.12 Fonts

Preload Inter latin with `crossorigin`, as MDN documents for fonts found inside CSS. 73 kB earlier in the queue means less for scripts on a
slow link, so it is a trade to measure by layout shift and first render. Don't preload latin-ext. `fonts.css` may stay: it is separate so
that a theme can replace `app.css` alone.

## 7. Target architecture

```
document   shell with icons, one CSS set, font preload, 6 to 8 preloaded scripts, catalog module
           page JSON: records + what the first view shows
app.js     resolve(name, page): page with its layout, controls and widgets the schema names, catalog
render     contexts: locale, panel (stable); table atoms; form session per field
after      one deferred request, read-only session: widgets, badges, counts
idle       the other page families
```

Each step ships alone. 1 to 3 need no contract change.

| Step | Contents | Findings | Can go wrong |
|---|---|---|---|
| 0 | Trace harness in the existing browser suite: request depth, bytes, long tasks, event durations, commits, on Forge's dashboard, posts list and post edit. `size-limit` per page with its layout | all | Numbers from shared runners are noisy: keep counts and bytes as gates, times as reports |
| 1 | Layout static; `resolve` starts controls and charts; lazy table in widgets and managers; one deferred group | 6.1, 6.2, 6.5 | The badge request loses its wait for a write: keep it, or the save's toast goes missing |
| 2 | Locale and panel contexts; selection through atoms; autosave and draft timers in the session | 6.3, 6.4 | A stale context value after a locale or tenant switch, which are Inertia visits (`nav-user.tsx:181-186`): keep a test for each |
| 3 | Chunk groups; precompressed files; `cn/vite` | 6.5, 6.9, 6.11 | Login grows by inheriting shared code; circular chunks; a shared module duplicated across the import map |
| 4 | Icons as data; catalog as an asset; stable navigation key | 6.6, 6.7, 6.8 | Contract, three codebases and plugins change together |
| 5 | Per-field form binding; shared tooltip and menu; shortcuts per table; queries in links | 6.4, 6.7, 6.10 | Conditional layouts, repeaters, live fields and collaborative editors are the hard cases |
| 6 | Read-only sessions from upstream, then remove the client's request gates | 6.1 | Upstream declines: Halogen keeps its own under D38 |

If only three things are done: step 1, the contexts of step 2, and the draft and autosave timers.

Kept through all of it: the look, the shell, keyboard and screen reader behaviour, asset modules and plugins on the shared
import map, the strict CSP.

Behaviour that changes: polling stops extending the session (6.1); a crash can lose the last pause of typing (6.4); sidebar links
show the remembered query (6.7); an open tab's sidebar can lag behind a policy-only deploy (6.7).

## 8. Server rendering

The frameworks support it: the guide runs `node bootstrap/ssr/app.js` beside the binary (`LR/inertia.md:961`). Halogen turns it off on
every page (`.without_ssr()` in `handlers/resources.rs`).

- **Buys:** the list's rows and the form's fields in the first paint, in place of bars.
- **Doesn't buy:** an earlier usable page. The same scripts load and hydrate, and the render work moves in part to the server. No search
  engines either, since panels sit behind a login.
- **Costs:** a Node process in every host, in both editions, with its deploys, memory and failure mode. Every component, plugins and
  custom elements included, must render without a DOM. The shell and its tests go.

Not recommended. Login already works before JavaScript, and the shell covers the wait. Look again only if, after steps 1 to 3, the
trace still shows a long gap between the shell and the rows. D74 offers it as an opt-in.

## 9. Already right, keep it

- The server-painted shell, and a login form that works without the bundle.
- `immutable` hashed assets; the exact preload of a page's static closure. It only lacks the layout.
- `once` props for catalog, navigation and schema; the schema's key by content; partial reloads by name on page, sort and search.
- Typed projection: the list sends only the columns it shows (D11, D12).
- Hover prefetch with cache tags in the sidebar, mouse-down prefetch on rows.
- Search and filter drafts that stay local until the pause.
- `memo(RecordTableRow)`, stable `cellLayout`, 20 rows first. They start to pay once the contexts are split.
- Editors, charts, the palette, dialogs and the WebSocket client behind `import()`.
- One instance of React, Inertia and core through the import map, and the strict entries that make it safe.
- A persistent layout; `preserveEqualProps`; fonts split by `unicode-range` and self-hosted; one CSS file for all pages.
- `rescue()` per widget; charts by viewport.
- History encryption. Its cost comes from the size and the rate of writes, so fix those and keep it.
- The session lock for requests that write.

## 10. What needs a trace

1. Milliseconds of 6.3 and 6.4 on a normal laptop and at 4x throttling. They decide whether per-field forms (step 5) are worth their size.
2. The lock's queue on a real dashboard: the sum of server times against the gaps.
3. Whether a cancelled visit releases its lock at once in each backend.
4. The cost of 125 files over HTTP/2 beyond their bytes, and parse and compile time of 1.1 to 1.3 MB of script.
5. Coverage: unused JavaScript and CSS per page. `app.css` at 247 kB is the likely surprise.
6. The time `structuredClone`, JSON and AES-GCM take on a page swap.
7. Layout shift when Inter arrives.
8. The size of real list and edit documents. Only the login document was measured.
