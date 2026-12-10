# The docs' outline

This is the approved structure of Halogen's documentation: the pages under `docs/`, grouped by section in sidebar order. Samples use the store in `rust/examples/shop`, the tutorial builds that app, and features are described as available. Read shipped behavior from code and unbuilt behavior from its phase spec and decisions.

- **Page** names a file under `docs/` without `.md`, and its route under `/docs/`. Opening pages use `index.md` where listed; not every section has one.
- **Title** is the page's front-matter title. Code formatting in this inventory identifies API names; omit the backticks in front matter.
- **Type** is T for tutorial, H for how-to, C for concept and R for reference. The overview suffix identifies an opening page, whose declared type still applies.
- **Purpose** defines the page's scope.
- **Source** records research provenance: paths and anchors from the guide's Git history, repository files at their current paths, phase specs under `roadmap/phases/`, or original writing marked “new”. These entries do not replace reading the current page and code.
- **Bold rows** define sidebar subgroups, represented by separators in `meta.json`.

Keep this inventory, the pages, each folder's explicit `meta.json` order and the attachments in `rust/examples/shop/src/docs/` in agreement. A page added beyond the outline, such as an upgrade guide, joins all four in the same change. Rewrite this file whole under [SKILL.md](SKILL.md) when its structure or facts change.

## 1. Getting started (`getting-started/`)

| Page | Title | Type | Purpose | Source |
|---|---|---|---|---|
| `getting-started/index` | Introduction | C·overview | What Halogen is in three sentences, a screenshot of Shop's panel, who the docs are for, how they're organised, and three doors: tutorial, quickstart, "coming from Filament". | `README.md`, `positioning.md#introduction` |
| `getting-started/installation` | Installation | H | Add `halogen` and `halogen-react` to a Laravel for Rust app, pick the database feature, run `laravel halogen:install`, create a user, log in. | `installation.md` |
| `getting-started/quickstart` | Quickstart | T | In 15 minutes, a working Products resource with a form, a table, a policy and a passing smoke test. | `installation.md#your-first-resource` |
| `getting-started/coming-from-filament` | Halogen for Filament developers | C | What carries over, what changes and why: typed columns, `new`, policies on every read, Inertia and React instead of Livewire, compile and boot errors; links to the full map in Reference. | `positioning.md`, P19 translation table |
| `getting-started/new-to-laravel` | Halogen for Rust developers | C | What Laravel for Rust gives a panel (models, policies, providers, Inertia, queues), what an admin panel is, and which Laravel for Rust pages to read first. | new |
| `getting-started/coding-agents` | Building with coding agents | H | `halogen:install --agents`, the skill, the version-matched documentation on the site, `llms.txt`, and the dev-time MCP server. | `installation.md#coding-agents`; P57 |
| `getting-started/example-apps` | Shop and The Forge | C | Shop, the store every sample and the tutorial are written over (its models, roles and logins), and The Forge, the reference app that uses every feature, with its live instance; how to read either to see a feature in place. | `rust/examples/shop/README.md`, `README.md#about-the-examples`, demo README |

## 2. Tutorial: build the Shop (`tutorial/`)

The tutorial starts with a fresh Laravel for Rust app and builds Shop: admins and staff managing products, categories, customers and orders. Each chapter's samples compile against Shop, and the last chapter agrees with the finished app. If a chapter needs data or application behavior Shop lacks, extend it in the same lane under [shop.md](shop.md).

| Page | Title | Type | Purpose | Source |
|---|---|---|---|---|
| `tutorial/index` | Introduction | T | What you'll build (a screenshot of Shop's finished panel), what you need, how chapters work. | new |
| `tutorial/set-up` | Set up the shop | T | A new Laravel for Rust app, Halogen installed, the `User` model with its `Role`, the first login, the empty dashboard. | new |
| `tutorial/products` | Manage products | T | The `Product` model and its migration, `#[halogen::resource]`, a form with name, slug, price, stock and status, a searchable, sortable table. | new |
| `tutorial/roles` | Decide who does what | T | The `Role` enum (`Admin`, `Staff`), the catalog's policies, staff who read the catalog but don't change it; the denied cases in the browser. | new |
| `tutorial/relations` | Add categories, customers and orders | T | `Select::tree` and a simple resource for categories, `Select::relationship` for an order's customer, relationship and count columns, the orders' status tabs. | new |
| `tutorial/actions` | Ship orders with an action | T | A typed `MarkAsShipped` action with its policy check, its optimistic outcome and a toast, then `MarkSelectedAsShipped` for a selection. | new |
| `tutorial/view-page` | Show an order | T | A View page with an infolist and the order's items. | new |
| `tutorial/dashboard` | Build the shop's dashboard | T | A stats overview with daily trends, a chart of revenue per week, and the orders by status. | new |
| `tutorial/tests` | Test the shop | T | The boot test, a smoke test per resource and role, an action test, a schema snapshot. | new |
| `tutorial/ship` | Ship it | T | `halogen:doctor`, a release build as one binary, environment, queue worker; what to read next. | new |

## 3. Core concepts (`core-concepts/`)

| Page | Title | Type | Purpose | Source |
|---|---|---|---|---|
| `core-concepts/index` | Core concepts | C·overview | The map of Halogen's vocabulary (panel, resource, page, field, column, action, widget, renderer) and of this section. | new |
| `core-concepts/request-lifecycle` | How a panel handles a request | C | Route, middleware stack, panel access rule, policy, resource, schema, Inertia props, renderer; one diagram. | `resources.md#how-a-request-goes-through-halogen` |
| `core-concepts/schema` | The schema | C | The versioned JSON that Rust builds and the renderer draws: what's in it, what never is (data a user may not read), its version promise. | `version-support.md`, `renderers.md` |
| `core-concepts/type-safety` | What the compiler and the boot check catch | C | The three layers (compile, boot, request), with real error messages; why typed columns. | `fields.md#introduction`, `security.md#the-boot-check`, P52 |
| `core-concepts/authorization` | Authorization | C | Policies on every read and write, scoped queries, field authorization, fail-closed defaults, what a denied user sees. | `security.md#authorization`, `resources.md#authorization` |
| `core-concepts/writes` | The life of a write | C | Validation, hooks, transaction, write events, version tokens and stale saves, the activity log; the same for UI, MCP and API. | `resources.md#hooks`…`#transactions-and-write-events` |
| `core-concepts/frontend` | Renderers and the frontend | C | Rust, `@halogenhq/core` and the renderer; why the panel needs no Node; what you write in TSX and when. | `renderers.md#introduction`, P63 |
| `core-concepts/three-doors` | One panel, three doors | C | UI, MCP and the HTTP API as doors into the same handlers, sharing policies, validation and the log. | P55, P59 |
| `core-concepts/performance` | Performance | C | What runs per request, partial reloads, counts and large tables, the published budgets and benchmark. | `positioning.md` (benchmark), P38, P40, P47 |

## 4. Resources (`resources/`)

| Page | Title | Type | Purpose | Source |
|---|---|---|---|---|
| `resources/index` | Resources | C·overview | What a resource is, the model behind it, the pages it gets, and where its form, table and infolist come from. | `resources.md#introduction`…`#defining-a-resource` |
| `resources/create-a-resource` | Create a resource | H | `make:halogen-resource`, `--generate` from the database, what the generator writes. | `installation.md#generators`, P41 |
| `resources/list-page` | Customize the List page | H | Titles, header actions, widgets, empty state, tabs; links to Tables. | `resources.md#the-list` |
| `resources/create-and-edit-pages` | Customize the Create and Edit pages | H | Redirects after save, form width, header actions, locking, saving a section alone. | `resources.md#the-create-and-edit-pages` |
| `resources/view-page` | Add a View page | H | Read-only form or infolist, header actions, sub-navigation. | `resources.md#the-view-page` |
| `resources/authorization` | Authorize a resource | H | The policy methods a resource calls, rules that need the user, what each denial does. | `resources.md#authorization`, `#rules-that-need-the-user` |
| `resources/scoping` | Scope the records a user sees | H | Query scopes per user, how they reach every read, search and export. | `resources.md#scoping-the-records` |
| `resources/labels-and-urls` | Set labels, URLs and navigation | H | Model labels, slugs, the navigation item, the panel's own paths. | `resources.md#labels-urls-and-navigation` |
| `resources/simple-resources` | Manage records in modals | H | Simple resources: create and edit from the list. | `resources.md#simple-resources` |
| `resources/relation-managers` | Manage related records | H | Relation managers: what they declare, their actions, sections, tabs and badges. | `resources.md#relation-managers` |
| `resources/record-pages` | Add pages under a record | H | Record pages and relation pages, sub-navigation. | `resources.md#a-records-pages` |
| `resources/nested-resources` | Nest a resource under its parent | H | Nested resources and their URLs. | `resources.md#nested-resources` |
| `resources/trees` | Show records as a tree | H | Records that nest under each other. | `resources.md#records-in-a-tree` |
| `resources/global-search` | Make records findable from global search | H | Searchable attributes, result details, limits. | `resources.md#global-search`, P12 |
| `resources/widgets` | Add widgets to a resource's pages | H | Header and footer widgets on List, Edit and View. | `resources.md#widgets-on-a-resources-pages` |
| `resources/lifecycle-hooks` | Run code before and after a write | H | Hooks, changing the form's data, after-save work. | `resources.md#hooks` |
| `resources/replacing-writes` | Replace a write | H | Custom create, update or delete for one operation while authorization, validation and the log still run. | `resources.md#replacing-the-write`, P62 |
| `resources/stale-saves` | Handle concurrent edits | H | Version tokens, the conflict dialog, autosave interaction. | `resources.md#stale-saves` |
| `resources/soft-deletes` | Delete, trash and restore records | H | Soft deletes, the trash filter, restore and force delete. | `resources.md#soft-deletes`, `actions.md#soft-deletes` |
| `resources/exports` | Export records | H | The export, its columns, formats, queued exports, who may export. | `resources.md#the-export` |
| `resources/imports` | Import records | H | The import, header mapping, validation per row, durable resumable imports. | `resources.md#the-import`, P39 |
| `resources/lenses` | Offer other views of a resource | H | Lenses. | P49 |
| `resources/record-stores` | Build a resource over other data | H | Record stores: capabilities, version tokens, the boot check. | `resources.md#records-from-a-store` |
| `resources/linking` | Link to a resource's pages | H | Typed URLs to List, Create, Edit, View and record pages. | `resources.md#linking-to-a-resources-pages` |
| `resources/resource-attribute` | `#[halogen::resource]` | R | Every argument of the macro and every method a resource may implement, with defaults. | `resources.md` (spread) |

## 5. Forms (`forms/`)

| Page | Title | Type | Purpose | Source |
|---|---|---|---|---|
| `forms/index` | Forms | C·overview | Fields bound to typed columns, where forms appear (resource, action modal, schema page, dashboard filters), the server deciding what's written. | `fields.md#introduction` |
| `forms/field-basics` | Field basics | R | Options every field has: label, placeholder, helper text, hints, required mark, disabled, hidden, default, column span, actions beside a field. | `fields.md#options-of-every-field`…`#defaults` |
| `forms/validation` | Validate input | H | Rules from the field, typed rules, server messages, validating as the user goes. | `fields.md#validation` |
| `forms/conditions` | Show, hide and disable fields | H | Conditions on other fields, keeping a hidden field's value, operation-specific fields. | `fields.md#conditions` |
| `forms/dependent-options` | Make options follow other fields | H | Options that depend on another field's value. | `fields.md#options-that-follow-other-fields` |
| `forms/live-fields` | React to input on the server | H | Live fields: the server adjusts the form while the user types. | `fields.md#live-fields`, P7 |
| `forms/field-authorization` | Control who sees and changes a field | H | Field-level authorization, values no page shows. | `fields.md#who-sees-and-changes-a-field` |
| `forms/transforming-values` | Transform values on the way in and out | H | Derived values, formatting before save and after load. | `fields.md#on-the-way-to-the-database-and-back` |
| `forms/extra-inputs` | Add inputs the record doesn't store | H | `halogen::Input` structs, password confirmations, action and page inputs. | `resources.md#extra-inputs` |
| `forms/drafts-and-autosave` | Keep drafts and autosave | H | Draft recovery, the save bar, autosave and its conflict handling. | `panel.md#drafts-and-network-failures`, P42 |
| `forms/layout` | Lay out a form | H | Sections, grids and tabs together; container sizes; the form's width. | `fields.md#layouts`, P64 |
| **Fields** | | | | `fields.md#available-fields` and each field's section |
| `forms/text-input` | `TextInput` | R | Text, email, password, numbers, masks, prefixes. |  |
| `forms/textarea` | `Textarea` | R |  |  |
| `forms/one-time-code-input` | `OneTimeCodeInput` | R |  |  |
| `forms/select` | `Select` | R | Static and enum options, search, multiple, look. |  |
| `forms/relationship-select` | Relationship selects | R | `Select::relationship`, `Select::belongs_to_many`, `Select::tree`, creating and editing the related record in place. | `fields.md#relationships`, `#trees` |
| `forms/checkbox-list` | `CheckboxList` | R | Including `CheckboxList::belongs_to_many`. |  |
| `forms/radio` | `Radio` | R |  |  |
| `forms/toggle-buttons` | `ToggleButtons` | R |  |  |
| `forms/toggle` | `Toggle` | R |  |  |
| `forms/checkbox` | `Checkbox` | R |  |  |
| `forms/date-time-picker` | `DateTimePicker` and `DatePicker` | R | One page: `DatePicker` is `DateTimePicker` without the time. |  |
| `forms/date-range-picker` | `DateRangePicker` | R |  |  |
| `forms/time-picker` | `TimePicker` | R |  |  |
| `forms/color-picker` | `ColorPicker` | R |  |  |
| `forms/slider` | `Slider` | R |  |  |
| `forms/hidden` | `Hidden` | R | Including `Hidden::fill_on_create`. |  |
| `forms/file-upload` | `FileUpload` | R | Disks, images and the editor, rules per file, showing and keeping files. | `fields.md#uploads`…`#showing-and-keeping-files` |
| `forms/rich-editor` | `RichEditor` | R | Toolbar, colors, custom blocks, mentions, merge tags, plugins, rendering the content. | `fields.md#the-rich-editor`… |
| `forms/markdown-editor` | `MarkdownEditor` | R |  |  |
| `forms/code-editor` | `CodeEditor` | R |  |  |
| `forms/tags-input` | `TagsInput` | R |  |  |
| `forms/key-value` | `KeyValue` | R |  |  |
| `forms/repeater` | `Repeater` | R | Items, simple and table layouts, ordering, `Repeater::has_many`. | `fields.md#lists-and-blocks`… |
| `forms/builder` | `Builder` | R | Blocks. | `fields.md#blocks` |
| **Layout components** | | | | `fields.md#layouts` |
| `forms/section-and-fieldset` | `Section`, `Fieldset` and `Group` | R | Grouping fields, collapsible sections, saving a section alone. |  |
| `forms/grid-and-flex` | `Grid`, `Flex` and container sizes | R | Columns by container width, `ContainerSize`. |  |
| `forms/fused-group` | `FusedGroup` | R |  |  |
| `forms/tabs` | `Tabs` | R |  |  |
| `forms/wizard` | `Wizard` | R | Steps, skippable steps, validation per step. | `fields.md#wizards` |
| `forms/content` | Content: `Callout`, `EmptyState` and prime components | R | Text, icons, images and lists among fields. | `fields.md#content-among-the-fields` |
| `forms/form-actions` | Form actions | R | `Actions::new()` inside a form, client actions. | `actions.md#form-actions` |

## 6. Tables (`tables/`)

| Page | Title | Type | Purpose | Source |
|---|---|---|---|---|
| `tables/index` | Tables | C·overview | Columns over typed columns, how search, sort, filters and pages run on the server under the policy's scope. | `columns.md#introduction` |
| `tables/column-basics` | Column basics | R | Options every column has: label, sortable, searchable, toggleable, alignment, width, visibility, tooltips, URLs. | `columns.md#options-of-every-column` |
| `tables/search` | Search a table | H | Table and per-column search, case and accent folding, full-text and search-engine modes. | `columns.md` search sections, P40, P45 |
| `tables/sort` | Sort a table | H | Default sort, user multi-sort, nulls, custom sort. | P45, P49 |
| `tables/pagination` | Paginate and count | H | Page, simple, cursor and infinite pagination, count limits. | `columns.md`, P40 |
| `tables/tabs` | Add tabs to a list | H | `Tab::query`, badges, defaults. | P49 |
| `tables/grouping` | Group rows | H | `Table::groups`, collapsible groups, groups in the URL. | P49 |
| `tables/summaries` | Summarize columns | H | Sums, averages, counts per page and group. | `columns.md` |
| `tables/editable-cells` | Edit records in the table | H | Editable columns, validation, policies, undo. | `columns.md`, P26 |
| `tables/reordering` | Let users reorder records | H | Drag to reorder. | P26 |
| `tables/layout` | Lay out a table on every screen | H | Stacked and grid layouts, responsive columns, column manager, density. | P48, P64 |
| `tables/empty-state` | Design the empty state | H |  | P25 |
| `tables/saved-views` | Save and share views | H | Private and team views, defaults per user. | `panel.md#saved-views`, P49 |
| `tables/client-side` | Build a table over other data | H | `TableSource`, `#[derive(halogen::Row)]`, client-side tables. | `columns.md`, P49 |
| `tables/large-tables` | Keep large tables fast | H | Indexes, count modes, keyset paging, search modes at a million rows. | `positioning.md`, P40, P41 |
| **Columns** | | | | `columns.md#available-columns` |
| `tables/text-column` | `TextColumn` | R | Text, dates, numbers, money, lists, Markdown and HTML, badges. | `columns.md#text-columns`… |
| `tables/relationship-columns` | Relationship and aggregate columns | R | `TextColumn::relationship`, `count`, `exists`, `sum`, `avg`, `computed`. |  |
| `tables/icon-column` | `IconColumn` | R | Including `list` and `exists`. |  |
| `tables/image-column` | `ImageColumn` | R |  |  |
| `tables/color-column` | `ColorColumn` | R |  |  |
| `tables/toggle-column` | `ToggleColumn` | R |  |  |
| `tables/checkbox-column` | `CheckboxColumn` | R |  |  |
| `tables/select-column` | `SelectColumn` | R |  |  |
| `tables/text-input-column` | `TextInputColumn` | R |  |  |
| **Filters** | | | | `filters.md` |
| `tables/filters` | Filters | C·overview | How filters narrow the query, their indicators and their place in the URL. | `filters.md#introduction` |
| `tables/filter-basics` | Filter basics | R | Options every filter has. | `filters.md#options-of-every-filter` |
| `tables/filter-layout` | Lay out filters | H | Dropdown, modal, above or beside the table, deferred filters, sheets on phones. | P49 |
| `tables/ternary-filter` | `TernaryFilter` | R |  |  |
| `tables/select-filter` | `SelectFilter` | R | Including `relationship` and enum options. |  |
| `tables/date-filter` | `DateFilter` | R |  |  |
| `tables/trashed-filter` | `TrashedFilter` | R |  |  |
| `tables/query-filter` | `QueryFilter` (custom filters) | R | Named query filters with a typed form. |  |
| `tables/query-builder` | `QueryBuilder` | R | Typed operators per column type, limits. | P49 |

## 7. Infolists (`infolists/`)

| Page | Title | Type | Purpose | Source |
|---|---|---|---|---|
| `infolists/index` | Infolists | C·overview | Read-only entries on View pages, in action modals and among form fields; same layouts as forms. | `entries.md#introduction` |
| `infolists/entry-basics` | Entry basics | R | Options every entry has. | `entries.md` |
| `infolists/text-entry` | `TextEntry` | R | Including `relationship` and `state`. |  |
| `infolists/icon-entry` | `IconEntry` | R |  |  |
| `infolists/image-entry` | `ImageEntry` | R |  |  |
| `infolists/color-entry` | `ColorEntry` | R |  |  |
| `infolists/code-entry` | `CodeEntry` | R |  |  |
| `infolists/key-value-entry` | `KeyValueEntry` | R |  |  |
| `infolists/repeatable-entry` | `RepeatableEntry` | R | Including `relationship`. |  |

## 8. Actions (`actions/`)

| Page | Title | Type | Purpose | Source |
|---|---|---|---|---|
| `actions/index` | Actions | C·overview | Actions as types; record, bulk, resource, page, user-menu, URL and form actions; what runs where; one authorization path. | `actions.md#introduction` |
| `actions/write-an-action` | Write an action | H | `make:halogen-action`, the type, its handler, listing it on a resource. | `actions.md#record-actions` |
| `actions/placing-actions` | Place actions on pages | H | Rows, headers, groups, relation managers, custom pages, the user menu. | `actions.md#listing-a-resources-actions`, `#page-actions`, `#user-menu-actions` |
| `actions/modals` | Ask for input in a modal | H | Shaping the modal, opening on the record, file fields, steps, footer actions. | `actions.md#modals-and-input` |
| `actions/confirmation` | Confirm before running | H | Confirmation modals, password confirmation, what a denied user sees. | `actions.md#triggers`… |
| `actions/results` | Show the result | H | Toasts, notification actions, redirects, downloads, partial work. | `actions.md#results-and-notifications` |
| `actions/optimistic` | Show the outcome at once | H | Optimistic runs and the record as the user saw it. | `actions.md#showing-the-outcome-at-once` |
| `actions/bulk-actions` | Act on many records | H | The selection bar, "all except", each record's outcome, all or nothing, collection actions. | `actions.md#bulk-actions` |
| `actions/queued-actions` | Run long actions in the background | H | Queued actions, progress, cancel, the time budget. | `actions.md#queued-actions`, P39 |
| `actions/undo` | Let users undo | H | Undoable runs and undoing with another action. | `actions.md#undoing-a-run` |
| `actions/url-actions` | Link out with an action | H | URL actions. | `actions.md#url-actions` |
| `actions/linking` | Open an action from a link | H | Links that open an action's modal. | `actions.md#linking-to-an-action` |
| `actions/rate-limits` | Limit how often an action runs | H |  | `actions.md#rate-limits` |
| `actions/key-bindings` | Bind keys to actions | H | Typed key bindings, conflicts at boot. | `actions.md#key-bindings` |
| `actions/built-in-actions` | Built-in actions | R | Every built-in action: where it appears, what it does, the policy method, how to adjust or replace its write. | `actions.md#built-in-actions` |
| `actions/reference` | `Action` and `ActionDefinition` | R | Every method of the action traits and builders, and `ActionResult`. | `actions.md` (spread) |

## 9. Dashboards and widgets (`dashboards-and-widgets/`)

| Page | Title | Type | Purpose | Source |
|---|---|---|---|---|
| `dashboards-and-widgets/index` | Dashboards and widgets | C·overview | The home page, more dashboards, widgets that load when shown. | `panel.md#dashboards` |
| `dashboards-and-widgets/dashboards` | Build a dashboard | H | Home page, extra dashboards, dashboard filters. | `panel.md#dashboards`…`#dashboard-filters` |
| `dashboards-and-widgets/write-a-widget` | Write a widget | H | `make:halogen-widget`, placement, loading. | `panel.md#writing-a-widget`, `#placement-and-loading` |
| `dashboards-and-widgets/stats` | Stats widgets | R |  | `panel.md#stats` |
| `dashboards-and-widgets/charts` | Chart widgets | R | Trends, partitions, options, a chart's filter. | `panel.md#charts` |
| `dashboards-and-widgets/table-widgets` | Table widgets | R |  | `panel.md#table-widgets` |

## 10. Notifications (`notifications/`)

| Page | Title | Type | Purpose | Source |
|---|---|---|---|---|
| `notifications/toasts` | Toasts | H | Flash toasts from any handler, actions on toasts, persistent toasts. | `panel.md#toasts`, `actions.md#toasts` |
| `notifications/database` | Database notifications | H | The bell, sending, reading, pruning. | `panel.md#database-notifications`, P13 |
| `notifications/broadcast` | Broadcast notifications | H | Live delivery once broadcasting is set up. | P38 |

## 11. Panels (`panels/`)

| Page | Title | Type | Purpose | Source |
|---|---|---|---|---|
| `panels/index` | Panels | C·overview | A panel as a service provider, its path, middleware stack, page kinds, and the full list of `Panel` options. | `panel.md#introduction`, `#reference` |
| `panels/schema-pages` | Build a page from fields, tables and widgets | H | Schema pages: settings forms and singular records in Rust, typed submit, who may submit. | `panel.md#schema-pages` |
| `panels/custom-pages` | Build a page with your own components | H | Custom pages with a React or custom-element component, typed props, handlers, header actions. | `plugins.md#custom-pages` |
| `panels/navigation` | Organize the navigation | H | Groups, sorting, badges, items under items, the top bar, no navigation, navigation per user. | `panel.md#navigation` |
| `panels/clusters` | Group resources in a cluster | H |  | `panel.md#clusters` |
| `panels/user-menu` | Customize the user menu | H |  | `panel.md#the-user-menu` |
| `panels/branding` | Brand a panel | H | Name, logo, monogram, colors, fonts, light and dark, density. | `panel.md#branding-and-theme` |
| `panels/colors` | Colors | R | The six semantic colors, registered colors, shades and contrast. | `panel.md#brand-colors`, P44 |
| `panels/icons` | Icons | R | Icon sets, aliases, custom icons. | `panel.md#icons` |
| `panels/layout` | Set the layout | H | Content width, sidebar behaviour, first paint. | `panel.md#layout` |
| `panels/command-palette` | Command palette and keyboard shortcuts | H | What the palette lists, shortcuts, turning single keys off. | `panel.md#command-palette`, `#keyboard-shortcuts` |
| `panels/errors-and-breadcrumbs` | Error pages and breadcrumbs | H |  | `panel.md#errors-and-breadcrumbs` |
| `panels/languages` | Translate a panel | H | Locales, host catalogs, overriding Halogen's strings, the boot check per locale. | `panel.md#languages`, P35 |
| `panels/time-zones` | Time zones and formatting | H | Panel and per-user time zones, number and date formatting by locale. | `panel.md#time-zones`, P35 |
| `panels/accessibility` | Accessibility | C | The WCAG 2.2 AA target, what builders require (labels, alt text), focus and announcements, testing. | P35, P44 |
| `panels/middleware` | Add middleware and change requests | H | The panel's stack, adding middleware, writes and uploads settings. | `panel.md#requests-and-writes` |
| `panels/multiple-panels` | Run several panels | H | Panels as types, URLs between them checked at compile time, domains, reusing actions and pages per panel. | P16 |
| `panels/tenancy` | Multi-tenancy | H | Tenants in the URL, tenant-owned resources, the boot check, per-tenant unique rules, tenant keys in jobs. | P16 |
| `panels/tenant-pages` | Tenant switching, registration and profile | H | The switcher, tenant registration and profile pages, tenant menu hooks. | P16 |
| `panels/tenant-domains` | Serve tenants on their own domains | H | Tenant domains, pivot ownership. | P16 |
| `panels/tenant-billing` | Require a subscription | H | Billing hooks with your own provider. | P16 |

## 12. Users and access (`users-and-access/`)

| Page | Title | Type | Purpose | Source |
|---|---|---|---|---|
| `users-and-access/index` | Users and access | C·overview | The user model types the panel, the session guard, the panel access rule, and the account features. | `panel.md#introduction`, `security.md#panel-access` |
| `users-and-access/panel-access` | Decide who may use a panel | H | `Panel::new(rule)`, `any_user` in development, what `halogen:doctor` flags. | `panel.md#introduction` |
| `users-and-access/auth-pages` | Login, password reset and email verification | H | The built-in pages, throttles, paths. | `panel.md#authentication-pages` |
| `users-and-access/custom-login` | Write your own login page | H |  | `panel.md#login-pages-of-your-own` |
| `users-and-access/registration` | Let users sign up | H |  | `panel.md#registration`, P51 |
| `users-and-access/profile` | Profile and account page | H |  | P14, P51 |
| `users-and-access/email-change` | Verify email changes | H |  | `panel.md#email-change-verification` |
| `users-and-access/social-login` | Social login | H |  | `panel.md#social-login` |
| `users-and-access/mfa` | Multi-factor authentication | H | TOTP, recovery codes, enforcing it per role. | `panel.md#multi-factor-authentication`, P15 |
| `users-and-access/password-confirmation` | Ask for the password again | H | Step-up confirmation for sensitive actions. | `panel.md#password-confirmation` |
| `users-and-access/impersonation` | Impersonate users | H | Policies, the banner, events. | `panel.md#impersonation`, `actions.md#acting-as-another-user` |
| `users-and-access/guest-access` | Open pages to guests | H | Public lists and View pages under `Option<&User>` policies. | `panel.md#guest-access` |
| `users-and-access/policies` | Policy methods | R | Every policy method Halogen calls (resource, field, action, panel, discussions, impersonation, AI), its arguments and when it's called. | `security.md#authorization`, spread |

## 13. Realtime and collaboration (`realtime-and-collaboration/`)

| Page | Title | Type | Purpose | Source |
|---|---|---|---|---|
| `realtime-and-collaboration/index` | Realtime and collaboration | C·overview | What's live with no app code, why every refresh re-runs each user's scoped query, what needs a broadcaster. | `panel.md#realtime` |
| `realtime-and-collaboration/set-up` | Set up broadcasting | H | The broadcaster, channels, the client. | `panel.md#broadcasting`, `deployment.md#realtime` |
| `realtime-and-collaboration/live-data` | Keep lists, records and widgets live | H | Live lists, live widgets and badges, polling as a fallback. | `panel.md#live-lists`, `#live-widgets-and-badges` |
| `realtime-and-collaboration/presence` | Show who else is editing | H | Presence and live record forms. | `panel.md#live-record-forms` |
| `realtime-and-collaboration/collaborative-editing` | Write rich text together | H | Shared drafts with live carets that save through the normal update. | `fields.md#writing-together`, P61 |
| `realtime-and-collaboration/discussions` | Discuss records and pages | H | Threads, replies, mentions, notifications that never leak. | `discussions.md`, P60 |
| `realtime-and-collaboration/activity-log` | Keep an activity log | H | Who did what, per-record timelines with diffs, the Activity page. | `activity-log.md`, P53 |

## 14. AI and APIs (`ai-and-apis/`)

| Page | Title | Type | Purpose | Source |
|---|---|---|---|---|
| `ai-and-apis/index` | AI and APIs | C·overview | The doors beside the UI, the one access check (resource access, grant and policy), confirmation of destructive work, origins in the log. | P54, P55, P59 |
| `ai-and-apis/access` | Give AI clients access | H | Personal access tokens, scopes, the account page's AI access, revoking. | P54 |
| `ai-and-apis/oauth` | Connect AI clients with OAuth | H | The authorization server, consent, PKCE, client metadata. | P54 |
| `ai-and-apis/enterprise` | Let your identity provider grant access | H | Enterprise-managed authorization. | P54 |
| `ai-and-apis/mcp-server` | Serve an MCP server | H | `Panel::mcp`, per-resource access, hidden fields, actions, rate limits. | P55 |
| `ai-and-apis/connect-clients` | Connect Claude, ChatGPT and VS Code | H | Step by step per client. | P55 |
| `ai-and-apis/mcp-tools` | MCP tools | R | The eight tools, their inputs, outputs and errors, confirmation and tasks. | P55 |
| `ai-and-apis/assistant` | Add the in-panel assistant | H | Provider configuration, budgets, context, approvals. | P56 (chat tasks) |
| `ai-and-apis/http-api` | Serve an HTTP API | H | `Panel::api`, per-resource exposure, representations, API-only panels. | P59 |
| `ai-and-apis/http-api-reference` | HTTP API reference | R | Endpoints, query conventions, preconditions, problem details, the OpenAPI document. | P59 |

## 15. Extending Halogen (`extending/`)

| Page | Title | Type | Purpose | Source |
|---|---|---|---|---|
| `extending/index` | Extending Halogen | C·overview | Which extension point for which need: a component, a custom element, a render hook, a theme, a plugin, a store, a renderer. | `plugins.md#introduction` |
| `extending/custom-components` | Write a custom field, column or entry | H | The Rust side (trait, typed props) and the TSX side, built into an asset module. | `plugins.md#custom-fields-columns-and-entries` |
| `extending/custom-elements` | Write a component for every renderer | H | Standard custom elements: properties in, `halogen-change` out. | `plugins.md#custom-elements` |
| `extending/element-contract` | The custom element contract | R | Attributes, properties, events, lifecycle, styling. | `plugins.md#the-element-contract` |
| `extending/render-hooks` | Insert content with render hooks | H |  | `plugins.md#render-hooks` |
| `extending/render-hook-places` | Render hook places | R | Every `RenderHook`, its scope and props. | P18 |
| `extending/asset-modules` | Asset modules | R | Targets, manifests, loading, deploys, missing modules. | `plugins.md#asset-modules` |
| `extending/themes` | Write a custom theme | H | Tokens, Tailwind, `make:halogen-theme`, UI primitives. | `panel.md#custom-theme` |
| `extending/css-hooks` | CSS hooks | R |  | `panel.md#css-hooks` |
| `extending/build-a-plugin` | Build a plugin | H | From `make:halogen-plugin` to a working plugin, built for Shop. | `plugins.md#writing-a-plugin`, P19 T19.3 |
| `extending/publish-a-plugin` | Publish a plugin | H | Crate and npm package, schema version, conformance in CI. | P18 |
| `extending/plugin-reference` | `Plugin` | R | The trait, configuration, routes, stylesheets, boot, what the boot checks. | `plugins.md#writing-a-plugin`…`#what-the-boot-checks` |
| `extending/renderers` | Renderers | C | What a renderer is, how a panel chooses one, what it draws and hosts. | `renderers.md` |
| `extending/write-a-renderer` | Write a renderer | H | `@halogenhq/core`, the `Renderer` trait, the conformance suite. | `renderers.md`, P63 |
| `extending/renderer-contract` | The renderer contract | R | Page components, props, the registry, the bundle and import map; the protocol page for renderer authors. | `renderers.md` |
| `extending/generators` | Customize the generators | H | Publishing and editing stubs, shared flags. | `installation.md#customizing-what-they-write` |

## 16. Testing (`testing/`)

| Page | Title | Type | Purpose | Source |
|---|---|---|---|---|
| `testing/index` | Testing | C·overview | What to test and what Halogen already proves; `halogen::testing` and its prelude; tests in the domain where the feature lives. | `testing.md#introduction` |
| `testing/set-up` | Set up tests | H | Database per test, users per role, the prelude. | `testing.md#setting-up` |
| `testing/smoke-tests` | Smoke-test every resource | H | One call per resource and role; the boot check in a test. | `testing.md#smoke-tests`, `#the-boot-check` |
| `testing/resources` | Test resource pages and writes | H | Visiting pages, asserting on them, writing records, validation errors, stale saves, the trash. | `testing.md#visiting-pages`… |
| `testing/forms` | Test forms | H | Field states, live fields, option forms, uploads. | `testing.md#field-states`, `#live-fields`, `#uploads` |
| `testing/tables` | Test tables | H | Search, sorts, groups, counts, filters, the query builder, saved views, other sources. | `testing.md#groups-sorts-searches-and-counts`… |
| `testing/actions` | Test actions | H | Running actions, outcomes, halts, redirects, downloads, undo, queued and form actions. | `testing.md#actions`… |
| `testing/authorization` | Test authorization | H | Denied writes, schema snapshots per role. | `testing.md#notifications-and-denied-writes`, `#schema-snapshots` |
| `testing/pages-and-widgets` | Test pages, dashboards and widgets | H |  | `testing.md#schema-pages`… `#widgets` |
| `testing/events-and-notifications` | Test events, notifications and realtime | H | Write and security events, database notifications, broadcasts, discussions. | `testing.md#write-events`… |
| `testing/accounts` | Test account flows | H | MFA, sign-up, password confirmation, impersonation, email change, guests. | `testing.md#multi-factor-authentication`, `#account-flows` |
| `testing/exports-and-imports` | Test exports and imports | H |  | `testing.md#exports-and-imports` |
| `testing/extensions` | Test plugins, stores and renderers | H | `assert_plugin_conforms`, `assert_store_conforms`, the renderer contract. | `testing.md#record-stores`, `#a-renderers-contract` |
| `testing/tenancy` | Test tenant isolation | H | `assert_tenant_isolation`. | P16 |
| `testing/ai-and-api` | Test the MCP server, the API and the assistant | H |  | P54, P55, P56, P59 |
| `testing/browser-tests` | Test in a browser | H | End-to-end tests of your own panel on a private port. | new (from the demo's practice) |
| `testing/reference` | `halogen::testing` | R | Every request helper and assertion, grouped, each linked to docs.rs. | `testing.md#reference` |

## 17. Production (`production/`)

| Page | Title | Type | Purpose | Source |
|---|---|---|---|---|
| `production/deployment` | Deploy a panel | H | Building one binary, no asset step, environment, what to run beside it. | `deployment.md` |
| `production/checklist` | Production checklist | R | Every item `halogen:doctor` cross-checks: proxies, hosts, HTTPS cookies, workers, scheduler, private disks, `APP_DEBUG`. | P19 T19.3, `deployment.md#before-you-deploy` |
| `production/doctor` | Check a release with `halogen:doctor` | H | What it checks against the real database, the readiness route. | `deployment.md#checking-a-release`, P41 |
| `production/workers` | Run queue workers, the scheduler and pruning | H | Queued actions, durable imports, pruning receipts. | `deployment.md#queue-workers`… `#pruning` |
| `production/files` | Store uploads and files | H | Disks, private files, limits. | `deployment.md#uploads-and-files` |
| `production/realtime` | Run realtime in production | H | The broadcast server. | `deployment.md#realtime` |
| `production/databases` | Databases | R | Supported engines and versions, features per engine, search and ordering semantics. | P45 |
| `production/performance` | Tune performance | H | Indexes, count modes, partial reloads, caching and compression, the budgets. | `deployment.md#caching-and-compression`, P38, P47 |
| `production/observability` | Trace requests and audit security | H | Tracing spans, security events. | `deployment.md#tracing`, `security.md#security-events` |
| `production/security` | Security | C | What the panel protects by default and what remains yours. | `security.md` |
| `production/csp` | Content Security Policy | H | The policy, violation reports, rolling out a stricter one. | `security.md#content-security-policy` |

## 18. Reference (`reference/`)

| Page | Title | Type | Purpose | Source |
|---|---|---|---|---|
| `reference/index` | Reference | C·overview | What's in this section and where the rest of the reference lives (component pages in each area, the Rust API on docs.rs). | new |
| `reference/rust-api` | Rust API (docs.rs) | R | The crates (`halogen`, `halogen-react`, `halogen-schema`, `halogen-macros`), their module map, the root's exports with a resource's capability traits, and how to read them on docs.rs. | `lib.rs` crate docs, P67 |
| `reference/commands` | Console commands | R | Every `make:halogen-*` and `halogen:*` command with flags. | `installation.md#generators` |
| `reference/configuration` | Configuration and environment | R | Config sections and environment variables. | spread |
| `reference/cargo-features` | Cargo features | R | Features of each crate, default ones marked. | `installation.md#cargo-features` |
| `reference/boot-errors` | Boot checks and errors | R | Every boot error, verbatim, with its cause and fix; the common compile errors with their notes. | `security.md#the-boot-check`, `testing.md#the-boot-check`, P52 |
| `reference/events` | Events | R | Write, security, account and AI events, with payloads. | spread |
| `reference/routes` | Routes and query strings | R | Every route a panel registers, and the query-string conventions (`search`, `sort=-col`, `filter[x]`, `page`, `per_page`). | spread |
| `reference/schema` | Schema | R | The schema's version, page components, the generated TypeScript types. | `version-support.md`, P63 |
| `reference/javascript` | `@halogenhq/core` and `@halogenhq/react` | R | Exported types and components for host code, as type tables. | P34, P63 |
| `reference/translation-keys` | Translation keys | R |  | P35 |
| `reference/keyboard-shortcuts` | Keyboard shortcuts | R |  | `panel.md#keyboard-shortcuts` |
| `reference/glossary` | Glossary | R | Every Halogen term in one line, with its Filament equivalent. | new |
| `reference/filament-map` | Filament to Halogen | R | The full name map: classes, methods, concepts, commands, with "not in Halogen" and "Halogen only" rows. | P19 translation table, `positioning.md` |

## 19. Project (`project/`)

The upgrade guides sit in `project/upgrade/`, one page per minor version, newest first after the opening page. Each lists the version's breaking changes by impact, with estimated time, the error that reveals each change and its fix, and its `meta.json`, the opening page's table and the Shop attachments in `rust/examples/shop/src/docs/project.rs` gain the page together.

| Page | Title | Type | Purpose | Source |
|---|---|---|---|---|
| `project/upgrade/index` | Upgrade guide | H·overview | The list of per-version guides; how to upgrade in general. | `upgrade.md` |
| `project/upgrade/0-3` | Upgrading to 0.3 from 0.2 | H | The `columns!` lines deleted and a resource's capability traits. | P67 |
| `project/upgrade/0-2` | Upgrading to 0.2 from 0.1 | H | Laravel for Rust 0.3, container sizes, custom pages' queries, durable imports, the list's toolbar and the other changes of 0.2. | `upgrade.md` |
| `project/versions` | Version support | R | Which versions get fixes, one version for crates and npm packages, the schema's promise, supported Rust, laravel-rust and databases. | `version-support.md` |
| `project/changelog` | Changelog | R | `CHANGELOG.md`, rendered. | `CHANGELOG.md` |
| `project/alternatives` | Halogen and its alternatives | C | Against Filament 6 and other Rust admin crates, with sources, including where Filament leads. | `positioning.md` |
| `project/contributing` | Contributing | H | The repository's layout (the Cargo workspace in `rust/`, the npm packages in `packages/`, the guide in `docs/`), its checks, its conventions, the docs' own rules. | `contributing.md` |
| `project/security-policy` | Reporting a vulnerability | R |  | `security.md#reporting-a-vulnerability`, `SECURITY.md` |
