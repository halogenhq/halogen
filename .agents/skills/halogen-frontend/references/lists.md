# Lists, filters and widgets

The server sorts, searches, filters and pages. The list draws what it answers and asks for the next query. `DataTable` is the renderer's own: a resource's list, a relation manager's table, a table widget, a select's table and a screen's table all use it.

## The table's files

In `packages/react/src/components/table/`, which Vue and Svelte [follow name by name](../SKILL.md#the-renderers):

| File | Responsibility |
|---|---|
| `data-table.tsx` | `DataTable` and what it composes, with `EmbeddedTable`, what a table on another page or on no page takes |
| `late-props.ts` | The contexts of what the page loads after the rows |
| `use-list-table.tsx` | The TanStack table, its column definitions, the rows under their groups |
| `use-table-layout.ts` | The viewer's layout, over which core's `tableColumns` says what shows and what stays in view |
| `use-rows-context.tsx` | What every row shares, and the `RowState` of each: its record, link, actions and edits |
| `use-row-expansion.tsx` | The expanded rows |
| `data-table-grid.tsx`, `data-table-row.tsx`, `data-table-cells.tsx` | The table and how it scrolls, its rows and its cells |
| `data-table-cards.tsx`, `list-cards.tsx` | The same records as cards |
| `data-table-board.tsx`, `data-table-calendar.tsx`, `data-table-planner.tsx` | The same records in a board's columns, on a calendar's days and in a planner's rows, each in a chunk of its own |
| `period-bar.tsx`, `draw-planner.ts` | The period, its arrows and the views over a calendar and a planner, and the one place that names the planner's library |
| `list-toolbar.tsx`, `list-search.tsx`, `list-layout-switch.tsx`, `display-popover.tsx`, `list-frame.tsx` | The searches and the bar, the switch between rows, a board, a calendar and a planner, the Display panel, what stands around the list |
| `saved-views-menu.tsx` | The view that the list is in, at the end of the tabs or the toolbar, and under Display on a phone |
| `data-table-bulk-bar.tsx` | The selection's bar, with the bulk actions, which loads with the first selection |
| `reorder-controls.tsx`, `data-table-reorder.tsx`, `fields/moves-menu.tsx` | Reorder's button and column head, the rows that move, which load once the user reorders, and a row's menu of moves, which a pair of a narrow form has too |

What these decide of their data is in core's `./table`:

| Module | Responsibility |
|---|---|
| `table-cells.ts` | `tableColumns`, the columns that show, link and pin, the spans of the column groups, and the classes of a column's cells |
| `cell-styles.ts` | `cellStyles`, a cell's width, its pinned place and its classes, by what the renderer's table says of its columns |
| `bulk-run.ts` | `bulkRun`, how a bulk action runs and what its modal says, `selectionWords`, the count and the offer to select more, and the bulk actions that the page's records offer |
| `table-rows.ts` | `rowRules`, where a row leads, whether it can be selected and whether a click does more, the column that holds its link, its tint, and whether the records show as cards |
| `table-measure.ts` | `watchPinnedOffsets`, `watchStickyHeader`, the header that stays in view, and `watchTableFit`, the fit of a table too wide for its box. The shadows over the scrolled edges are the root's `watchScrollEdges` |

Beside them:

| File | Responsibility |
|---|---|
| `hooks/use-list-session.ts` | The list's `createListSession` |
| `hooks/use-record-write.ts` | A drop's write through the column updates' route, with the record's version |
| `hooks/use-selection.ts`, `hooks/use-snapshot.ts` | The list's `createSelection`, and how a component follows one of core's sessions |
| `hooks/use-table-scrolling.ts` | Runs core's watchers over the table |
| `components/patterns/tip.tsx` | `NameTip`, the name and shortcut of an icon alone, `Tip`, and the popover of reasons that the rows share |
| `components/actions/action-group-menu.tsx` | The menus of grouped actions, and those that the rows share |
| `hooks/use-key-bindings.ts` | The shortcuts, the rows' among them |
| `components/screens/screen-table.tsx` | A screen's table |

## TanStack Table

Load the `table-state` skill first. `@tanstack/table-core` ships others, unlinked since the dependency is indirect: `node_modules/@tanstack/table-core/skills/<name>/SKILL.md`.

- **The query and the layout are controlled.** They come from the page, and each `on…Change` turns an updater into a visit or a layout with `functionalUpdate`. TanStack compares a slice by identity, so each one is memoized.
- **The selection is core's,** not a feature of the table. `createSelection` (`table-selection.ts`) holds it, and what shows it follows it with `WithSnapshot` or `useSnapshot`: a row's `tr`, its checkbox, the page's checkbox and the toolbar's row.
- **Features** are declared once, in `lib/table-features.ts`. A client-side table adds its own in a chunk that it waits for.
- **The column definitions** change with the schema alone. A cell reads its record from `RowContext` and what the rows share from `RowsContext`, so a visit doesn't rebuild them.
- **The store** stays TanStack Table's. `@tanstack/react-store` and `@tanstack/store` aren't dependencies.
- **The adapter** is the framework's: `@tanstack/react-table`, `@tanstack/vue-table` or `@tanstack/svelte-table`, at one minor. The linked skill is React's, so read the others' in `node_modules/@tanstack/<framework>-table/skills/`.

## What renders

`data-table-renders.test.tsx` counts each of these: the parts with React's `<Profiler>`, and the list by its calls of `useListTable`, since a part that renders in the list is a commit of the list too.

| What happens | What renders |
|---|---|
| A page of rows arrives | The list once, and a second time for the rows past the twentieth |
| The tabs' counts or the summaries of every record arrive | The tabs or the footer |
| A response without the list's props, such as the navigation's badges | Nothing on the page: the list, its page's actions and its widgets are each a `memo` |
| A widget's data | The widget |
| A key typed in a search | The toolbar, which holds the searches' drafts. They follow `searched` when something else changes the query |
| A click that sorts | The header, until the answer's records arrive |
| A checkbox | Its row's `tr` and checkbox, the page's checkbox and the selection bar, without the cells |
| A pointer that crosses the rows | The table's tooltip and the trigger under the pointer. Nothing mounts in a row |
| A poll | The list, and the rows and cards whose `RowState` or place changed |
| Any response with records | The cells that show how long ago a moment was, which read `RecordsContext` |

- **Inertia sets a page with each answer,** and keeps the identity of the props that it leaves alone. So a part that reads the page hands what it found to a `memo`, as a widget's `Content` does.
- **A page's `layout` runs with each answer** and returns new elements. What it puts in the header is a `memo` over the page's props, as the list's `PageActions` is.
- **A prop that loads after the rows** has a context in `late-props.ts`, which each `DataTable` provides and what shows the prop reads.
- **A row compares its `RowState`** field by field as JSON (`sameRow`), since each visit brings its records anew. What a cell shows of its record belongs in it, as a value. `memo` can't see what a row's methods read.
- **`RowsContext` keeps its identity** while a visit changes the records alone. A handler reads the latest render through `latest`, and never while rendering.
- **In Svelte, a method of the table or of a column follows the table's options,** which each sort and visit sets anew. A row's cells call them under `untrack` and draw again as `cellLayout` changes. A prop that comes in a spread object counts as changed with every other prop of it, so what each row reads goes through a `$derived` first.
- **An action that reads the selection** renders as it starts and ends (`WithSelected`), and takes the keys as it runs.
- **`usePage` stays out** of `components/table` and `components/columns`, which oxlint's `no-restricted-imports` checks. The page passes the value as a prop, or `lib/panel-context.tsx` provides it.

## What lays out

A read of the layout after a write makes the browser style and lay out the page at once.

- **The table's elements are refs** that the grid's effects read as it mounts. An element in state would render the list again.
- **A pinned column** sticks at TanStack's offset (`getStart`, `getAfter`) from its first paint. `usePinnedOffsets` reads every width before it writes, and writes an offset only for a column that isn't at it, since every cell inherits the property.
- **A table that would scroll** first narrows the gaps between its columns, by its `data-tight`, then takes room from the record's title, down to 17 rem, by the box's `--title-measure`: `useTableFit` decides before the paint. A table still too wide scrolls under its rows' actions, which stay whole. After the paint only a box of another width changes either, so a cell that grows late never moves a word from under the pointer.
- **A placeholder in a cell** has the width of what replaces it (`PendingControl` of `columns/column-cell.tsx`), since the fit is decided by it.
- **The rows' lines** are the cells' borders in a table of separate borders. A pinned cell covers a collapsed one.
- **A `Toolbar`** measures its row when the keys of its controls change. Its `ResizeObserver` sees a control or a row that changes its width.

## What the rows share

A table mounts one of each, however many rows it has. The rows hold the triggers, which name the table's popup by its controller, as UI SDK documents it (`controllers.md`, "Share a Popup").

| Shared | Provider | A trigger in a row |
|---|---|---|
| The tooltip | `SharedTips` | `Tip`, with its text as the payload |
| The popover that says why an action is disabled | `SharedTips` | `Reason`, with the reason as the payload |
| A menu for each group of row actions | `SharedMenus` | `ActionGroupMenu`, with the row's key and the trigger as the payload |
| A shortcut for each row action that has one | `useRowKeyBindings` | None: it runs on the row that has the focus |

- **Outside a table**, `Tip`, `Reason` and `ActionGroupMenu` mount their own popup. A part that a row may draw uses them rather than the registry's `Tooltip`.
- **Each trigger keeps its own description**, an element beside it, since the shared tooltip describes only the trigger that it is on.
- **A menu reads its row as the table renders**, so an open one follows a poll. It closes when its row leaves. UI SDK returns the focus to the row's trigger, or near where it was.
- **A group has a menu of its own** because its placement and width are the menu's. A table with one group has one menu.
- **`data-record-row`** holds the record's key on a row and on a card. The shortcuts read it from the row that has the focus as a key is pressed.
- **A column header's tooltip, an editable cell and its select** keep a popup of their own.

## The query

- **`createListSession`** (`list-session.ts` in core) makes every visit of the list, announces its result and remembers the query. It sorts and searches a client-side table in the address alone.
- **A change made while a visit loads** adds to what that visit asks for, until it ends. The snapshot's `pending` holds the tab, the sort and the filters asked for, which the controls show and `useFilterLabels` names. A client-side table's search and sort go with the visit too.
- `listParams` writes the query string: `search`, `search_columns`, `sort`, `group`, `tab`, `layout`, `limits[..]`, `calendar`, `planner`, `date`, `page` or `cursor`, `per_page` and `filter[..]`. An empty `filter[]` or `group=` means that the user cleared a default. `calendar` goes in only once the user chose a view, so a calendar in a narrow place opens on its agenda.
- A visit keeps the state and the scroll, replaces the history entry and asks for `RECORD_PROPS` with the props that read the query. A reload under the same query, as after a poll, asks for `LIST_PROPS`.
- `tabCounts`, `actionBadges` and `allSummaries` load after the page. `useActionBadge` gives a trigger its count, keeps the last one through the list's visits, and the trigger holds its room until the first comes. Core's `createAllSummaries` asks for the summaries again after the rows of another search, filter or tab, and the footer holds their room with skeletons until they come.
- **A table on another page** (`EmbeddedTable`) keeps its query under its namespace in the page's address, and reloads its own prop.
- **A table on no page** takes `EmbeddedTable.source`: the session hands each query to its `visit`, whose request answers the records, and its `loading` dims the rows. A select's table asks its field's endpoint, and a screen's table its part's `dataUrl`, which takes the same query string. Neither touches the address or the remembered query.
- The URL comes first, then the user's default view, then the query that the browser remembers.
- **The remembered query** is in core's `remembered-query.ts`, by user, tenant and path. `PanelLink` and the command palette put it in the link (`rememberedUrl`), so the click and the prefetch ask for the list as the user left it. A list that opens on a default view of the user's remembers none.
- **A redirect to the bare list** is the one arrival that visits again, with `arrivalQuery`. A list loaded by its address shows what the address says.
- A sort has up to `MAX_SORT_LEVELS` levels. Only the first column has an `aria-sort`.
- The result of a visit is announced once it settles, with the limit that a capped count or search has.

## Rows

- **The keyboard** moves along the rows on one tab stop (`./rows`), with the keys of `ROW_KEYS`, which the shortcut sheet lists. A field and a cell's open popup keep their keys. Enter in a cell's text input goes down its column, and Shift+Enter up it (`focusCellBeside`). When the focused row leaves, its neighbour takes the focus.
- **A click** follows the row's link, or does what `recordClick` says. A control in the row, a cell with `data-without-click` and a text selection don't count.
- **A pinned cell** is opaque, and draws the row's fill over its own surface as a gradient, since the registry's hover is translucent. Core's `css/patterns/record-row.css` draws the focus ring over the pins.
- **A height** is at least 40 px, or 48 px in a comfortable table.
- **A gap** of 24 px parts two columns, and of 16 px in a table that would scroll. Each cell of the grid takes half of it at either side, as `--cell-padding`. In a table that would scroll, a column of icons or numbers takes 9 px in all.
- **An unsorted column's icon** shows on hover and focus. `aria-sort` says that the column sorts, on a touch screen too.
- **An editable cell** writes by itself, with the record's version (`components/columns/cell-write.tsx`). A lazy column shows a skeleton until `lazyStates` come.
- **A long page** draws its first twenty rows (`EAGER_ROWS`), then the rest in a deferred render. React renders again after any initial value of `useDeferredValue`, so a shorter page gives none. A page that the user came back to (core's `isReturning`) draws them all at once, since Inertia restores its scroll in the next frame.
- **Cards** stand in for the table on a phone, unless the table opts out, and at every width with a `columnsLayout`. They share the rows' links, actions and selection. The main action stands on the facts' first line, or beside the menu on the title's line where no line parts the two (`actsOnTitleLine`), so that a finger's targets never overlap.
- **A bare list** (`isBareList` of core's `./table`) has no record and nothing applied, so `withoutTools` leaves its toolbar the filter of deleted records alone. Its tabs and any saved views stay, and a table on another page follows the same rule. A blank one (`isBlankList`) has none of those either, and holds the page's New button in its empty state. As the tools or that button go, `takeBackFocus` returns the focus to the list.
- **A related list's actions** have a row of their own above a narrow toolbar only with a New button (`creates`), and fold into the toolbar's menu otherwise.
- **A board, a calendar and a planner** are layouts that the user picks in the toolbar, or under **Display** in a narrow list, as `layout=board`, `layout=calendar` or `layout=planner` in the address. The server bounds what each reads. A move from the keyboard is announced and saved once it's dropped.
- **A board's keys** are core's (`./board`). Each column is a grid of one column, whose cards are its rows, since a card holds links and a menu. The whole board is one tab stop: `CARD_KEYS` move between the cards, and only the focused card's controls take Tab. `aria-label` and `aria-describedby` give a card its title and facts. A page that shows rows or cards says so with `useNavigation('rows')` or `useNavigation('cards')`, which the shortcut sheet reads.
- **A board's card** (`data-table-board-card.tsx`) labels a fact only where its value says too little alone, and draws a plain date as its day. The host's own format wins. Its actions are in one menu that the cards share (`data-table-board-menu.tsx`), a sheet on a phone. **Move to** there writes through the same transfer as a drop. A move whose card the list then leaves out says so in the toast of its save (`leavesList`), and the focus goes to the card that takes its place. A filter of the board's own column hides the columns that it leaves out (`filteredLanes`).
- **A planner** draws in the browser alone. On the server, and until the grid is there, a list of its rows' names holds its place. Event Calendar draws it, whose own roles and names core takes off, since they don't pass axe, and it has no moves by the keyboard, so core has them (`planner-grid.ts`). A drop is read by how far it went, never by the time that the library gives it, which is an hour late where the browser's zone skips one.
- **Reordering** moves the rows by their handles with `./sortable`, in the table's own order. While they move, each row's menu has **Move up** and **Move down** in place of its actions, and a tree's **Move under** and **Move out of**, from the `move` slot of core's primitives, which sends what a drop sends. Its code loads as the pointer or the focus reaches **Reorder**, and the rows stay as they are until it has.

## Selection, groups, pages

- A selection outlives a page and ends with the search, the filters or the tab. It is a list of keys, or everything that matches but the keys left out. A record that its own action deletes or detaches leaves it (`drop`). Shift selects a range, and the session keeps the version that each row showed, for a bulk action that requires them.
- The selection bar lies over the whole header, after the checkbox, so selecting a row never moves the rows and the toolbar stays usable. The bulk actions belong to the toolbar's chunk and draw the bar through a portal into the list's `Slot`. The columns' names stay in the document for assistive technology, with their controls out of the tab order.
- Cards, a calendar and a planner have no header. `SelectionStrip` holds the page's checkbox and the bar above them, and shows before anything is selected. A board has no checkbox for the page: its strip lies below the cards once one is selected, and the bar offers the cards shown, then every match.
- Escape clears the selection while the focus is in the list, unless a field, an open popup or a dialog has the key.
- **A list's selection is a chip of the assistant's** while it holds records, off until the user turns it on. The bulk bar offers it with `offerContext` from `@halogenhq/core/assistant-context`, and the message reads it as a bulk action sends it, with the list's query. A table on another page or on no page offers none.
- The server orders the groups and counts them. `joinGroups` joins those that span pages of an infinite list.
- The pager follows the paginator that the server sent: with a total, without one, or with a cursor. A capped count reads as `1,000+`, with no last page. The page sizes are left out where the smallest shows the whole list (`fitsEveryPageSize`).
- An infinite list polls while it shows its first page alone.

## Filters

`./filters` places them, and applies and describes them. `besideFrom` gives the container size from which a layout stands beside the records. Below it they open from their button, as a sheet on a phone.

- A deferred filter waits for Apply.
- The chips stand on the toolbar's own line where they fit, and under it otherwise (`useInlineChips`).
- A chip opens its own filter (`filters/quick-filter.tsx`), which applies at once whatever the table defers. A short list opens by itself, and any other control in a popover. The chip stays while its filter is open.
- A promoted filter (`filters/promoted-filters.tsx`) is the same `QuickFilter` behind a button beside the search. Where the toolbar shows it, its chip is hidden.
- A select filter shows a search field past `SEARCH_THRESHOLD` options, and only the options in view past `VIRTUALIZE_THRESHOLD`.
- `./query-builder` reads and writes the rules under `filter[..]`, with the groups' depth and the rules' count that the schema allows.
- A form filter and a custom filter draw with the form's own renderer.
- A filter that the renderer doesn't know is left out, and the rest works.

## Saved views, exports, imports

- Core's `saved-views.ts` compares a view's query with the page's, without the page or the cursor.
- The dialogs load when they open.
- An export sends the columns, the format and the records, as keys or as the query with its exceptions.
- `./import` reads a CSV's header row from the file's first 64 KiB (`IMPORT_HEADER_BYTES`), in the encodings that the server reads, and guesses the mapping. The server reads a workbook's header.

## Widgets and dashboards

- A widget's data is the prop `widget:<name>`, sent with the page, deferred or asked for in view, behind a skeleton of its size. One that fails offers to try again alone.
- A widget draws again with its own data alone, a host's included, so no other answer draws a chart again.
- A chart takes its card's width, a round one too, and its legend wraps in a narrow card. It has its table beside it for who can't see it, dashes the line to a partial bucket, and puts `CHART_LABELS_HOOK` on each label of its category axis. A bar or a slice with an address in `urls` opens it, through `markClicks` of `./chart-shape`.
- **A widget stands in a `WidgetFrame`**, a `Card` with its title and its actions in the header. A chart is `CHART_HEIGHT.regular` of core's `./chart` high, `compact` above a list or `band` beside its tabs' counts, and its placeholder holds that height, so a row of them lines up. A stats overview lays its tiles out by `statPlaces` of core's `./grid`.
- The widgets above a list fold behind a button that `widgetNames` names, which `userStorageKey` keeps by user and list. Until the user chooses, a phone starts folded, and a chart beside its tabs' counts below `BAND_FOLDS_BELOW`, where it would stand under them. `pageStarter` leaves out the code of a chart that starts folded.
- A screen's parts reuse what draws them elsewhere (`components/screens/screen-view.tsx`): figures as `StatsOverviewWidget`, a chart as `ChartWidget`, a table as `ScreenTable`, a record as `RecordView` and a host's widget as its registered component, each with the data of its part's own `dataUrl`.
- **A dashboard that its user arranges** has `dashboard.layout`. Core's `./dashboard-layout` says where a widget goes, how wide it may be and which writes that takes, and `customize-dashboard.*` of each renderer draws the grid with its drag and its menus, in a chunk that loads with **Customize**. A move writes the whole layout, one write after the other, and a refused one keeps the page.
- A dashboard's filters validate on the server and persist by user and dashboard (D22).
- Polling waits for a write.
