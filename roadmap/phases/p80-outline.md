# P80 outline: the docs after the restructure

T80.0 of [P80](p80-docs.md), under D89. Each row is a page in each language's tree, `docs/rust/<path>.md` and `docs/go/<path>.md`, served at `/rust/docs/<version>/<path>` and `/go/docs/<version>/<path>`, or a page written once at `/docs/<version>/shared/<page>` for a page that names no language. The 13 sections hold 128 pages, the upgrade guides 3 and the shared area 16: 147 in all, from 627 files. It is drawn from the external report's R2 and the audit's merge map, measured on `main` at `ffeaf8b1c5`.

## How to read it

- **Page** is the new path, `<section>/<page>`, the same in both trees. `index` is the section's landing, at the section's URL.
- **Type** is Diátaxis's. **Words** is the budget of prose words in one language's page, tables included and samples aside, under D89: a reference page at most 1,200 and 500 at the median, a how-to 800, an explanation 1,200, a tutorial chapter 1,500 and an upgrade guide 2,000.
- **Absorbs** lists the old pages that the page replaces. A slug names `docs/rust/<slug>.md` and `docs/go/<slug>.md`, and `shared/<page>` names `docs/shared/<page>.md`. (Rust) marks a page that only Rust has. The first is the primary. Each other one gets the H2 that follows its arrow, with that custom anchor, so a component or task keeps a heading that search scores and its old URL redirects to it. "Opening" folds a page into the text before the first H2.
- **Language** names the parts that each language writes on its own, D63's †, because the procedure differs end to end: an installation, a test setup, a deployment or a package's integration. `whole: all` is a page written on its own in each tree. Blank is a page whose Go version follows its Rust version's structure and samples. `none` is the shared area, which names no language.
- Each section keeps its rationale and its comparison with Filament on one page, named in the line under its heading. The old `Why it works this way`, `See also` and `Testing` sections go: rationale to that page, related pages to the front matter, tests to Test and deploy.

### Samples

Region IDs start with their page's path, and the docs tests enforce it. A move renames them by one rule, in both Shops, in the includes, in the frozen scenes' file names and in both scene maps:

- The primary page's regions keep their names: `<old page>/<name>` becomes `<new page>/<name>`.
- Every other absorbed page's regions take its last segment, or its section's name for an `index`, as a prefix: `forms/textarea/3` becomes `forms/text-input/textarea-3`.
- A frozen scene `conformance/previews/<region>.json` follows its region, with its entry in `docs/previews/tests/<section>.rs` and in `go/examples/shop/tests/scenes`.
- The Rust sample modules (`docs/<group>/src/<page>.rs`, `tests/samples/<page>.rs`), the rejected cases (`tests/compile_fail/<section>/<page>/`) and the Go sample directories (`go/examples/shop/docs/<section>/<page>/`) follow their page's new path. A docs crate keeps to about 20 `#[halogen::resource]` expansions, so a section splits its crates along its sidebar groups, as `forms`, `tables` and `resources` do.
- A sample in a page's `## Testing` section leaves with that section: its lane deletes the region's markers and the test, unless Shop's own code holds it. The test pages keep the area samples of the old testing guides. The **Dropped** column counts these.

The samples tables give, per page, the regions that move with it in Rust and Go, its scenes, the renames as `old/*` → `new/*` with their counts (Rust/Go/scenes), and the dropped Testing samples (Rust/Go). Every region of both Shops and every frozen scene is accounted for.

## The sidebar

| Band | Section | Folder | Lane | Pages | Words |
|---|---|---|---|---|---|
| Start | Get started | `getting-started` | T80.2 | 9 | 10,200 |
| Start | Upgrade guides | `upgrade` | T80.6 | 3 | 4,300 |
| Build | Panels | `panels` | T80.3 | 10 | 7,500 |
| Build | Resources | `resources` | T80.3 | 13 | 9,000 |
| Build | Forms | `forms` | T80.4 | 20 | 12,800 |
| Build | Tables | `tables` | T80.3 | 13 | 9,200 |
| Build | Infolists | `infolists` | T80.4 | 5 | 2,700 |
| Build | Actions | `actions` | T80.4 | 7 | 5,000 |
| Build | Widgets | `widgets` | T80.4 | 4 | 2,600 |
| Run | Users and access | `users-and-access` | T80.5 | 11 | 8,100 |
| Run | AI and APIs | `integrations` | T80.5 | 8 | 6,400 |
| Run | Extend | `extending` | T80.5 | 9 | 6,200 |
| Run | Test and deploy | `test-and-deploy` | T80.2 | 10 | 8,100 |
| Look up | Reference | `reference` | T80.2 | 9 | 7,300 |
| Renderers and protocols | Renderers and protocols | `shared` | T80.5 | 16 | 10,500 |
| | **The user sidebar** | | | **131** | **99,400** |
| | **All** | | | **147** | **109,900** |

The budgets add up to 99,400 words per language in the user sidebar and 10,500 in the shared area, 209,300 over both trees: D89's 220,000 is the ceiling, and a page that needs less stops short of its budget.

- The upgrade guides keep their folder, `upgrade`, and their URLs, which the doctor, the boot errors and the changelog link. The root `meta.json` lists the folder in the Start band after Get started. It holds the current minor and the one before it.
- The shared area, `docs/shared`, leaves the user sidebar for a sidebar tab of its own (Fumadocs' `root: true` folder). It holds the pages for renderer and protocol authors and the project's pages that name no language. The pages that link into it are named in each row's section. Reference's landing links the glossary, the support policy and the contributing guide.
- Tutorial chapters are pages of Get started under a `---Tutorial---` group, since each section has one `meta.json`.

## Start

### Get started · `getting-started`

Lane T80.2. Landing: `getting-started`. Rationale: `getting-started/how-it-works`. Sidebar groups: Tutorial.

| Page | Title | Type | Words | Absorbs | Language |
|---|---|---|---|---|---|
| `getting-started/index` | Introduction | explanation | 600 | `getting-started/index`<br>`getting-started/example-apps` → Example apps `#example-apps`<br>`getting-started/new-to-laravel` → New to Laravel `#new-to-laravel` |  |
| `getting-started/installation` | Installation | how-to | 800 | `getting-started/installation`<br>`getting-started/compatibility` → Requirements `#requirements`<br>`getting-started/development` → Develop locally `#development` | whole: all |
| `getting-started/how-it-works` | How a panel works | explanation | 1,200 | `concepts/index`<br>`concepts/request-lifecycle` → A request `#request-lifecycle`<br>`concepts/schema-and-renderers` → Schema and renderers `#schema-and-renderers`<br>`concepts/type-safety` → Compiler, boot and request checks `#type-safety`<br>`concepts/writes` → A write `#writes` |  |
| `getting-started/coming-from-filament` | Coming from Filament | explanation | 1,000 | `getting-started/coming-from-filament`<br>`getting-started/alternatives` → Choosing Halogen `#alternatives` |  |
| `getting-started/coding-agents` | Coding agents | how-to | 600 | `getting-started/coding-agents` | whole: Register the development server |
| `getting-started/tutorial` | Tutorial: the catalog | tutorial | 1,500 | `tutorial/index`<br>`getting-started/quickstart` → opening<br>`tutorial/set-up` → Set up the shop `#set-up`<br>`tutorial/products` → Products and categories `#products`<br>`tutorial/roles` → Roles `#roles` | whole: Set up the shop |
| `getting-started/tutorial-orders` | Tutorial: customers and orders | tutorial | 1,500 | `tutorial/orders`<br>`tutorial/customers` → Customers `#customers`<br>`tutorial/view-page` → The order page `#view-page` |  |
| `getting-started/tutorial-actions` | Tutorial: shipping and the dashboard | tutorial | 1,500 | `tutorial/actions`<br>`tutorial/dashboard` → The dashboard `#dashboard` |  |
| `getting-started/tutorial-ship` | Tutorial: test and ship | tutorial | 1,500 | `tutorial/ship`<br>`tutorial/tests` → Test the shop `#tests` | whole: Test the shop, Deploy the shop |

| Samples of | Rust | Go | Scenes | Renamed | Dropped |
|---|---|---|---|---|---|
| `getting-started/index` | 1 | 1 | 0 | none | 0/0 |
| `getting-started/installation` | 4 | 4 | 0 | `getting-started/development/*` → `getting-started/installation/development-*` (1/1/0) | 0/0 |
| `getting-started/how-it-works` | 7 | 5 | 0 | `concepts/schema-and-renderers/*` → `getting-started/how-it-works/schema-and-renderers-*` (1/1/0)<br>`concepts/type-safety/*` → `getting-started/how-it-works/type-safety-*` (4/2/0)<br>`concepts/writes/*` → `getting-started/how-it-works/writes-*` (2/2/0) | 0/0 |
| `getting-started/coming-from-filament` | 1 | 1 | 0 | none | 0/0 |
| `getting-started/tutorial` | 23 | 23 | 0 | `getting-started/quickstart/*` → `getting-started/tutorial/quickstart-*` (4/4/0)<br>`tutorial/set-up/*` → `getting-started/tutorial/set-up-*` (8/8/0)<br>`tutorial/products/*` → `getting-started/tutorial/products-*` (9/9/0)<br>`tutorial/roles/*` → `getting-started/tutorial/roles-*` (2/2/0) | 0/0 |
| `getting-started/tutorial-orders` | 20 | 20 | 0 | `tutorial/orders/*` → `getting-started/tutorial-orders/*` (9/9/0)<br>`tutorial/customers/*` → `getting-started/tutorial-orders/customers-*` (4/4/0)<br>`tutorial/view-page/*` → `getting-started/tutorial-orders/view-page-*` (7/7/0) | 0/0 |
| `getting-started/tutorial-actions` | 11 | 11 | 0 | `tutorial/actions/*` → `getting-started/tutorial-actions/*` (5/5/0)<br>`tutorial/dashboard/*` → `getting-started/tutorial-actions/dashboard-*` (6/6/0) | 0/0 |
| `getting-started/tutorial-ship` | 5 | 5 | 0 | `tutorial/ship/*` → `getting-started/tutorial-ship/*` (1/1/0)<br>`tutorial/tests/*` → `getting-started/tutorial-ship/tests-*` (4/4/0) | 0/0 |

### Upgrade guides · `upgrade`

Lane T80.6. Landing: `upgrade`.

| Page | Title | Type | Words | Absorbs | Language |
|---|---|---|---|---|---|
| `upgrade/index` | Upgrade guides | how-to | 300 | `upgrade/index` |  |
| `upgrade/0-5` | Upgrade to 0.5 | how-to | 2,000 | `upgrade/0-5` |  |
| `upgrade/0-4` | Upgrade to 0.4 | how-to | 2,000 | `upgrade/0-4` |  |

| Samples of | Rust | Go | Scenes | Renamed | Dropped |
|---|---|---|---|---|---|
| `upgrade/0-5` | 3 | 3 | 0 | none | 0/0 |
| `upgrade/0-4` | 26 | 11 | 0 | none | 0/0 |

## Build

### Panels · `panels`

Lane T80.3. Landing: `panels`. The landing holds the rationale.

| Page | Title | Type | Words | Absorbs | Language |
|---|---|---|---|---|---|
| `panels/index` | Panels | explanation | 800 | `panels/index`<br>`panels/middleware` → Middleware `#middleware`<br>`panels/multiple-panels` → Multiple panels `#multiple-panels`<br>`panels/errors` → Failed requests `#errors` |  |
| `panels/configuration` | Panel configuration | reference | 500 | `panels/configuration` |  |
| `panels/navigation` | Navigation | how-to | 800 | `panels/navigation`<br>`panels/clusters` → Clusters `#clusters`<br>`panels/breadcrumbs` → Breadcrumbs `#breadcrumbs`<br>`panels/user-menu` → User menu `#user-menu` |  |
| `panels/command-palette` | Command palette and shortcuts | how-to | 600 | `panels/command-palette`<br>`actions/key-bindings` → Key bindings `#key-bindings`<br>`shared/keyboard-shortcuts` → Keyboard shortcuts `#keyboard-shortcuts` |  |
| `panels/branding` | Branding | how-to | 800 | `panels/branding`<br>`panels/colors` → Colors `#colors`<br>`panels/icons` → Icons `#icons`<br>`panels/layout` → Layout `#layout` |  |
| `panels/languages` | Languages and time zones | how-to | 800 | `panels/languages`<br>`panels/time-zones` → Time zones `#time-zones` |  |
| `panels/pages` | Schema pages and custom pages | how-to | 800 | `pages/schema-pages` → Schema pages `#schema-pages`<br>`pages/index` → opening<br>`pages/custom-pages` → Custom pages `#custom-pages`<br>`shared/custom-pages` → Draw a custom page `#draw-a-custom-page` |  |
| `panels/notifications` | Notifications | how-to | 800 | `notifications/index`<br>`notifications/toasts` → Toasts `#toasts`<br>`notifications/database` → Database notifications `#database`<br>`notifications/broadcast` → Broadcast notifications `#broadcast`<br>`notifications/reference` → Options `#options` |  |
| `panels/realtime` | Realtime | how-to | 800 | `realtime/index`<br>`realtime/set-up` → Set up broadcasting `#set-up`<br>`deployment/realtime` → Run it in production `#production`<br>`realtime/live-data` → Live data `#live-data`<br>`realtime/presence` → Presence `#presence` | whole: Set up broadcasting, Run it in production |
| `panels/collaboration` | Collaborative editing and discussions | how-to | 800 | `realtime/collaborative-editing` → Collaborative editing `#collaborative-editing`<br>`realtime/discussions` → Discussions `#discussions` |  |

| Samples of | Rust | Go | Scenes | Renamed | Dropped |
|---|---|---|---|---|---|
| `panels/index` | 11 | 11 | 0 | `panels/middleware/*` → `panels/index/middleware-*` (3/3/0)<br>`panels/multiple-panels/*` → `panels/index/multiple-panels-*` (5/5/0)<br>`panels/errors/*` → `panels/index/errors-*` (2/2/0) | 0/0 |
| `panels/configuration` | 3 | 3 | 0 | none | 0/0 |
| `panels/navigation` | 16 | 16 | 0 | `panels/clusters/*` → `panels/navigation/clusters-*` (6/6/0)<br>`panels/breadcrumbs/*` → `panels/navigation/breadcrumbs-*` (1/1/0)<br>`panels/user-menu/*` → `panels/navigation/user-menu-*` (3/3/0) | 0/0 |
| `panels/command-palette` | 2 | 2 | 0 | `actions/key-bindings/*` → `panels/command-palette/key-bindings-*` (1/1/0) | 0/0 |
| `panels/branding` | 12 | 12 | 0 | `panels/colors/*` → `panels/branding/colors-*` (4/4/0)<br>`panels/icons/*` → `panels/branding/icons-*` (2/2/0)<br>`panels/layout/*` → `panels/branding/layout-*` (2/2/0) | 1/1 |
| `panels/languages` | 16 | 16 | 0 | `panels/time-zones/*` → `panels/languages/time-zones-*` (7/7/0) | 0/0 |
| `panels/pages` | 10 | 10 | 0 | `pages/schema-pages/*` → `panels/pages/*` (8/8/0)<br>`pages/custom-pages/*` → `panels/pages/custom-pages-*` (2/2/0) | 0/0 |
| `panels/notifications` | 34 | 34 | 15 | `notifications/toasts/*` → `panels/notifications/toasts-*` (4/4/0)<br>`notifications/database/*` → `panels/notifications/database-*` (12/12/3)<br>`notifications/broadcast/*` → `panels/notifications/broadcast-*` (6/6/2)<br>`notifications/reference/*` → `panels/notifications/reference-*` (12/12/10) | 0/0 |
| `panels/realtime` | 11 | 11 | 0 | `realtime/index/*` → `panels/realtime/*` (1/1/0)<br>`realtime/set-up/*` → `panels/realtime/set-up-*` (2/2/0)<br>`deployment/realtime/*` → `panels/realtime/realtime-*` (1/1/0)<br>`realtime/live-data/*` → `panels/realtime/live-data-*` (6/6/0)<br>`realtime/presence/*` → `panels/realtime/presence-*` (1/1/0) | 0/0 |
| `panels/collaboration` | 10 | 10 | 0 | `realtime/collaborative-editing/*` → `panels/collaboration/*` (4/4/0)<br>`realtime/discussions/*` → `panels/collaboration/discussions-*` (6/6/0) | 0/0 |

### Resources · `resources`

Lane T80.3. Landing: `resources`. The landing holds the rationale.

| Page | Title | Type | Words | Absorbs | Language |
|---|---|---|---|---|---|
| `resources/index` | Resources | explanation | 800 | `resources/index`<br>`resources/create-a-resource` → Create a resource `#create-a-resource` |  |
| `resources/definition` | Resource definition | reference | 500 | `resources/definition` |  |
| `resources/pages` | Resource pages | how-to | 800 | `resources/list-page` → List page `#list-page`<br>`resources/create-page` → Create page `#create-page`<br>`resources/edit-page` → Edit page `#edit-page`<br>`resources/view-page` → View page `#view-page`<br>`resources/simple-resources` → Simple resources `#simple-resources` |  |
| `resources/labels-and-urls` | Labels and URLs | how-to | 800 | `resources/labels-and-urls`<br>`resources/linking` → Links to pages and actions `#linking`<br>`reference/routes` → Routes and typed URLs `#routes` |  |
| `resources/relation-managers` | Relation managers | how-to | 800 | `resources/relation-managers`<br>`resources/nested-resources` → Nested resources `#nested-resources` |  |
| `resources/record-pages` | Record pages | how-to | 600 | `resources/record-pages` |  |
| `resources/global-search` | Global search | how-to | 500 | `resources/global-search` |  |
| `resources/lifecycle-hooks` | Lifecycle hooks and writes | how-to | 800 | `resources/lifecycle-hooks`<br>`resources/replacing-writes` → Replace a write `#replacing-writes`<br>`resources/stale-saves` → Concurrent edits `#stale-saves` |  |
| `resources/soft-deletes` | Soft deletes | how-to | 500 | `resources/soft-deletes`<br>`tables/trashed-filter` → TrashedFilter `#trashed-filter` |  |
| `resources/exports` | Exports and imports | how-to | 800 | `resources/exports` → Exports `#exports`<br>`resources/imports` → Imports `#imports` |  |
| `resources/lenses` | Lenses | how-to | 500 | `resources/lenses` |  |
| `resources/record-stores` | Record stores | how-to | 800 | `resources/record-stores` |  |
| `resources/activity-log` | Activity log | how-to | 800 | `resources/activity-log` |  |

| Samples of | Rust | Go | Scenes | Renamed | Dropped |
|---|---|---|---|---|---|
| `resources/index` | 3 | 3 | 1 | `resources/create-a-resource/*` → `resources/index/create-a-resource-*` (2/2/0) | 0/0 |
| `resources/definition` | 2 | 2 | 1 | none | 0/0 |
| `resources/pages` | 23 | 23 | 8 | `resources/list-page/*` → `resources/pages/*` (7/7/2)<br>`resources/create-page/*` → `resources/pages/create-page-*` (1/1/0)<br>`resources/edit-page/*` → `resources/pages/edit-page-*` (7/7/2)<br>`resources/view-page/*` → `resources/pages/view-page-*` (5/5/3)<br>`resources/simple-resources/*` → `resources/pages/simple-resources-*` (3/3/1) | 0/0 |
| `resources/labels-and-urls` | 14 | 13 | 0 | `resources/linking/*` → `resources/labels-and-urls/linking-*` (5/4/0)<br>`reference/routes/*` → `resources/labels-and-urls/routes-*` (2/2/0) | 0/0 |
| `resources/relation-managers` | 11 | 11 | 0 | `resources/nested-resources/*` → `resources/relation-managers/nested-resources-*` (2/2/0) | 0/0 |
| `resources/record-pages` | 4 | 4 | 0 | none | 0/0 |
| `resources/global-search` | 11 | 11 | 0 | none | 0/0 |
| `resources/lifecycle-hooks` | 10 | 10 | 0 | `resources/replacing-writes/*` → `resources/lifecycle-hooks/replacing-writes-*` (3/3/0)<br>`resources/stale-saves/*` → `resources/lifecycle-hooks/stale-saves-*` (3/3/0) | 0/0 |
| `resources/soft-deletes` | 5 | 5 | 1 | `tables/trashed-filter/*` → `resources/soft-deletes/trashed-filter-*` (2/2/0) | 1/1 |
| `resources/exports` | 13 | 13 | 0 | `resources/imports/*` → `resources/exports/imports-*` (4/4/0) | 0/0 |
| `resources/lenses` | 2 | 2 | 0 | none | 0/0 |
| `resources/record-stores` | 3 | 3 | 0 | none | 0/0 |
| `resources/activity-log` | 10 | 9 | 0 | none | 0/0 |

### Forms · `forms`

Lane T80.4. Landing: `forms`. The landing holds the rationale. Sidebar groups: Fields, Layout.

| Page | Title | Type | Words | Absorbs | Language |
|---|---|---|---|---|---|
| `forms/index` | Forms | explanation | 800 | `forms/index`<br>`forms/form-state` → Form state `#form-state` |  |
| `forms/field-basics` | Field basics | reference | 800 | `forms/field-basics`<br>`forms/hidden` → Hidden `#hidden`<br>`forms/extra-inputs` → Extra inputs `#extra-inputs`<br>`forms/form-actions` → Form actions `#form-actions` |  |
| `forms/setters` | Setter grammar | reference | 400 | new |  |
| `forms/validation` | Validation | reference | 800 | `forms/validation`<br>`forms/validation-rules` → Validation rules `#validation-rules` |  |
| `forms/expressions` | Expressions and live fields | how-to | 800 | `forms/expressions`<br>`forms/dependent-options` → Dependent options `#dependent-options`<br>`forms/live-fields` → Live fields `#live-fields`<br>`forms/transforming-values` → Transform values `#transforming-values` |  |
| `forms/drafts-and-autosave` | Drafts and autosave | how-to | 500 | `forms/drafts-and-autosave` |  |
| `forms/translatable-fields` | Translatable fields | how-to | 800 | `forms/translatable-fields` |  |
| `forms/text-input` | TextInput, Textarea and OneTimeCodeInput | reference | 800 | `forms/text-input`<br>`forms/textarea` → Textarea `#textarea`<br>`forms/one-time-code-input` → OneTimeCodeInput `#one-time-code-input` |  |
| `forms/select` | Select | reference | 500 | `forms/select` |  |
| `forms/relationship-select` | Relationship selects | reference | 600 | `forms/relationship-select`<br>`forms/morph-to-select` → MorphToSelect `#morph-to-select`<br>`forms/tree-selects` → Tree selects `#tree-selects` |  |
| `forms/checkbox-list` | CheckboxList, Radio and ToggleButtons | reference | 800 | `forms/checkbox-list`<br>`forms/radio` → Radio `#radio`<br>`forms/toggle-buttons` → ToggleButtons `#toggle-buttons` |  |
| `forms/toggle` | Toggle and Checkbox | reference | 300 | `forms/toggle`<br>`forms/checkbox` → Checkbox `#checkbox` |  |
| `forms/date-time-picker` | DateTimePicker, DateRangePicker and TimePicker | reference | 600 | `forms/date-time-picker`<br>`forms/date-range-picker` → DateRangePicker `#date-range-picker`<br>`forms/time-picker` → TimePicker `#time-picker` |  |
| `forms/slider` | Slider and ColorPicker | reference | 300 | `forms/slider`<br>`forms/color-picker` → ColorPicker `#color-picker` |  |
| `forms/file-upload` | FileUpload | reference | 600 | `forms/file-upload` |  |
| `forms/rich-editor` | RichEditor, MarkdownEditor and CodeEditor | reference | 800 | `forms/rich-editor`<br>`forms/markdown-editor` → MarkdownEditor `#markdown-editor`<br>`forms/code-editor` → CodeEditor `#code-editor` |  |
| `forms/tags-input` | TagsInput and KeyValue | reference | 500 | `forms/tags-input`<br>`forms/key-value` → KeyValue `#key-value` |  |
| `forms/repeater` | Repeater and Builder | reference | 800 | `forms/repeater`<br>`forms/builder` → Builder `#builder` |  |
| `forms/layout` | Layout components | reference | 500 | `layouts/index`<br>`layouts/compose` → Compose a form `#compose`<br>`layouts/grid-and-flex` → Grid and Flex `#grid-and-flex`<br>`layouts/fused-group` → FusedGroup `#fused-group`<br>`layouts/content` → Content components `#content` |  |
| `forms/sections` | Section, Fieldset, Tabs and Wizard | reference | 800 | `layouts/section-and-fieldset` → Section and Fieldset `#section-and-fieldset`<br>`layouts/tabs` → Tabs `#tabs`<br>`layouts/wizard` → Wizard `#wizard` |  |

| Samples of | Rust | Go | Scenes | Renamed | Dropped |
|---|---|---|---|---|---|
| `forms/index` | 2 | 2 | 1 | `forms/form-state/*` → `forms/index/form-state-*` (1/1/0) | 0/0 |
| `forms/field-basics` | 40 | 40 | 24 | `forms/hidden/*` → `forms/field-basics/hidden-*` (3/3/0)<br>`forms/extra-inputs/*` → `forms/field-basics/extra-inputs-*` (2/2/0)<br>`forms/form-actions/*` → `forms/field-basics/form-actions-*` (5/5/2) | 3/3 |
| `forms/validation` | 9 | 9 | 1 | `forms/validation-rules/*` → `forms/validation/validation-rules-*` (1/1/0) | 0/0 |
| `forms/expressions` | 24 | 24 | 7 | `forms/dependent-options/*` → `forms/expressions/dependent-options-*` (3/3/0)<br>`forms/live-fields/*` → `forms/expressions/live-fields-*` (5/5/0)<br>`forms/transforming-values/*` → `forms/expressions/transforming-values-*` (7/7/0) | 0/0 |
| `forms/drafts-and-autosave` | 4 | 4 | 0 | none | 0/0 |
| `forms/translatable-fields` | 9 | 7 | 0 | none | 1/0 |
| `forms/text-input` | 51 | 49 | 13 | `forms/textarea/*` → `forms/text-input/textarea-*` (12/11/3)<br>`forms/one-time-code-input/*` → `forms/text-input/one-time-code-input-*` (3/3/2) | 3/3 |
| `forms/select` | 23 | 23 | 10 | none | 1/1 |
| `forms/relationship-select` | 24 | 24 | 3 | `forms/morph-to-select/*` → `forms/relationship-select/morph-to-select-*` (6/6/0)<br>`forms/tree-selects/*` → `forms/relationship-select/tree-selects-*` (3/3/0) | 1/1 |
| `forms/checkbox-list` | 34 | 34 | 30 | `forms/radio/*` → `forms/checkbox-list/radio-*` (10/10/9)<br>`forms/toggle-buttons/*` → `forms/checkbox-list/toggle-buttons-*` (13/13/13) | 3/3 |
| `forms/toggle` | 9 | 9 | 7 | `forms/checkbox/*` → `forms/toggle/checkbox-*` (3/3/2) | 2/2 |
| `forms/date-time-picker` | 29 | 29 | 15 | `forms/date-range-picker/*` → `forms/date-time-picker/date-range-picker-*` (12/12/8)<br>`forms/time-picker/*` → `forms/date-time-picker/time-picker-*` (6/6/4) | 3/3 |
| `forms/slider` | 7 | 7 | 4 | `forms/color-picker/*` → `forms/slider/color-picker-*` (4/4/2) | 2/2 |
| `forms/file-upload` | 6 | 6 | 0 | none | 1/1 |
| `forms/rich-editor` | 23 | 23 | 10 | `forms/markdown-editor/*` → `forms/rich-editor/markdown-editor-*` (6/6/3)<br>`forms/code-editor/*` → `forms/rich-editor/code-editor-*` (2/2/1) | 3/3 |
| `forms/tags-input` | 14 | 13 | 10 | `forms/key-value/*` → `forms/tags-input/key-value-*` (4/3/3) | 2/2 |
| `forms/repeater` | 30 | 30 | 21 | `forms/builder/*` → `forms/repeater/builder-*` (3/3/1) | 2/2 |
| `forms/layout` | 24 | 24 | 22 | `layouts/compose/*` → `forms/layout/compose-*` (7/7/6)<br>`layouts/grid-and-flex/*` → `forms/layout/grid-and-flex-*` (4/4/4)<br>`layouts/fused-group/*` → `forms/layout/fused-group-*` (1/1/1)<br>`layouts/content/*` → `forms/layout/content-*` (12/12/11) | 3/3 |
| `forms/sections` | 27 | 27 | 21 | `layouts/section-and-fieldset/*` → `forms/sections/*` (15/15/12)<br>`layouts/tabs/*` → `forms/sections/tabs-*` (9/9/7)<br>`layouts/wizard/*` → `forms/sections/wizard-*` (3/3/2) | 3/3 |

### Tables · `tables`

Lane T80.3. Landing: `tables`. The landing holds the rationale. Sidebar groups: Columns, Filters.

| Page | Title | Type | Words | Absorbs | Language |
|---|---|---|---|---|---|
| `tables/index` | Tables | explanation | 600 | `tables/index` |  |
| `tables/search` | Search, sort and pagination | how-to | 800 | `tables/search` → Search `#search`<br>`tables/sort` → Sort `#sort`<br>`tables/pagination` → Pagination `#pagination` |  |
| `tables/saved-views` | Tabs and saved views | how-to | 600 | `tables/saved-views` → Saved views `#saved-views`<br>`tables/tabs` → Tabs `#tabs` |  |
| `tables/grouping` | Groups and summaries | how-to | 800 | `tables/grouping` → Groups `#grouping`<br>`tables/summaries` → Summaries `#summaries` |  |
| `tables/layout` | Table layout | how-to | 500 | `tables/layout`<br>`tables/empty-state` → Empty state `#empty-state` |  |
| `tables/reordering` | Reordering | how-to | 500 | `tables/reordering` |  |
| `tables/custom-data` | Custom data | how-to | 600 | `tables/custom-data`<br>`tables/client-side` → Client-side tables `#client-side` |  |
| `tables/column-basics` | Column basics | reference | 500 | `tables/column-basics` |  |
| `tables/text-column` | TextColumn | reference | 1,000 | `tables/text-column`<br>`tables/text-formatting` → Formatting `#text-formatting` |  |
| `tables/relationship-columns` | Relationship and aggregate columns | reference | 500 | `tables/relationship-columns` |  |
| `tables/icon-column` | IconColumn, ImageColumn, ColorColumn and ProgressColumn | reference | 800 | `tables/icon-column`<br>`tables/image-column` → ImageColumn `#image-column`<br>`tables/color-column` → ColorColumn `#color-column`<br>`tables/progress-column` → ProgressColumn `#progress-column` |  |
| `tables/editable-cells` | Editable cells | reference | 800 | `tables/editable-cells`<br>`tables/toggle-column` → ToggleColumn `#toggle-column`<br>`tables/checkbox-column` → CheckboxColumn `#checkbox-column`<br>`tables/select-column` → SelectColumn `#select-column`<br>`tables/text-input-column` → TextInputColumn `#text-input-column` |  |
| `tables/filters` | Filters | reference | 1,200 | `tables/filter-basics`<br>`tables/filter-layout` → Filter layout `#filter-layout`<br>`tables/ternary-filter` → TernaryFilter `#ternary-filter`<br>`tables/select-filter` → SelectFilter `#select-filter`<br>`tables/date-filter` → DateFilter `#date-filter`<br>`tables/query-filter` → QueryFilter `#query-filter`<br>`tables/query-builder` → QueryBuilder `#query-builder` |  |

| Samples of | Rust | Go | Scenes | Renamed | Dropped |
|---|---|---|---|---|---|
| `tables/index` | 1 | 1 | 1 | none | 0/0 |
| `tables/search` | 26 | 26 | 8 | `tables/sort/*` → `tables/search/sort-*` (5/5/3)<br>`tables/pagination/*` → `tables/search/pagination-*` (6/6/2) | 0/0 |
| `tables/saved-views` | 9 | 9 | 2 | `tables/tabs/*` → `tables/saved-views/tabs-*` (5/5/2) | 0/0 |
| `tables/grouping` | 8 | 7 | 2 | `tables/summaries/*` → `tables/grouping/summaries-*` (5/4/0) | 0/0 |
| `tables/layout` | 10 | 10 | 3 | `tables/empty-state/*` → `tables/layout/empty-state-*` (4/4/1) | 0/0 |
| `tables/reordering` | 5 | 5 | 0 | none | 0/0 |
| `tables/custom-data` | 3 | 3 | 0 | `tables/client-side/*` → `tables/custom-data/client-side-*` (1/1/0) | 0/0 |
| `tables/column-basics` | 19 | 19 | 7 | none | 1/1 |
| `tables/text-column` | 56 | 56 | 37 | `tables/text-formatting/*` → `tables/text-column/text-formatting-*` (24/24/17) | 2/2 |
| `tables/relationship-columns` | 9 | 9 | 6 | none | 1/1 |
| `tables/icon-column` | 34 | 33 | 18 | `tables/image-column/*` → `tables/icon-column/image-column-*` (8/8/0)<br>`tables/color-column/*` → `tables/icon-column/color-column-*` (1/1/1)<br>`tables/progress-column/*` → `tables/icon-column/progress-column-*` (9/8/4) | 4/4 |
| `tables/editable-cells` | 23 | 23 | 10 | `tables/toggle-column/*` → `tables/editable-cells/toggle-column-*` (4/4/2)<br>`tables/checkbox-column/*` → `tables/editable-cells/checkbox-column-*` (3/3/1)<br>`tables/select-column/*` → `tables/editable-cells/select-column-*` (5/5/2)<br>`tables/text-input-column/*` → `tables/editable-cells/text-input-column-*` (7/7/4) | 4/4 |
| `tables/filters` | 29 | 29 | 2 | `tables/filter-basics/*` → `tables/filters/*` (1/1/1)<br>`tables/filter-layout/*` → `tables/filters/filter-layout-*` (6/6/0)<br>`tables/ternary-filter/*` → `tables/filters/ternary-filter-*` (3/3/0)<br>`tables/select-filter/*` → `tables/filters/select-filter-*` (10/10/0)<br>`tables/date-filter/*` → `tables/filters/date-filter-*` (2/2/0)<br>`tables/query-filter/*` → `tables/filters/query-filter-*` (3/3/1)<br>`tables/query-builder/*` → `tables/filters/query-builder-*` (4/4/0) | 6/6 |

### Infolists · `infolists`

Lane T80.4. Landing: `infolists`. The landing holds the rationale.

| Page | Title | Type | Words | Absorbs | Language |
|---|---|---|---|---|---|
| `infolists/index` | Infolists | explanation | 500 | `infolists/index` |  |
| `infolists/entry-basics` | Entry basics | reference | 500 | `infolists/entry-basics` |  |
| `infolists/text-entry` | TextEntry | reference | 500 | `infolists/text-entry` |  |
| `infolists/icon-entry` | Icon, image, color, progress, code and key-value entries | reference | 800 | `infolists/icon-entry` → IconEntry `#icon-entry`<br>`infolists/image-entry` → ImageEntry `#image-entry`<br>`infolists/color-entry` → ColorEntry `#color-entry`<br>`infolists/progress-entry` → ProgressEntry `#progress-entry`<br>`infolists/code-entry` → CodeEntry `#code-entry`<br>`infolists/key-value-entry` → KeyValueEntry `#key-value-entry` |  |
| `infolists/repeatable-entry` | RepeatableEntry | reference | 400 | `infolists/repeatable-entry` |  |

| Samples of | Rust | Go | Scenes | Renamed | Dropped |
|---|---|---|---|---|---|
| `infolists/index` | 1 | 1 | 0 | none | 0/0 |
| `infolists/entry-basics` | 17 | 17 | 6 | none | 1/1 |
| `infolists/text-entry` | 34 | 34 | 27 | none | 1/1 |
| `infolists/icon-entry` | 30 | 25 | 14 | `infolists/image-entry/*` → `infolists/icon-entry/image-entry-*` (7/6/0)<br>`infolists/color-entry/*` → `infolists/icon-entry/color-entry-*` (2/1/1)<br>`infolists/progress-entry/*` → `infolists/icon-entry/progress-entry-*` (7/6/2)<br>`infolists/code-entry/*` → `infolists/icon-entry/code-entry-*` (1/1/1)<br>`infolists/key-value-entry/*` → `infolists/icon-entry/key-value-entry-*` (3/2/2) | 6/6 |
| `infolists/repeatable-entry` | 6 | 5 | 3 | none | 1/1 |

### Actions · `actions`

Lane T80.4. Landing: `actions`. The landing holds the rationale.

| Page | Title | Type | Words | Absorbs | Language |
|---|---|---|---|---|---|
| `actions/index` | Actions | explanation | 800 | `actions/index`<br>`actions/write-an-action` → Write an action `#write-an-action` |  |
| `actions/placing-actions` | Placing actions | how-to | 800 | `actions/placing-actions`<br>`actions/url-actions` → URL actions `#url-actions` |  |
| `actions/modals` | Modals and confirmation | how-to | 800 | `actions/modals`<br>`actions/confirmation` → Confirmation `#confirmation` |  |
| `actions/results` | Results | how-to | 800 | `actions/results`<br>`actions/optimistic` → Optimistic results `#optimistic`<br>`actions/undo` → Undo `#undo` |  |
| `actions/bulk-actions` | Bulk actions | how-to | 500 | `actions/bulk-actions` |  |
| `actions/queued-actions` | Queued actions and rate limits | how-to | 800 | `actions/queued-actions`<br>`actions/rate-limits` → Rate limits `#rate-limits` |  |
| `actions/reference` | Action reference | reference | 500 | `actions/reference`<br>`actions/built-in-actions` → Built-in actions `#built-in-actions` |  |

| Samples of | Rust | Go | Scenes | Renamed | Dropped |
|---|---|---|---|---|---|
| `actions/index` | 4 | 4 | 1 | `actions/write-an-action/*` → `actions/index/write-an-action-*` (4/4/1) | 0/0 |
| `actions/placing-actions` | 10 | 10 | 1 | `actions/url-actions/*` → `actions/placing-actions/url-actions-*` (4/4/0) | 0/0 |
| `actions/modals` | 11 | 11 | 8 | `actions/confirmation/*` → `actions/modals/confirmation-*` (5/5/3) | 0/0 |
| `actions/results` | 10 | 10 | 0 | `actions/optimistic/*` → `actions/results/optimistic-*` (4/4/0)<br>`actions/undo/*` → `actions/results/undo-*` (2/2/0) | 0/0 |
| `actions/bulk-actions` | 5 | 5 | 0 | none | 0/0 |
| `actions/queued-actions` | 2 | 2 | 0 | `actions/rate-limits/*` → `actions/queued-actions/rate-limits-*` (1/1/0) | 0/0 |
| `actions/reference` | 3 | 3 | 0 | `actions/built-in-actions/*` → `actions/reference/built-in-actions-*` (2/2/0) | 0/0 |

### Widgets · `widgets`

Lane T80.4. Landing: `widgets`. The landing holds the rationale.

| Page | Title | Type | Words | Absorbs | Language |
|---|---|---|---|---|---|
| `widgets/index` | Dashboards and widgets | explanation | 800 | `widgets/index`<br>`widgets/write-a-widget` → Write a widget `#write-a-widget` |  |
| `widgets/dashboards` | Dashboards | how-to | 800 | `widgets/dashboards`<br>`resources/widgets` → Widgets on resource pages `#resource-widgets`<br>`widgets/table-widgets` → Table widgets `#table-widgets` |  |
| `widgets/stats` | Stats | reference | 500 | `widgets/stats` |  |
| `widgets/charts` | Charts | reference | 500 | `widgets/charts` |  |

| Samples of | Rust | Go | Scenes | Renamed | Dropped |
|---|---|---|---|---|---|
| `widgets/index` | 9 | 9 | 0 | `widgets/write-a-widget/*` → `widgets/index/write-a-widget-*` (8/8/0) | 0/0 |
| `widgets/dashboards` | 19 | 19 | 0 | `resources/widgets/*` → `widgets/dashboards/widgets-*` (3/3/0)<br>`widgets/table-widgets/*` → `widgets/dashboards/table-widgets-*` (7/7/0) | 1/1 |
| `widgets/stats` | 20 | 20 | 9 | none | 1/1 |
| `widgets/charts` | 12 | 12 | 4 | none | 1/1 |

## Run

### Users and access · `users-and-access`

Lane T80.5. Landing: `users-and-access`. Rationale: `users-and-access/authorization`. Sidebar groups: Accounts, Tenancy.

| Page | Title | Type | Words | Absorbs | Language |
|---|---|---|---|---|---|
| `users-and-access/index` | Users and access | explanation | 600 | `users-and-access/index`<br>`users-and-access/panel-access` → Panel access `#panel-access` |  |
| `users-and-access/authorization` | Authorization | explanation | 1,200 | `resources/authorization`<br>`concepts/authorization` → Policies and scopes `#policies-and-scopes`<br>`resources/scoping` → Scopes `#scoping`<br>`forms/field-authorization` → Fields `#field-authorization`<br>`users-and-access/guest-access` → Guests `#guest-access` |  |
| `users-and-access/policies` | Policies | reference | 500 | `users-and-access/policies` |  |
| `users-and-access/login` | Login and account pages | how-to | 800 | `users-and-access/login`<br>`users-and-access/customize-auth-pages` → Account pages `#customize-auth-pages` |  |
| `users-and-access/registration` | Registration and password reset | how-to | 800 | `users-and-access/registration`<br>`users-and-access/email-verification` → Email verification `#email-verification`<br>`users-and-access/password-reset` → Password reset `#password-reset` |  |
| `users-and-access/profile` | Profile | how-to | 800 | `users-and-access/profile`<br>`users-and-access/email-change` → Email change `#email-change`<br>`users-and-access/password-confirmation` → Password confirmation `#password-confirmation` |  |
| `users-and-access/social-login` | Social login | how-to | 500 | `users-and-access/social-login` |  |
| `users-and-access/mfa` | Multi-factor authentication | how-to | 800 | `users-and-access/mfa` |  |
| `users-and-access/impersonation` | Impersonation | how-to | 500 | `users-and-access/impersonation` |  |
| `users-and-access/tenancy` | Tenancy | how-to | 800 | `tenancy/index`<br>`tenancy/set-up` → Set up a tenant-aware panel `#set-up`<br>`tenancy/ownership` → Ownership `#ownership` | whole: Set up a tenant-aware panel |
| `users-and-access/tenant-pages` | Tenant pages, domains and billing | how-to | 800 | `tenancy/tenant-pages`<br>`tenancy/domains` → Domains `#domains`<br>`tenancy/billing` → Billing `#billing` | whole: Domains, Billing |

| Samples of | Rust | Go | Scenes | Renamed | Dropped |
|---|---|---|---|---|---|
| `users-and-access/index` | 7 | 6 | 0 | `users-and-access/panel-access/*` → `users-and-access/index/panel-access-*` (6/5/0) | 0/0 |
| `users-and-access/authorization` | 16 | 16 | 0 | `resources/authorization/*` → `users-and-access/authorization/*` (5/5/0)<br>`concepts/authorization/*` → `users-and-access/authorization/authorization-*` (2/2/0)<br>`resources/scoping/*` → `users-and-access/authorization/scoping-*` (2/2/0)<br>`forms/field-authorization/*` → `users-and-access/authorization/field-authorization-*` (5/5/0)<br>`users-and-access/guest-access/*` → `users-and-access/authorization/guest-access-*` (2/2/0) | 0/0 |
| `users-and-access/policies` | 1 | 1 | 0 | none | 0/0 |
| `users-and-access/login` | 8 | 8 | 0 | `users-and-access/customize-auth-pages/*` → `users-and-access/login/customize-auth-pages-*` (6/6/0) | 0/0 |
| `users-and-access/registration` | 9 | 9 | 0 | `users-and-access/email-verification/*` → `users-and-access/registration/email-verification-*` (3/3/0)<br>`users-and-access/password-reset/*` → `users-and-access/registration/password-reset-*` (2/2/0) | 0/0 |
| `users-and-access/profile` | 11 | 10 | 0 | `users-and-access/email-change/*` → `users-and-access/profile/email-change-*` (4/4/0)<br>`users-and-access/password-confirmation/*` → `users-and-access/profile/password-confirmation-*` (3/3/0) | 0/0 |
| `users-and-access/social-login` | 3 | 3 | 0 | none | 0/0 |
| `users-and-access/mfa` | 7 | 7 | 0 | none | 0/0 |
| `users-and-access/impersonation` | 4 | 3 | 0 | none | 0/0 |
| `users-and-access/tenancy` | 7 | 7 | 0 | `tenancy/set-up/*` → `users-and-access/tenancy/set-up-*` (4/4/0)<br>`tenancy/ownership/*` → `users-and-access/tenancy/ownership-*` (3/3/0) | 0/0 |
| `users-and-access/tenant-pages` | 9 | 9 | 0 | `tenancy/tenant-pages/*` → `users-and-access/tenant-pages/*` (4/4/0)<br>`tenancy/domains/*` → `users-and-access/tenant-pages/domains-*` (2/2/0)<br>`tenancy/billing/*` → `users-and-access/tenant-pages/billing-*` (3/3/0) | 0/0 |

### AI and APIs · `integrations`

Lane T80.5. Landing: `integrations`. The landing holds the rationale.

| Page | Title | Type | Words | Absorbs | Language |
|---|---|---|---|---|---|
| `integrations/index` | AI and APIs | explanation | 800 | `integrations/index`<br>`concepts/three-doors` → One panel, three interfaces `#three-doors` |  |
| `integrations/access` | Access tokens | how-to | 800 | `integrations/access` |  |
| `integrations/oauth` | OAuth | how-to | 800 | `integrations/oauth`<br>`integrations/enterprise` → Enterprise identity providers `#enterprise` |  |
| `integrations/resource-access` | Resource access | how-to | 600 | `integrations/resource-access` |  |
| `integrations/mcp-server` | MCP server | reference | 1,000 | `integrations/mcp-server`<br>`shared/connect-clients` → Connect a client `#connect-clients`<br>`shared/ai-tools` → Tools `#ai-tools` |  |
| `integrations/http-api` | HTTP API | reference | 1,000 | `integrations/http-api`<br>`shared/http-api` → Requests and responses `#requests-and-responses` |  |
| `integrations/assistant` | Assistant | how-to | 800 | `integrations/assistant`<br>`integrations/providers` → Providers `#providers` |  |
| `integrations/screens` | Assistant screens | how-to | 600 | `integrations/screens` |  |

| Samples of | Rust | Go | Scenes | Renamed | Dropped |
|---|---|---|---|---|---|
| `integrations/access` | 5 | 5 | 0 | none | 0/0 |
| `integrations/oauth` | 2 | 2 | 0 | none | 0/0 |
| `integrations/resource-access` | 1 | 1 | 0 | none | 0/0 |
| `integrations/mcp-server` | 2 | 2 | 0 | none | 0/0 |
| `integrations/http-api` | 7 | 6 | 0 | none | 0/0 |
| `integrations/assistant` | 7 | 7 | 0 | `integrations/providers/*` → `integrations/assistant/providers-*` (3/3/0) | 0/0 |
| `integrations/screens` | 2 | 1 | 0 | none | 0/0 |

### Extend · `extending`

Lane T80.5. Landing: `extending`. The landing holds the rationale. Sidebar groups: Plugins.

| Page | Title | Type | Words | Absorbs | Language |
|---|---|---|---|---|---|
| `extending/index` | Extend | explanation | 500 | `extending/index` |  |
| `extending/custom-components` | Custom components | how-to | 800 | `extending/custom-components`<br>`shared/custom-components` → Draw the component `#draw` |  |
| `extending/custom-elements` | Custom elements | how-to | 800 | `extending/custom-elements`<br>`shared/custom-elements` → Build the element `#build` |  |
| `extending/render-hooks` | Render hooks | reference | 500 | `extending/render-hooks`<br>`shared/render-hook-places` → Places `#places` |  |
| `extending/themes` | Themes | how-to | 800 | `extending/themes`<br>`shared/themes` → Style the panel `#style` |  |
| `extending/asset-modules` | Asset modules and renderers | reference | 600 | `extending/asset-modules`<br>`extending/renderer-integration` → Package a renderer `#renderer-integration` | whole: Package a renderer |
| `extending/plugins` | Plugins | how-to | 600 | `plugins/index`<br>`plugins/install` → Install a plugin `#install` | whole: Install a plugin |
| `extending/build-a-plugin` | Build a plugin | how-to | 800 | `plugins/build`<br>`plugins/reference` → Registration points `#registration` | whole: all |
| `extending/publish-a-plugin` | Publish a plugin | how-to | 800 | `plugins/publish` | whole: all |

| Samples of | Rust | Go | Scenes | Renamed | Dropped |
|---|---|---|---|---|---|
| `extending/custom-components` | 9 | 8 | 0 | none | 0/0 |
| `extending/custom-elements` | 2 | 2 | 0 | none | 0/0 |
| `extending/render-hooks` | 5 | 5 | 0 | none | 0/0 |
| `extending/themes` | 4 | 4 | 0 | none | 0/0 |
| `extending/asset-modules` | 5 | 4 | 0 | `extending/renderer-integration/*` → `extending/asset-modules/renderer-integration-*` (2/1/0) | 0/0 |
| `extending/plugins` | 3 | 2 | 0 | `plugins/index/*` → `extending/plugins/*` (1/1/0)<br>`plugins/install/*` → `extending/plugins/install-*` (2/1/0) | 0/0 |
| `extending/build-a-plugin` | 18 | 18 | 0 | `plugins/build/*` → `extending/build-a-plugin/*` (8/8/0)<br>`plugins/reference/*` → `extending/build-a-plugin/reference-*` (10/10/0) | 0/0 |
| `extending/publish-a-plugin` | 8 | 5 | 0 | `plugins/publish/*` → `extending/publish-a-plugin/*` (8/5/0) | 0/0 |

### Test and deploy · `test-and-deploy`

Lane T80.2. Landing: `test-and-deploy`. Rationale: `test-and-deploy/security`. Sidebar groups: Testing, Deployment.

| Page | Title | Type | Words | Absorbs | Language |
|---|---|---|---|---|---|
| `test-and-deploy/index` | Test and deploy | explanation | 500 | `testing/index`<br>`deployment/index` → opening |  |
| `test-and-deploy/set-up-tests` | Set up tests | how-to | 800 | `testing/set-up`<br>`testing/smoke-tests` → Smoke tests `#smoke-tests`<br>`testing/browser-tests` → Browser tests `#browser-tests` | whole: all |
| `test-and-deploy/test-resources` | Test resources, forms and tables | how-to | 800 | `testing/resources`<br>`testing/forms` → Forms `#forms`<br>`testing/tables` → Tables `#tables`<br>`testing/authorization` → Authorization `#authorization`<br>`testing/exports-and-imports` → Exports and imports `#exports-and-imports`<br>`testing/pages-and-widgets` → Pages and widgets `#pages-and-widgets` |  |
| `test-and-deploy/test-actions` | Test actions, accounts and events | how-to | 800 | `testing/actions`<br>`testing/events-and-notifications` → Events and notifications `#events-and-notifications`<br>`testing/accounts` → Accounts `#accounts`<br>`testing/tenancy` → Tenants `#tenancy` |  |
| `test-and-deploy/test-extensions` | Test plugins, APIs and the assistant | how-to | 800 | `testing/extensions`<br>`testing/mcp` → MCP server `#mcp`<br>`testing/http-api` → HTTP API `#http-api`<br>`testing/assistant` → Assistant `#assistant` |  |
| `test-and-deploy/deployment` | Deploy a panel | how-to | 800 | `deployment/deployment`<br>`deployment/checklist` → Production checklist `#checklist` | whole: all |
| `test-and-deploy/workers` | Workers and files | how-to | 800 | `deployment/workers`<br>`deployment/files` → Files `#files` | whole: all |
| `test-and-deploy/doctor` | Doctor and observability | how-to | 800 | `deployment/doctor`<br>`deployment/observability` → Observability `#observability` |  |
| `test-and-deploy/performance` | Performance | how-to | 800 | `deployment/performance`<br>`concepts/performance` → Where the time goes `#where-the-time-goes`<br>`tables/large-tables` → Large tables `#large-tables`<br>`deployment/server-rendering` → Server rendering `#server-rendering` |  |
| `test-and-deploy/security` | Security | explanation | 1,200 | `concepts/security`<br>`deployment/csp` → Content security policy `#csp` |  |

| Samples of | Rust | Go | Scenes | Renamed | Dropped |
|---|---|---|---|---|---|
| `test-and-deploy/index` | 1 | 1 | 0 | `testing/index/*` → `test-and-deploy/index/*` (1/1/0) | 0/0 |
| `test-and-deploy/set-up-tests` | 6 | 8 | 0 | `testing/set-up/*` → `test-and-deploy/set-up-tests/*` (3/3/0)<br>`testing/smoke-tests/*` → `test-and-deploy/set-up-tests/smoke-tests-*` (3/3/0)<br>`testing/browser-tests/*` → `test-and-deploy/set-up-tests/browser-tests-*` (0/2/0) | 0/0 |
| `test-and-deploy/test-resources` | 19 | 19 | 0 | `testing/resources/*` → `test-and-deploy/test-resources/*` (7/7/0)<br>`testing/forms/*` → `test-and-deploy/test-resources/forms-*` (3/3/0)<br>`testing/tables/*` → `test-and-deploy/test-resources/tables-*` (2/2/0)<br>`testing/authorization/*` → `test-and-deploy/test-resources/authorization-*` (2/2/0)<br>`testing/exports-and-imports/*` → `test-and-deploy/test-resources/exports-and-imports-*` (3/3/0)<br>`testing/pages-and-widgets/*` → `test-and-deploy/test-resources/pages-and-widgets-*` (2/2/0) | 0/0 |
| `test-and-deploy/test-actions` | 8 | 8 | 0 | `testing/actions/*` → `test-and-deploy/test-actions/*` (3/3/0)<br>`testing/events-and-notifications/*` → `test-and-deploy/test-actions/events-and-notifications-*` (2/2/0)<br>`testing/accounts/*` → `test-and-deploy/test-actions/accounts-*` (2/2/0)<br>`testing/tenancy/*` → `test-and-deploy/test-actions/tenancy-*` (1/1/0) | 0/0 |
| `test-and-deploy/test-extensions` | 17 | 16 | 0 | `testing/extensions/*` → `test-and-deploy/test-extensions/*` (7/6/0)<br>`testing/mcp/*` → `test-and-deploy/test-extensions/mcp-*` (2/2/0)<br>`testing/http-api/*` → `test-and-deploy/test-extensions/http-api-*` (3/3/0)<br>`testing/assistant/*` → `test-and-deploy/test-extensions/assistant-*` (5/5/0) | 0/0 |
| `test-and-deploy/deployment` | 1 | 1 | 0 | `deployment/deployment/*` → `test-and-deploy/deployment/*` (1/1/0) | 0/0 |
| `test-and-deploy/workers` | 7 | 7 | 0 | `deployment/workers/*` → `test-and-deploy/workers/*` (3/3/0)<br>`deployment/files/*` → `test-and-deploy/workers/files-*` (4/4/0) | 0/0 |
| `test-and-deploy/doctor` | 3 | 3 | 0 | `deployment/doctor/*` → `test-and-deploy/doctor/*` (2/2/0)<br>`deployment/observability/*` → `test-and-deploy/doctor/observability-*` (1/1/0) | 0/0 |
| `test-and-deploy/performance` | 10 | 10 | 0 | `deployment/performance/*` → `test-and-deploy/performance/*` (2/2/0)<br>`concepts/performance/*` → `test-and-deploy/performance/performance-*` (1/1/0)<br>`tables/large-tables/*` → `test-and-deploy/performance/large-tables-*` (6/6/0)<br>`deployment/server-rendering/*` → `test-and-deploy/performance/server-rendering-*` (1/1/0) | 0/0 |
| `test-and-deploy/security` | 3 | 3 | 0 | `deployment/csp/*` → `test-and-deploy/security/csp-*` (3/3/0) | 0/0 |

## Look up

### Reference · `reference`

Lane T80.2. Landing: `reference`. The landing holds the rationale. Sidebar groups: Diagnostics.

| Page | Title | Type | Words | Absorbs | Language |
|---|---|---|---|---|---|
| `reference/index` | Reference | reference | 400 | `reference/index` |  |
| `reference/commands` | Commands | reference | 1,000 | `reference/commands`<br>`extending/generators` → Generator stubs `#generators` |  |
| `reference/configuration` | Configuration | reference | 500 | `reference/configuration`<br>`reference/optional-features` → Optional features `#optional-features` |  |
| `reference/databases` | Databases | reference | 500 | `reference/databases` |  |
| `reference/events` | Events | reference | 500 | `reference/events` |  |
| `reference/filament-map` | Filament map | reference | 1,200 | `reference/filament-map` |  |
| `reference/boot-errors` | Boot and compile errors | reference | 1,200 | `reference/boot-errors`<br>`reference/boot-configuration` → Panel and integrations `#boot-configuration`<br>`reference/boot-actions` → Actions and key bindings `#boot-actions`<br>`reference/compile-errors` → Compile errors `#compile-errors` |  |
| `reference/boot-resources` | Resource boot errors | reference | 1,000 | `reference/boot-resources` |  |
| `reference/boot-forms` | Form and table boot errors | reference | 1,000 | `reference/boot-forms`<br>`reference/boot-tables` → Tables `#boot-tables` |  |

| Samples of | Rust | Go | Scenes | Renamed | Dropped |
|---|---|---|---|---|---|
| `reference/commands` | 2 | 2 | 0 | none | 0/0 |
| `reference/configuration` | 1 | 1 | 0 | none | 0/0 |
| `reference/databases` | 2 | 2 | 0 | none | 0/0 |
| `reference/events` | 1 | 1 | 0 | none | 0/0 |
| `reference/boot-errors` | 2 | 2 | 0 | `reference/compile-errors/*` → `reference/boot-errors/compile-errors-*` (1/1/0) | 0/0 |

## Renderers and protocols · `shared`

Lane T80.5. Landing: `shared`. The landing holds the rationale. Sidebar groups: Wire contract, Renderers, Protocols, Project.

| Page | Title | Type | Words | Absorbs | Language |
|---|---|---|---|---|---|
| `shared/index` | Renderers and protocols | explanation | 400 | `shared/index` | none |
| `shared/schema` | Schema | reference | 500 | `shared/schema`<br>`shared/expressions` → Expressions `#expressions` | none |
| `shared/pages` | Page props | reference | 500 | `shared/pages` | none |
| `shared/records` | Records and queries | reference | 500 | `shared/records`<br>`shared/query` → Query strings `#query` | none |
| `shared/routes` | Routes and responses | reference | 1,000 | `shared/routes`<br>`shared/flash-and-errors` → Flash and errors `#flash-and-errors`<br>`shared/uploads` → Uploads `#uploads` | none |
| `shared/broadcasts` | Broadcasts | reference | 400 | `shared/broadcasts` | none |
| `shared/catalog` | Catalog and icons | reference | 500 | `shared/catalog`<br>`shared/icons` → Icons `#icons` | none |
| `shared/renderer-contract` | Renderer contract | reference | 1,000 | `shared/renderer-contract`<br>`shared/accessibility` → Accessibility `#accessibility` | none |
| `shared/write-a-renderer` | Write a renderer | how-to | 800 | `shared/write-a-renderer`<br>`shared/frontend-conformance` → Conformance `#frontend-conformance` | none |
| `shared/element-contract` | Element and asset module contract | reference | 800 | `shared/element-contract`<br>`shared/asset-module-contract` → Asset modules `#asset-module-contract` | none |
| `shared/javascript-core` | JavaScript packages | reference | 500 | `shared/javascript-core` → @halogenhq/core `#core`<br>`shared/javascript-react` → @halogenhq/react `#react` | none |
| `shared/design-tokens` | Design tokens and CSS hooks | reference | 800 | `shared/design-tokens`<br>`shared/css-hooks` → CSS hooks `#css-hooks` | none |
| `shared/assistant-protocol` | Assistant protocol | reference | 500 | `shared/assistant-protocol` | none |
| `shared/glossary` | Glossary | reference | 1,000 | `shared/glossary` | none |
| `shared/support-policy` | Support policy | reference | 500 | `shared/support-policy`<br>`shared/changelog` → Changelog `#changelog`<br>`shared/security-policy` → Report a vulnerability `#security-policy` | none |
| `shared/contributing` | Contributing | how-to | 800 | `shared/contributing`<br>`reference/contributing` → Develop and check a change `#develop` | none |

No samples.

## Removed

Pages with no home, each with its redirect. The redirect list carries them too.

| Old page | Languages | Why | Redirect | Lane |
|---|---|---|---|---|
| `testing/reference` | Rust, Go | Hand-written API listing. `test-and-deploy/set-up-tests` links `halogen::testing` on docs.rs and `halogentest` on pkg.go.dev. | `test-and-deploy/set-up-tests#test-kit` | T80.2 |
| `reference/server-api` | Rust, Go | Hand-written API listing. The Reference landing links each crate on docs.rs and each package on pkg.go.dev. | `reference#api-documentation` | T80.2 |
| `upgrade/0-3` | Rust | Older guide. It stays at the `v0.5.0` tag and in `CHANGELOG.md`. | https://github.com/halogenhq/halogen/blob/v0.5.0/docs/rust/upgrade/0-3.md | T80.6 |
| `upgrade/0-2` | Rust | Older guide. It stays at the `v0.5.0` tag and in `CHANGELOG.md`. | https://github.com/halogenhq/halogen/blob/v0.5.0/docs/rust/upgrade/0-2.md | T80.6 |

Their regions go with them, Rust/Go: `reference/server-api` (1/1), `upgrade/0-3` (20/0), `upgrade/0-2` (27/0). `samples/upgrade/0-3.rs` and `samples/upgrade/0-2.rs` go with the two guides.

Parts of pages that go:

- `concepts/performance`'s benchmark results move to the bench report. `test-and-deploy/performance` keeps the advice.
- `plugins/reference`'s signatures, and every per-option "on docs.rs" line, give way to docs.rs and pkg.go.dev. Its registration points stay, as a table in `extending/build-a-plugin`.
- The `## Testing` sections of 74 Rust and 74 Go feature pages, with the samples counted under Dropped.

## Anchors to keep

Sources that can't be edited, or that T80.7 would otherwise have to chase, link these. Each page keeps the anchor as a custom one.

| Page | Anchor | Linked from |
|---|---|---|
| `forms/select` | `#enum_options` | `rust/halogen-macros/README.md`, published on crates.io |
| `upgrade/0-5` | `#token-panel` | the 0.5 doctor (`rust/halogen/src/console/doctor.rs`) and `go/ai_access.go` |
| `upgrade/0-4` | `#plugin-boot` | `go/plugin_extensions.go` in the released module |
| `upgrade/0-4` | `#stored-ulids` | `CHANGELOG.md` |
| `upgrade/0-4` | `#store-reads` | `CHANGELOG.md` |
| `integrations/http-api` | `#serve-a-resource-without-pages` | `CHANGELOG.md` |
| `users-and-access/mfa` | `#sign-in-with-a-passkey` | `CHANGELOG.md` |
| `shared/support-policy` | `#laravel-versions` | `README.md` |
| `test-and-deploy/set-up-tests` | `#test-kit` | the redirect from `testing/reference` |
| `reference/index` | `#api-documentation` | the redirect from `reference/server-api` |

## Redirects

`docs/redirects.json` holds 216 entries, one per old URL that moves, written by this outline. T80.1 writes the site's `_redirects` from it, and T80.7 adds each version and each page's Markdown copy.

- `from` and `to` are page URLs below the version: an `index` is its folder, as `tutorial` for `tutorial/index`. A `to` takes the absorbing H2's anchor, since a browser keeps the request's fragment only when the `Location` has none.
- An entry with no `language` holds in both languages, since Rust and Go share every slug that moves. `"language": "rust"` marks a page that only Rust has.
- A `from` under `shared/` is the language-free URL `/docs/<version>/shared/<page>`. A `to` under `shared/` stays in the shared area. A `shared/` page that moves into a section redirects to the Rust rendering, where the language switch keeps the anchor.
- A `to` that starts with `https://` leaves the site.

The outline keeps every slug that something outside `docs/` links to where the page still has that subject, as the audit lists them: `getting-started/installation`, `getting-started/coding-agents`, `resources`, `resources/definition`, `resources/record-stores`, `resources/relation-managers`, `resources/lifecycle-hooks`, `resources/activity-log`, `resources/lenses`, `resources/exports`, `resources/global-search`, `resources/soft-deletes`, `forms`, `forms/select`, `forms/file-upload`, `forms/translatable-fields`, `forms/expressions`, `forms/drafts-and-autosave`, `forms/rich-editor`, `forms/text-input`, `tables`, `tables/saved-views`, `tables/editable-cells`, `tables/reordering`, `actions/bulk-actions`, `widgets/charts`, `users-and-access/mfa`, `users-and-access/social-login`, `users-and-access/impersonation`, `integrations/access`, `integrations/oauth`, `integrations/resource-access`, `integrations/mcp-server`, `integrations/http-api`, `integrations/assistant`, `integrations/screens`, `extending/custom-components`, `panels/languages`, `panels/command-palette`, `reference/configuration`, `reference/filament-map`, `upgrade`, `upgrade/0-5`, `upgrade/0-4`, `shared/schema`, `shared/javascript-core`, `shared/element-contract`, `shared/catalog`, `shared/support-policy`, `shared/contributing`, `shared/glossary`.

Linked slugs that move, because their section folds or their subject joins another page: `getting-started/quickstart`, `getting-started/compatibility`, `getting-started/development`, `tutorial`, `concepts/security`, `concepts/schema-and-renderers`, `concepts/authorization`, `concepts/performance`, `resources/authorization`, `resources/stale-saves`, `resources/imports`, `pages/schema-pages`, `notifications/database`, `realtime/discussions`, `realtime/collaborative-editing`, `realtime/presence`, `tables/progress-column`, `tables/summaries`, `panels/icons`, `forms/markdown-editor`, `forms/code-editor`, `actions/undo`, `tenancy`, `tenancy/billing`, `integrations/providers`, `plugins/build`, `deployment/csp`, `deployment/server-rendering`, `testing`, `reference/server-api`, `upgrade/0-3`, `upgrade/0-2`, `shared/custom-components`, `shared/themes`, `shared/javascript-react`, `shared/frontend-conformance`. Their redirects cover the published crate docs, the released binaries, the blog and `built-in.toml` for good. T80.7 points the editable sources at the new homes.

## Moves across lanes

The lane that owns a page's new home moves the old page in both languages, with its regions and scenes, and deletes the old files. The other lane leaves them alone. The lane that empties an old folder deletes its `meta.json`.

| Old page | New home | From | To |
|---|---|---|---|
| `actions/key-bindings` | `panels/command-palette` | T80.4 | T80.3 |
| `shared/keyboard-shortcuts` | `panels/command-palette` | T80.5 | T80.3 |
| `shared/custom-pages` | `panels/pages` | T80.5 | T80.3 |
| `deployment/realtime` | `panels/realtime` | T80.2 | T80.3 |
| `reference/routes` | `resources/labels-and-urls` | T80.2 | T80.3 |
| `resources/widgets` | `widgets/dashboards` | T80.3 | T80.4 |
| `resources/authorization` | `users-and-access/authorization` | T80.3 | T80.5 |
| `concepts/authorization` | `users-and-access/authorization` | T80.2 | T80.5 |
| `resources/scoping` | `users-and-access/authorization` | T80.3 | T80.5 |
| `forms/field-authorization` | `users-and-access/authorization` | T80.4 | T80.5 |
| `concepts/three-doors` | `integrations/index` | T80.2 | T80.5 |
| `tables/large-tables` | `test-and-deploy/performance` | T80.3 | T80.2 |
| `extending/generators` | `reference/commands` | T80.5 | T80.2 |
| `reference/contributing` | `shared/contributing` | T80.2 | T80.5 |

## Lanes

Old words are the prose that a lane reads and rewrites, in Rust, Go and the shared pages, counted as the audit counts them. Regions and scenes are those that it renames.

| Lane | Sections | Pages | Budget | Old words | Regions renamed (Rust/Go) | Scenes renamed |
|---|---|---|---|---|---|---|
| T80.2 | Get started, Test and deploy, Reference | 28 | 25,600 | 137,065 | 143/142 | 0 |
| T80.3 | Panels, Resources, Tables | 36 | 25,700 | 163,368 | 263/260 | 64 |
| T80.4 | Forms, Infolists, Actions, Widgets | 36 | 23,100 | 163,244 | 225/219 | 106 |
| T80.5 | Users and access, AI and APIs, Extend, Renderers and protocols | 44 | 31,200 | 160,270 | 90/84 | 0 |
| T80.6 | Upgrade guides | 3 | 4,300 | 27,000 | 0/0 | 0 |

- T80.2 has the fewest pages and the most old words per page: the testing reference goes, and seven diagnostics pages become three in the rule-list form.
- T80.3 and T80.4 carry every previewed page, so their pull requests run the previews' scene tests in both Shops on CI.
- T80.5 has the most pages, many of them short lookups in the shared area.
- Run T80.3, T80.4 and T80.5 first and T80.2 after them: the tutorial, How a panel works, the Filament map and the test pages link into every section, so they are written against the new paths.

## Checking the outline

A script outside the repository reads this file and the tree at `main`, and fails when:

- a file of `docs/rust`, `docs/go` or `docs/shared` has no home and no removal, or more than one;
- an absorbed slug names no file, or a new path repeats;
- a region of either Shop or a frozen scene has no new ID, or two get the same one;
- a samples row disagrees with the tree;
- `docs/redirects.json` misses a moved URL, sends one that doesn't move, or points at a page or anchor that the outline lacks;
- a page breaks its type's budget, or the reference pages' median passes 500.
