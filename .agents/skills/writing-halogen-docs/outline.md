# The docs' outline

This is the approved structure of Halogen's documentation, decided on 2026-12-11 (D63). The docs are three sets, as Laravel's own are two editions: the Rust edition under `docs/rust/`, the Go edition under `docs/go/`, and the shared pages under `docs/shared/`. The site serves them at `/rust/docs/<version>/<section>/<page>`, `/go/docs/<version>/<section>/<page>` and `/docs/<version>/shared/<page>`, where the version is `0.x` for the latest release and `main` for the development line.

The two editions have the same sections, slugs, titles, headings and sidebar order. The Rust edition holds every page of this outline. The Go edition holds only the pages whose Go counterpart is written and verified, and `docs/go/known-missing.json` lists every other Rust page with the phase that writes its Go page, apart from the pages that the Go column marks as the Rust edition's alone. The shared pages are written once, hold no Rust or Go, and both editions' sidebars list them.

The pages of the phases after 1.0 (D53) are AI access, OAuth and enterprise access (P54), the MCP server and its tests (P55), the assistant, the APIs and AI landing page and the assistant's tests (P56), coding agents (P57), and the HTTP API, its tests and One panel, three interfaces (P59). Their Go pages land with those phases, which `docs/go/known-missing.json` names for them. A page that every edition needs holds no H2 or H3 about those features: their content sits on the pages of their phases, which the page links in its prose, so the Go page can have the Rust page's headings before those phases land.

Read [SKILL.md](SKILL.md) for how each page is written and checked, and [shop.md](shop.md) for the store the samples use. Read shipped behaviour from code and unbuilt behaviour from its phase spec and decisions; the docs describe the whole roadmap as available.

## How to read this outline

Each band below groups sections in the editions' sidebar, and each section has a table of its pages in sidebar order:

- **Page** is the page's slug in its section, the file `<section>/<slug>.md` of each edition, or `docs/shared/<slug>.md`. A section's opening page is `index`.
- **Title** is the page's front-matter title.
- **Type** is the page's front-matter `type`: `tutorial`, `how-to`, `explanation` or `reference`.
- **Group** is the sidebar group the page sits in, a separator in `meta.json`. Pages with no group come first, then each group in the order it first appears. A feature section lists its explanations first, then its tasks under **Guides**, then its lookups under **Reference**, which a large section splits into named groups (**Fields**, **Columns**, **Filters**, **Diagnostics**). A section of one kind of page, and the reading paths (Getting started, Tutorial, Concepts, Upgrade guides), have no groups.
- **Go** is `†` where the Go page is written independently: its procedure, server binding, scaffolding, test setup or deployment differs from Rust's, so it follows the Rust page's headings but not its steps. It is `Rust only` where the page has no Go edition (D63): the historic upgrade guides, and every later guide of a release with no Go migration. An unmarked Go page mirrors its Rust page one to one, translating the samples and the API's spelling.
- **From** names the pages at commit `1ae687901` whose content feeds the page, by their paths under `docs/` at that commit. Read them with `git show 1ae687901:docs/<page>.md`; the last table says what became of each. A page written from them, or written again, starts from a blank file, so a source is material, never text to keep.
- **Purpose** is the page's scope.

`rust/halogen/tests/docs.rs` reads this file: the bands, the section headings (`` ### Title · `folder` ``), and the Page, Type, Group and Go columns of each table. It fails when a page of the Rust edition or the shared set isn't in this outline, when an outline page isn't written, when a page's type isn't its row's, when a folder's `meta.json` isn't titled as its section heading, and when a `meta.json` doesn't list the written pages in this order and these groups. It reads a `Rust only` mark in place of an entry of `docs/go/known-missing.json`, and fails when such a page has a Go page or an entry there. So a page added, moved, renamed or retitled changes this file, the page, its `meta.json` and its Shop attachment in the same change, with this file rewritten whole under SKILL.md.

## Start

### Getting started · `getting-started`

Evaluate Halogen, check the requirements, install it and reach a working resource. The pages read in order: evaluate, check the requirements, install, develop, then build the first resource. Requirements and compatibility link the detailed Databases and Optional capabilities references.

| Page | Title | Type | Group | Go | From | Purpose |
|---|---|---|---|---|---|---|
| `index` | Introduction | explanation |  |  | `getting-started/index` | What Halogen is, a screenshot of Shop's panel, who the docs are for, the two editions and the shared section, and the doors: tutorial, quickstart, coming from Filament. |
| `alternatives` | Choosing Halogen | explanation |  |  | `project/alternatives` | Against Filament 6 and other Rust admin crates, with sources, including where Filament leads. |
| `compatibility` | Requirements and compatibility | reference |  | † | `getting-started/index`, `project/versions` | The language and framework versions, databases, browsers and operating systems a panel needs; product and schema versions, with links to Databases, Optional capabilities and the shared extension stability policy. |
| `installation` | Install Halogen | how-to |  | † | `getting-started/installation` | Add Halogen and its renderer to a Laravel application, pick the database driver, run `halogen:install`, create a user and log in. |
| `development` | Run and develop a panel | how-to |  | † | `getting-started/installation` | The development loop after installation: running the app, rebuilding the renderer's assets only when you change them, logs, the boot check, resetting the database. |
| `quickstart` | Build your first resource | tutorial |  | † | `getting-started/quickstart` | In 15 minutes, a working Products resource with a form, a table, a policy and a passing smoke test. |
| `new-to-laravel` | Laravel foundations | explanation |  | † | `getting-started/new-to-laravel` | What Laravel for Rust gives a panel (models, policies, providers, Inertia, queues), what an admin panel is, and which Laravel for Rust pages to read first. |
| `coming-from-filament` | Halogen for Filament developers | explanation |  |  | `getting-started/coming-from-filament` | What carries over, what changes and why: typed columns, `new`, policies on every read, Inertia and React instead of Livewire, compile and boot errors; links to the full map in Reference. |
| `coding-agents` | Build with coding agents | how-to |  | † | `getting-started/coding-agents`, `reference/commands` | `halogen:install --agents`, the skill, the version-matched documentation on the site, `llms.txt`, and the development MCP server, `halogen:mcp`, with its tools. |
| `example-apps` | Shop and The Forge | explanation |  | † | `getting-started/example-apps`, `tutorial/tests` | Shop and The Forge, how to run each, how to read a feature in place, and the finished Shop compared with the tutorial's result, including the companion features the tutorial leaves out. |

### Tutorial · `tutorial`

Build a bounded Shop workflow through a controlled sequence with visible and testable outcomes. The tutorial starts with a fresh Laravel application and finishes a defined store workflow: admins and staff managing products, categories, customers and orders, shipping orders, a View page, a dashboard, tests and a deploy. Each chapter's samples compile against Shop. The finished Shop holds more than the tutorial builds; Shop and The Forge (`getting-started/example-apps`) compares the two, and the testing chapter tests what the chapters built, never features copied in from the finished app. A chapter that needs data or behaviour Shop lacks extends Shop in the same change under [shop.md](shop.md).

| Page | Title | Type | Group | Go | From | Purpose |
|---|---|---|---|---|---|---|
| `index` | Build the Shop | tutorial |  | † | `tutorial/index` | What you'll build (a screenshot of the panel the tutorial ends with), what you need, how the chapters work. |
| `set-up` | Set up the shop | tutorial |  | † | `tutorial/set-up` | A Laravel for Rust app from scratch, Halogen installed, the `User` model with its `Role`, the first login, the empty dashboard. |
| `products` | Manage products and categories | tutorial |  | † | `tutorial/products`, `tutorial/relations` | The `Product` and `Category` models and migrations, the products resource with its form and searchable, sortable table, and categories chosen from a tree. |
| `roles` | Decide who does what | tutorial |  | † | `tutorial/roles` | The `Role` enum (`Admin`, `Staff`), the catalog's policies, staff who read the catalog but don't change it; the denied cases in the browser. |
| `customers` | Manage customers | tutorial |  | † | `tutorial/relations` | The customers resource and its relationship to orders: a relationship select and count columns. |
| `orders` | Connect customers, products and orders | tutorial |  | † | `tutorial/relations` | The orders resource with its customer, its items and products, relationship columns and the orders' status tabs. |
| `actions` | Ship orders with an action | tutorial |  | † | `tutorial/actions` | A typed `MarkAsShipped` action with its policy check, its optimistic outcome and a toast, then `MarkSelectedAsShipped` for a selection. |
| `view-page` | Show an order | tutorial |  | † | `tutorial/view-page` | A View page with an infolist and the order's items. |
| `dashboard` | Build the shop's dashboard | tutorial |  | † | `tutorial/dashboard` | A stats overview with daily trends, a chart of revenue per week, and the orders by status. |
| `tests` | Test the shop | tutorial |  | † | `tutorial/tests` | The boot test, a smoke test per resource and role, an action test and a schema snapshot, over what the chapters built and nothing else. |
| `ship` | Deploy the shop | tutorial |  | † | `tutorial/ship` | `halogen:doctor`, a release build as one binary, environment, queue worker; what to read next. |

### Concepts · `concepts`

Explain the boundaries and guarantees a reader needs when combining features. Each page explains one boundary or guarantee; the tasks that apply it are how-tos in their sections. Declarations, the schema and the renderer explains the server's side; the wire and the browser's details are Shared's.

| Page | Title | Type | Group | Go | From | Purpose |
|---|---|---|---|---|---|---|
| `index` | How Halogen fits together | explanation |  |  | `core-concepts/index` | The map of Halogen's vocabulary (panel, resource, page, field, column, action, widget, renderer) and of this section. |
| `request-lifecycle` | How a panel handles a request | explanation |  |  | `core-concepts/request-lifecycle` | Route, middleware stack, panel access rule, policy, resource, schema, Inertia props, renderer; one diagram. |
| `schema-and-renderers` | Declarations, the schema and the renderer | explanation |  | † | `core-concepts/schema`, `core-concepts/frontend`, `extending/renderers` | What the server declares, the versioned schema it emits and what never enters it, how the renderer draws it, why the panel needs no Node, and when you write frontend code. Wire and browser details belong to Shared. |
| `type-safety` | Types, boot checks and request checks | explanation |  | † | `core-concepts/type-safety` | The three layers (what the language checks, what the boot checks, what each request checks), with real errors, and where each edition checks a guarantee. |
| `authorization` | Policies and record scopes | explanation |  |  | `core-concepts/authorization` | Policies on every read and write, scoped queries, field authorization, fail-closed defaults, what a denied user sees. |
| `writes` | The life of a write | explanation |  |  | `core-concepts/writes` | Validation, hooks, transaction, write events, version tokens and stale saves, the activity log; the same for UI, MCP and API. |
| `three-doors` | One panel, three interfaces | explanation |  |  | `core-concepts/three-doors` | UI, MCP and the HTTP API as doors into the same handlers, sharing policies, validation and the log. |
| `performance` | Where a panel spends its time | explanation |  |  | `core-concepts/performance` | What runs per request, partial reloads, counts and large tables, the published budgets and benchmark: the cost model behind the tuning guides. |
| `security` | Security boundaries and responsibilities | explanation |  |  | `production/security` | What the panel protects by default and what remains yours. |

## Build

### Panels · `panels`

Register and configure the application shell, its navigation and its presentation defaults. Panel configuration owns the panel-wide options and their defaults; each guide applies them to a task.

| Page | Title | Type | Group | Go | From | Purpose |
|---|---|---|---|---|---|---|
| `index` | Panels | explanation |  | † | `panels/index` | A panel as a service provider, its path, its middleware stack and its page kinds, with a map of this section. |
| `middleware` | Add panel middleware | how-to | Guides | † | `panels/middleware` | The panel's stack and adding middleware to it. Write defaults belong to Panel configuration and upload storage to Deployment. |
| `multiple-panels` | Run several panels | how-to | Guides | † | `panels/multiple-panels` | Panels as types, URLs between them checked at compile time, domains, reusing actions and pages per panel. |
| `navigation` | Organize the navigation | how-to | Guides |  | `panels/navigation` | Groups, sorting, badges, items under items and their active icons, the top bar, no navigation, navigation per user. |
| `clusters` | Group resources in a cluster | how-to | Guides |  | `panels/clusters` | A cluster: resources, schema pages, custom pages and dashboards under one navigation item and URL prefix, with its sub-navigation. |
| `user-menu` | Customize the user menu | how-to | Guides |  | `panels/user-menu` | The user menu's items, actions and order. |
| `branding` | Brand a panel | how-to | Guides |  | `panels/branding` | Name, logo, monogram, colors, fonts, light and dark, density. |
| `layout` | Set content widths and navigation layout | how-to | Guides |  | `panels/layout` | Content width, sidebar behaviour, first paint. |
| `command-palette` | Configure the command palette | how-to | Guides |  | `panels/command-palette` | What the palette lists, its shortcut and turning single keys off. The shortcuts themselves are in Shared's keyboard reference. |
| `errors` | Customize failed-request feedback | how-to | Guides |  | `panels/errors-and-breadcrumbs` | Error pages, failed visits and network failures, and what a user sees for each. |
| `breadcrumbs` | Configure breadcrumbs | how-to | Guides |  | `panels/errors-and-breadcrumbs` | The breadcrumbs each page gets and how to change them. |
| `languages` | Translate a panel | how-to | Guides |  | `panels/languages`, `reference/translation-keys` | Locales, host catalogs, overriding Halogen's strings and the boot check per locale. The keys themselves are in Shared's catalog reference. |
| `time-zones` | Configure time zones and formatting | how-to | Guides |  | `panels/time-zones` | Panel and per-user time zones, number and date formatting by locale. |
| `configuration` | Panel configuration | reference | Reference | † | `panels/index`, `panels/middleware` | Every option of a panel with its default: paths, access, write defaults, uploads, pages and the rest, each linked to the guide that applies it. |
| `colors` | Colors | reference | Reference |  | `panels/colors` | The six semantic colors, registered colors, shades and contrast. |
| `icons` | Icons | reference | Reference |  | `panels/icons` | Icon sets, aliases, custom icons. |

### Resources · `resources`

Define model-backed or store-backed record workflows and customize their pages. Resource definition is one slug in both editions: the Rust page documents the macro and the capability traits, the Go page the Go declaration and its interfaces.

| Page | Title | Type | Group | Go | From | Purpose |
|---|---|---|---|---|---|---|
| `index` | Resources | explanation |  |  | `resources/index` | What a resource is, the model behind it, the pages it gets, and where its form, table and infolist come from. |
| `create-a-resource` | Define and register a resource | how-to | Guides | † | `resources/create-a-resource` | The resource declaration, the generator and what it writes, `--generate` from the database, and registering the resource on a panel. |
| `list-page` | Customize the List page | how-to | Guides |  | `resources/list-page` | Titles, header actions, widgets, empty state, tabs; links to Tables. |
| `create-page` | Customize the Create page | how-to | Guides |  | `resources/create-and-edit-pages` | The Create page: redirects after create, form width, header actions, creating another. |
| `edit-page` | Customize the Edit page | how-to | Guides |  | `resources/create-and-edit-pages` | The Edit page: redirects after save, form width, header actions, locking, saving a section alone. |
| `view-page` | Add a View page | how-to | Guides |  | `resources/view-page` | Read-only form or infolist, header actions, sub-navigation. |
| `authorization` | Authorize a resource | how-to | Guides |  | `resources/authorization` | The policy methods a resource calls, rules that need the user, what each denial does. |
| `scoping` | Scope the records a user sees | how-to | Guides |  | `resources/scoping` | Query scopes per user, how they reach every read, search and export. |
| `labels-and-urls` | Set labels, URLs and navigation | how-to | Guides |  | `resources/labels-and-urls` | Model labels, slugs, the navigation item, the panel's own paths. |
| `simple-resources` | Manage records in modals | how-to | Guides |  | `resources/simple-resources` | Simple resources: create and edit from the list. |
| `relation-managers` | Manage related records | how-to | Guides |  | `resources/relation-managers` | Relation managers: what they declare, their actions, sections, tabs and badges. |
| `record-pages` | Add pages under a record | how-to | Guides |  | `resources/record-pages` | Record pages, their forms and file fields, relation pages, sub-navigation. |
| `nested-resources` | Nest a resource under its parent | how-to | Guides |  | `resources/nested-resources` | Nested resources and their URLs. |
| `global-search` | Make records findable from global search | how-to | Guides |  | `resources/global-search` | Searchable attributes, result details, limits. |
| `widgets` | Add widgets to resource pages | how-to | Guides |  | `resources/widgets` | Header and footer widgets on List, Edit and View. |
| `lifecycle-hooks` | Run code around a write | how-to | Guides |  | `resources/lifecycle-hooks` | Hooks, changing the form's data, after-save work. |
| `replacing-writes` | Replace a write | how-to | Guides |  | `resources/replacing-writes` | Custom create, update or delete for one operation while authorization, validation and the log still run. |
| `stale-saves` | Handle concurrent edits | how-to | Guides |  | `resources/stale-saves` | Version tokens, the conflict dialog, autosave interaction. |
| `soft-deletes` | Delete, trash and restore records | how-to | Guides |  | `resources/soft-deletes` | Soft deletes, the trash filter, restore and force delete. |
| `exports` | Export records | how-to | Guides |  | `resources/exports` | The export, its columns, formats, queued exports, who may export. |
| `imports` | Import records | how-to | Guides |  | `resources/imports` | The import, header mapping, validation per row, durable resumable imports. |
| `lenses` | Offer another view of a resource | how-to | Guides |  | `resources/lenses` | Lenses. |
| `record-stores` | Build a resource over other data | how-to | Guides | † | `resources/record-stores` | Record stores: capabilities, version tokens, the boot check. |
| `linking` | Link to pages and actions | how-to | Guides |  | `resources/linking`, `actions/linking` | Typed URLs to List, Create, Edit, View and record pages, and links that open an action's modal. Defining a URL action is Actions' page. |
| `activity-log` | Keep an activity log | how-to | Guides |  | `realtime-and-collaboration/activity-log` | Who did what, per-record timelines with diffs, the Activity page. |
| `definition` | Resource definition | reference | Reference | † | `resources/resource-attribute` | Everything a resource declares, with defaults: in Rust the macro's arguments and the methods and capability traits a resource implements; in Go the declaration and its interfaces. |

### Pages · `pages`

Build screens whose structure isn't a resource's record workflow. The landing page tells schema pages, custom pages, dashboards and record pages apart and links the section that owns each.

| Page | Title | Type | Group | Go | From | Purpose |
|---|---|---|---|---|---|---|
| `index` | Pages | explanation |  |  | none | The page kinds and which to choose: schema pages, custom pages, dashboards and record pages, linking to the section that owns each. |
| `schema-pages` | Build a page from fields, tables and widgets | how-to |  | † | `panels/schema-pages` | Schema pages: settings forms and singular records in Rust, typed submit, who may submit. |
| `custom-pages` | Integrate a custom page | how-to |  | † | `panels/custom-pages` | The server half of a custom page: its typed props, handler, registration and header actions. Drawing it is Shared's custom page guide. |

### Forms · `forms`

Collect, validate and transform input, then look up each field's options. Field basics states the options every field shares once; a field's page links it rather than repeating them. DatePicker shares DateTimePicker's page as its date-only variant.

| Page | Title | Type | Group | Go | From | Purpose |
|---|---|---|---|---|---|---|
| `index` | Forms | explanation |  |  | `forms/index` | Fields bound to typed columns, where forms appear (resource, action modal, schema page, dashboard filters), and the server deciding what's written. |
| `form-state` | Form values and their lifecycle | explanation |  |  | `forms/index` | How a form's values flow: defaults, hydration on Edit, live state, transformation, validation and the write, in order, with the hooks at each stage. |
| `validation` | Validate input | how-to | Guides |  | `forms/validation` | Rules from the field, server messages, validating as the user goes. Every rule is listed in Validation rules. |
| `expressions` | Show, hide and disable fields | how-to | Guides |  | `forms/conditions` | Expressions over other fields' values, keeping a hidden field's value, operation-specific fields. |
| `dependent-options` | Make options follow other fields | how-to | Guides |  | `forms/dependent-options` | Options that depend on another field's value. |
| `live-fields` | React to input on the server | how-to | Guides |  | `forms/live-fields` | Live fields: the server adjusts the form while the user types. |
| `field-authorization` | Control who sees and changes a field | how-to | Guides |  | `forms/field-authorization` | Field-level authorization, values no page shows. |
| `transforming-values` | Transform values on the way in and out | how-to | Guides |  | `forms/transforming-values` | Derived values, formatting before save and after load. |
| `extra-inputs` | Add inputs the record doesn't store | how-to | Guides | † | `forms/extra-inputs` | `halogen::Input` structs, password confirmations, action and page inputs. |
| `drafts-and-autosave` | Keep drafts and autosave | how-to | Guides |  | `forms/drafts-and-autosave` | Draft recovery, the save bar, autosave and its conflict handling. |
| `tree-selects` | Select parents and related records from a tree | how-to | Guides |  | `resources/trees` | Choosing a parent or related records from a hierarchical picker; the resource's list stays flat. |
| `field-basics` | Field basics | reference | Reference |  | `forms/field-basics`, `panels/accessibility` | Options every field has: label, placeholder, helper text, hints, required mark, disabled, hidden, default, column span, actions beside a field, and what a field must declare to be accessible. |
| `validation-rules` | Validation rules | reference | Reference |  | `forms/validation` | Every validation rule a field takes, with its Laravel name, arguments and message. |
| `form-actions` | Form actions | reference | Reference |  | `forms/form-actions` | `Actions::new()` inside a form, client actions. |
| `text-input` | TextInput | reference | Fields |  | `forms/text-input` | Text, email, password, numbers, masks, prefixes. |
| `textarea` | Textarea | reference | Fields |  | `forms/textarea` |  |
| `one-time-code-input` | OneTimeCodeInput | reference | Fields |  | `forms/one-time-code-input` |  |
| `select` | Select | reference | Fields |  | `forms/select` | Static and enum options, search, multiple, look. |
| `relationship-select` | Relationship selects | reference | Fields |  | `forms/relationship-select` | `Select::relationship`, `Select::belongs_to_many`, `Select::tree`, creating and editing the related record in place. |
| `checkbox-list` | CheckboxList | reference | Fields |  | `forms/checkbox-list` | Including `CheckboxList::belongs_to_many`. |
| `radio` | Radio | reference | Fields |  | `forms/radio` |  |
| `toggle-buttons` | ToggleButtons | reference | Fields |  | `forms/toggle-buttons` |  |
| `toggle` | Toggle | reference | Fields |  | `forms/toggle` |  |
| `checkbox` | Checkbox | reference | Fields |  | `forms/checkbox` |  |
| `date-time-picker` | DateTimePicker and DatePicker | reference | Fields |  | `forms/date-time-picker` | One page: `DatePicker` is `DateTimePicker` without the time. |
| `date-range-picker` | DateRangePicker | reference | Fields |  | `forms/date-range-picker` |  |
| `time-picker` | TimePicker | reference | Fields |  | `forms/time-picker` |  |
| `color-picker` | ColorPicker | reference | Fields |  | `forms/color-picker` |  |
| `slider` | Slider | reference | Fields |  | `forms/slider` |  |
| `hidden` | Hidden | reference | Fields |  | `forms/hidden` | Including `Hidden::fill_on_create`. |
| `file-upload` | FileUpload | reference | Fields |  | `forms/file-upload` | Disks, images and the editor, rules per file, showing and keeping files. |
| `rich-editor` | RichEditor | reference | Fields |  | `forms/rich-editor` | Toolbar, colors, custom blocks, mentions, merge tags, plugins, rendering the content. |
| `markdown-editor` | MarkdownEditor | reference | Fields |  | `forms/markdown-editor` |  |
| `code-editor` | CodeEditor | reference | Fields |  | `forms/code-editor` |  |
| `tags-input` | TagsInput | reference | Fields |  | `forms/tags-input` |  |
| `key-value` | KeyValue | reference | Fields |  | `forms/key-value` |  |
| `repeater` | Repeater | reference | Fields |  | `forms/repeater` | Items, simple and table layouts, ordering, `Repeater::has_many`. |
| `builder` | Builder | reference | Fields |  | `forms/builder` | Blocks. |

### Layout components · `layouts`

Compose fields, entries and content the same way in forms, infolists and every other container. Layout components serve forms, infolists, filters and schema pages alike. The section isn't called Schemas: in Halogen the schema is the wire.

| Page | Title | Type | Group | Go | From | Purpose |
|---|---|---|---|---|---|---|
| `index` | Layout components | explanation |  |  | none | What layout components are, where they apply (forms, infolists, filters, schema pages), container sizes, and the component pages. |
| `compose` | Compose sections, columns and tabs | how-to | Guides |  | `forms/layout` | Sections, grids and tabs together, container sizes and the form's width. |
| `section-and-fieldset` | Section, Fieldset and Group | reference | Reference |  | `forms/section-and-fieldset` | Grouping fields, collapsible sections, saving a section alone. |
| `grid-and-flex` | Grid, Flex and container sizes | reference | Reference |  | `forms/grid-and-flex` | Columns by container width, `ContainerSize`. |
| `fused-group` | FusedGroup | reference | Reference |  | `forms/fused-group` | Fields fused into one control, such as an amount and its currency. |
| `tabs` | Tabs | reference | Reference |  | `forms/tabs` | Tabs among fields and entries, their keys, badges and the tab in the URL. |
| `wizard` | Wizard | reference | Reference |  | `forms/wizard` | Steps, skippable steps, validation per step. |
| `content` | Content components | reference | Reference |  | `forms/content` | Text, icons, images and lists among fields. |

### Tables · `tables`

Select and present records, configure the list's interactions, and look up columns and filters. TextColumn keeps its whole option index; its formatting options are the companion page.

| Page | Title | Type | Group | Go | From | Purpose |
|---|---|---|---|---|---|---|
| `index` | Tables, queries and filters | explanation |  |  | `tables/index`, `tables/filters` | Columns over typed columns; how search, sort, filters and pages run on the server under the policy's scope; how filters narrow the query, show their indicators and live in the URL. |
| `search` | Search a table | how-to | Guides |  | `tables/search` | Searchable columns, search modes, column searches and what the search reaches. |
| `sort` | Sort a table | how-to | Guides |  | `tables/sort` | Default sort, user multi-sort, nulls, custom sort. |
| `pagination` | Paginate and count | how-to | Guides |  | `tables/pagination` | Page, simple, cursor and infinite pagination, count limits. |
| `tabs` | Add tabs to a list | how-to | Guides |  | `tables/tabs` | `Tab::query`, badges, defaults. |
| `grouping` | Group rows | how-to | Guides |  | `tables/grouping` | `Table::groups`, collapsible groups, groups in the URL. |
| `summaries` | Summarize columns | how-to | Guides |  | `tables/summaries` | Sums, averages, counts per page and group. |
| `editable-cells` | Edit records in the table | how-to | Guides |  | `tables/editable-cells` | Editable columns, validation, policies, undo. |
| `reordering` | Let users reorder records | how-to | Guides |  | `tables/reordering` | Drag to reorder. |
| `layout` | Lay out a table on every screen | how-to | Guides |  | `tables/layout` | Stacked and grid layouts, responsive columns, column manager, density. |
| `empty-state` | Design the empty state | how-to | Guides |  | `tables/empty-state` | What a list shows with no records and with no match, its heading, description, icon and actions. |
| `saved-views` | Save and share views | how-to | Guides |  | `tables/saved-views` | Private and team views, defaults per user. |
| `custom-data` | Build a table over another data source | how-to | Guides | † | `tables/client-side` | `TableSource` and its row type: a table over data that isn't a model. |
| `client-side` | Search and sort loaded records in the browser | how-to | Guides |  | `tables/client-side` | Model records loaded once and searched, sorted and paged in the browser, and when that beats the server. |
| `large-tables` | Keep large tables fast | how-to | Guides |  | `tables/large-tables` | Indexes, count modes, keyset paging, search modes at a million rows. |
| `filter-layout` | Lay out filters | how-to | Guides |  | `tables/filter-layout` | Dropdown, modal, above or beside the table, deferred filters, sheets on phones. |
| `column-basics` | Column basics | reference | Columns |  | `tables/column-basics` | Options every column has: label, sorting, searching, visibility, toggling, width, alignment, tooltips, actions and URLs. |
| `text-column` | TextColumn | reference | Columns |  | `tables/text-column` | Every option of `TextColumn` with its index; formatting values is its companion page. |
| `text-formatting` | TextColumn formatting | reference | Columns |  | `tables/text-column` | Dates, times, numbers, money, lists, Markdown and HTML in a text column. |
| `relationship-columns` | Relationship and aggregate columns | reference | Columns |  | `tables/relationship-columns` | `TextColumn::relationship`, `count`, `exists`, `sum`, `avg`, `computed`. |
| `icon-column` | IconColumn | reference | Columns |  | `tables/icon-column` | Including `list` and `exists`. |
| `image-column` | ImageColumn | reference | Columns |  | `tables/image-column`, `panels/accessibility` |  |
| `color-column` | ColorColumn | reference | Columns |  | `tables/color-column` |  |
| `toggle-column` | ToggleColumn | reference | Columns |  | `tables/toggle-column` |  |
| `checkbox-column` | CheckboxColumn | reference | Columns |  | `tables/checkbox-column` |  |
| `select-column` | SelectColumn | reference | Columns |  | `tables/select-column` |  |
| `text-input-column` | TextInputColumn | reference | Columns |  | `tables/text-input-column` |  |
| `filter-basics` | Filter basics | reference | Filters |  | `tables/filter-basics` | Options every filter has. |
| `ternary-filter` | TernaryFilter | reference | Filters |  | `tables/ternary-filter` |  |
| `select-filter` | SelectFilter | reference | Filters |  | `tables/select-filter` | Including `relationship` and enum options. |
| `date-filter` | DateFilter | reference | Filters |  | `tables/date-filter` |  |
| `trashed-filter` | TrashedFilter | reference | Filters |  | `tables/trashed-filter` |  |
| `query-filter` | QueryFilter | reference | Filters |  | `tables/query-filter` | Named query filters with a typed form. |
| `query-builder` | QueryBuilder | reference | Filters |  | `tables/query-builder` | Typed operators per column type, limits. |

### Infolists · `infolists`

Present authorized, read-only record values.

| Page | Title | Type | Group | Go | From | Purpose |
|---|---|---|---|---|---|---|
| `index` | Infolists | explanation |  |  | `infolists/index` | Read-only entries on View pages, in action modals and among form fields; same layouts as forms. |
| `entry-basics` | Entry basics | reference |  |  | `infolists/entry-basics` | Options every entry has. |
| `text-entry` | TextEntry | reference |  |  | `infolists/text-entry` | Including `relationship` and `state`. |
| `icon-entry` | IconEntry | reference |  |  | `infolists/icon-entry` |  |
| `image-entry` | ImageEntry | reference |  |  | `infolists/image-entry`, `panels/accessibility` |  |
| `color-entry` | ColorEntry | reference |  |  | `infolists/color-entry` |  |
| `code-entry` | CodeEntry | reference |  |  | `infolists/code-entry` |  |
| `key-value-entry` | KeyValueEntry | reference |  |  | `infolists/key-value-entry` |  |
| `repeatable-entry` | RepeatableEntry | reference |  |  | `infolists/repeatable-entry` | Including `relationship`. |

### Actions · `actions`

Define application operations, collect input, run the work and report the outcome. Return an action's result owns choosing and returning an outcome; Notifications owns a notification's options.

| Page | Title | Type | Group | Go | From | Purpose |
|---|---|---|---|---|---|---|
| `index` | Actions | explanation |  |  | `actions/index` | Actions as types; record, bulk, resource, page, user-menu, URL and form actions; what runs where; one authorization path. |
| `write-an-action` | Write an action | how-to | Guides | † | `actions/write-an-action` | `make:halogen-action`, the type, its handler, listing it on a resource. |
| `placing-actions` | Place actions on pages | how-to | Guides |  | `actions/placing-actions` | Rows, headers, groups, relation managers, custom pages, the user menu. |
| `modals` | Ask for input in a modal | how-to | Guides |  | `actions/modals` | Shaping the modal, opening on the record, file fields, steps, footer actions. |
| `confirmation` | Confirm before running | how-to | Guides |  | `actions/confirmation` | Confirmation modals, password confirmation, what a denied user sees. Confirming a run from an MCP client is Serve an MCP server's. |
| `results` | Return an action's result | how-to | Guides |  | `actions/results` | Choosing and returning an outcome: a notification, a redirect, a download or partial work. Notification options are Notifications' page. |
| `optimistic` | Show the outcome at once | how-to | Guides |  | `actions/optimistic` | Optimistic runs of record and bulk actions, a patch per record, and the record as the user saw it. |
| `bulk-actions` | Act on many records | how-to | Guides |  | `actions/bulk-actions` | The selection bar, "all except", each record's outcome, all or nothing, collection actions. |
| `queued-actions` | Run long actions in the background | how-to | Guides |  | `actions/queued-actions` | Queued actions, progress, cancel, the time budget. |
| `undo` | Let users undo | how-to | Guides |  | `actions/undo` | Undoable runs and undoing with another action. |
| `url-actions` | Link out with an action | how-to | Guides |  | `actions/url-actions` | URL actions. |
| `rate-limits` | Limit how often an action runs | how-to | Guides |  | `actions/rate-limits` | How often a user may run an action, the window, the message and what the limit counts. |
| `key-bindings` | Bind keys to actions | how-to | Guides |  | `actions/key-bindings`, `reference/keyboard-shortcuts` | Typed key bindings on actions and their conflicts at boot. The panel's own shortcuts are in Shared's keyboard reference. |
| `built-in-actions` | Built-in actions | reference | Reference |  | `actions/built-in-actions` | Every built-in action: where it appears, what it does, the policy method, how to adjust or replace its write. |
| `reference` | Action definitions and results | reference | Reference | † | `actions/reference` | Everything an action declares and returns: in Rust the action traits, builders and `ActionResult`; in Go the action's interfaces and result. |

### Dashboards and widgets · `widgets`

Combine scoped data into dashboards and reusable summaries.

| Page | Title | Type | Group | Go | From | Purpose |
|---|---|---|---|---|---|---|
| `index` | Dashboards and widgets | explanation |  |  | `dashboards-and-widgets/index` | The home page, more dashboards, widgets that load when shown. |
| `dashboards` | Build a dashboard | how-to | Guides |  | `dashboards-and-widgets/dashboards` | Home page, extra dashboards, a dashboard in a cluster, dashboard filters. |
| `write-a-widget` | Write a widget | how-to | Guides | † | `dashboards-and-widgets/write-a-widget` | `make:halogen-widget`, placement, loading. |
| `stats` | Stats widgets | reference | Reference |  | `dashboards-and-widgets/stats` | Stats overviews and single stats: values, descriptions, trends, comparisons, colours and links. |
| `charts` | Chart widgets | reference | Reference |  | `dashboards-and-widgets/charts` | Trends, partitions, options, a chart's filter. |
| `table-widgets` | Table widgets | reference | Reference |  | `dashboards-and-widgets/table-widgets` | A table on a dashboard: its query, columns, actions and paging. |

### Notifications · `notifications`

Choose transient, stored or live delivery, then configure what a notification says.

| Page | Title | Type | Group | Go | From | Purpose |
|---|---|---|---|---|---|---|
| `index` | Notifications and delivery | explanation |  |  | none | The three deliveries (a toast on the next page, the stored list behind the bell, live delivery to open pages) and when to choose each. |
| `toasts` | Show a toast | how-to | Guides |  | `notifications/toasts` | Flashing toasts from any handler and their placement. Every option of a notification is on the reference page. |
| `database` | Keep database notifications | how-to | Guides |  | `notifications/database` | The bell, sending, reading, pruning. |
| `broadcast` | Broadcast a notification | how-to | Guides |  | `notifications/broadcast` | Live delivery once broadcasting is set up. |
| `reference` | Notification options | reference | Reference |  | `notifications/toasts` | Every option of a notification: title, body, icon, colour, duration, actions and their behaviour. |

## Connect people and clients

### Users and access · `users-and-access`

Admit users, provide their account flows and look up what authorization calls.

| Page | Title | Type | Group | Go | From | Purpose |
|---|---|---|---|---|---|---|
| `index` | Users and access | explanation |  |  | `users-and-access/index` | The user model types the panel, the session guard, the panel access rule, and the account features. |
| `panel-access` | Decide who may use a panel | how-to | Guides |  | `users-and-access/panel-access` | `Panel::new(rule)`, `any_user` in development, what `halogen:doctor` flags. |
| `login` | Configure login | how-to | Guides |  | `users-and-access/auth-pages` | The built-in login page: its path, throttle, remember-me and redirect. |
| `password-reset` | Let users reset a password | how-to | Guides |  | `users-and-access/auth-pages` | The password reset pages, their mail, throttle and expiry. |
| `email-verification` | Require verified email addresses | how-to | Guides |  | `users-and-access/auth-pages` | Requiring a verified email address, the notice and verification pages, and resending. |
| `customize-auth-pages` | Customize account forms | how-to | Guides | † | `users-and-access/custom-login` | Changing the account pages' forms, or leaving login to the application with a page of its own. |
| `registration` | Let users sign up | how-to | Guides |  | `users-and-access/registration` |  |
| `profile` | Provide a profile and account page | how-to | Guides |  | `users-and-access/profile` | The profile page and the account page's sections: details, password and second factors. Its AI access section is Give clients scoped access's. |
| `email-change` | Verify email changes | how-to | Guides |  | `users-and-access/email-change` |  |
| `social-login` | Connect social login | how-to | Guides |  | `users-and-access/social-login` | Signing in with an OAuth provider, linking accounts and who may sign up that way. |
| `mfa` | Configure multi-factor authentication | how-to | Guides |  | `users-and-access/mfa` | TOTP, recovery codes, enforcing it per role. |
| `password-confirmation` | Ask for the password again | how-to | Guides |  | `users-and-access/password-confirmation` | Step-up confirmation for sensitive actions. |
| `impersonation` | Impersonate users | how-to | Guides |  | `users-and-access/impersonation` | Policies, the banner, events. |
| `guest-access` | Open pages to guests | how-to | Guides |  | `users-and-access/guest-access` | Public lists and View pages under `Option<&User>` policies. |
| `policies` | Policy methods | reference | Reference |  | `users-and-access/policies` | Every policy method Halogen calls (panel, resource, field, page, action, discussions, impersonation, guests), its arguments and when it's called. How a client's grant meets the policies is Give clients scoped access's. |

### Tenancy · `tenancy`

Establish tenant identity, ownership and the members' tenant workflows. Ownership covers direct and pivot ownership; domain routing owns neither.

| Page | Title | Type | Group | Go | From | Purpose |
|---|---|---|---|---|---|---|
| `index` | Tenant boundaries | explanation |  |  | `panels/tenancy` | What a tenant is, how a request finds it, what it scopes, the boot check, and the pages of this section. |
| `set-up` | Set up a tenant-aware panel | how-to |  | † | `panels/tenancy` | Tenants in the URL, the tenant model and membership, the default tenant and members who wait for one. |
| `ownership` | Assign tenant ownership to records | how-to |  | † | `panels/tenancy`, `panels/tenant-domains` | Direct and pivot ownership, per-tenant unique rules and tenant keys in jobs. |
| `tenant-pages` | Switch, register and manage tenants | how-to |  |  | `panels/tenant-pages` | The switcher, tenant registration and profile pages, tenant menu hooks. |
| `domains` | Serve tenants on their own domains | how-to |  | † | `panels/tenant-domains` | Tenant domains, the hosts a panel answers and absolute URLs. Ownership is its own page. |
| `billing` | Require a tenant subscription | how-to |  | † | `panels/tenant-billing` | Billing hooks with your own provider. |

### Realtime and collaboration · `realtime`

Keep connected clients current and support simultaneous work.

| Page | Title | Type | Group | Go | From | Purpose |
|---|---|---|---|---|---|---|
| `index` | Realtime and collaboration | explanation |  |  | `realtime-and-collaboration/index` | What's live with no app code, why every refresh re-runs each user's scoped query, what needs a broadcaster. |
| `set-up` | Set up broadcasting | how-to |  | † | `realtime-and-collaboration/set-up` | The broadcaster, channels, the client. |
| `live-data` | Keep lists, records and widgets live | how-to |  |  | `realtime-and-collaboration/live-data` | Live lists, live widgets and badges, polling as a fallback. |
| `presence` | Show who else is editing | how-to |  |  | `realtime-and-collaboration/presence` | Presence and live record forms. |
| `collaborative-editing` | Write rich text together | how-to |  |  | `realtime-and-collaboration/collaborative-editing` | Shared drafts with live carets that save through the normal update. |
| `discussions` | Discuss records and pages | how-to |  |  | `realtime-and-collaboration/discussions` | Threads, replies, mentions, notifications that never leak. |

### APIs and AI · `integrations`

Expose resources to authenticated clients beside the browser. Connecting a client and the protocols' reference are Shared's, since the endpoints behave the same in both editions. Every page of this section belongs to a phase after 1.0 (D53), whose Go half writes its Go page; these pages hold the AI and API content that the pages every edition needs leave out.

| Page | Title | Type | Group | Go | From | Purpose |
|---|---|---|---|---|---|---|
| `index` | APIs and AI | explanation |  |  | `ai-and-apis/index` | The doors beside the UI, the one access check (resource access, grant and policy), confirmation of destructive work, origins in the log. |
| `access` | Give clients scoped access | how-to |  | † | `ai-and-apis/access`, `users-and-access/policies`, `users-and-access/profile`, `reference/events` | Personal access tokens, scopes, how a grant meets the policies, the account page's AI access, the bearer credential, revoking, and the token and client events. |
| `oauth` | Connect clients with OAuth | how-to |  | † | `ai-and-apis/oauth` | The authorization server, consent, PKCE, client metadata. |
| `enterprise` | Let an identity provider grant access | how-to |  | † | `ai-and-apis/enterprise` | Enterprise-managed authorization. |
| `mcp-server` | Serve an MCP server | how-to |  |  | `ai-and-apis/mcp-server`, `actions/confirmation`, `reference/routes` | `Panel::mcp` and its routes, per-resource access, hidden fields, writes, confirming destructive runs, queued actions, tenants, rate limits. |
| `http-api` | Serve an HTTP API | how-to |  |  | `ai-and-apis/http-api`, `reference/routes`, `reference/commands` | `Panel::api` and its routes, per-resource exposure, representations, preconditions, API-only panels, and the OpenAPI document with `halogen:openapi`. |
| `assistant` | Add the in-panel assistant | how-to |  | † | `ai-and-apis/assistant` | Provider configuration, budgets, context, approvals. |

## Extend

### Extending Halogen · `extending`

Bind application-specific frontend parts to the edition's server declarations. The React or custom-element half of each extension is written once in Shared; these pages own typed props, registration on the server, asset serving and packaging.

| Page | Title | Type | Group | Go | From | Purpose |
|---|---|---|---|---|---|---|
| `index` | Choose an extension point | explanation |  |  | `extending/index` | Which extension point for which need: a component, a custom element, a render hook, a theme, a plugin, a store, a renderer. |
| `custom-components` | Integrate custom fields, columns and entries | how-to | Guides | † | `extending/custom-components` | The server half of a custom component: its declaration, typed props and registration. Drawing it is Shared's guide. |
| `custom-elements` | Integrate custom elements | how-to | Guides | † | `extending/custom-elements`, `extending/element-contract` | Declaring a custom element on the server, its typed props and the asset module that defines it. The element's contract is in Shared. |
| `render-hooks` | Insert content with render hooks | how-to | Guides | † | `extending/render-hooks`, `extending/render-hook-places` | Registering content at a render hook from the server. Every place is listed in Shared. |
| `themes` | Load a custom theme | how-to | Guides | † | `extending/themes` | The edition's side of a theme: layering a theme crate over the renderer with `theme_preset`, compiling a custom theme with your components' utilities from `make:halogen-theme` and loading it with `theme`, writing a theme crate with `make:halogen-theme --crate`, checking it with `assert_theme_conforms`, and publishing the crate with its npm package. The tokens and the stylesheet's styling are Shared's guide and reference. |
| `renderer-integration` | Package and register a renderer | how-to | Guides | † | `extending/write-a-renderer`, `extending/renderer-contract` | The edition's side of a renderer: the package that embeds its bundle, the renderer's registration and the conformance test that runs it. |
| `generators` | Customize the generators | how-to | Guides | † | `extending/generators` | Publishing and editing stubs, shared flags. |
| `asset-modules` | Register and serve asset modules | reference | Reference | † | `extending/asset-modules` | Registering an asset module on a panel, its targets and how the server serves and versions it. The module's contract is in Shared. |

### Plugins · `plugins`

Consume, configure, build and distribute reusable panel features.

| Page | Title | Type | Group | Go | From | Purpose |
|---|---|---|---|---|---|---|
| `index` | Plugins | explanation |  |  | none | What a plugin can add, how it is installed and configured, and the pages for building and publishing one. |
| `install` | Install and configure a plugin | how-to | Guides | † | none | Adding a plugin's package, registering it on a panel, its configuration and assets, and checking it boots. |
| `build` | Build a plugin | how-to | Guides | † | `extending/build-a-plugin` | From `make:halogen-plugin` to a working plugin, built for Shop. |
| `publish` | Package and publish a plugin | how-to | Guides | † | `extending/publish-a-plugin` | Crate and npm package, schema version, conformance in CI. |
| `reference` | Plugin registration and lifecycle | reference | Reference | † | `extending/plugin-reference` | The trait, configuration, routes, stylesheets, boot, what the boot checks. |

## Verify and operate

### Testing · `testing`

Set up a test environment, test application behaviour and look up the test helpers. A renderer's or a custom element's conformance is Shared's. Browser tests stay edition pages, since starting and seeding the server differs. The MCP, HTTP API and assistant test guides belong to the phases after 1.0 and list their own helpers, which the testing reference leaves out.

| Page | Title | Type | Group | Go | From | Purpose |
|---|---|---|---|---|---|---|
| `index` | Testing a panel | explanation |  | † | `testing/index` | What to test and what Halogen already proves; `halogen::testing` and its prelude; tests in the domain where the feature lives. |
| `set-up` | Set up tests | how-to | Guides | † | `testing/set-up` | Database per test, users per role, the prelude. |
| `smoke-tests` | Smoke-test every resource | how-to | Guides |  | `testing/smoke-tests` | One call per resource and role; the boot check in a test. |
| `resources` | Test resource pages and writes | how-to | Guides |  | `testing/resources` | Visiting pages, asserting on them, writing records, validation errors, stale saves, the trash. |
| `forms` | Test forms | how-to | Guides |  | `testing/forms` | Field states, live fields, Precognition, option forms, uploads. |
| `tables` | Test tables | how-to | Guides |  | `testing/tables` | Search, sorts, groups, counts, filters, the query builder, saved views, lazily loaded lists, other sources. |
| `actions` | Test actions | how-to | Guides |  | `testing/actions` | Running actions, outcomes, halts, redirects, downloads, undo, queued and form actions. |
| `authorization` | Test authorization | how-to | Guides |  | `testing/authorization` | Denied writes, schema snapshots per role. |
| `pages-and-widgets` | Test pages, dashboards and widgets | how-to | Guides |  | `testing/pages-and-widgets` | Schema pages, custom pages, record pages, dashboards and widget data. |
| `events-and-notifications` | Test events, notifications and collaboration | how-to | Guides |  | `testing/events-and-notifications` | Write and security events, database notifications, broadcasts, discussions. |
| `accounts` | Test account flows | how-to | Guides |  | `testing/accounts` | MFA, sign-up, password confirmation, impersonation, email change, guests. |
| `exports-and-imports` | Test exports and imports | how-to | Guides |  | `testing/exports-and-imports` | Export planning and files, import rows and workflows, under the queue fake and without it. |
| `extensions` | Test server extensions and stores | how-to | Guides |  | `testing/extensions` | Plugins, themes and record stores against their conformance assertions. A renderer's own suite is Shared's conformance guide. |
| `tenancy` | Test tenant isolation | how-to | Guides |  | `testing/tenancy` | `assert_tenant_isolation`. |
| `mcp` | Test the MCP server | how-to | Guides |  | `ai-and-apis/mcp-tools`, `testing/ai-and-api`, `testing/reference` | Calling the MCP tools in a test, their results, confirmations and denials, with the access-token and MCP client helpers. |
| `http-api` | Test the HTTP API | how-to | Guides |  | `testing/ai-and-api`, `testing/reference` | Requests to the HTTP API in a test, problem details and denials, with the API client helper. |
| `assistant` | Test the assistant | how-to | Guides |  | `testing/ai-and-api`, `testing/reference` | The assistant against a fake provider: tool calls, approvals and budgets, with the fake's helper. |
| `browser-tests` | Test in a browser | how-to | Guides | † | `testing/browser-tests` | End-to-end tests of your own panel on a private port. |
| `reference` | Testing helpers and assertions | reference | Reference | † | `testing/reference` | Every request helper and assertion, grouped, each linked to docs.rs. The MCP, HTTP API and assistant clients are on their test guides. |

### Deployment and operations · `deployment`

Release a panel and run the processes beside it. Halogen's own operational needs; each page links the edition's framework deployment guide for the rest of hosting an application.

| Page | Title | Type | Group | Go | From | Purpose |
|---|---|---|---|---|---|---|
| `index` | Deployment and operations | explanation |  |  | none | What a release of a panel needs beyond the framework's deployment guide, and the order to read this section in. |
| `deployment` | Deploy a panel | how-to | Guides | † | `production/deployment` | Building one binary, no asset step, environment, what to run beside it. |
| `doctor` | Check a release with halogen:doctor | how-to | Guides |  | `production/doctor` | What it checks against the real database, the readiness route. |
| `workers` | Run workers, scheduling and pruning | how-to | Guides | † | `production/workers` | Queued actions, durable imports, pruning receipts. |
| `files` | Store uploads and generated files | how-to | Guides |  | `panels/middleware`, `production/files` | Disks, private files, limits, upload retention and generated files such as exports. |
| `realtime` | Run realtime in production | how-to | Guides | † | `production/realtime` | The broadcast server. |
| `performance` | Diagnose and tune performance | how-to | Guides |  | `production/performance` | Indexes, count modes, partial reloads, caching and compression, the budgets. |
| `observability` | Trace requests and audit security | how-to | Guides | † | `production/observability` | Tracing spans, security events. |
| `csp` | Configure Content Security Policy | how-to | Guides | † | `production/csp` | The policy, violation reports, rolling out a stricter one. |
| `checklist` | Production checklist | reference | Reference |  | `production/checklist` | Every item `halogen:doctor` cross-checks: proxies, hosts, HTTPS cookies, workers, scheduler, private disks, `APP_DEBUG`. |

## Look up and maintain

### Server reference · `reference`

Look up the edition's APIs, configuration, diagnostics and integration details. Optional capabilities documents the edition's own mechanism (Cargo features in Rust) and never invents an equivalent for the other edition. The boot error pages split the catalogue by area: renderers, assets, navigation, plugins, locales and panels; resources, relations, record pages, nesting and tenants; fields and validation; columns, filters, sources and import tables; actions and key bindings; and the compiler's diagnostics.

| Page | Title | Type | Group | Go | From | Purpose |
|---|---|---|---|---|---|---|
| `index` | Server reference | explanation |  |  | `reference/index` | What's in this section and where the rest of the reference lives: component pages in each area, the shared contract, and the edition's API documentation. |
| `contributing` | Develop and check this edition | how-to | Guides | † | `project/contributing` | The edition's toolchain in the repository: its commands, checks and conventions. |
| `server-api` | Server API and package map | reference | Reference | † | `reference/rust-api`, `reference/schema` | The edition's packages, their module map, the root's exports and how to read them in the language's API documentation (docs.rs, pkg.go.dev). |
| `commands` | Console commands | reference | Reference | † | `reference/commands` | Every `make:halogen-*` and `halogen:*` command with flags, but the integrations' `halogen:mcp` and `halogen:openapi`, which Build with coding agents and Serve an HTTP API document. |
| `configuration` | Configuration and environment | reference | Reference | † | `reference/configuration` | Config sections and environment variables. |
| `optional-features` | Optional capabilities | reference | Reference | † | `reference/cargo-features` | The edition's own mechanism for optional capabilities and each capability it gates: Cargo features in Rust, default ones marked. |
| `databases` | Database compatibility and behavior | reference | Reference |  | `production/databases`, `project/versions` | Supported engines and versions, features per engine, search and ordering semantics. |
| `events` | Server events | reference | Reference | † | `reference/events` | Write, security, account and realtime events, with payloads. The token and AI client events are Give clients scoped access's. |
| `routes` | Route registration and typed URLs | reference | Reference | † | `reference/routes` | How the edition registers a panel's routes and builds typed URLs to them. The routes and query strings themselves are in Shared; the MCP server's and the HTTP API's are on their pages. |
| `filament-map` | Filament to Halogen | reference | Reference | † | `reference/filament-map` | The full name map: classes, methods, concepts, commands, with "not in Halogen" and "Halogen only" rows. |
| `boot-errors` | Diagnose a failed boot | reference | Diagnostics | † | `reference/boot-errors` | How the boot check reports, how to read an error, and the index of the boot error pages. |
| `boot-configuration` | Panel and integration boot errors | reference | Diagnostics | † | `reference/boot-errors` | Boot errors of renderers, assets, navigation, plugins, locales and multi-panel configuration, verbatim, with cause and fix. |
| `boot-resources` | Resource, relationship and tenancy boot errors | reference | Diagnostics | † | `reference/boot-errors` | Boot errors of resources, relations, record pages, nesting and tenants, verbatim, with cause and fix. |
| `boot-forms` | Form boot errors | reference | Diagnostics | † | `reference/boot-errors` | Boot errors of fields and validation, verbatim, with cause and fix. |
| `boot-tables` | Table and data-source boot errors | reference | Diagnostics | † | `reference/boot-errors` | Boot errors of columns, filters, sources and import tables, verbatim, with cause and fix. |
| `boot-actions` | Action and key-binding boot errors | reference | Diagnostics | † | `reference/boot-errors` | Boot errors of actions and key bindings, verbatim, with cause and fix. |
| `compile-errors` | Compiler diagnostics | reference | Diagnostics | † | `reference/boot-errors` | The compiler errors a declaration can raise, verbatim, with their notes, cause and fix. |

### Upgrade guides · `upgrade`

Apply each release's migrations and verify the application after them. One page per minor version, newest first after the opening page. The historic guides are the Rust edition's alone (D63), marked `Rust only`; a Go guide exists only for a release with a real Go migration, and a later guide of a release with no Go migration takes the mark too. Each guide lists the release's breaking changes by impact, with the error that reveals each and its fix.

| Page | Title | Type | Group | Go | From | Purpose |
|---|---|---|---|---|---|---|
| `index` | Upgrade an application | how-to |  | † | `project/upgrade/index` | The list of per-version guides; how to upgrade in general. |
| `0-3` | Upgrade to 0.3 from 0.2 | how-to |  | Rust only | `project/upgrade/0-3` | The `columns!` lines deleted, widget names, the setter grammar, a resource's capability traits, replaced writes, page titles as labels, plugins configured in code, export formats as types and the other changes of 0.3. |
| `0-2` | Upgrade to 0.2 from 0.1 | how-to |  | Rust only | `project/upgrade/0-2` | Laravel for Rust 0.3, container sizes, custom pages' queries, durable imports, the list's toolbar and the other changes of 0.2, with its samples ignored as a historic guide's. |

## Shared

### Shared · `shared`

Define everything both editions share, with no Rust or Go code. One canonical URL per page, listed in both editions' sidebars. Shared pages hold JSON, TypeScript, JavaScript, CSS, shell commands and protocol examples, never Rust or Go; they describe what the contract and the browser do, never a language's types.

| Page | Title | Type | Group | Go | From | Purpose |
|---|---|---|---|---|---|---|
| `index` | Shared contracts and frontend | explanation |  |  | none | What the editions share (the wire contract, the browser and the project's policies), and the groups of this section. |
| `schema` | Schema structure, identifiers and versioning | reference | Wire contract |  | `reference/schema` | The schema's shape, its version `v`, identifiers and their naming rules, and the docs line versus the wire version. |
| `pages` | Page components and shared props | reference | Wire contract |  | `reference/schema` | Every page component, its props and the shared props, with their Inertia modes. |
| `records` | Records, permissions and paginators | reference | Wire contract |  | `reference/schema` | Record values, keys past 2^53, permissions on records, and the paginator's three shapes. |
| `query` | Query strings and saved-view state | reference | Wire contract |  | `reference/schema` | The query-string grammar (`search`, `sort`, `filter[x]`, `page`, `per_page`) and a saved view's state. |
| `routes` | HTTP routes and endpoint behavior | reference | Wire contract |  | `reference/routes` | Every route a panel answers, its method, its response and its errors. |
| `flash-and-errors` | Flash data, validation and errors | reference | Wire contract |  | `reference/schema` | Toasts, flash keys, validation errors and error responses. |
| `uploads` | Upload requests, tokens and values | reference | Wire contract |  | `reference/schema` | The upload request and what it is for (a resource's form or action, a schema page or a record page), its token, the value a field saves and the limits. |
| `broadcasts` | Channels, events and broadcast payloads | reference | Wire contract |  | `reference/schema` | The channels, the events and their payloads. |
| `expressions` | Expressions and field-state evaluation | reference | Wire contract |  | `reference/schema` | The expression language that runs in the browser and on the server, and how a field's state is evaluated. |
| `catalog` | Message catalog and translation keys | reference | Wire contract |  | `reference/schema`, `reference/translation-keys` | The catalog's keys, placeholders and plural forms. |
| `icons` | Icon names and wire values | reference | Wire contract |  | `reference/schema` | Icon names on the wire and the icon set they resolve to. |
| `renderer-contract` | Renderer requirements | reference | Frontend reference |  | `extending/renderer-contract` | What a renderer must draw and host: page components, the registry, the bundle and the import map. |
| `element-contract` | Custom element properties, events and lifecycle | reference | Frontend reference |  | `extending/element-contract` | Attributes, properties, events, lifecycle, styling. |
| `asset-module-contract` | Asset modules, manifests and loading | reference | Frontend reference |  | `extending/asset-modules` | An asset module's format, its manifest and how the renderer loads it. |
| `render-hook-places` | Render hook places | reference | Frontend reference |  | `extending/render-hook-places` | Every `RenderHook`, its scope and props. |
| `javascript-core` | @halogenhq/core | reference | Frontend reference |  | `reference/javascript` | Core's exported types and functions for host code, as type tables. |
| `javascript-react` | @halogenhq/react | reference | Frontend reference |  | `reference/javascript` | The React renderer's exported components and hooks for host code, as type tables. |
| `css-hooks` | CSS hooks | reference | Frontend reference |  | `extending/css-hooks` | The `data-halogen` hooks a theme may style, and their states. |
| `design-tokens` | Design tokens and styling primitives | reference | Frontend reference |  | `extending/themes` | The design tokens, their light and dark values, densities and the primitives a theme overrides. |
| `keyboard-shortcuts` | Keyboard shortcuts | reference | Frontend reference |  | `reference/keyboard-shortcuts` | Every shortcut the panel answers, by page. |
| `accessibility` | Accessibility behavior and responsibilities | explanation | Frontend reference |  | `panels/accessibility` | The WCAG 2.2 AA target, what the renderer guarantees, what each declaration must supply, focus and announcements. |
| `custom-components` | Draw custom fields, columns, entries and hook content | how-to | Frontend guides |  | `extending/custom-components`, `extending/build-a-plugin` | The component that draws a custom field, column, entry or hook content, its props' types and the asset module it ships in. |
| `custom-elements` | Build a custom element | how-to | Frontend guides |  | `extending/custom-elements` | A standard custom element that every renderer hosts: properties in, `halogen-change` out. |
| `custom-pages` | Draw a custom page | how-to | Frontend guides |  | `panels/custom-pages` | The component that draws a custom page, its props' types and its header actions. |
| `themes` | Build and style a theme | how-to | Frontend guides |  | `extending/themes` | Tokens, Tailwind and the theme's stylesheet, light and dark, built for a panel to load or for a theme crate to ship. |
| `write-a-renderer` | Implement a renderer | how-to | Frontend guides |  | `extending/write-a-renderer` | Building a renderer on `@halogenhq/core`: pages, the registry, the bundle and the import map. |
| `frontend-conformance` | Test frontend contracts and accessibility | how-to | Frontend guides |  | `panels/accessibility`, `extending/write-a-renderer`, `extending/renderer-contract`, `testing/extensions` | Running `@halogenhq/conformance` against a renderer or a custom element, with its accessibility checks. |
| `mcp-tools` | MCP tools, results and confirmation | reference | Client protocols |  | `ai-and-apis/mcp-tools` | The eight tools, their inputs, outputs and errors, confirmation and tasks. |
| `http-api` | HTTP API requests and responses | reference | Client protocols |  | `ai-and-apis/http-api-reference` | Endpoints, query conventions, preconditions, problem details, the OpenAPI document. |
| `connect-clients` | Connect an MCP client | how-to | Client protocols |  | `ai-and-apis/connect-clients` | Step by step per client. |
| `glossary` | Glossary | reference | Project |  | `reference/glossary` | Every Halogen term in one line, with its Filament equivalent. |
| `support-policy` | Release and support policy | reference | Project |  | `project/versions` | Supported release lines, synchronized packages, publication and tags; stable plugin and theme surfaces, release rules and extension risks; schema compatibility and why plugin schema versions must match the backend. |
| `changelog` | Changelog | reference | Project |  | `project/changelog` | `CHANGELOG.md`, rendered. |
| `contributing` | Contribute to Halogen | how-to | Project |  | `project/versions`, `project/contributing` | How to contribute: the repository's layout, the workflow, the docs' rules and who owns what. Each edition's toolchain is its Server reference page. |
| `security-policy` | Report a vulnerability | reference | Project |  | `project/security-policy` |  |

## Old pages and where their content is

Every page under `docs/` at commit `1ae687901`, with what became of it: **K** keeps its responsibility under its path in an edition, **M** merges into another page, **S** splits across several, and **SH** moves to the shared set. Each was moved with `git mv` to the first of its pages that was free and could hold it, so its history follows it. A shared page holds no Rust, so a page with Rust samples whose first destination is shared went to its first edition destination instead. A page with no such destination left the tree: its content is in git only, at its old path. So **Content in** is the file whose history continues the old page's, which `git log --follow` traces back to it, while its text is the page written again under this outline. The edit page continues the create and edit pages because its previews draw the Edit page.

The site has no redirects from the old pages' URLs, `/docs/<old page>`. A link from outside the docs that named one, in a README, a crate's documentation or the bundled skill, names the site URL of the page in **Pages** that holds what it pointed at, in the form [SKILL.md](SKILL.md#site-and-agent-contract) gives.

| Old page | Action | Pages | Content in |
|---|---|---|---|
| `getting-started/index` | S | `getting-started/index`, `getting-started/compatibility` | `docs/rust/getting-started/index.md` |
| `getting-started/installation` | S | `getting-started/installation`, `getting-started/development` | `docs/rust/getting-started/installation.md` |
| `getting-started/quickstart` | K | `getting-started/quickstart` | `docs/rust/getting-started/quickstart.md` |
| `getting-started/coming-from-filament` | K | `getting-started/coming-from-filament` | `docs/rust/getting-started/coming-from-filament.md` |
| `getting-started/new-to-laravel` | K | `getting-started/new-to-laravel` | `docs/rust/getting-started/new-to-laravel.md` |
| `getting-started/coding-agents` | K | `getting-started/coding-agents` | `docs/rust/getting-started/coding-agents.md` |
| `getting-started/example-apps` | K | `getting-started/example-apps` | `docs/rust/getting-started/example-apps.md` |
| `tutorial/index` | K | `tutorial/index` | `docs/rust/tutorial/index.md` |
| `tutorial/set-up` | K | `tutorial/set-up` | `docs/rust/tutorial/set-up.md` |
| `tutorial/products` | K | `tutorial/products` | `docs/rust/tutorial/products.md` |
| `tutorial/roles` | K | `tutorial/roles` | `docs/rust/tutorial/roles.md` |
| `tutorial/relations` | S | `tutorial/products`, `tutorial/customers`, `tutorial/orders` | `docs/rust/tutorial/customers.md` |
| `tutorial/actions` | K | `tutorial/actions` | `docs/rust/tutorial/actions.md` |
| `tutorial/view-page` | K | `tutorial/view-page` | `docs/rust/tutorial/view-page.md` |
| `tutorial/dashboard` | K | `tutorial/dashboard` | `docs/rust/tutorial/dashboard.md` |
| `tutorial/tests` | S | `tutorial/tests`, `getting-started/example-apps` | `docs/rust/tutorial/tests.md` |
| `tutorial/ship` | K | `tutorial/ship` | `docs/rust/tutorial/ship.md` |
| `core-concepts/index` | K | `concepts/index` | `docs/rust/concepts/index.md` |
| `core-concepts/request-lifecycle` | K | `concepts/request-lifecycle` | `docs/rust/concepts/request-lifecycle.md` |
| `core-concepts/schema` | M | `concepts/schema-and-renderers` | `docs/rust/concepts/schema-and-renderers.md` |
| `core-concepts/type-safety` | K | `concepts/type-safety` | `docs/rust/concepts/type-safety.md` |
| `core-concepts/authorization` | K | `concepts/authorization` | `docs/rust/concepts/authorization.md` |
| `core-concepts/writes` | K | `concepts/writes` | `docs/rust/concepts/writes.md` |
| `core-concepts/frontend` | M | `concepts/schema-and-renderers` | git only |
| `core-concepts/three-doors` | K | `concepts/three-doors` | `docs/rust/concepts/three-doors.md` |
| `core-concepts/performance` | K | `concepts/performance` | `docs/rust/concepts/performance.md` |
| `resources/index` | K | `resources/index` | `docs/rust/resources/index.md` |
| `resources/create-a-resource` | K | `resources/create-a-resource` | `docs/rust/resources/create-a-resource.md` |
| `resources/list-page` | K | `resources/list-page` | `docs/rust/resources/list-page.md` |
| `resources/create-and-edit-pages` | S | `resources/create-page`, `resources/edit-page` | `docs/rust/resources/edit-page.md` |
| `resources/view-page` | K | `resources/view-page` | `docs/rust/resources/view-page.md` |
| `resources/authorization` | K | `resources/authorization` | `docs/rust/resources/authorization.md` |
| `resources/scoping` | K | `resources/scoping` | `docs/rust/resources/scoping.md` |
| `resources/labels-and-urls` | K | `resources/labels-and-urls` | `docs/rust/resources/labels-and-urls.md` |
| `resources/simple-resources` | K | `resources/simple-resources` | `docs/rust/resources/simple-resources.md` |
| `resources/relation-managers` | K | `resources/relation-managers` | `docs/rust/resources/relation-managers.md` |
| `resources/record-pages` | K | `resources/record-pages` | `docs/rust/resources/record-pages.md` |
| `resources/nested-resources` | K | `resources/nested-resources` | `docs/rust/resources/nested-resources.md` |
| `resources/trees` | K | `forms/tree-selects` | `docs/rust/forms/tree-selects.md` |
| `resources/global-search` | K | `resources/global-search` | `docs/rust/resources/global-search.md` |
| `resources/widgets` | K | `resources/widgets` | `docs/rust/resources/widgets.md` |
| `resources/lifecycle-hooks` | K | `resources/lifecycle-hooks` | `docs/rust/resources/lifecycle-hooks.md` |
| `resources/replacing-writes` | K | `resources/replacing-writes` | `docs/rust/resources/replacing-writes.md` |
| `resources/stale-saves` | K | `resources/stale-saves` | `docs/rust/resources/stale-saves.md` |
| `resources/soft-deletes` | K | `resources/soft-deletes` | `docs/rust/resources/soft-deletes.md` |
| `resources/exports` | K | `resources/exports` | `docs/rust/resources/exports.md` |
| `resources/imports` | K | `resources/imports` | `docs/rust/resources/imports.md` |
| `resources/lenses` | K | `resources/lenses` | `docs/rust/resources/lenses.md` |
| `resources/record-stores` | K | `resources/record-stores` | `docs/rust/resources/record-stores.md` |
| `resources/linking` | K | `resources/linking` | `docs/rust/resources/linking.md` |
| `resources/resource-attribute` | K | `resources/definition` | `docs/rust/resources/definition.md` |
| `forms/index` | S | `forms/index`, `forms/form-state` | `docs/rust/forms/index.md` |
| `forms/field-basics` | K | `forms/field-basics` | `docs/rust/forms/field-basics.md` |
| `forms/validation` | S | `forms/validation`, `forms/validation-rules` | `docs/rust/forms/validation.md` |
| `forms/conditions` | K | `forms/expressions` | `docs/rust/forms/expressions.md` |
| `forms/dependent-options` | K | `forms/dependent-options` | `docs/rust/forms/dependent-options.md` |
| `forms/live-fields` | K | `forms/live-fields` | `docs/rust/forms/live-fields.md` |
| `forms/field-authorization` | K | `forms/field-authorization` | `docs/rust/forms/field-authorization.md` |
| `forms/transforming-values` | K | `forms/transforming-values` | `docs/rust/forms/transforming-values.md` |
| `forms/extra-inputs` | K | `forms/extra-inputs` | `docs/rust/forms/extra-inputs.md` |
| `forms/drafts-and-autosave` | K | `forms/drafts-and-autosave` | `docs/rust/forms/drafts-and-autosave.md` |
| `forms/layout` | K | `layouts/compose` | `docs/rust/layouts/compose.md` |
| `forms/text-input` | K | `forms/text-input` | `docs/rust/forms/text-input.md` |
| `forms/textarea` | K | `forms/textarea` | `docs/rust/forms/textarea.md` |
| `forms/one-time-code-input` | K | `forms/one-time-code-input` | `docs/rust/forms/one-time-code-input.md` |
| `forms/select` | K | `forms/select` | `docs/rust/forms/select.md` |
| `forms/relationship-select` | K | `forms/relationship-select` | `docs/rust/forms/relationship-select.md` |
| `forms/checkbox-list` | K | `forms/checkbox-list` | `docs/rust/forms/checkbox-list.md` |
| `forms/radio` | K | `forms/radio` | `docs/rust/forms/radio.md` |
| `forms/toggle-buttons` | K | `forms/toggle-buttons` | `docs/rust/forms/toggle-buttons.md` |
| `forms/toggle` | K | `forms/toggle` | `docs/rust/forms/toggle.md` |
| `forms/checkbox` | K | `forms/checkbox` | `docs/rust/forms/checkbox.md` |
| `forms/date-time-picker` | K | `forms/date-time-picker` | `docs/rust/forms/date-time-picker.md` |
| `forms/date-range-picker` | K | `forms/date-range-picker` | `docs/rust/forms/date-range-picker.md` |
| `forms/time-picker` | K | `forms/time-picker` | `docs/rust/forms/time-picker.md` |
| `forms/color-picker` | K | `forms/color-picker` | `docs/rust/forms/color-picker.md` |
| `forms/slider` | K | `forms/slider` | `docs/rust/forms/slider.md` |
| `forms/hidden` | K | `forms/hidden` | `docs/rust/forms/hidden.md` |
| `forms/file-upload` | K | `forms/file-upload` | `docs/rust/forms/file-upload.md` |
| `forms/rich-editor` | K | `forms/rich-editor` | `docs/rust/forms/rich-editor.md` |
| `forms/markdown-editor` | K | `forms/markdown-editor` | `docs/rust/forms/markdown-editor.md` |
| `forms/code-editor` | K | `forms/code-editor` | `docs/rust/forms/code-editor.md` |
| `forms/tags-input` | K | `forms/tags-input` | `docs/rust/forms/tags-input.md` |
| `forms/key-value` | K | `forms/key-value` | `docs/rust/forms/key-value.md` |
| `forms/repeater` | K | `forms/repeater` | `docs/rust/forms/repeater.md` |
| `forms/builder` | K | `forms/builder` | `docs/rust/forms/builder.md` |
| `forms/section-and-fieldset` | K | `layouts/section-and-fieldset` | `docs/rust/layouts/section-and-fieldset.md` |
| `forms/grid-and-flex` | K | `layouts/grid-and-flex` | `docs/rust/layouts/grid-and-flex.md` |
| `forms/fused-group` | K | `layouts/fused-group` | `docs/rust/layouts/fused-group.md` |
| `forms/tabs` | K | `layouts/tabs` | `docs/rust/layouts/tabs.md` |
| `forms/wizard` | K | `layouts/wizard` | `docs/rust/layouts/wizard.md` |
| `forms/content` | K | `layouts/content` | `docs/rust/layouts/content.md` |
| `forms/form-actions` | K | `forms/form-actions` | `docs/rust/forms/form-actions.md` |
| `tables/index` | K | `tables/index` | `docs/rust/tables/index.md` |
| `tables/column-basics` | K | `tables/column-basics` | `docs/rust/tables/column-basics.md` |
| `tables/search` | K | `tables/search` | `docs/rust/tables/search.md` |
| `tables/sort` | K | `tables/sort` | `docs/rust/tables/sort.md` |
| `tables/pagination` | K | `tables/pagination` | `docs/rust/tables/pagination.md` |
| `tables/tabs` | K | `tables/tabs` | `docs/rust/tables/tabs.md` |
| `tables/grouping` | K | `tables/grouping` | `docs/rust/tables/grouping.md` |
| `tables/summaries` | K | `tables/summaries` | `docs/rust/tables/summaries.md` |
| `tables/editable-cells` | K | `tables/editable-cells` | `docs/rust/tables/editable-cells.md` |
| `tables/reordering` | K | `tables/reordering` | `docs/rust/tables/reordering.md` |
| `tables/layout` | K | `tables/layout` | `docs/rust/tables/layout.md` |
| `tables/empty-state` | K | `tables/empty-state` | `docs/rust/tables/empty-state.md` |
| `tables/saved-views` | K | `tables/saved-views` | `docs/rust/tables/saved-views.md` |
| `tables/client-side` | S | `tables/custom-data`, `tables/client-side` | `docs/rust/tables/custom-data.md` |
| `tables/large-tables` | K | `tables/large-tables` | `docs/rust/tables/large-tables.md` |
| `tables/text-column` | S | `tables/text-column`, `tables/text-formatting` | `docs/rust/tables/text-column.md` |
| `tables/relationship-columns` | K | `tables/relationship-columns` | `docs/rust/tables/relationship-columns.md` |
| `tables/icon-column` | K | `tables/icon-column` | `docs/rust/tables/icon-column.md` |
| `tables/image-column` | K | `tables/image-column` | `docs/rust/tables/image-column.md` |
| `tables/color-column` | K | `tables/color-column` | `docs/rust/tables/color-column.md` |
| `tables/toggle-column` | K | `tables/toggle-column` | `docs/rust/tables/toggle-column.md` |
| `tables/checkbox-column` | K | `tables/checkbox-column` | `docs/rust/tables/checkbox-column.md` |
| `tables/select-column` | K | `tables/select-column` | `docs/rust/tables/select-column.md` |
| `tables/text-input-column` | K | `tables/text-input-column` | `docs/rust/tables/text-input-column.md` |
| `tables/filters` | M | `tables/index` | git only |
| `tables/filter-basics` | K | `tables/filter-basics` | `docs/rust/tables/filter-basics.md` |
| `tables/filter-layout` | K | `tables/filter-layout` | `docs/rust/tables/filter-layout.md` |
| `tables/ternary-filter` | K | `tables/ternary-filter` | `docs/rust/tables/ternary-filter.md` |
| `tables/select-filter` | K | `tables/select-filter` | `docs/rust/tables/select-filter.md` |
| `tables/date-filter` | K | `tables/date-filter` | `docs/rust/tables/date-filter.md` |
| `tables/trashed-filter` | K | `tables/trashed-filter` | `docs/rust/tables/trashed-filter.md` |
| `tables/query-filter` | K | `tables/query-filter` | `docs/rust/tables/query-filter.md` |
| `tables/query-builder` | K | `tables/query-builder` | `docs/rust/tables/query-builder.md` |
| `infolists/index` | K | `infolists/index` | `docs/rust/infolists/index.md` |
| `infolists/entry-basics` | K | `infolists/entry-basics` | `docs/rust/infolists/entry-basics.md` |
| `infolists/text-entry` | K | `infolists/text-entry` | `docs/rust/infolists/text-entry.md` |
| `infolists/icon-entry` | K | `infolists/icon-entry` | `docs/rust/infolists/icon-entry.md` |
| `infolists/image-entry` | K | `infolists/image-entry` | `docs/rust/infolists/image-entry.md` |
| `infolists/color-entry` | K | `infolists/color-entry` | `docs/rust/infolists/color-entry.md` |
| `infolists/code-entry` | K | `infolists/code-entry` | `docs/rust/infolists/code-entry.md` |
| `infolists/key-value-entry` | K | `infolists/key-value-entry` | `docs/rust/infolists/key-value-entry.md` |
| `infolists/repeatable-entry` | K | `infolists/repeatable-entry` | `docs/rust/infolists/repeatable-entry.md` |
| `actions/index` | K | `actions/index` | `docs/rust/actions/index.md` |
| `actions/write-an-action` | K | `actions/write-an-action` | `docs/rust/actions/write-an-action.md` |
| `actions/placing-actions` | K | `actions/placing-actions` | `docs/rust/actions/placing-actions.md` |
| `actions/modals` | K | `actions/modals` | `docs/rust/actions/modals.md` |
| `actions/confirmation` | K | `actions/confirmation` | `docs/rust/actions/confirmation.md` |
| `actions/results` | K | `actions/results` | `docs/rust/actions/results.md` |
| `actions/optimistic` | K | `actions/optimistic` | `docs/rust/actions/optimistic.md` |
| `actions/bulk-actions` | K | `actions/bulk-actions` | `docs/rust/actions/bulk-actions.md` |
| `actions/queued-actions` | K | `actions/queued-actions` | `docs/rust/actions/queued-actions.md` |
| `actions/undo` | K | `actions/undo` | `docs/rust/actions/undo.md` |
| `actions/url-actions` | K | `actions/url-actions` | `docs/rust/actions/url-actions.md` |
| `actions/linking` | M | `resources/linking` | git only |
| `actions/rate-limits` | K | `actions/rate-limits` | `docs/rust/actions/rate-limits.md` |
| `actions/key-bindings` | K | `actions/key-bindings` | `docs/rust/actions/key-bindings.md` |
| `actions/built-in-actions` | K | `actions/built-in-actions` | `docs/rust/actions/built-in-actions.md` |
| `actions/reference` | K | `actions/reference` | `docs/rust/actions/reference.md` |
| `dashboards-and-widgets/index` | K | `widgets/index` | `docs/rust/widgets/index.md` |
| `dashboards-and-widgets/dashboards` | K | `widgets/dashboards` | `docs/rust/widgets/dashboards.md` |
| `dashboards-and-widgets/write-a-widget` | K | `widgets/write-a-widget` | `docs/rust/widgets/write-a-widget.md` |
| `dashboards-and-widgets/stats` | K | `widgets/stats` | `docs/rust/widgets/stats.md` |
| `dashboards-and-widgets/charts` | K | `widgets/charts` | `docs/rust/widgets/charts.md` |
| `dashboards-and-widgets/table-widgets` | K | `widgets/table-widgets` | `docs/rust/widgets/table-widgets.md` |
| `notifications/toasts` | S | `notifications/toasts`, `notifications/reference` | `docs/rust/notifications/toasts.md` |
| `notifications/database` | K | `notifications/database` | `docs/rust/notifications/database.md` |
| `notifications/broadcast` | K | `notifications/broadcast` | `docs/rust/notifications/broadcast.md` |
| `panels/index` | S | `panels/index`, `panels/configuration` | `docs/rust/panels/index.md` |
| `panels/schema-pages` | K | `pages/schema-pages` | `docs/rust/pages/schema-pages.md` |
| `panels/custom-pages` | S | `pages/custom-pages`, `shared/custom-pages` | `docs/rust/pages/custom-pages.md` |
| `panels/navigation` | K | `panels/navigation` | `docs/rust/panels/navigation.md` |
| `panels/clusters` | K | `panels/clusters` | `docs/rust/panels/clusters.md` |
| `panels/user-menu` | K | `panels/user-menu` | `docs/rust/panels/user-menu.md` |
| `panels/branding` | K | `panels/branding` | `docs/rust/panels/branding.md` |
| `panels/colors` | K | `panels/colors` | `docs/rust/panels/colors.md` |
| `panels/icons` | K | `panels/icons` | `docs/rust/panels/icons.md` |
| `panels/layout` | K | `panels/layout` | `docs/rust/panels/layout.md` |
| `panels/command-palette` | K | `panels/command-palette` | `docs/rust/panels/command-palette.md` |
| `panels/errors-and-breadcrumbs` | S | `panels/errors`, `panels/breadcrumbs` | `docs/rust/panels/errors.md` |
| `panels/languages` | K | `panels/languages` | `docs/rust/panels/languages.md` |
| `panels/time-zones` | K | `panels/time-zones` | `docs/rust/panels/time-zones.md` |
| `panels/accessibility` | S | `shared/accessibility`, `shared/frontend-conformance`, `forms/field-basics`, `tables/image-column`, `infolists/image-entry` | git only |
| `panels/middleware` | S | `panels/middleware`, `panels/configuration`, `deployment/files` | `docs/rust/panels/middleware.md` |
| `panels/multiple-panels` | K | `panels/multiple-panels` | `docs/rust/panels/multiple-panels.md` |
| `panels/tenancy` | S | `tenancy/index`, `tenancy/set-up`, `tenancy/ownership` | `docs/rust/tenancy/index.md` |
| `panels/tenant-pages` | K | `tenancy/tenant-pages` | `docs/rust/tenancy/tenant-pages.md` |
| `panels/tenant-domains` | S | `tenancy/domains`, `tenancy/ownership` | `docs/rust/tenancy/domains.md` |
| `panels/tenant-billing` | K | `tenancy/billing` | `docs/rust/tenancy/billing.md` |
| `users-and-access/index` | K | `users-and-access/index` | `docs/rust/users-and-access/index.md` |
| `users-and-access/panel-access` | K | `users-and-access/panel-access` | `docs/rust/users-and-access/panel-access.md` |
| `users-and-access/auth-pages` | S | `users-and-access/login`, `users-and-access/password-reset`, `users-and-access/email-verification` | `docs/rust/users-and-access/login.md` |
| `users-and-access/custom-login` | K | `users-and-access/customize-auth-pages` | `docs/rust/users-and-access/customize-auth-pages.md` |
| `users-and-access/registration` | K | `users-and-access/registration` | `docs/rust/users-and-access/registration.md` |
| `users-and-access/profile` | K | `users-and-access/profile` | `docs/rust/users-and-access/profile.md` |
| `users-and-access/email-change` | K | `users-and-access/email-change` | `docs/rust/users-and-access/email-change.md` |
| `users-and-access/social-login` | K | `users-and-access/social-login` | `docs/rust/users-and-access/social-login.md` |
| `users-and-access/mfa` | K | `users-and-access/mfa` | `docs/rust/users-and-access/mfa.md` |
| `users-and-access/password-confirmation` | K | `users-and-access/password-confirmation` | `docs/rust/users-and-access/password-confirmation.md` |
| `users-and-access/impersonation` | K | `users-and-access/impersonation` | `docs/rust/users-and-access/impersonation.md` |
| `users-and-access/guest-access` | K | `users-and-access/guest-access` | `docs/rust/users-and-access/guest-access.md` |
| `users-and-access/policies` | K | `users-and-access/policies` | `docs/rust/users-and-access/policies.md` |
| `realtime-and-collaboration/index` | K | `realtime/index` | `docs/rust/realtime/index.md` |
| `realtime-and-collaboration/set-up` | K | `realtime/set-up` | `docs/rust/realtime/set-up.md` |
| `realtime-and-collaboration/live-data` | K | `realtime/live-data` | `docs/rust/realtime/live-data.md` |
| `realtime-and-collaboration/presence` | K | `realtime/presence` | `docs/rust/realtime/presence.md` |
| `realtime-and-collaboration/collaborative-editing` | K | `realtime/collaborative-editing` | `docs/rust/realtime/collaborative-editing.md` |
| `realtime-and-collaboration/discussions` | K | `realtime/discussions` | `docs/rust/realtime/discussions.md` |
| `realtime-and-collaboration/activity-log` | K | `resources/activity-log` | `docs/rust/resources/activity-log.md` |
| `ai-and-apis/index` | K | `integrations/index` | `docs/rust/integrations/index.md` |
| `ai-and-apis/access` | K | `integrations/access` | `docs/rust/integrations/access.md` |
| `ai-and-apis/oauth` | K | `integrations/oauth` | `docs/rust/integrations/oauth.md` |
| `ai-and-apis/enterprise` | K | `integrations/enterprise` | `docs/rust/integrations/enterprise.md` |
| `ai-and-apis/mcp-server` | K | `integrations/mcp-server` | `docs/rust/integrations/mcp-server.md` |
| `ai-and-apis/connect-clients` | SH | `shared/connect-clients` | `docs/shared/connect-clients.md` |
| `ai-and-apis/mcp-tools` | S | `shared/mcp-tools`, `testing/mcp` | git only |
| `ai-and-apis/assistant` | K | `integrations/assistant` | `docs/rust/integrations/assistant.md` |
| `ai-and-apis/http-api` | K | `integrations/http-api` | `docs/rust/integrations/http-api.md` |
| `ai-and-apis/http-api-reference` | SH | `shared/http-api` | `docs/shared/http-api.md` |
| `extending/index` | K | `extending/index` | `docs/rust/extending/index.md` |
| `extending/custom-components` | S | `extending/custom-components`, `shared/custom-components` | `docs/rust/extending/custom-components.md` |
| `extending/custom-elements` | S | `extending/custom-elements`, `shared/custom-elements` | `docs/rust/extending/custom-elements.md` |
| `extending/element-contract` | S | `shared/element-contract`, `extending/custom-elements` | `docs/shared/element-contract.md` |
| `extending/render-hooks` | K | `extending/render-hooks` | `docs/rust/extending/render-hooks.md` |
| `extending/render-hook-places` | S | `shared/render-hook-places`, `extending/render-hooks` | git only |
| `extending/asset-modules` | S | `extending/asset-modules`, `shared/asset-module-contract` | `docs/rust/extending/asset-modules.md` |
| `extending/themes` | S | `extending/themes`, `shared/themes`, `shared/design-tokens` | `docs/rust/extending/themes.md` |
| `extending/css-hooks` | SH | `shared/css-hooks` | `docs/shared/css-hooks.md` |
| `extending/build-a-plugin` | S | `plugins/build`, `shared/custom-components` | `docs/rust/plugins/build.md` |
| `extending/publish-a-plugin` | K | `plugins/publish` | `docs/rust/plugins/publish.md` |
| `extending/plugin-reference` | K | `plugins/reference` | `docs/rust/plugins/reference.md` |
| `extending/renderers` | M | `concepts/schema-and-renderers` | git only |
| `extending/write-a-renderer` | S | `shared/write-a-renderer`, `extending/renderer-integration`, `shared/frontend-conformance` | `docs/rust/extending/renderer-integration.md` |
| `extending/renderer-contract` | S | `shared/renderer-contract`, `extending/renderer-integration`, `shared/frontend-conformance` | git only |
| `extending/generators` | K | `extending/generators` | `docs/rust/extending/generators.md` |
| `testing/index` | K | `testing/index` | `docs/rust/testing/index.md` |
| `testing/set-up` | K | `testing/set-up` | `docs/rust/testing/set-up.md` |
| `testing/smoke-tests` | K | `testing/smoke-tests` | `docs/rust/testing/smoke-tests.md` |
| `testing/resources` | K | `testing/resources` | `docs/rust/testing/resources.md` |
| `testing/forms` | K | `testing/forms` | `docs/rust/testing/forms.md` |
| `testing/tables` | K | `testing/tables` | `docs/rust/testing/tables.md` |
| `testing/actions` | K | `testing/actions` | `docs/rust/testing/actions.md` |
| `testing/authorization` | K | `testing/authorization` | `docs/rust/testing/authorization.md` |
| `testing/pages-and-widgets` | K | `testing/pages-and-widgets` | `docs/rust/testing/pages-and-widgets.md` |
| `testing/events-and-notifications` | K | `testing/events-and-notifications` | `docs/rust/testing/events-and-notifications.md` |
| `testing/accounts` | K | `testing/accounts` | `docs/rust/testing/accounts.md` |
| `testing/exports-and-imports` | K | `testing/exports-and-imports` | `docs/rust/testing/exports-and-imports.md` |
| `testing/extensions` | S | `testing/extensions`, `shared/frontend-conformance` | `docs/rust/testing/extensions.md` |
| `testing/tenancy` | K | `testing/tenancy` | `docs/rust/testing/tenancy.md` |
| `testing/ai-and-api` | S | `testing/mcp`, `testing/http-api`, `testing/assistant` | `docs/rust/testing/mcp.md` |
| `testing/browser-tests` | K | `testing/browser-tests` | `docs/rust/testing/browser-tests.md` |
| `testing/reference` | K | `testing/reference` | `docs/rust/testing/reference.md` |
| `production/deployment` | K | `deployment/deployment` | `docs/rust/deployment/deployment.md` |
| `production/checklist` | K | `deployment/checklist` | `docs/rust/deployment/checklist.md` |
| `production/doctor` | K | `deployment/doctor` | `docs/rust/deployment/doctor.md` |
| `production/workers` | K | `deployment/workers` | `docs/rust/deployment/workers.md` |
| `production/files` | K | `deployment/files` | `docs/rust/deployment/files.md` |
| `production/realtime` | K | `deployment/realtime` | `docs/rust/deployment/realtime.md` |
| `production/databases` | K | `reference/databases` | `docs/rust/reference/databases.md` |
| `production/performance` | K | `deployment/performance` | `docs/rust/deployment/performance.md` |
| `production/observability` | K | `deployment/observability` | `docs/rust/deployment/observability.md` |
| `production/security` | K | `concepts/security` | `docs/rust/concepts/security.md` |
| `production/csp` | K | `deployment/csp` | `docs/rust/deployment/csp.md` |
| `reference/index` | K | `reference/index` | `docs/rust/reference/index.md` |
| `reference/rust-api` | K | `reference/server-api` | `docs/rust/reference/server-api.md` |
| `reference/commands` | K | `reference/commands` | `docs/rust/reference/commands.md` |
| `reference/configuration` | K | `reference/configuration` | `docs/rust/reference/configuration.md` |
| `reference/cargo-features` | K | `reference/optional-features` | `docs/rust/reference/optional-features.md` |
| `reference/boot-errors` | S | `reference/boot-errors`, `reference/boot-configuration`, `reference/boot-resources`, `reference/boot-forms`, `reference/boot-tables`, `reference/boot-actions`, `reference/compile-errors` | `docs/rust/reference/boot-errors.md` |
| `reference/events` | K | `reference/events` | `docs/rust/reference/events.md` |
| `reference/routes` | S | `reference/routes`, `shared/routes` | `docs/rust/reference/routes.md` |
| `reference/schema` | S | `shared/schema`, `shared/pages`, `shared/records`, `shared/query`, `shared/flash-and-errors`, `shared/uploads`, `shared/broadcasts`, `shared/expressions`, `shared/catalog`, `shared/icons`, `reference/server-api` | `docs/shared/schema.md` |
| `reference/javascript` | S | `shared/javascript-core`, `shared/javascript-react` | `docs/shared/javascript-core.md` |
| `reference/translation-keys` | S | `shared/catalog`, `panels/languages` | git only |
| `reference/keyboard-shortcuts` | S | `shared/keyboard-shortcuts`, `actions/key-bindings` | `docs/shared/keyboard-shortcuts.md` |
| `reference/glossary` | SH | `shared/glossary` | `docs/shared/glossary.md` |
| `reference/filament-map` | K | `reference/filament-map` | `docs/rust/reference/filament-map.md` |
| `project/upgrade/index` | K | `upgrade/index` | `docs/rust/upgrade/index.md` |
| `project/upgrade/0-3` | K | `upgrade/0-3` | `docs/rust/upgrade/0-3.md` |
| `project/upgrade/0-2` | K | `upgrade/0-2` | `docs/rust/upgrade/0-2.md` |
| `project/versions` | S | `getting-started/compatibility`, `shared/support-policy`, `reference/databases`, `shared/contributing` | `docs/rust/getting-started/compatibility.md` |
| `project/changelog` | SH | `shared/changelog` | `docs/shared/changelog.md` |
| `project/alternatives` | K | `getting-started/alternatives` | `docs/rust/getting-started/alternatives.md` |
| `project/contributing` | S | `reference/contributing`, `shared/contributing` | `docs/rust/reference/contributing.md` |
| `project/security-policy` | SH | `shared/security-policy` | `docs/shared/security-policy.md` |
