---
title: Boot checks and errors
description: Panel boot errors and common compiler diagnostics, with their messages, causes and fixes.
type: reference
related:
  - core-concepts/type-safety
  - testing/smoke-tests
  - production/doctor
  - reference/commands
---

As your app starts, each panel checks its renderer, resources, pages, clusters, dashboards, tenancy, plugins and configuration. When something is wrong, the app refuses to start once, with every problem in one report:

```text
the panel at `/admin` can't boot:
- OrderResource and CustomerResource share the slug `orders`, so only the first would be reachable: give each its own
- OrderResource: a create could leave out `customer_id`, whose column the model requires: show the field on create, with no condition that hides or disables it, and make it `required()` or `required_on(Operation::Create)`, give it a `default(..)`, set it with `Hidden::fill_on_create`, or make the column an `Option` or `#[default]`
```

Each section below quotes one message as it reads for Shop, with its cause and its fix. The parts in backticks that name your types, slugs and columns change with your code; the rest is fixed text you can search for.

## Run the check in a test

`halogen:install` writes `tests/panel_boots.rs`, so `cargo test` finds a problem before a deploy does:

```rust,no_run,test_harness {title="tests/panel_boots.rs"}
use laravel::testing::prelude::*;

#[laravel::test]
fn panel_boots(_app: Application) {
    halogen::testing::assert_panel_boots(&app::admin::panel());
}
```

`assert_panel_boots` panics with the same report. Inside `#[laravel::test]` it reads the app's configuration as the boot does, so it also checks the disks, the plugins' config sections and the files in the public directory. An app with several panels calls it once per panel. No database is read: [`halogen:doctor`](commands.md#halogendoctor) compares the panel with the database.

## The renderer and asset modules

### No renderer

```text
no renderer draws its pages: choose one with `.renderer::<R>()`, where `R` is the type that a renderer crate exports
```

The panel names no renderer. Add `.renderer::<halogen_react::React>()` to the panel, and `halogen-react` to your dependencies.

### A renderer ID that cannot name its assets

```text
the renderer React's ID `react/ui` isn't a plain name, such as `fixture`, which its vendor namespace needs
```

A renderer ID names its vendor directory. Set `Renderer::ID` to a plain name such as `react`.

### A renderer of another schema version

```text
the renderer `react` (React) was built for schema version 2, but this Halogen's is version 1: update it to a release built for version 1
```

`halogen` and `halogen-react` come from different releases. Bring them to the same one with `cargo update -p halogen -p halogen-react`.

### A renderer's bundle lacks a file

```text
the renderer `react` (React)'s bundle has no `app.css`: build it, and embed the directory that holds it
```

The renderer's crate embeds a bundle without `app.js`, `app.css`, `fonts.css`, Vite's `manifest.json` or a shared module's entry. It happens to a renderer you build yourself; see [The renderer contract](../extending/renderer-contract.md).

### An asset module for another renderer

```text
the asset module `/build/halogen-extensions.js` is written for the renderer `vue` (Vue), but the panel's renderer is `react` (React): build it for the panel's renderer, as `AssetModule::new::<React>(url)`, or as custom elements
```

Build the module for the panel's renderer, or write its components as [custom elements](../extending/custom-elements.md) and load it with `AssetModule::new::<CustomElements>(url)`.

### An asset module of another schema version

```text
the asset module `/build/halogen-extensions.js` lists schema version 2, but this Halogen's is version 1: rebuild it with the `@halogenhq/core` of this Halogen
```

Install the `@halogenhq/core` and `@halogenhq/react` of your `halogen` release from npm, and rebuild the module with `npm run build:halogen`.

### A component no asset module lists

```text
ProductResource renders the component `StockGauge`, which none of the panel's asset modules lists: register it in one, and list it, as in `AssetModule::new::<R>(url).components(["StockGauge"])`
```

A custom field, column, entry, widget or render hook names a component that the panel's modules don't list. Register it in your [asset module](../extending/asset-modules.md) and list it on the module's `AssetModule`. A custom page's component goes in `.pages([..])`.

### An asset module, stylesheet or theme missing from the public directory

```text
the asset module `/build/halogen-extensions.js` isn't in the public directory, at `/srv/shop/public/build/halogen-extensions.js`: build it before the server starts
```

```text
the theme `/build/halogen/theme.css` isn't in the public directory, at `/srv/shop/public/build/halogen/theme.css`: compile it before the server starts
```

The panel loads a file that hasn't been built. Run `npm run build:halogen` for the module, or the Tailwind CLI command that `make:halogen-theme` printed for the theme, before the server starts. A stylesheet gives the same message with "the stylesheet". A path that isn't under the public directory at all, such as one without a leading `/`, fails with "isn't a path of the public directory".

### A stylesheet on an origin the policy refuses

```text
the stylesheet `https://cdn.example.com/print.css` is on an origin that the panel's Content Security Policy doesn't allow: add it with `content_security_policy(|csp| csp.add(Directive::StyleSrc, [..]))`
```

Allow the origin in the panel's [Content Security Policy](../production/csp.md), or serve the file from `public/`.

## Slugs, paths and labels

### Two resources share a slug

```text
OrderResource and CustomerResource share the slug `orders`, so only the first would be reachable: give each its own
```

Two resources, pages, clusters or dashboards take one path. Set `slug = ".."` on one of them.

### A slug that the panel's own routes take

```text
UploadResource's slug `uploads` is one of the panel's own paths, whose routes would shadow it: give it another
```

The panel keeps these paths: `logout`, `auth`, `email-change`, `impersonation`, `uploads`, `verify-email`, `password`, `database-notifications`, `multi-factor-authentication`, `queued-runs`, `global-search`, the login pages' slugs (`login`, `forgot-password`, `reset-password` and `register` unless set), and `activity` when the panel has an Activity page. The home dashboard also takes the panel's own path and the slugs `actions` and `fields`. See [Routes and query strings](routes.md).

### An empty label

```text
ProductResource has an empty label on the column `sku`: give each a label, as in `.label("Title")`
```

A field, column, filter, action or page title is labelled with an empty string. Give it text, or a key of your [catalog](../panels/languages.md).

### A login page's slug

```text
the login page's slug `sign/in` isn't one path segment of letters, digits, `-` and `_`
```

Give the login page a slug of one segment, such as `sign-in`.

### A home dashboard and a home URL

```text
it has a home dashboard and a `home_url`, which both claim the panel's own path: give the dashboard a slug, or drop the `home_url`
```

`ShopDashboard`'s `SLUG = ""` makes it the panel's home. Drop `.home_url(..)`, or give the dashboard a slug.

### A dashboard without a title

```text
SalesDashboard is at `sales` and has no title, which its page and sidebar item show: give it a `TITLE`
```

A dashboard at a slug of its own is a page in the navigation. Set its `TITLE`.

### A custom page's component

```text
StockReportPage's `COMPONENT` is empty: give it the name that the asset module registers
```

```text
StockReportPage's component `Halogen/StockReport` is in Halogen's own `Halogen/` namespace: give it a name of its own
```

Set `COMPONENT` to the name your asset module registers with `registerHalogenPage`, outside `Halogen/`.

## Navigation and clusters

### Shell options that leave no place for navigation

```text
it has `top_navigation` and `without_topbar`, but the top navigation shows in the topbar
```

```text
it has `top_navigation` and `without_navigation`: drop one of them
```

```text
it has `without_navigation` and `without_topbar`, which leave its user menu no place: keep one of the sidebar and the topbar
```

These settings remove the place another setting needs. Keep the topbar for `top_navigation()`, or keep the sidebar when calling `without_topbar()`.

### A navigation item without a URL

```text
a navigation item has no URL: give it one, as in `NavigationItem::new("Reports").url("/reports")`
```

A link has no destination. Set `.url("/reports")`, or use `NavigationItem::resource::<ProductResource>()` for a resource.

### A navigation item names an unregistered resource

```text
a navigation item names `ProductResource`, which the panel doesn't register: add it with `resource` or `page`
```

Register the destination with `.resource::<ProductResource>()` or the page with `.page::<P>()`.

### Two navigation items name one resource

```text
two navigation items name `ProductResource`: keep one
```

The panel has two explicit items for the same resource. Remove one `navigation_item(..)` call.

### An item is its own parent

```text
the navigation item `ProductResource` is its own parent
```

Remove its `.parent_item::<ProductResource>()`, or choose another registered item.

### An item's parent is absent

```text
the parent of the navigation item `ProductResource`, `CategoryResource`, isn't a resource or a page that the panel registers
```

Register the parent with `.resource::<CategoryResource>()`.

### An item and its parent have different groups

```text
the navigation item `ProductResource` is in another group than its parent `CategoryResource`: put it in its parent's group
```

Give both items the same `.group(..)`.

### Navigation nested more than one level

```text
the parent of the navigation item `ProductResource`, `CategoryResource`, is itself under another item: the navigation nests one level
```

Remove the parent's `parent_item` setting, or move the child under the top-level item.

### A cluster has an empty label

```text
the cluster `CatalogCluster` has an empty label: give it a title
```

Give the cluster's `navigation_label` and `breadcrumb` nonempty text.

### Two clusters share a slug

```text
the clusters `CatalogCluster` and `SalesCluster` share the slug `catalog`: give one another
```

Give one cluster another `slug` in its `#[halogen::cluster(..)]` attribute.

### A nested resource joins a cluster

```text
the resource `order-items` is nested under a parent's records and joins the cluster `SalesCluster`: its pages live under its parent record, so let its parent join the cluster instead
```

Remove `cluster = SalesCluster` from the nested resource and set it on the parent resource.

### A clustered resource lacks its prefix

```text
the resource `products` joins the cluster `CatalogCluster`, whose resources' slugs start with `catalog/`
```

Use the cluster prefix in a hand-written resource's slug, such as `catalog/products`. The resource macro supplies the prefix for you.

## Relationships

### A relationship to a model without a resource

```text
the `products` resource's `category_id` relates to a model that the panel has no resource for: add that model's resource, whose query scope and policy bound the records it offers and writes
```

A relationship select, filter or column offers records of a model that the panel has no resource for, so no scope or policy would bound them. Add the related model's resource to the panel, as Shop's `CategoryResource` is for `Select::tree(Product::category_id, ..)`. A schema page's or a dashboard's relationship select fails the same way, naming the page.

### A relation manager of a model without a resource

```text
the `customers` resource's relation manager of `orders` manages records of a model that the panel has no resource for: add that model's resource, whose query scope and policy the manager's records keep to
```

Add the related model's resource to the panel.

### An action's select has no matching form select

```text
ProductResource's form has no relationship select of the same column and title as the action `change-category`'s `category_id`: an action's relationship select chooses among the records that the form's does
```

An action's relationship select needs the resource form's scope and policy. Add the same `Select::relationship(Product::category_id, Category::name)` to the form.

### A relationship select over a column no relation holds

```text
OrderResource's relationship select of `customer_id` writes a related record's key in a column that no `#[belongs_to]` relation of Order holds its key in: choose the relation's foreign key, as in `Select::relationship(Post::user_id, User::name)`
```

Bind the select to the foreign key of a `#[belongs_to]` relation, as `Select::relationship(Order::customer_id, Customer::name)` with `customer: BelongsTo<Customer>` on the model.

## Forms

### A column the macro cannot project

```text
ProductResource can't show `sku` on the list page: write its column as `Product::sku` in `table()`
```

Write `Product::sku` directly in `table()`. The edit-page variant asks for the column in `form()`.

### A unique rule cannot read the column type

```text
ProductResource can't check that `sku` is unique: `Rule::unique` can't look up its column's type
```

Use a column type supported by `Rule::unique`, or replace `.unique()` with a custom rule.

### Live fields outside a resource form

```text
ShopDashboard's filters can't run the `after_state_updated` of `status`: only a resource's create and edit forms send their state
```

Remove `.after_state_updated(..)` from the dashboard filter. Put the hook on a resource form field.

### The same form action appears twice

```text
ProductResource's form has the form action `generate-sku` twice: show it once
```

Keep one `.suffix_action::<GenerateSku>()` placement for that server action in the form.

### A create could leave out a required column

```text
OrderResource: a create could leave out `customer_id`, whose column the model requires: show the field on create, with no condition that hides or disables it, and make it `required()` or `required_on(Operation::Create)`, give it a `default(..)`, set it with `Hidden::fill_on_create`, or make the column an `Option` or `#[default]`
```

A column that is neither an `Option` nor `#[default]` would get no value from some create, and the `INSERT` would fail for the user. Do one of the things the message lists. See [Validate input](../forms/validation.md).

### A field the resource can't save

```text
ProductResource can't save the form field `sku`: write its column as `Product::sku` in `form()`
```

The macro saves the columns it sees written as `Product::sku` inside `form()`. Write the column that way, not through a variable or a helper the macro can't read.

### An invalid regex

```text
ProductResource: `sku` has an invalid regex `[A-Z`: regex parse error:
    [A-Z
    ^
error: unclosed character class
```

Fix the pattern. The panel compiles each `regex` as it builds the form.

### Conditions that read one another

```text
ProductResource: the conditions that hide or disable `price`, `stock` read one another in a cycle (`price` → `stock` → `price`), so the form could never settle which fields it submits: a field's `visible_when`, `hidden_when` and `disabled_when` can't read the field itself, nor a field whose own conditions read it
```

Break the cycle: let one of the fields show without reading the other. See [Show, hide and disable fields](../forms/conditions.md).

### A file field's names in a column no field writes

```text
ProductResource: `images` keeps its files' names in `image_names`, which no field of the form writes: add `Hidden::new(..)` of that column beside it
```

Add the file-names column to the model, bind it with `Hidden::new(..)` beside the `FileUpload`, and pass that column to `.store_file_names_in(..)`.

### A rule for a column the form lacks

```text
ProductResource's `rules` checks `sku`, which the form has no field for, so the rule never sees a value that the form writes: add the field, or remove the rule
```

### A field named `version`

```text
ProductResource can't show a field named `version`: the edit page's record holds the record's version there. Add `without_version_check` to `#[halogen::resource]`
```

The [stale-save check](../resources/stale-saves.md) sends the record's version as `version`. Rename the column, or turn the check off.

### A collaborative field without its drafts

```text
the `products` resource's `description` is collaborative, whose drafts the panel keeps: add `collaboration_drafts::<S>()` to the panel, with the model that `halogen:install --collaboration` writes
```

Run `laravel halogen:install --collaboration` and add `.collaboration_drafts::<CollaborationDraft>()` to the panel. See [Write rich text together](../realtime-and-collaboration/collaborative-editing.md).

## Tables

### A method that a tab, sort, search or filter names

```text
OrderResource can't apply `Tab::query("pending")`: add a `#[tab("pending")]` method
```

```text
OrderResource's `#[tab("pending")]` method applies nothing: add `Tab::query("pending")` to `table()`
```

The table names a method the resource doesn't have, or the resource has a method nothing names. Add the method, or the call. The same pair exists for `Sort::using` and `#[sort]`, `Table::search_using` and `#[search]`, `TernaryFilter::query` and `#[ternary]`, and `QueryFilter::new` and `#[filter]`. An unused `#[filter]` method says "applies no filter" rather than "applies nothing".

### A relation hidden from the macro

```text
ProductResource can't filter through `category`: write its relation as `Product::category` in `table()`
```

Write `SelectFilter::relationship(Product::category, Category::name)` directly in `table()`.

### A search column hidden from the macro

```text
ProductResource can't search `sku`: write its column as `Product::sku` in `table()`
```

Name `Product::sku` directly in the table definition.

### An engine mode hidden from the macro

```text
ProductResource searches its search engine only when `table()` names `SearchMode::Engine` itself
```

Write `.search_mode(SearchMode::Engine)` directly in `table()`.

### A column action absent from the row actions

```text
OrderResource's `number` column runs `mark-as-shipped` on a click, which isn't among its `record_actions`
```

Include `MarkAsShipped` in `record_actions`, or remove the column's `.action::<MarkAsShipped>()`.

### An empty-state action absent from the header

```text
ProductResource's table offers `create` in its empty state, which isn't among its `index_header_actions`
```

Include `CreateAction` in `index_header_actions`, or remove `.empty_state_action::<CreateAction>()`.

### A filter laid out twice

```text
ProductResource's filters form lays the `status` filter out twice
```

Keep `Product::status` in one group of `.filters_form_schema(..)`.

### A layout names an absent filter

```text
ProductResource's filters form lays out a `status` filter, which isn't among its table's filters
```

Add the status filter to `.filters((..))`, or remove it from `.filters_form_schema(..)`.

### A polling toggle without polling

```text
OrderResource's `with_polling_toggle()` toggles nothing: add `poll(..)` to the table
```

Set `.poll(Duration::from_secs(15))`, or remove `.with_polling_toggle()`.

### A count limit on a list that does not count

```text
OrderResource counts no records, which `simple_paginate()` pages without: remove `count_limit(500)` or `simple_paginate()`
```

Keep `.count_limit(500)` with numbered pagination, or remove it. The same check names `cursor_paginate()`, `infinite_scroll()` or `without_pagination()` when used.

### One page combined with a cursor

```text
OrderResource shows its records on one page, which pages by no cursor: remove `without_pagination()` or `infinite_scroll()`
```

Keep one pagination mode. Calling `.cursor_paginate()` after `.without_pagination()` gives the same message with `cursor_paginate()`.

### Full-text relevance combined with a cursor

```text
ProductResource orders what its full-text search finds by relevance, which `cursor_paginate()` can't page by: remove `search_mode(SearchMode::FullText)` or `cursor_paginate()`
```

Use numbered pagination with `.search_mode(SearchMode::FullText)`, or choose another search mode. The check also applies to `.infinite_scroll()`.

### An editable column without its form field

```text
ProductResource's ToggleColumn `featured` writes through the form's field of its name, which the form must have and its edit page write
```

An editable cell saves through the form field of its column's name, under that field's rules. Add `Toggle::new(Product::featured)` to the form, writable on the edit page. See [Edit records in the table](../tables/editable-cells.md).

### A cursor-paginated table sorted by a nullable column

```text
OrderResource can't sort by `shipped_at`: a cursor-paginated table can't sort by a column that holds NULL. Remove `sortable()` or `cursor_paginate()`
```

A cursor holds the sorted columns' values, which a `NULL` breaks. Sort by a column that holds none, or page by number. The same table also refuses a sort through a method, a sort by a count, a group by a nullable column and groups ordered by `labels(..)`. See [Paginate and count](../tables/pagination.md).

### Cursor groups ordered by labels

```text
OrderResource can't order its `status` groups by their labels: a cursor-paginated table orders by columns alone. Remove the group's `labels(..)` or `cursor_paginate()`
```

Remove `.labels(..)` from the group, or use numbered pagination.

### Cursor groups on a nullable column

```text
OrderResource can't group by `shipped_at`: a cursor-paginated table can't order by a column that holds NULL. Remove the group or `cursor_paginate()`
```

Group by a non-null column, such as `Order::status`, or use numbered pagination.

### A cursor sort through a method

```text
OrderResource can't sort by `by_total`: a cursor-paginated table can't sort through a method. Remove `Sort::using("by_total", ..)` or `cursor_paginate()`
```

Use a column sort or numbered pagination.

### A cursor sort by a count

```text
CustomerResource can't sort by `orders_count`: a cursor-paginated table can't sort by a count. Remove `sortable()` or `cursor_paginate()`
```

Remove `.sortable()` from the count column, or use numbered pagination.

### A page larger than the selection cap

```text
OrderResource can't show 2000 records a page: no page may hold more than the 1000 that a selection may. Lower the page size or raise `max_selectable_records`
```

### A client-side table the browser can't serve

```text
CategoryResource can't sort by `products_count` in the browser, which sorts a column by its own values: remove its sort's method or columns, or `client_side()`
```

A [client-side table](../tables/client-side.md) sends every record at once, at most its row cap, and sorts and searches in the browser. It refuses groups, a sort or search through a method, a search of a column it doesn't show, and a selection cap above its row cap.

### A client-side selection above the row cap

```text
CategoryResource sends its records to the browser at once, at most 1000: lower `max_selectable_records(2000)` or remove `client_side()`
```

Keep `.max_selectable_records(..)` at or below 1000, or remove `.client_side()`.

### Client-side groups

```text
CategoryResource can't group its records in the browser: remove `groups(..)` or `client_side()`
```

Keep server-side grouping, or remove `.groups(..)`.

### Client-side search through a method

```text
ProductResource can't search through `by_sku` in the browser: remove `search_using("by_sku")` or `client_side()`
```

Use the browser's column search with `.client_side()`, or keep the search method on a server-side table.

### Client-side search of an absent column

```text
ProductResource can't search `sku` in the browser, which searches the values that its columns show: show it in a column or remove `client_side()`
```

Add `TextColumn::new(Product::sku)` to the table, or remove `.client_side()`.

### A search mode on a client-side table

```text
ProductResource searches in the browser, which leaves its search mode unused: remove `search_mode(SearchMode::FullText)` or `client_side()`
```

Use the browser's contains search, or keep `.search_mode(SearchMode::FullText)` on a server-side table.

### A search mode that goes unused

```text
ProductResource searches through `by_sku`, which leaves its search mode unused: remove `search_using("by_sku")` or `search_mode(SearchMode::FullText)`
```

Keep one of the two. See [Search a table](../tables/search.md).

### A trashed filter without soft deletes

```text
OrderResource's `TrashedFilter` lists the trash, and the resource deletes its records for good: soft-delete them with `soft_deletes = Order::deleted_at`
```

Add an `Option<Timestamp>` column and `soft_deletes = Order::deleted_at`, or remove the filter. See [Delete, trash and restore records](../resources/soft-deletes.md).

## Tables backed by a source

These messages name the owner and the full Rust path of its `TableSource`. In these examples, the source is `app::admin::sources::RecentOrders`, with rows keyed by `id`.

### A source cannot sort a column

```text
RecentOrders sorts by `number`, which its source `app::admin::sources::RecentOrders` doesn't sort by
```

Include `number` in `TableSource::SORTABLE` and handle it in the source query, or remove `.sortable()` from that column.

### A paginated source cannot sort its key

```text
RecentOrders pages its rows, but its source `app::admin::sources::RecentOrders` doesn't sort by the row's key `id`, which keeps each row on one page
```

Include the row's `KEY` in `TableSource::SORTABLE` and apply that final sort in the source query.

### An unpaginated source cannot finish its sort

```text
RecentOrders's source `app::admin::sources::RecentOrders` sorts, but not by the row's key `id`, with which every sort ends
```

Include `id` in `TableSource::SORTABLE`, or offer no sorts on the unpaginated table.

### A source cannot search

```text
RecentOrders searches, which its source `app::admin::sources::RecentOrders` doesn't
```

Implement the search and set `TableSource::SEARCHABLE = true`, or remove searchable columns.

### A source cannot apply a filter

```text
RecentOrders has the filter `status`, which its source `app::admin::sources::RecentOrders` doesn't apply
```

Include `status` in `TableSource::FILTERABLE` and apply it in the query, or remove the filter.

## Imports

### An import without columns

```text
CustomerResource: the import has no columns: add them with `columns`
```

Declare the import's `.columns([..])`.

### An imported column without a form field

```text
CustomerResource: the import writes `email` through the form, which has no field for it: add one
```

Add `TextInput::new(Customer::email)` to the resource form, or remove the import column or fill.

### Duplicate import columns

```text
CustomerResource: the import has two `email` columns
```

Keep one `ImportColumn::new(Customer::email)`.

### A fallback on an ordinary import column

```text
CustomerResource: the import column `email` has a fallback, which only a relationship column takes
```

Remove `.fallback(..)` from the ordinary column, or use a relationship import column.

### An update-only import without a resolver

```text
CustomerResource: the import only updates records, which it finds by `resolve_record`: add it
```

Set `.resolve_record(Customer::email)` on the import.

### An import resolver absent from its columns

```text
CustomerResource: the import resolves records by `email`, which it doesn't import: add an `ImportColumn` for it
```

Add `ImportColumn::new(Customer::email)` to `.columns([..])`.

## Actions and key bindings

### An action in a place that can't run it

```text
OrderResource's `index_header_actions` shows `mark-as-shipped`, which runs on a record, and the page has none: show it in `record_actions`, `edit_header_actions` or `view_header_actions`
```

```text
OrderResource's `record_actions` shows `sync-orders`, which runs on no record: show it in a page's header actions or in `toolbar_actions`
```

Move the action to a place of its kind. See [Place actions on pages](../actions/placing-actions.md).

### Two actions bind one key

```text
OrderResource's actions `mark-as-shipped` and `cancel-order` both bind `alt+shift+s` on one page: give each its own
```

A list page holds its rows' actions and its header's; each other page holds its header's. Give one of the actions another binding.

### An action takes one of the panel's keys

```text
OrderResource's action `mark-as-shipped` binds `mod+k`, which opens the command palette: give it another key
```

`mod+k` opens the command palette, `?` the shortcut sheet, and `mod+s` saves the form on the create and edit pages. See [Keyboard shortcuts](keyboard-shortcuts.md).

### Enter alone

```text
OrderResource's action `mark-as-shipped` binds `enter`, which also presses the focused button: hold `mod` or `alt` with it, as in `KeyBinding::primary(Key::Enter)`
```

### Punctuation with Alt or Shift

```text
OrderResource's action `mark-as-shipped` binds `alt+.`, which the browser can't match yet: UI SDK matches `,`, `.` and `/` only by the character they type, which Alt and Shift change (https://github.com/vercel-labs/ui/issues/1974): give it another key
```

Bind a letter or a digit, which match by their physical key.

### A bulk action with key bindings

```text
OrderResource's bulk action `mark-selected-as-shipped` has key bindings, which no shortcut runs: a bulk action runs on the selected records, so remove them
```

### Form actions outside a form that runs them

```text
StockReportPage's read-only form can't run the form actions `generate-sku`: only a resource's create and edit forms and the form of a schema page that submits run them
```

### Impersonation without the panel's support

```text
the `users` resource's `ImpersonateAction` acts as another user, which the panel's impersonation does: add `impersonation()` to the panel
```

See [Impersonate users](../users-and-access/impersonation.md).

## Features that need another

### An import or a queued export without database notifications

```text
the `customers` resource's import tells its user how it went in a database notification: add `database_notifications` to the panel
```

```text
the `orders` resource's export is queued, or writes an XLSX file, whose link a database notification sends: add `database_notifications` to the panel
```

Run `laravel halogen:install --notifications` and add `.database_notifications::<DatabaseNotification>()` to the panel. See [Database notifications](../notifications/database.md). Discussions need them too.

### Multi-factor authentication without a profile

```text
it has multi-factor authentication but no profile, where users turn it on and off: add one with `.profile::<EditProfile>()`
```

Write a profile with `laravel make:halogen-page EditProfile --profile`. See [Multi-factor authentication](../users-and-access/mfa.md).

### Social login without providers

```text
its social login has no providers: pass at least one, such as `Provider::github()`
```

An empty `social_login(..)` has no button to show. Pass a provider such as `Provider::github()`.

### A social login provider listed twice

```text
its social login offers the provider `github` twice: list each provider once
```

Remove the duplicate provider from `social_login(..)`.

### Duplicate second-factor provider IDs

```text
its multi-factor authentication has two providers with the ID `app`, which the challenge can't tell apart: give each its own
```

List each provider once, and give a custom provider its own `id()` result.

### Social login without a login page

```text
it has a social login and no login page, where its buttons show: drop `without_login()`
```

### Database notifications that poll too often

```text
the database notifications can't poll more often than every millisecond
```

Set `database_notifications_polling_interval` to at least `Duration::from_millis(1)`.

### An Activity page without an activity log

```text
the Activity page lists the panel's activity log: call `activity_log::<S>()` first
```

Register the store with `activity_log::<ActivityEntry>()` before `activity_log_page(..)`.

### The global search

```text
the global search can't wait more than 5 seconds for the typing to stop
```

```text
the global search needs a key binding that opens the palette
```

Lower `global_search_debounce`, or give `global_search_key_bindings` at least one binding.

### A retention without its store

```text
the retention prunes the panel's activity log: call `activity_log::<S>()` first
```

`activity_log_retention` comes after `activity_log::<ActivityEntry>()`. `collaboration_draft_retention` needs `collaboration_drafts::<S>()` the same way.

### Discussions without database notifications

```text
discussions notify through the panel's database notifications: call `database_notifications::<S>()` first
```

Call `.database_notifications::<DatabaseNotification>()` before `.discussions::<DiscussionMessage>()`.

### Discussion emails without discussions

```text
the discussions' mail sends their notifications: call `discussions::<S>()` first
```

Call `.discussions::<DiscussionMessage>()` before `.discussion_mail([DiscussionReason::Mention])`.

### A user menu item without a URL

```text
a user menu item has no URL: give it one, as in `MenuItem::new("Billing").url("/billing")`
```

Set `.url(..)` on each link in `.user_menu_items([..])`.

### Duplicate user menu actions

```text
the user menu has the action `refresh-account` twice
```

Keep one occurrence of each typed action in the user menu.

## Tenancy

### A resource that doesn't say whose its records are

```text
the `orders` resource doesn't say whose its records are, in a panel whose tenants are `Store`: own them with `tenant = Store, tenant_ownership_relationship = ..`, or share them between every tenant with `without_tenant_scope`
```

Every resource of a panel with tenants either belongs to a tenant or is shared. See [Multi-tenancy](../panels/tenancy.md).

### A tenant-owned resource in a panel without those tenants

```text
the `orders` resource's records belong to a `Store`, and the panel has no tenants: name them with `.tenant::<Store>()`, or remove `tenant` from the resource
```

A panel with tenants of another model fails with "and the panel's tenants are `Warehouse`".

### A field, column or filter over the tenant's column

```text
OrderResource's form field `store_id` writes the column `store_id`, which holds the record's tenant: the panel writes it from the request's tenant, so remove the field
```

The same check refuses an editable column or a searchable column over the tenant's column, and a filter by it. The list already keeps to the request's tenant.

### Ownership through a parent

```text
OrderItemResource is owned through `product_id`, which isn't a `#[belongs_to]` relation: a record is owned through the one parent record that its foreign key names
```

```text
the `order-items` resource's records are owned through `order`, and the panel has no resource of `Order` whose records a `Store` owns: add one, whose condition the records keep to
```

```text
OrderItemResource checks that `sku` is unique, across every tenant, since its records are owned through `order`: own them by a column of the tenant's key, or check the value with a rule of its own
```

### Tenants with guest access

```text
it has tenants and guest access, but a guest belongs to no tenant, under which the panel's pages answer: drop `guest_access()`
```

### Tenant settings without tenants

```text
it sets `tenant_menu_items` without tenants: name them with `.tenant::<T>()`
```

### A slug attribute of another model

```text
its tenant slug attribute `name` is a column of `Product`, not of its tenants' `Store`
```

Pass a column of the tenant model to `.tenant_slug_attribute(..)`.

### A tenant menu item without a URL

```text
a tenant menu item has no URL: give it one, as in `MenuItem::new("Style guide").url("/style-guide")`
```

Set `.url(..)` on the tenant menu link.

### Duplicate tenant menu actions

```text
the tenant menu has the action `switch-store` twice
```

List each typed action once in `.tenant_menu_items([..])`.

### A tenant route prefix with several segments

```text
the tenants' route prefix `stores/current` isn't one path segment of letters, digits, `-` and `_`
```

Set `tenant_route_prefix("stores")` to a single segment.

### An invalid billing slug

```text
the tenants' billing route slug `account/billing` isn't one path segment of letters, digits, `-` and `_`
```

Set `tenant_billing_route_slug("billing")` to a single segment.

### A tenant domain

```text
its tenant domain `shop.example.com` isn't a host with one `{tenant}` label, such as `{tenant}.example.com`
```

```text
its tenants answer on their own hosts, `{tenant}.example.com`, where `tenant_route_prefix` has no path to shape: drop it, and find the tenants by their model's route key, as `#[model(route_key = "slug")]` sets it
```

See [Serve tenants on their own domains](../panels/tenant-domains.md).

### A subscription that nothing confirms

```text
the panel says whether a tenant's subscription is required, which no billing provider confirms: add one with `.tenant_billing_provider(provider)`
```

Register the provider with `.tenant_billing_provider(provider)`. See [Require a subscription](../panels/tenant-billing.md).

### A billing provider for another model

```text
its billing provider bills `Customer`, not its tenants' `Store`
```

Implement `BillingProvider<Store>` for the provider passed to `tenant_billing_provider(..)`.

### A billing slug taken by another page

```text
its billing page is at `orders` under a tenant, which a resource or a page takes too: give the one or the other another slug, as with `tenant_billing_route_slug`
```

Choose another slug with `tenant_billing_route_slug("billing")`.

## Files and configuration

### A files disk that isn't configured

```text
the panel's files disk is `uploads`, which the `filesystems` configuration doesn't have: add the disk, or name another
```

### A public files disk

```text
the panel's files disk is `public`, a public disk, from which anyone with a file's URL would download the users' uploads, exports and failed import rows: name a private disk, such as `local`, or allow it with `Panel::allow_public_files_disk`
```

The panel's files disk, and the disks of exports and imports, must be private. See [Store uploads and files](../production/files.md).

### A plugin's config section isn't set

```text
the `reviews` plugin: its config section `ReviewsConfig` isn't set: derive `laravel::config::Section` for it, and discover it from the plugin crate's service provider
```

See [Configuration and environment](configuration.md#a-plugins-config-section).

## Languages and time zones

### A locale without messages

```text
the panel's locale `vi` has no messages: add them with `Panel::translations("vi", ..)`
```

### Translations of keys Halogen doesn't have

```text
the `vi` translations name messages that Halogen doesn't have: `resources.craeted`
```

Fix the key; [Translation keys](translation-keys.md) lists the groups. A JSON value that isn't an object of strings fails with "aren't a JSON object of messages".

### An app catalog that misses a locale or a key

```text
the `ShopText` catalog has no `vi` messages, a locale of the panel: add them to its `#[catalog(..)]`
```

```text
the `ShopText` catalog's `vi` messages lack `low_stock`
```

```text
the `ShopText` catalog's `vi` messages name keys that it doesn't declare: `low_stok`
```

### A time zone the database lacks

```text
the panel's time zone: `Asia/Saigon City` isn't a time zone of the IANA database, such as `Asia/Ho_Chi_Minh`: failed to find time zone `Asia/Saigon City` in time zone database
```

## Plugins

### A plugin of another schema version

```text
the `reviews` plugin (Reviews) was built for schema version 2, but this Halogen's is version 1: update it to a release built for version 1
```

### Two plugins share an ID

```text
the plugins Reviews and ProductReviews share the ID `reviews`: give each its own
```

Adding one plugin twice fails with "is added twice: add it once".

### A plugin module without a schema declaration

```text
the `reviews` plugin's asset module `/build/reviews.js` doesn't say which schema version its bundle was built for: list it, as in `.schema(1)`
```

The module omits its bundle's version. Add `.schema(halogen::schema::VERSION)` when building the plugin's `AssetModule`.

### A plugin module with a different schema declaration

```text
the `reviews` plugin says its bundle was built for schema version 1, but its asset module `/build/reviews.js` lists version 2: rebuild the bundle with the `@halogenhq/core` of this Halogen, and set the plugin's `SCHEMA` and the module's `schema` to its version
```

Rebuild the module against the matching core package, then align `Plugin::SCHEMA` and the module's `.schema(..)`.

### A component the plugin's modules don't list

```text
the `reviews` plugin's ProductResource renders the component `RatingStars`, which none of the plugin's asset modules for the renderer `react` or for custom elements lists: register it in one, and list it, as in `AssetModule::new::<React>(url).components(["RatingStars"])` or `AssetModule::new::<CustomElements>(url).components(["RatingStars"])`
```

A plugin's problems start with "the `reviews` plugin:", so you know whose they are. See [Build a plugin](../extending/build-a-plugin.md).

## Several panels

### An invalid panel domain

```text
its domain `https://shop.example.com` isn't a host, such as `write.example.com`
```

Pass the host alone: `.domain("shop.example.com")`.

### Duplicate panel IDs

These checks stop the app rather than one panel:

```text
two panels of the users `User` have the ID `admin`: give each its own with `.id::<W>()`
```

Give each panel its own ID type with `.id::<Wholesale>()`.

### Duplicate paths and domains

```text
the panels `admin` and `wholesale` are both at `/admin`: give each its own path or domain
```

Give the panels different `.path(..)` or `.domain(..)` values.

### An ID set after its pages

```text
`.id::<Wholesale>()` comes right after `Panel::new`, but its pages came before it, bound to the panel `admin`: call `.id` first
```

Move `.id::<Wholesale>()` directly after `Panel::new(..)`. See [Run several panels](../panels/multiple-panels.md).

## Dashboards and record pages

### A widget restricted to a resource page on a dashboard

```text
ShopDashboard's widget `shop-overview` is placed on a resource's page with `on`, but a dashboard shows each of its widgets: leave `on` to a resource's header and footer widgets
```

Remove `.on(..)` from the dashboard widget's configuration.

### A unique dashboard filter

```text
ShopDashboard's filters can't have `number`: a `unique` rule needs a table
```

Remove `.unique()` from the filter. A filter narrows records and writes none.

### A record page takes a reserved slug

```text
PackingSlipPage takes the path of one of the record's own routes: give it another slug
```

Choose a page slug such as `packing-slip`.

### A record page uploads files

```text
PackingSlipPage can't show a file field: a record page takes no uploads, so its record's edit page edits the files
```

Place `FileUpload` on the resource's edit form.

### A record page needs a resource-only field

```text
PackingSlipPage can't show `customer_id`: a relationship select needs a resource of its records, which a page hasn't
```

Use the resource's edit form for the relationship select. The same check names "a `unique` rule needs a table" for `.unique()` and `a select whose options follow another field needs a resource to serve them` for dependent options.

### A conditional relation manager used as a page

```text
CustomerResource's relation page `orders` has `is_visible`, which a page of the record's sub-navigation can't follow: show it as a tab of `relation_managers` instead
```

Place the manager in `relation_managers` rather than `record_sub_navigation`.

### Duplicate sub-navigation pages

```text
OrderResource's sub-navigation lists `edit` twice
```

Keep one entry for each page in `record_sub_navigation`.

## Nested resources

### A nested resource needs live state

```text
OrderItemResource can't show `quantity`: its `after_state_updated` needs the form's state, which a nested resource's form doesn't send
```

Remove `.after_state_updated(..)` from the nested resource form.

### A nested resource needs an options route

```text
OrderItemResource can't show `product_id`: its options need a route of the resource's, which a nested resource hasn't
```

Use a non-relationship field without dependent options, or place the resource outside its parent's record pages.

### A nested resource runs form actions

```text
OrderItemResource's form can't run a form action on the server: a nested resource's form doesn't run them
```

Remove server form actions from the nested resource form.

### A nested resource uploads files

```text
OrderItemResource can't show a file field: a nested resource takes no uploads
```

Remove `FileUpload` from the nested resource form.

### A nested resource edits cells

```text
OrderItemResource can't edit its records in its table: a nested resource's records are edited on their pages
```

Use `TextColumn` or another display column and edit the record on its edit page.

### A nested slug shadows a record route

```text
OrderItemResource's slug `create` is one of its parent record's own routes: give it another
```

Set `slug = "items"` on the nested resource attribute.

## Common compile errors

Most mistakes never reach the boot: the compiler rejects them, and Halogen's diagnostics name the fix.

### A model without `halogen::columns!`

```text
error[E0277]: `Product` has no `halogen::columns!` line, so Halogen's builders can't reach its columns
```

Add `halogen::columns!(Product);` under the model's struct. Each of its columns then reports "isn't a column of `_`" until you do.

### A component that doesn't fit the column

```rust,compile_fail,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, Toggle};

use crate::models::Product;

fn form(form: Form<Product>) -> Form<Product> {
    form.components((Toggle::new(Product::name),))
}
# fn main() {}
```

```text
error[E0277]: a boolean component can't show a column of type `String`
```

The note lists what fits: `Toggle`, `Checkbox`, `Radio::boolean`, `ToggleButtons::boolean` and `IconColumn::boolean` take a `bool` column. `TextInput` on a `bool` says "a text input can't edit a column of type `bool`", and a date component on text says "a date component can't show a column of type `String`".

### A policy without a method

```text
error[E0277]: `ProductPolicy` lacks a method that `#[halogen::resource]` authorizes with
```

A resource's policy needs `view_any`, `create`, `update` and `delete`, and `restore` and `force_delete` with `soft_deletes`. Each returns `bool`, `Access`, or a `laravel::Result` of either, and may be `async`. See [Policy methods](../users-and-access/policies.md).

### An action of another resource

```text
error[E0277]: `MarkAsShipped` isn't an action of `ProductResource`
```

`MarkAsShipped` implements `Action<OrderResource>`, so only the orders' places list it. An action struct without `#[derive(halogen::Action)]` fails with "has no action name".

### A column of another model

```text
error[E0277]: `laravel::model::Column<Order, String>` isn't a column of `Product`
```

A relationship's column is its related model's: write `TextColumn::relationship(Product::category, Category::name)`.

## See also

- Concept: [What the compiler and the boot check catch](../core-concepts/type-safety.md)
- How-to: [Check a release with `halogen:doctor`](../production/doctor.md)
- How-to: [Smoke-test every resource](../testing/smoke-tests.md)
- Reference: [Routes and query strings](routes.md)
