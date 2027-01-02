# Core and the host's registry

What `packages/core` exports and what a host registers.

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
| `form-*.ts`, `field-text.ts`, `expr.ts`, `mask.ts` | [Forms](forms.md), the assistant's suggestions among them |
| `page-parts.ts` | Which chunks start early, of the renderer's own `import()` maps: a page's by its props (`pageStarter`) and a form's by its components (`startControls`) |
| `part-load-error.ts`, `report-failure.ts`, `focus-first-empty.ts`, `page-props.ts` | A part whose code didn't arrive and its retry, a host component's failure as the window's `error` event, the field that a dialog's form focuses, the props of a related table and a widget |
| `table-*.ts`, `saved-views.ts`, `record.ts`, `rows.ts` | [Lists](lists.md) |
| `writes.ts`, `errors.ts`, `undo.ts`, `cache-tags.ts` | Requests, their failures and what they invalidate |
| `navigation.ts`, `slow-visits.ts`, `toast.ts`, `toast-options.ts`, `session-ended.ts`, `gateway.ts`, `panel-update.ts`, `leaving.ts`, `stuck.ts`, `scroll-edges.ts`, `login.ts`, `member.ts` | The shell's rules |
| `assistant-context.ts` | What a page offers to share with the assistant's message, and the suggestions that come back to a shared form |
| `user-storage.ts`, `remember.ts`, `remembered-query.ts` | What the browser keeps, by user, tenant and path |
| `key-bindings.ts`, `appearance.ts`, `breakpoint.ts` | The shortcuts that a user leaves on and the appearance that they choose, as stores that a renderer subscribes to, and the media query of a theme's breakpoint |
| `i18n.ts`, `format.ts`, `color-map.ts`, `css-hooks.ts`, `render-hooks.ts`, `width.ts`, `csp.ts`, `url.ts`, `search-fold.ts`, `json.ts` | Messages, values, looks and small rules |

| Entry | What it holds |
|---|---|
| `./registry` | The host's components, pages, elements, icons and editor extensions |
| `./form-session`, `./form-layout`, `./page-cards`, `./grid`, `./sortable` | A form's session, which of its layouts hide and what they count, its cards, grids and reordering |
| `./realtime` | The panel's connection, a record's presence and its live form |
| `./upload`, `./image`, `./rich-content`, `./date-time`, `./number-input`, `./phone`, `./collaboration` | What one kind of field needs |
| `./form-control`, `./choices`, `./list-fields`, `./markdown-edit` | A control's props and the focus after an error, a select's choice and the options of a tree, a repeater's and a builder's items, the edits of a Markdown toolbar |
| `./table`, `./rows`, `./filters`, `./date-filter`, `./query-builder`, `./import` | A list's parts, with the places of a card's columns in `./table` |
| `./rich-editor` | The rich editor's extensions, tools, triggers and value, on TipTap |
| `./rich-editor-collaboration` | A collaborative editor's shared document and carets, which load Yjs |
| `./dashboard-layout` | Where a widget goes on a dashboard that its user arranges, the widths that it offers, and the writes |
| `./board`, `./calendar` | Where a card or a record goes on a board and a calendar, and what the move writes, with a calendar's events, options and keys |
| `./planner` | The whole planner: its rows, its days and hours, its shades, its look, its keys and what a move writes. `createPlannerGrid` drives the grid library through the `DrawPlanner` that the renderer gives it. `./planner.css` gives the library Halogen's tokens |
| `./record-summaries` | The summaries that a client-side table adds up over the records that it holds |
| `./action-run` | The actions of a page: their modal and their runs |
| `./password-confirmation` | The question before an action that requires a confirmation: when to ask, and what the renderer's dialog shows |
| `./action-items` | The actions that a header and a row show, their words, how a trigger and its button look, a record's runs, and the key bindings of an action |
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
