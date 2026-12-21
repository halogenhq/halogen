# Halogen documentation outline

Use this outline to decide where a subject belongs. The bands and sections follow `docs/rust/meta.json`. Each table follows its folder's `meta.json`, which also sets the sidebar groups. A slug names a Markdown file: `docs/<section>/<page>.md` for a section written once for every language, such as `widgets`, and `docs/rust/<section>/<page>.md` with its Go page for the others. Read its front matter for the title and page type. Each section opens with `index`.

Rust covers the full outline. Go keeps the same slugs, titles, types and ordered H2 and H3 anchors for the pages it can verify. A blank Go cell means both languages teach the same procedure with their own APIs. A † keeps the headings but gives Go its own steps. `Rust only` marks a historic upgrade guide, which Go doesn't have. `docs/go/known-missing.json` lists every other missing counterpart. Shared has one copy for both sidebars.

D60 includes AI access and OAuth, the MCP server, the assistant and the HTTP API in v1 for Rust and Go. Rust covers them in P54, P55, P56 and P59 respectively. P70 brings Go access and the server interfaces in G12 and the assistant in G13. Keep headings for a feature awaiting Go support on its own pages so readers can switch languages on the common pages.

See [the writing guide](SKILL.md) for page templates and checks and [Shop](shop.md) for samples. Keep each page in exactly one row.

## Start

### Getting started · `getting-started`

Help a developer choose Halogen, install it and get one resource working. Leave the full store workflow to the tutorial.

| Page | Go | Purpose |
|---|---|---|
| `index` |  | Choose a reading path from a screenshot of Shop and a description of the languages' pages and Shared. |
| `alternatives` |  | Compare Halogen with Filament 6 and other admin frameworks using sourced trade-offs. |
| `compatibility` | † | Check language, framework, database, browser and OS requirements and version support. |
| `installation` | † | Install Halogen and a renderer, choose a driver, create a user and sign in. |
| `development` | † | Run the app locally, inspect boot checks and logs, rebuild changed assets and reset test data. |
| `quickstart` | † | Build a Products resource with a form, table, policy and smoke test in 15 minutes. |
| `new-to-laravel` | † | Find the framework guides for models, policies, providers, Inertia and queues. |
| `coming-from-filament` |  | Relate Filament concepts to typed declarations, access checks and Inertia. Link the full name map. |
| `coding-agents` | † | Install the agent skill, register the development server and let an agent read the docs and the panels. |
| `example-apps` | † | Run Shop and The Forge and compare the finished store with the tutorial result. |

### Tutorial · `tutorial`

Build a store from a fresh application through deployment. Each chapter produces a result you can see or test. The tests cover only the workflow the chapters build.

| Page | Go | Purpose |
|---|---|---|
| `index` | † | Show the finished panel, prerequisites and chapter sequence. |
| `set-up` | † | Install the panel, define the team and sign in to an empty dashboard. |
| `products` | † | Create the catalog tables, product form, searchable list and category picker. |
| `roles` | † | Give admins catalog writes and check what staff see when denied. |
| `customers` | † | Connect customers to orders and display order counts. |
| `orders` | † | Build an orders list with customer details, items, products and status tabs. |
| `actions` | † | Authorize shipping for one order or a selection and show the optimistic result and toast. |
| `view-page` | † | Read an order and its items together on a View page. |
| `dashboard` | † | Compare store totals and chart weekly revenue and order status. |
| `tests` | † | Check boot, smoke cases by role, shipping and a schema snapshot. |
| `ship` | † | Run the doctor, build the binary, configure production and start the worker. |

### Concepts · `concepts`

Explain which guarantees a panel provides and where they apply. Link to the relevant task for implementation steps.

| Page | Go | Purpose |
|---|---|---|
| `index` |  | Introduce the panel, its parts and the renderer. |
| `request-lifecycle` |  | Trace one visit from middleware and policies to Inertia props and the rendered page. |
| `schema-and-renderers` | † | Explain what enters the schema, what stays on the server and when frontend work is needed. |
| `type-safety` | † | Distinguish compiler, boot and request checks using actual errors. |
| `authorization` |  | Explain scoped reads, write policies, field access and denial behaviour. |
| `writes` |  | Trace validation, hooks, transactions, events, conflict checks and activity history. |
| `three-doors` |  | Show how the browser, MCP and HTTP API share handlers, policies and validation. |
| `performance` |  | Connect request work, counts and partial reloads to measured budgets and benchmarks. |
| `security` |  | Separate panel protections from application responsibilities. |

## Build

### Panels · `panels`

Register the panel and shape the shell around its pages. Use the configuration reference for defaults and the guides for individual tasks.

| Page | Go | Purpose |
|---|---|---|
| `index` | † | Locate the panel's registration, path, middleware and page kinds. |
| `middleware` | † | Add middleware to the panel's own stack. |
| `multiple-panels` | † | Give panels distinct identities and domains and link between them. |
| `navigation` |  | Arrange groups, order, badges, child items and per-user navigation. |
| `clusters` |  | Group resources, pages and dashboards under one URL prefix and navigation item. |
| `user-menu` |  | Choose and order profile links and actions. |
| `branding` |  | Set the name, logos, fonts, density, light and dark appearance and the environment badge. |
| `layout` |  | Control content width, sidebar behaviour and first paint. |
| `command-palette` |  | Choose palette entries and manage shortcut behaviour. |
| `errors` |  | Explain what users see after page, visit and network failures. |
| `breadcrumbs` |  | Adjust the trail each page displays. |
| `languages` |  | Supply locale catalogs, override strings and check translations at boot. |
| `time-zones` |  | Choose panel and user time zones and format local dates and numbers. |
| `configuration` | † | Look up panel options, defaults and the guides that use them. |
| `colors` |  | Choose semantic colours, register shades and check contrast. |
| `icons` |  | Select icon sets, aliases and custom icons. |

### Resources · `resources`

Build a record workflow around a model or record store. Keep the declaration reference together across languages, including Rust's macro and traits and Go's interfaces.

| Page | Go | Purpose |
|---|---|---|
| `index` |  | Identify the model, generated pages, form, table and infolist. |
| `create-a-resource` | † | Generate or declare a resource and register it on a panel. |
| `list-page` |  | Configure the list heading, actions, widgets, tabs and empty state. |
| `create-page` |  | Set Create page width, actions, redirects and repeat creation. |
| `edit-page` |  | Set Edit page width, redirects, locking and section saves. |
| `view-page` |  | Choose a read-only form or infolist and configure header actions and sub-navigation. |
| `authorization` |  | Map resource operations to policy methods and denial outcomes. |
| `scoping` |  | Apply a user's scope to reads, searches and exports. |
| `labels-and-urls` |  | Set labels, slugs, navigation and paths. |
| `simple-resources` |  | Create and edit in list modals. |
| `relation-managers` |  | Manage related records with actions, sections, tabs and badges. |
| `record-pages` |  | Add record-specific pages, forms, uploads and navigation. |
| `nested-resources` |  | Nest a resource under its parent and build its URLs. |
| `global-search` |  | Choose searchable attributes, result details and limits. |
| `widgets` |  | Place header and footer widgets on List, Edit and View. |
| `lifecycle-hooks` |  | Adjust input and run work around a save. |
| `replacing-writes` |  | Replace one write while preserving authorization, validation and logging. |
| `stale-saves` |  | Handle version conflicts during saves and autosaves. |
| `soft-deletes` |  | Filter the trash, restore records and delete permanently. |
| `exports` |  | Choose export columns, formats, queueing and access. |
| `imports` |  | Map headers, validate rows and resume interrupted imports. |
| `lenses` |  | Give a resource an alternate query and table with its own URL. |
| `record-stores` | † | Declare a record store's capabilities, version tokens and boot requirements. |
| `linking` |  | Build typed page URLs and links that open action modals. |
| `activity-log` |  | Read actor, origin and changes on a timeline or Activity page. |
| `definition` | † | Look up declaration options, defaults and capability requirements. |

### Pages · `pages`

Choose a page for a task outside the standard resource workflow. Keep dashboard and record page procedures in their own sections.

| Page | Go | Purpose |
|---|---|---|
| `index` |  | Compare schema pages, custom pages, dashboards and record pages. |
| `schema-pages` | † | Compose fields, tables and widgets and authorize typed submissions. |
| `custom-pages` | † | Declare custom page props, handler, registration and header actions. Link the browser guide. |

### Forms · `forms`

Follow input through the form and look up each field's own options. Keep common options on the basics page and the date-only variant with the date and time picker.

| Page | Go | Purpose |
|---|---|---|
| `index` |  | Bind fields to columns in resources, modals, pages and dashboard filters. |
| `form-state` |  | Trace defaults, hydration, live changes, transformation, validation and saving. |
| `validation` |  | Choose rules, return messages and validate while the user types. |
| `expressions` |  | Read other values, vary fields by operation and control hidden state. |
| `dependent-options` |  | Load choices based on another field. |
| `live-fields` |  | Update the form from the server as input changes. |
| `field-authorization` |  | Decide who can read or write a field. |
| `transforming-values` |  | Derive and format values on load and before save. |
| `extra-inputs` | † | Collect typed input outside stored columns for confirmations, actions and pages. |
| `drafts-and-autosave` |  | Recover drafts and handle autosave conflicts. |
| `tree-selects` |  | Pick parents and related records in a tree while keeping the list flat. |
| `translatable-fields` |  | Keep a text field's value in each content locale, show it in lists and on the View page, and list what has no translation. |
| `field-basics` |  | Look up labels, hints, states, spans, adjacent actions and accessibility requirements. |
| `validation-rules` |  | Find each validation rule's name, arguments and message. |
| `form-actions` |  | Place actions in the form and choose client behaviour. |
| `text-input` |  | Collect a single line, including email, passwords, numbers, masks and affixes. |
| `textarea` |  | Collect multiline text and control its height. |
| `one-time-code-input` |  | Collect a fixed number of digits and submit on completion. |
| `select` |  | Offer static or enum choices with search and multiple selection. |
| `relationship-select` |  | Choose related records, edit options in place and use a tree. |
| `morph-to-select` |  | Choose the type of a polymorphic relation's record, then the record. |
| `checkbox-list` |  | Collect several choices, including many-to-many relationships. |
| `radio` |  | Choose one visible option from a group. |
| `toggle-buttons` |  | Display choices as buttons with labels, icons and colours. |
| `toggle` |  | Switch a boolean setting. |
| `checkbox` |  | Collect a checked or unchecked value. |
| `date-time-picker` |  | Choose a date with or without a time. |
| `date-range-picker` |  | Collect a start and end date. |
| `time-picker` |  | Collect a time of day. |
| `color-picker` |  | Choose a colour value. |
| `slider` |  | Set a number or range within bounds. |
| `hidden` |  | Distinguish browser-carried values from server assignments on creation. |
| `file-upload` |  | Choose storage, per-file rules, image editing and retention. |
| `rich-editor` |  | Configure rich content, toolbar, mentions, merge tags, blocks and rendering. |
| `markdown-editor` |  | Edit Markdown and configure the toolbar. |
| `code-editor` |  | Edit source or JSON with syntax highlighting. |
| `tags-input` |  | Enter and manage a list of tags. |
| `key-value` |  | Edit a map of keys and values. |
| `repeater` |  | Edit and order repeated values or related records in cards or rows. |
| `builder` |  | Build a JSON list of typed blocks with separate forms. |

### Layout components · `layouts`

Arrange fields, entries and surrounding content. Use the same layout vocabulary for forms, infolists, filters and schema pages.

| Page | Go | Purpose |
|---|---|---|
| `index` |  | Choose a layout for the available container width. |
| `compose` |  | Combine sections, grids and tabs within a form. |
| `section-and-fieldset` |  | Group fields, collapse sections and save one section. |
| `grid-and-flex` |  | Change columns and flexible groups at container sizes. |
| `fused-group` |  | Join related inputs into one visual control. |
| `tabs` |  | Name tabs, show badges and keep selection in the URL. |
| `wizard` |  | Validate one step at a time and control which steps can be skipped. |
| `content` |  | Place text, icons, images and lists among inputs. |

### Tables · `tables`

Shape a scoped list and its controls. Look up columns and filters separately. Keep the full text column option index on its component page.

| Page | Go | Purpose |
|---|---|---|
| `index` |  | Trace scoped records through search, sort, filters and pagination to the URL. |
| `search` |  | Choose global and per-column search modes and coverage. |
| `sort` |  | Set default and multi-column order, null placement and custom sorting. |
| `pagination` |  | Choose page, simple, cursor or infinite pagination and control counts. |
| `tabs` |  | Define tab queries, defaults and badge counts. |
| `grouping` |  | Group records, collapse groups and keep the grouping in the URL. |
| `summaries` |  | Calculate sums, averages and counts per group and page. |
| `editable-cells` |  | Validate, authorize and undo edits in the list. |
| `reordering` |  | Persist a dragged row's position. |
| `layout` |  | Arrange stacked and grid rows, responsive columns, density and column controls. |
| `empty-state` |  | Distinguish an empty list from an unmatched search and offer useful actions. |
| `saved-views` |  | Save personal and team views and choose defaults. |
| `custom-data` | † | Supply a typed row and table source independent of a model. |
| `client-side` |  | Load records once and search, sort and page in the browser. |
| `large-tables` |  | Choose indexes, count strategy, keyset paging and search at scale. |
| `filter-layout` |  | Place filters across screen sizes and defer application. |
| `column-basics` |  | Look up labels, search, sorting, visibility, widths, tooltips and links. |
| `text-column` |  | Find every text column option and its formatting reference. |
| `text-formatting` |  | Format dates, numbers, money, lists, Markdown and HTML. |
| `relationship-columns` |  | Show related attributes, counts, aggregates and computed values. |
| `icon-column` |  | Map values, lists and existence checks to icons, and draw images, colors, progress bars and sparklines. |
| `progress-column` |  | Show a number as a bar toward a maximum. |
| `image-column` |  | Show images in a cell. |
| `color-column` |  | Display colour values as swatches. |
| `toggle-column` |  | Change a boolean with a switch in a row. |
| `checkbox-column` |  | Edit a boolean with a checkbox in a row. |
| `select-column` |  | Choose a row value from a list. |
| `text-input-column` |  | Edit text and numeric values in a cell. |
| `filter-basics` |  | Define filter defaults, indicators and common options. |
| `ternary-filter` |  | Distinguish either boolean value from an unrestricted query. |
| `select-filter` |  | Filter by selected values, enum cases or related records. |
| `date-filter` |  | Limit records by date. |
| `trashed-filter` |  | Include or isolate soft-deleted records. |
| `query-filter` |  | Apply a named query with a typed form. |
| `query-builder` |  | Combine typed column conditions within query limits. |

### Infolists · `infolists`

Present the values a user may read. Link to Layout components for arrangement and Resources for the surrounding View page.

| Page | Go | Purpose |
|---|---|---|
| `index` |  | Place entries on View pages, in modals and among form fields. |
| `entry-basics` |  | Look up shared entry labels, state and display options. |
| `text-entry` |  | Display and format text from a record, relation or supplied state. |
| `icon-entry` |  | Represent values with icons. |
| `progress-entry` |  | Show a number as a bar toward a maximum. |
| `image-entry` |  | Display stored images. |
| `color-entry` |  | Show colour values. |
| `code-entry` |  | Highlight source or structured text. |
| `key-value-entry` |  | Read a map of keys and values. |
| `repeatable-entry` |  | Repeat entries for items or related records. |

### Actions · `actions`

Define an operation, authorize it, collect input and report the result. Keep delivery options in Notifications.

| Page | Go | Purpose |
|---|---|---|
| `index` |  | Choose an action kind and identify what it runs against. |
| `write-an-action` | † | Generate an action, implement its handler and register it. |
| `placing-actions` |  | Place triggers on rows, headers, groups, pages, relation managers and menus. |
| `modals` |  | Open a record modal with input, uploads, steps and footer actions. |
| `confirmation` |  | Ask for confirmation or a password and handle denial. |
| `results` |  | Return a notification, redirect, download or partial result. |
| `optimistic` |  | Show a pending row patch and reconcile the saved result. |
| `bulk-actions` |  | Handle selections, exclusions and per-record or all-or-nothing outcomes. |
| `queued-actions` |  | Queue work and expose progress, cancellation and time limits. |
| `undo` |  | Reverse a completed operation with an undo action. |
| `url-actions` |  | Use a URL as the destination of a trigger. |
| `rate-limits` |  | Choose a window, count attempts and explain refusal. |
| `key-bindings` |  | Assign shortcuts and diagnose conflicts at boot. |
| `built-in-actions` |  | Find each built-in action's placement, policy and write customization. |
| `reference` | † | Look up action declarations, input and return types. |

### Dashboards and widgets · `widgets`

Combine data under the user's scope and present it on dashboards or resource pages.

| Page | Go | Purpose |
|---|---|---|
| `index` |  | Choose widgets and when they load. |
| `dashboards` |  | Configure the home dashboard, additional dashboards, clusters and filters. |
| `write-a-widget` | † | Generate a widget and control placement and loading. |
| `stats` |  | Show totals with descriptions, comparisons, trends and links. |
| `charts` |  | Chart trends and partitions and let users filter the result. |
| `table-widgets` |  | Give a dashboard table its query, columns, actions and pagination. |

### Notifications · `notifications`

Choose how a message reaches a user. Keep the content options in one reference across delivery methods.

| Page | Go | Purpose |
|---|---|---|
| `index` |  | Compare a toast, a stored notification and a live update. |
| `toasts` |  | Flash a toast from a handler and choose its position. |
| `database` |  | Send, read and prune notifications behind the bell. |
| `broadcast` |  | Broadcast a message to open pages. |
| `reference` |  | Set title, body, icon, colour, duration and actions. |

## Connect people and clients

### Users and access · `users-and-access`

Control who can enter the panel and what team members can do with their accounts. Keep client grants in APIs and AI.

| Page | Go | Purpose |
|---|---|---|
| `index` |  | Connect the user model, session guard, panel rule and account pages. |
| `panel-access` |  | Choose an admission rule and understand the doctor's development-access warning. |
| `login` |  | Configure login, throttling, remembered sessions and redirects. |
| `password-reset` |  | Set up reset mail, expiry and throttling. |
| `email-verification` |  | Require a verified address and handle resends. |
| `customize-auth-pages` | † | Arrange account fields or provide an application login page. |
| `registration` |  | Decide who can register and collect their details. |
| `profile` |  | Edit profile details, passwords and second factors. |
| `email-change` |  | Verify a replacement address before using it. |
| `social-login` |  | Sign in through a provider and link accounts. |
| `mfa` |  | Offer second factors, recovery codes and role-based enforcement. |
| `password-confirmation` |  | Require another password check for a sensitive operation. |
| `impersonation` |  | Authorize impersonation and track the banner and events. |
| `guest-access` |  | Allow public lists and View pages through guest-aware policies. |
| `policies` |  | Find each policy method, its arguments and the point where the panel calls it. |

### Tenancy · `tenancy`

Identify the tenant for a request and keep records within its scope. Treat domain routing and record ownership separately.

| Page | Go | Purpose |
|---|---|---|
| `index` |  | Trace tenant selection, scope and boot checks. |
| `set-up` | † | Define membership, tenant paths and defaults for users with or without a tenant. |
| `ownership` | † | Model direct and pivot ownership, scoped uniqueness and queued work. |
| `tenant-pages` |  | Add registration, profile, switcher and tenant menu options. |
| `domains` | † | Resolve tenant domains, allowed hosts and absolute URLs. |
| `billing` | † | Connect a billing provider and check subscriptions. |

### Realtime and collaboration · `realtime`

Keep open pages current and coordinate people working on the same record. Account for each viewer's scope.

| Page | Go | Purpose |
|---|---|---|
| `index` |  | Identify updates that need broadcasting and explain scoped refreshes. |
| `set-up` | † | Configure the broadcaster, channels and client. |
| `live-data` |  | Refresh lists, widgets and badges with polling as a fallback. |
| `presence` |  | Show who is present and keep record forms current. |
| `collaborative-editing` |  | Share draft changes and carets and save through the normal update path. |
| `discussions` |  | Authorize threads, replies, mentions and notifications. |

### APIs and AI · `integrations`

Expose panel operations to clients and the assistant. Keep server configuration here, client protocols in Shared and each integration's test helpers in Testing.

| Page | Go | Purpose |
|---|---|---|
| `index` |  | Trace resource exposure, grants, policy checks, confirmation and origin logging. |
| `access` | † | Issue and revoke scoped tokens, manage profile access and track client events. |
| `oauth` | † | Configure the authorization server, client metadata, consent and PKCE. |
| `enterprise` | † | Delegate managed access to an enterprise identity provider. |
| `resource-access` |  | Declare in one `fn ai` what the assistant and MCP clients read, write and run, and keep fields from both. |
| `mcp-server` |  | Enable MCP tools, confirm runs and handle tasks and limits. |
| `http-api` |  | Expose resources and API-only panels, set preconditions and publish OpenAPI. |
| `assistant` | † | Configure the assistant's provider, context, approvals and budgets. |
| `screens` |  | Keep, share, pin and copy the assistant's screens, offer widgets, and read what each viewer sees and the limits. |
| `providers` |  | Name the assistant's provider, its model and key, a compatible endpoint, a provider per user, or one of your own. |

## Extend

### Extending Halogen · `extending`

Connect server declarations to custom UI. Link each extension to its browser implementation or contract in Shared.

| Page | Go | Purpose |
|---|---|---|
| `index` |  | Select a component, element, hook, theme, plugin, store or renderer. |
| `custom-components` | † | Declare a custom component's typed props and register it. |
| `custom-elements` | † | Bind a custom element to its props and defining asset module. |
| `render-hooks` | † | Supply content at a render hook. |
| `themes` | † | Load a preset or build, test and distribute a theme with its assets. |
| `renderer-integration` | † | Package a renderer's bundle, register it and verify conformance. |
| `generators` | † | Publish and edit generator stubs and choose flags. |
| `asset-modules` | † | Declare asset targets and control serving and versioning. |

### Plugins · `plugins`

Use an existing plugin or package a reusable panel feature. Distinguish the consumer's setup from the author's work.

| Page | Go | Purpose |
|---|---|---|
| `index` |  | Identify what a plugin can add and how to choose one. |
| `install` | † | Install the package, register it, configure assets and check boot. |
| `build` | † | Build a Shop plugin from the generator through registration. |
| `publish` | † | Release server and npm packages with a compatible schema and CI checks. |
| `reference` | † | Look up configuration, registration, routes, stylesheets and boot checks. |

## Verify and operate

### Testing · `testing`

Test the behaviour of the reader's application. Keep frontend conformance in Shared. Browser tests belong here because server startup and seeding vary by language.

| Page | Go | Purpose |
|---|---|---|
| `index` | † | Choose application assertions and locate the test kit. |
| `set-up` | † | Isolate test data and prepare users for each role. |
| `smoke-tests` |  | Check panel boot and exercise every resource by role. |
| `resources` |  | Inspect pages, submit writes and check invalid data, conflicts and trash. |
| `forms` |  | Check state, live changes, Precognition, option forms and uploads. |
| `tables` |  | Exercise search, order, groups, filters, counts, saved views and other data sources. |
| `actions` |  | Assert outcomes, halts, redirects, downloads, undo and queued work. |
| `authorization` |  | Prove denied writes and compare role-specific schema snapshots. |
| `pages-and-widgets` |  | Test page requests, dashboard contents and widget data. |
| `events-and-notifications` |  | Assert write events, stored notifications, broadcasts and discussions. |
| `accounts` |  | Exercise account flows, second factors, impersonation and guest access. |
| `exports-and-imports` |  | Check export files and resumable imports with and without a queue fake. |
| `extensions` |  | Check plugin, theme and record store conformance. |
| `tenancy` |  | Prove tenant isolation. |
| `mcp` |  | Call MCP tools and verify results, confirmations and denials. |
| `http-api` |  | Send HTTP API requests and assert problem details and denials. |
| `assistant` |  | Use a fake provider to verify tool calls, approvals and budgets. |
| `browser-tests` | † | Boot an isolated server for end-to-end browser tests. |
| `reference` | † | Find request helpers and assertions and follow links to API items. |

### Deployment and operations · `deployment`

Release the panel and run the processes it depends on. Link to the framework guide for general hosting steps.

| Page | Go | Purpose |
|---|---|---|
| `index` |  | Identify the panel's operational requirements and order of setup. |
| `deployment` | † | Build the application binary, set the environment and start supporting processes. |
| `doctor` |  | Run database checks and expose readiness. |
| `workers` | † | Operate queued actions, durable imports and receipt cleanup. |
| `files` |  | Configure private storage, upload limits, retention and generated files. |
| `realtime` | † | Deploy the broadcast server. |
| `performance` |  | Tune indexes, counts, partial reloads, caching and compression against budgets. |
| `server-rendering` |  | Render pages on the server through a Node process, with what it gains and costs. |
| `observability` | † | Read tracing spans and security events. |
| `csp` | † | Collect violation reports and roll out a content security policy. |
| `checklist` |  | Check hosts, proxies, cookies, workers, schedules, disks and debug settings. |

## Look up and maintain

### Server reference · `reference`

Look up server details by language. Group diagnostics by the declaration to fix. Keep component options in their feature sections and wire formats in Shared.

| Page | Go | Purpose |
|---|---|---|
| `index` |  | Find a component reference, contract document or package API. |
| `contributing` | † | Run the language's development tools and contribution checks. |
| `server-api` | † | Navigate packages, modules, exports and generated API documentation. |
| `commands` | † | Find generator and panel commands, flags and links to integration commands. |
| `configuration` | † | Match configuration sections to environment variables. |
| `optional-features` | † | Identify optional capabilities and defaults using each language's mechanism. |
| `databases` |  | Compare supported engines, versions, search and ordering. |
| `events` | † | Look up write, security, account and realtime event payloads. |
| `routes` | † | Register panel routes and construct typed URLs. |
| `filament-map` | † | Map Filament names, methods, concepts and commands and identify gaps on either side. |
| `boot-errors` | † | Read a boot report and choose the diagnostic area. |
| `boot-configuration` | † | Fix panel, renderer, asset, navigation, plugin and locale errors. |
| `boot-resources` | † | Fix resource, relation, record page, nesting and tenant errors. |
| `boot-forms` | † | Fix field and validation declarations. |
| `boot-tables` | † | Fix columns, filters, table sources and import tables. |
| `boot-actions` | † | Fix action definitions and conflicting shortcuts. |
| `compile-errors` | † | Identify compiler diagnostics and apply the corresponding code fixes. |

### Upgrade guides · `upgrade`

Guide one minor release at a time, newest first. Rank changes by impact, give the diagnostic and show the fix. A release gets a Go guide only when it requires a Go migration.

| Page | Go | Purpose |
|---|---|---|
| `index` | † | Choose a release guide and plan verification. |
| `0-5` | † | Upgrade to 0.5. The newest guide of each language holds its own changes. Rust checks before code with trybuild, and both compile after code in Shop. |
| `0-4` | † | Upgrade to 0.4. Rust's historic guide preserves its release samples in `samples/upgrade/0-4.rs`, and Go's compile in Shop. |
| `0-3` | Rust only | Upgrade to 0.3. The historic guide preserves its release samples in `samples/upgrade/0-3.rs`. |
| `0-2` | Rust only | Upgrade to 0.2. The historic guide preserves its release samples in `samples/upgrade/0-2.rs`. |

## Shared

### Shared · `shared`

Write the contract, frontend, client protocols and project policies once for every language. Use language-independent examples and link to a language's pages for server work.

| Page | Go | Purpose |
|---|---|---|
| `index` |  | Find the shared contracts, browser guides, protocols and policies. |
| `schema` |  | Read schema versions, identifiers and naming rules. |
| `pages` |  | Look up page components, shared props and Inertia delivery modes. |
| `records` |  | Interpret keys, large numbers, permissions and pagination shapes. |
| `query` |  | Parse search, sort, filters, pagination and saved views. |
| `routes` |  | Find each panel endpoint's method, response and errors. |
| `flash-and-errors` |  | Interpret toast arrays, flash keys, validation and error responses. |
| `uploads` |  | Follow upload purpose, token, limits and stored value. |
| `broadcasts` |  | Look up channels, events and payloads. |
| `expressions` |  | Evaluate expressions and field state consistently across clients and servers. |
| `catalog` |  | Find translation keys, placeholders and plural forms. |
| `icons` |  | Resolve wire names to icons. |
| `renderer-contract` |  | Implement page components, registry, bundle and import map requirements. |
| `element-contract` |  | Handle element attributes, properties, events, lifecycle and styling. |
| `asset-module-contract` |  | Read the asset manifest and load the module. |
| `render-hook-places` |  | Choose a hook location by scope and available props. |
| `javascript-core` |  | Find public core types and functions. |
| `javascript-react` |  | Find public React components and hooks. |
| `css-hooks` |  | Target supported `data-halogen` selectors and states. |
| `design-tokens` |  | Look up light and dark tokens, densities and primitive overrides. |
| `keyboard-shortcuts` |  | Find keyboard shortcuts by page. |
| `accessibility` |  | Check focus, announcements and author responsibilities against WCAG 2.2 AA. |
| `custom-components` |  | Draw a field, column, entry or hook with typed props and bundle it. |
| `custom-elements` |  | Build a custom element that receives properties and emits `halogen-change`. |
| `custom-pages` |  | Draw a page from typed props and header actions. |
| `themes` |  | Style a panel with tokens, Tailwind and a distributable stylesheet. |
| `write-a-renderer` |  | Build and package a renderer on `@halogenhq/core`. |
| `frontend-conformance` |  | Run renderer and element suites with accessibility checks. |
| `ai-tools` |  | Look up the tools that MCP clients and the assistant call: inputs, results, errors, confirmation and tasks. |
| `http-api` |  | Read endpoint conventions, preconditions, problem details and OpenAPI. |
| `assistant-protocol` |  | Talk to the assistant: its routes, its stream of chunks, a stored message and its limits. |
| `connect-clients` |  | Configure each supported client and verify the connection. |
| `glossary` |  | Find the meaning of a Halogen term and its Filament counterpart. |
| `support-policy` |  | Check release support, tags, package coordination and extension compatibility. |
| `changelog` |  | Follow release links to the corresponding sections of `CHANGELOG.md`. |
| `contributing` |  | Navigate the repository, contribution workflow, docs rules and ownership. |
| `security-policy` |  | Find the private reporting process and security policy. |
