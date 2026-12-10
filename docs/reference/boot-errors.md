---
title: Boot checks and errors
description: Panel boot diagnostics and common compiler errors, with causes and fixes.
type: reference
related:
  - core-concepts/type-safety
  - testing/smoke-tests
  - production/doctor
  - reference/commands
---

The boot check refuses a panel whose declarations don't agree, and it reports every problem it finds at once.

```text
the panel at `/admin` can't boot:
- OrderResource and CustomerResource share the slug `orders`, so only the first would be reachable: give each its own
- OrderResource: a create could leave out `customer_id`, whose column the model requires: show the field on create, with no condition that hides or disables it, and make it `required()` or `required_on(Operation::Create)`, give it a `default(..)`, set it with `Hidden::fill_on_create`, or make the column an `Option` or `#[default]`
```

The diagnostics below use Shop's names; yours carry your application's types, paths and columns. The compiler diagnostics at the end cover mistakes refused before the panel boots. [What the compiler and the boot check catch](../core-concepts/type-safety.md) explains where one check ends and the other begins.

## Run the check in a test

The installer writes a test that runs the panel's check against the application's configuration:

```rust,no_run,test_harness {title="tests/panel_boots.rs"}
use laravel::testing::prelude::*;

#[laravel::test]
fn panel_boots(_app: Application) {
    halogen::testing::assert_panel_boots(&app::admin::panel());
}
```

`assert_panel_boots` panics with the boot report. In a `#[laravel::test]` it checks the configured disks, plugin sections and public assets as the application's boot does. Call it for each panel. It doesn't inspect database tables: [`halogen:doctor`](commands.md#halogendoctor) does. [Smoke-test every resource](../testing/smoke-tests.md) covers page and write checks, and [Check a release with `halogen:doctor`](../production/doctor.md) covers deployment checks.

## The renderer and asset modules

### No renderer

```text
no renderer draws its pages: choose one with `.renderer::<R>()`, where `R` is the type that a renderer crate exports
```

The panel registers no renderer. Add `.renderer::<halogen_react::React>()` and the `halogen-react` dependency.

### A renderer ID that cannot name its assets

```text
the renderer React's ID `react/ui` isn't a plain name, such as `fixture`, which its vendor namespace needs
```

The renderer's ID can't form a vendor namespace. Set `Renderer::ID` to a plain name, such as `react`.

### A renderer of another schema version

```text
the renderer `react` (React) was built for schema version 2, but this Halogen's is version 1: update it to a release built for version 1
```

The renderer and the server declare different schema versions. Choose matching releases with `cargo update -p halogen -p halogen-react`.

### A renderer's bundle lacks a file

```text
the renderer `react` (React)'s bundle has no `app.css`: build it, and embed the directory that holds it
```

The embedded bundle is incomplete. Build and embed `app.js`, `app.css`, `fonts.css`, the Vite manifest and every shared entry the contract needs; see [The renderer contract](../extending/renderer-contract.md).

### An asset module for another renderer

```text
the asset module `/build/halogen-extensions.js` is written for the renderer `vue` (Vue), but the panel's renderer is `react` (React): build it for the panel's renderer, as `AssetModule::new::<React>(url)`, or as custom elements
```

The module targets another renderer. Build it for the panel's renderer, or register [custom elements](../extending/custom-elements.md) with `AssetModule::new::<CustomElements>(url)`.

### An asset module of another schema version

```text
the asset module `/build/halogen-extensions.js` lists schema version 2, but this Halogen's is version 1: rebuild it with the `@halogenhq/core` of this Halogen
```

The module declares another wire contract. Install the matching frontend packages and run `npm run build:halogen`.

### A component no asset module lists

```text
ProductResource renders the component `StockGauge`, which none of the panel's asset modules lists: register it in one, and list it, as in `AssetModule::new::<R>(url).components(["StockGauge"])`
```

No declared module lists the component. Register it in an [asset module](../extending/asset-modules.md) and add `.components(["StockGauge"])`; a custom page goes in `.pages([..])`.

### An asset module, stylesheet or theme missing from the public directory

```text
the asset module `/build/halogen-extensions.js` isn't in the public directory, at `/srv/shop/public/build/halogen-extensions.js`: build it before the server starts
```

```text
the theme `/build/halogen/theme.css` isn't in the public directory, at `/srv/shop/public/build/halogen/theme.css`: compile it before the server starts
```

The declared public file is absent. Run `npm run build:halogen` for an asset module, or the generated Tailwind command for a theme. A stylesheet gets the same report with "the stylesheet", and a path outside the public directory reports "isn't a path of the public directory".

### A stylesheet on an origin the policy refuses

```text
the stylesheet `https://cdn.example.com/print.css` is on an origin that the panel's Content Security Policy doesn't allow: add it with `content_security_policy(|csp| csp.add(Directive::StyleSrc, [..]))`
```

The stylesheet's origin is outside the policy. Add it through `content_security_policy(..)`, or serve the file yourself; see [Content Security Policy](../production/csp.md).

## Slugs, paths and labels

### Two resources share a slug

```text
OrderResource and CustomerResource share the slug `orders`, so only the first would be reachable: give each its own
```

More than one resource or page claims one route. Give each its own `slug = ".."`.

### A slug that the panel's own routes take

```text
UploadResource's slug `uploads` is one of the panel's own paths, whose routes would shadow it: give it another
```

The slug collides with a reserved route. Choose another `slug`. The reserved names are `logout`, `auth`, `email-change`, `impersonation`, `uploads`, `verify-email`, `password`, `database-notifications`, `multi-factor-authentication`, `queued-runs`, `global-search`, `mcp`, `oauth`, `access-tokens` and `ai-clients`, and the authentication pages' slugs. An Activity page reserves `activity`, and a home dashboard reserves the panel's root, `actions` and `fields`. See [Routes and query strings](routes.md).

### An empty label

```text
ProductResource has an empty label on the column `sku`: give each a label, as in `.label("Title")`
```

A label or title the panel shows is blank. Give it text with `.label("SKU")`, or a key of an [application catalog](../panels/languages.md).

### A login page's slug

```text
the login page's slug `sign/in` isn't one path segment of letters, digits, `-` and `_`
```

The authentication slug holds more than one segment, or characters a segment can't. Use one segment, such as `sign-in`.

### A home dashboard and a home URL

```text
it has a home dashboard and a `home_url`, which both claim the panel's own path: give the dashboard a slug, or drop the `home_url`
```

Both settings claim the panel's root. Remove `.home_url(..)`, or give the dashboard a nonempty `SLUG`.

### A dashboard without a title

```text
SalesDashboard is at `sales` and has no title, which its page and sidebar item show: give it a `TITLE`
```

A dashboard at its own slug needs a title for its page and its navigation item. Define `TITLE` on the dashboard.

### A custom page's component

```text
StockReportPage's `COMPONENT` is empty: give it the name that the asset module registers
```

```text
StockReportPage's component `Halogen/StockReport` is in Halogen's own `Halogen/` namespace: give it a name of its own
```

The component's name is empty, or in the reserved namespace. Set `COMPONENT` to the name that `registerHalogenPage` registers, outside `Halogen/`.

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

The shell settings remove a region that another setting needs. Keep the topbar with `.top_navigation()`, and keep the sidebar with `.without_topbar()`.

### A navigation item without a URL

```text
a navigation item has no URL: give it one, as in `NavigationItem::new("Reports").url("/reports")`
```

The link has no destination. Give it `.url("/reports")`, or a typed destination such as `NavigationItem::resource::<ProductResource>()`.

### A navigation item names an unregistered resource

```text
a navigation item names `ProductResource`, which the panel doesn't register: add it with `resource` or `page`
```

The destination isn't in the panel. Register it with `.resource::<ProductResource>()` or `.page::<P>()`.

### Two navigation items name one resource

```text
two navigation items name `ProductResource`: keep one
```

The resource has two explicit navigation items. Keep one `navigation_item(..)`.

### An item is its own parent

```text
the navigation item `ProductResource` is its own parent
```

The parent points back at the item. Remove `.parent_item::<ProductResource>()`, or choose another item.

### An item's parent is absent

```text
the parent of the navigation item `ProductResource`, `CategoryResource`, isn't a resource or a page that the panel registers
```

The parent isn't registered. Add `.resource::<CategoryResource>()` to the panel.

### An item and its parent have different groups

```text
the navigation item `ProductResource` is in another group than its parent `CategoryResource`: put it in its parent's group
```

The child and the parent sit in different navigation groups. Give them the same `.group(..)`.

### Navigation nested more than one level

```text
the parent of the navigation item `ProductResource`, `CategoryResource`, is itself under another item: the navigation nests one level
```

The parent is itself a child. Remove its `parent_item`, or attach the child to a top-level item.

### A cluster has an empty label

```text
the cluster `CatalogCluster` has an empty label: give it a title
```

The cluster's navigation or breadcrumb text is blank. Set a nonempty `navigation_label` and `breadcrumb`.

### Two clusters share a slug

```text
the clusters `CatalogCluster` and `SalesCluster` share the slug `catalog`: give one another
```

Both clusters claim one prefix. Give each `#[halogen::cluster(..)]` its own `slug`.

### A nested resource joins a cluster

```text
the resource `order-items` is nested under a parent's records and joins the cluster `SalesCluster`: its pages live under its parent record, so let its parent join the cluster instead
```

A nested resource lives where its parent record does. Move `cluster = SalesCluster` to the parent resource.

### A clustered resource lacks its prefix

```text
the resource `products` joins the cluster `CatalogCluster`, whose resources' slugs start with `catalog/`
```

A hand-written resource leaves out its cluster's prefix. Use a slug such as `catalog/products`; the resource macro writes the prefix for you.

## Relationships

### A relationship to a model without a resource

```text
the `products` resource's `category_id` relates to a model that the panel has no resource for: add that model's resource, whose query scope and policy bound the records it offers and writes
```

No registered resource supplies the related model's query scope and policy. Register its resource, such as `.resource::<CategoryResource>()`. Selects on pages and dashboards need the same registration.

### A relation manager of a model without a resource

```text
the `customers` resource's relation manager of `orders` manages records of a model that the panel has no resource for: add that model's resource, whose query scope and policy the manager's records keep to
```

No resource authorizes the manager's records. Register the managed model's resource on the panel.

### An action's select has no matching form select

```text
ProductResource's form has no relationship select of the same column and title as the action `change-category`'s `category_id`: an action's relationship select chooses among the records that the form's does
```

No form select gives the action's select its scope. Add `Select::relationship(Product::category_id, Category::name)` to the resource's form.

### A relationship select over a column no relation holds

```text
OrderResource's relationship select of `customer_id` writes a related record's key in a column that no `#[belongs_to]` relation of Order holds its key in: choose the relation's foreign key, as in `Select::relationship(Post::user_id, User::name)`
```

The column isn't a declared relation's foreign key. Bind `Select::relationship(Order::customer_id, Customer::name)` to the key of `customer: BelongsTo<Customer>`.

## Forms

### A column the macro cannot project

```text
ProductResource can't show `sku` on the list page: write its column as `Product::sku` in `table()`
```

The macro can't tell which column the list shows. Write `Product::sku` in `table()` itself; the edit page's report asks for it in `form()`.

### A unique rule cannot read the column type

```text
ProductResource can't check that `sku` is unique: `Rule::unique` can't look up its column's type
```

The rule can't resolve the column's type. Use a supported type, or replace `.unique()` with a rule of your own.

### Live fields outside a resource form

```text
ShopDashboard's filters can't run the `after_state_updated` of `status`: only a resource's create and edit forms send their state
```

Dashboard filters send no live form state. Put `.after_state_updated(..)` on a field of a resource's form.

### The same form action appears twice

```text
ProductResource's form has the form action `generate-sku` twice: show it once
```

The form places one action twice. Keep one `.suffix_action::<GenerateSku>()`.

### A create could leave out a required column

```text
OrderResource: a create could leave out `customer_id`, whose column the model requires: show the field on create, with no condition that hides or disables it, and make it `required()` or `required_on(Operation::Create)`, give it a `default(..)`, set it with `Hidden::fill_on_create`, or make the column an `Option` or `#[default]`
```

A required column can reach the insert without a value. Show its field on create with no condition and make it `.required()`, give it `.default(..)` or `Hidden::fill_on_create`, or declare the column optional or defaulted. [Validate input](../forms/validation.md) covers the form's rules.

### A field the resource can't save

```text
ProductResource can't save the form field `sku`: write its column as `Product::sku` in `form()`
```

The macro can't tell which column the field writes. Write `Product::sku` in `form()` itself.

### An invalid regex

```text
ProductResource: `sku` has an invalid regex `[A-Z`: regex parse error:
    [A-Z
    ^
error: unclosed character class
```

The field's pattern doesn't compile. Close the character class, as in `.regex("[A-Z]")`.

### Conditions that read one another

```text
ProductResource: the conditions that hide or disable `price`, `stock` read one another in a cycle (`price` → `stock` → `price`), so the form could never settle which fields it submits: a field's `visible_when`, `hidden_when` and `disabled_when` can't read the field itself, nor a field whose own conditions read it
```

The visibility or disabled conditions form a cycle. Remove one dependency, so each field settles on its own; see [Show, hide and disable fields](../forms/conditions.md).

### A file field's names in a column no field writes

```text
ProductResource: `images` keeps its files' names in `image_names`, which no field of the form writes: add `Hidden::new(..)` of that column beside it
```

No form field writes the column that keeps the names. Add `Hidden::new(..)` of that column beside the upload, and name it in `.store_file_names_in(..)`.

### A rule for a column the form lacks

```text
ProductResource's `rules` checks `sku`, which the form has no field for, so the rule never sees a value that the form writes: add the field, or remove the rule
```

The rule names a column that no field writes. Add `TextInput::new(Product::sku)`, or remove the rule.

### A field named `version`

```text
ProductResource can't show a field named `version`: the edit page's record holds the record's version there. Add `without_version_check` to `#[halogen::resource]`
```

The field collides with the record's version. Rename the column, or set `without_version_check`; see [Stale-save protection](../resources/stale-saves.md).

### A collaborative field without its drafts

```text
the `products` resource's `description` is collaborative, whose drafts the panel keeps: add `collaboration_drafts::<S>()` to the panel, with the model that `halogen:install --collaboration` writes
```

The panel has no store for the shared drafts. Run `laravel halogen:install --collaboration` and register `.collaboration_drafts::<CollaborationDraft>()`. [Write rich text together](../realtime-and-collaboration/collaborative-editing.md) covers the storage.

## Tables

### A method that a tab, sort, search or filter names

```text
OrderResource can't apply `Tab::query("pending")`: add a `#[tab("pending")]` method
```

```text
OrderResource's `#[tab("pending")]` method applies nothing: add `Tab::query("pending")` to `table()`
```

The declaration and the method it names don't match. Pair `Tab::query` with `#[tab]`, `Sort::using` with `#[sort]`, `Table::search_using` with `#[search]`, `TernaryFilter::query` with `#[ternary]` and `QueryFilter::new` with `#[filter]`. Remove a method nothing names, or add its declaration. An unused filter method reports "applies no filter".

### A relation hidden from the macro

```text
ProductResource can't filter through `category`: write its relation as `Product::category` in `table()`
```

The macro can't tell which relation the filter reads. Write `SelectFilter::relationship(Product::category, Category::name)` in `table()` itself.

### A search column hidden from the macro

```text
ProductResource can't search `sku`: write its column as `Product::sku` in `table()`
```

The macro can't see the searchable column. Name `Product::sku` in `table()` itself.

### An engine mode hidden from the macro

```text
ProductResource searches its search engine only when `table()` names `SearchMode::Engine` itself
```

The macro writes an engine search only from a direct declaration. Write `.search_mode(SearchMode::Engine)` in `table()` itself.

### A column action absent from the row actions

```text
OrderResource's `number` column runs `mark-as-shipped` on a click, which isn't among its `record_actions`
```

The column runs an action the row doesn't offer. Register `MarkAsShipped` in `record_actions`, or remove `.action::<MarkAsShipped>()`.

### An empty-state action absent from the header

```text
ProductResource's table offers `create` in its empty state, which isn't among its `index_header_actions`
```

The empty state names an action the list's header doesn't have. Add `CreateAction` to `index_header_actions`, or remove `.empty_state_action::<CreateAction>()`.

### A filter laid out twice

```text
ProductResource's filters form lays the `status` filter out twice
```

The filters' layout holds one filter twice. Keep `Product::status` in one group of `.filters_form_schema(..)`.

### A layout names an absent filter

```text
ProductResource's filters form lays out a `status` filter, which isn't among its table's filters
```

The layout names a filter the table doesn't declare. Register it in `.filters((..))`, or remove it from the layout.

### A polling toggle without polling

```text
OrderResource's `with_polling_toggle()` toggles nothing: add `poll(..)` to the table
```

The toggle has no polling to switch. Set `.poll(Duration::from_secs(15))`, or remove `.with_polling_toggle()`.

### A count limit on a list that does not count

```text
OrderResource counts no records, which `simple_paginate()` pages without: remove `count_limit(500)` or `simple_paginate()`
```

The pagination takes no total. Remove `.count_limit(500)`, or use numbered pagination. The check covers cursor, infinite and unpaginated lists too.

### One page combined with a cursor

```text
OrderResource shows its records on one page, which pages by no cursor: remove `without_pagination()` or `infinite_scroll()`
```

A single page and a cursor exclude each other. Keep one of `.without_pagination()`, `.cursor_paginate()` and `.infinite_scroll()`.

### Full-text relevance combined with a cursor

```text
ProductResource orders what its full-text search finds by relevance, which `cursor_paginate()` can't page by: remove `search_mode(SearchMode::FullText)` or `cursor_paginate()`
```

A cursor can't page by relevance. Use numbered pagination with `.search_mode(SearchMode::FullText)`, or choose another search mode; infinite scroll has the same limit.

### An editable column without its form field

```text
ProductResource's ToggleColumn `featured` writes through the form's field of its name, which the form must have and its edit page write
```

No field of the edit form validates and saves the cell. Add `Toggle::new(Product::featured)` to the form. [Edit records in the table](../tables/editable-cells.md) covers the write.

### A cursor-paginated table sorted by a nullable column

```text
OrderResource can't sort by `shipped_at`: a cursor-paginated table can't sort by a column that holds NULL. Remove `sortable()` or `cursor_paginate()`
```

A column that holds NULL can't carry the cursor. Sort by a non-nullable column, or use numbered pagination; see [Paginate and count](../tables/pagination.md).

### Cursor groups ordered by labels

```text
OrderResource can't order its `status` groups by their labels: a cursor-paginated table orders by columns alone. Remove the group's `labels(..)` or `cursor_paginate()`
```

A cursor orders by columns, not by labels. Remove `.labels(..)` from the group, or use numbered pagination.

### Cursor groups on a nullable column

```text
OrderResource can't group by `shipped_at`: a cursor-paginated table can't order by a column that holds NULL. Remove the group or `cursor_paginate()`
```

The group's column holds NULL, which a cursor can't order by. Group by a non-null column such as `Order::status`, or use numbered pagination.

### A cursor sort through a method

```text
OrderResource can't sort by `by_total`: a cursor-paginated table can't sort through a method. Remove `Sort::using("by_total", ..)` or `cursor_paginate()`
```

A method's sort can't become a cursor. Replace `Sort::using(..)` with a column's sort, or use numbered pagination.

### A cursor sort by a count

```text
CustomerResource can't sort by `orders_count`: a cursor-paginated table can't sort by a count. Remove `sortable()` or `cursor_paginate()`
```

A count can't carry the cursor. Remove `.sortable()` from the count column, or use numbered pagination.

### A page larger than the selection cap

```text
OrderResource can't show 2000 records a page: no page may hold more than the 1000 that a selection may. Lower the page size or raise `max_selectable_records`
```

A page size the list offers is above the selection's cap. Lower the sizes in `.paginated([..])`, or raise `.max_selectable_records(..)`.

### A client-side table the browser can't serve

```text
CategoryResource can't sort by `products_count` in the browser, which sorts a column by its own values: remove its sort's method or columns, or `client_side()`
```

The browser's sort would need values only the server has. Sort by a shown column's own value, or remove `.client_side()`. [Client-side tables](../tables/client-side.md) lists what the browser does.

### A client-side selection above the row cap

```text
CategoryResource sends its records to the browser at once, at most 1000: lower `max_selectable_records(2000)` or remove `client_side()`
```

The selection's cap is above the records the browser receives. Lower `.max_selectable_records(..)` to the client-side cap, or remove `.client_side()`.

### Client-side groups

```text
CategoryResource can't group its records in the browser: remove `groups(..)` or `client_side()`
```

A browser table doesn't group records. Remove `.groups(..)` or `.client_side()`.

### Client-side search through a method

```text
ProductResource can't search through `by_sku` in the browser: remove `search_using("by_sku")` or `client_side()`
```

The browser can't call the server's method. Remove `.search_using(..)` or `.client_side()`.

### Client-side search of an absent column

```text
ProductResource can't search `sku` in the browser, which searches the values that its columns show: show it in a column or remove `client_side()`
```

The browser doesn't receive the searched column. Add `TextColumn::new(Product::sku)`, or remove `.client_side()`.

### A search mode on a client-side table

```text
ProductResource searches in the browser, which leaves its search mode unused: remove `search_mode(SearchMode::FullText)` or `client_side()`
```

The browser searches with its own contains match. Remove `.search_mode(..)`, or keep the table on the server.

### A search mode that goes unused

```text
ProductResource searches through `by_sku`, which leaves its search mode unused: remove `search_using("by_sku")` or `search_mode(SearchMode::FullText)`
```

A named search method takes the place of the mode. Keep `.search_using(..)` or `.search_mode(..)`; see [Search a table](../tables/search.md).

### A trashed filter without soft deletes

```text
OrderResource's `TrashedFilter` lists the trash, and the resource deletes its records for good: soft-delete them with `soft_deletes = Order::deleted_at`
```

The resource deletes its records for good, so there's no trash to list. Add an `Option<Timestamp>` column and `soft_deletes = Order::deleted_at`, or remove `TrashedFilter`. [Delete, trash and restore records](../resources/soft-deletes.md) covers the setup.

## Tables backed by a source

A source's diagnostics carry the owner and the full `TableSource` type path. These use `app::admin::sources::RecentOrders`, with `id` as the row's key.

### A source cannot sort a column

```text
RecentOrders sorts by `number`, which its source `app::admin::sources::RecentOrders` doesn't sort by
```

The table offers a sort that the source doesn't declare. Add `number` to `TableSource::SORTABLE` and order by it, or remove `.sortable()`.

### A paginated source cannot sort its key

```text
RecentOrders pages its rows, but its source `app::admin::sources::RecentOrders` doesn't sort by the row's key `id`, which keeps each row on one page
```

Paging needs the key's sort, which keeps each row on one page. Add `KEY` to `TableSource::SORTABLE` and apply it last.

### An unpaginated source cannot finish its sort

```text
RecentOrders's source `app::admin::sources::RecentOrders` sorts, but not by the row's key `id`, with which every sort ends
```

Every sort ends with the key's order, which the source lacks. Add `id` to `TableSource::SORTABLE`, or remove sorting.

### A source cannot search

```text
RecentOrders searches, which its source `app::admin::sources::RecentOrders` doesn't
```

The table offers a search the source doesn't run. Implement it and set `TableSource::SEARCHABLE = true`, or remove the searchable columns.

### A source cannot apply a filter

```text
RecentOrders has the filter `status`, which its source `app::admin::sources::RecentOrders` doesn't apply
```

The source's contract leaves the filter out. Add `status` to `TableSource::FILTERABLE` and apply it, or remove the filter.

## Imports

### An import without columns

```text
CustomerResource: the import has no columns: add them with `columns`
```

The import declares no columns. Add `.columns([..])`.

### An imported column without a form field

```text
CustomerResource: the import writes `email` through the form, which has no field for it: add one
```

No form field writes the value. Add `TextInput::new(Customer::email)`, or remove the import's column or fill.

### Duplicate import columns

```text
CustomerResource: the import has two `email` columns
```

The import declares one column twice. Keep one `ImportColumn::new(Customer::email)`.

### A fallback on an ordinary import column

```text
CustomerResource: the import column `email` has a fallback, which only a relationship column takes
```

A fallback looks up a related record, so only a relationship column takes one. Remove `.fallback(..)`, or declare a relationship column.

### An update-only import without a resolver

```text
CustomerResource: the import only updates records, which it finds by `resolve_record`: add it
```

The import can't find the records it updates. Set `.resolve_record(Customer::email)`.

### An import resolver absent from its columns

```text
CustomerResource: the import resolves records by `email`, which it doesn't import: add an `ImportColumn` for it
```

The resolver names a value that the file doesn't import. Add `ImportColumn::new(Customer::email)` to `.columns([..])`.

## Actions and key bindings

### An action in a place that can't run it

```text
OrderResource's `index_header_actions` shows `mark-as-shipped`, which runs on a record, and the page has none: show it in `record_actions`, `edit_header_actions` or `view_header_actions`
```

```text
OrderResource's `record_actions` shows `sync-orders`, which runs on no record: show it in a page's header actions or in `toolbar_actions`
```

The place lacks the record the action needs, or has one it doesn't. Put a record's action in `record_actions`, `edit_header_actions` or `view_header_actions`, and a resource's action in a header or the toolbar. [Place actions on pages](../actions/placing-actions.md) lists every place.

### Two actions bind one key

```text
OrderResource's actions `mark-as-shipped` and `cancel-order` both bind `alt+shift+s` on one page: give each its own
```

The page can't tell the two bindings apart. Give each its own `.key_bindings([..])`. A list checks its row and header actions together, and the other resource pages check their headers.

### An action takes one of the panel's keys

```text
OrderResource's action `mark-as-shipped` binds `mod+k`, which opens the command palette: give it another key
```

The panel takes the binding. Choose another key: `mod+k` opens the palette, `?` the shortcut sheet, and `mod+s` saves the create and edit forms. See [Keyboard shortcuts](keyboard-shortcuts.md).

### Enter alone

```text
OrderResource's action `mark-as-shipped` binds `enter`, which also presses the focused button: hold `mod` or `alt` with it, as in `KeyBinding::primary(Key::Enter)`
```

Enter also presses the focused control. Add a modifier, as in `KeyBinding::primary(Key::Enter)`.

### A bulk action with key bindings

```text
OrderResource's bulk action `mark-selected-as-shipped` has key bindings, which no shortcut runs: a bulk action runs on the selected records, so remove them
```

A bulk action runs on a selection, which a shortcut has no way to target. Remove `.key_bindings(..)`.

### Form actions outside a form that runs them

```text
StockReportPage's read-only form can't run the form actions `generate-sku`: only a resource's create and edit forms and the form of a schema page that submits run them
```

The form has no way to run an action on the server. Move the action to a resource's create or edit form, or to a schema page with `submit`.

### Impersonation without the panel's support

```text
the `users` resource's `ImpersonateAction` acts as another user, which the panel's impersonation does: add `impersonation()` to the panel
```

The action needs the impersonation routes. Add `.impersonation()`; see [Impersonate users](../users-and-access/impersonation.md).

## Features that need another

### An import or a queued export without database notifications

```text
the `customers` resource's import tells its user how it went in a database notification: add `database_notifications` to the panel
```

```text
the `orders` resource's export is queued, or writes an XLSX file, whose link a database notification sends: add `database_notifications` to the panel
```

The result reaches the user as a stored notification. Run `laravel halogen:install --notifications` and register `.database_notifications::<DatabaseNotification>()`. [Database notifications](../notifications/database.md) describes the store.

### Multi-factor authentication without a profile

```text
it has multi-factor authentication but no profile, where users turn it on and off: add one with `.profile::<EditProfile>()`
```

Users have no page to manage their second factors on. Generate a profile with `laravel make:halogen-page EditProfile --profile`; see [Multi-factor authentication](../users-and-access/mfa.md).

### Social login without providers

```text
its social login has no providers: pass at least one, such as `Provider::github()`
```

No provider gives the page a sign-in button. Pass at least one to `social_login(..)`, such as `Provider::github()`.

### A social login provider listed twice

```text
its social login offers the provider `github` twice: list each provider once
```

Two sign-in buttons share one provider's ID. List the provider once in `social_login(..)`.

### Duplicate second-factor provider IDs

```text
its multi-factor authentication has two providers with the ID `app`, which the challenge can't tell apart: give each its own
```

The challenge can't tell two providers with one ID apart. Register each once, and give your own providers distinct `id()` values.

### Social login without a login page

```text
it has a social login and no login page, where its buttons show: drop `without_login()`
```

The sign-in buttons show on the login page. Remove `.without_login()`.

### Database notifications that poll too often

```text
the database notifications can't poll more often than every millisecond
```

The polling interval rounds below one millisecond. Set `.database_notifications_polling_interval(Duration::from_millis(1))` or longer.

### An Activity page without an activity log

```text
the Activity page lists the panel's activity log: call `activity_log::<S>()` first
```

The page has no store to read. Call `.activity_log::<ActivityEntry>()` before `.activity_log_page(..)`.

### The global search

```text
the global search can't wait more than 5 seconds for the typing to stop
```

```text
the global search needs a key binding that opens the palette
```

The palette waits too long for typing to stop, or has no key to open it. Set `.global_search_debounce(..)` to five seconds or less, and give `.global_search_key_bindings([..])` at least one binding.

### A retention without its store

```text
the retention prunes the panel's activity log: call `activity_log::<S>()` first
```

The retention comes before the store it prunes. Call `.activity_log::<ActivityEntry>()` before `.activity_log_retention(..)`; the drafts' retention follows `.collaboration_drafts::<S>()` the same way.

### Discussions without database notifications

```text
discussions notify through the panel's database notifications: call `database_notifications::<S>()` first
```

Discussions notify through the database store. Register `.database_notifications::<DatabaseNotification>()` before `.discussions::<DiscussionMessage>()`.

### Discussion emails without discussions

```text
the discussions' mail sends their notifications: call `discussions::<S>()` first
```

The mail sends the discussions' notifications. Call `.discussions::<DiscussionMessage>()` before `.discussion_mail([DiscussionReason::Mention])`.

### A user menu item without a URL

```text
a user menu item has no URL: give it one, as in `MenuItem::new("Billing").url("/billing")`
```

The menu's link has no destination. Set `.url(..)` on the item in `.user_menu_items([..])`.

### Duplicate user menu actions

```text
the user menu has the action `refresh-account` twice
```

One action sits in the menu twice. Keep one.

## Tenancy

### A resource that doesn't say whose its records are

```text
the `orders` resource doesn't say whose its records are, in a panel whose tenants are `Store`: own them with `tenant = Store, tenant_ownership_relationship = ..`, or share them between every tenant with `without_tenant_scope`
```

The resource doesn't say whose its records are, in a panel with tenants. Set `tenant = Store, tenant_ownership_relationship = ..`, or share the records with `without_tenant_scope`. See [Multi-tenancy](../panels/tenancy.md).

### A tenant-owned resource in a panel without those tenants

```text
the `orders` resource's records belong to a `Store`, and the panel has no tenants: name them with `.tenant::<Store>()`, or remove `tenant` from the resource
```

The resource's owner and the panel's tenants don't match. Register `.tenant::<Store>()`, or remove the resource's `tenant`. A panel with another tenant model gets the report with that model's name.

### A field, column or filter over the tenant's column

```text
OrderResource's form field `store_id` writes the column `store_id`, which holds the record's tenant: the panel writes it from the request's tenant, so remove the field
```

The form or the table shows the tenant's key, which the request sets. Remove the field, the editable or searchable column, or the filter of that key.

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

Ownership through a parent needs a `#[belongs_to]` foreign key and a registered, tenant-owned resource of the parent. Fix the relation and register that resource. To check uniqueness among records owned through a parent, write a rule of your own, or own the records by the tenant's key.

### Tenants with guest access

```text
it has tenants and guest access, but a guest belongs to no tenant, under which the panel's pages answer: drop `guest_access()`
```

A guest belongs to no tenant. Remove `.guest_access()` from the panel.

### Tenant settings without tenants

```text
it sets `tenant_menu_items` without tenants: name them with `.tenant::<T>()`
```

The tenants' settings have no tenant model. Register `.tenant::<Store>()` before setting them.

### A slug attribute of another model

```text
its tenant slug attribute `name` is a column of `Product`, not of its tenants' `Store`
```

The slug's column belongs to another model. Pass `Store::slug` to `.tenant_slug_attribute(..)`.

### A tenant menu item without a URL

```text
a tenant menu item has no URL: give it one, as in `MenuItem::new("Style guide").url("/style-guide")`
```

The tenant menu's link has no destination. Set `.url(..)` on the item.

### Duplicate tenant menu actions

```text
the tenant menu has the action `switch-store` twice
```

The tenant menu lists one action twice. Keep one in `.tenant_menu_items([..])`.

### A tenant route prefix with several segments

```text
the tenants' route prefix `stores/current` isn't one path segment of letters, digits, `-` and `_`
```

The prefix isn't one path segment. Use `.tenant_route_prefix("stores")`.

### An invalid billing slug

```text
the tenants' billing route slug `account/billing` isn't one path segment of letters, digits, `-` and `_`
```

The billing slug holds several segments. Use `.tenant_billing_route_slug("billing")`.

### A tenant domain

```text
its tenant domain `shop.example.com` isn't a host with one `{tenant}` label, such as `{tenant}.example.com`
```

```text
its tenants answer on their own hosts, `{tenant}.example.com`, where `tenant_route_prefix` has no path to shape: drop it, and find the tenants by their model's route key, as `#[model(route_key = "slug")]` sets it
```

A tenant domain holds exactly one `{tenant}` label, and tenants on their own hosts take no path prefix. Use `.tenant_domain("{tenant}.example.com")`, remove `.tenant_route_prefix(..)`, and find tenants by the model's route key. See [Serve tenants on their own domains](../panels/tenant-domains.md).

### A subscription that nothing confirms

```text
the panel says whether a tenant's subscription is required, which no billing provider confirms: add one with `.tenant_billing_provider(provider)`
```

No provider checks the subscription the panel requires. Register `.tenant_billing_provider(provider)`; see [Require a subscription](../panels/tenant-billing.md).

### A billing provider for another model

```text
its billing provider bills `Customer`, not its tenants' `Store`
```

The provider bills another model. Implement `BillingProvider<Store>` for the panel's tenants.

### A billing slug taken by another page

```text
its billing page is at `orders` under a tenant, which a resource or a page takes too: give the one or the other another slug, as with `tenant_billing_route_slug`
```

A resource or a page holds the billing page's path. Set another `.tenant_billing_route_slug("billing")`.

## Files and configuration

### A files disk that isn't configured

```text
the panel's files disk is `uploads`, which the `filesystems` configuration doesn't have: add the disk, or name another
```

The `filesystems` configuration has no disk of that name. Configure it, or choose another with `.files_disk("local")`.

### A public files disk

```text
the panel's files disk is `public`, a public disk, from which anyone with a file's URL would download the users' uploads, exports and failed import rows: name a private disk, such as `local`, or allow it with `Panel::allow_public_files_disk`
```

The disk serves uploads and generated files at public URLs. Choose a private disk, and use `.allow_public_files_disk()` only when anyone may download them. [Store uploads and files](../production/files.md) covers the disks.

### A plugin's config section isn't set

```text
the `reviews` plugin: its config section `ReviewsConfig` isn't set: derive `laravel::config::Section` for it, and discover it from the plugin crate's service provider
```

The application's configuration lacks the plugin's section. Derive `laravel::config::Section` and discover it from the plugin's service provider; see [Configuration and environment](configuration.md#a-plugins-config-section).

## Languages and time zones

### A locale without messages

```text
the panel's locale `vi` has no messages: add them with `Panel::translations("vi", ..)`
```

The locale has no catalog. Add `.translations("vi", ..)` before choosing `.locale("vi")`.

### Translations of keys Halogen doesn't have

```text
the `vi` translations name messages that Halogen doesn't have: `resources.craeted`
```

The translations hold a key Halogen's catalog doesn't. Correct it against [Translation keys](translation-keys.md). JSON that isn't an object, or values that aren't strings, report "aren't a JSON object of messages".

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

The application's catalog misses a locale or a key, or names a key it doesn't declare. Give every declared key for each of the panel's locales in `#[catalog(..)]`, and correct the misspelling.

### A time zone the database lacks

```text
the panel's time zone: `Asia/Saigon City` isn't a time zone of the IANA database, such as `Asia/Ho_Chi_Minh`: failed to find time zone `Asia/Saigon City` in time zone database
```

The IANA database has no zone of that name. Set `.timezone("Asia/Ho_Chi_Minh")` or another IANA name.

### An invalid formatting locale

```text
the panel's formatting locale: "vi_VN" isn't a BCP 47 language tag, such as "vi" or "vi-VN"
```

The formatting locale isn't a valid language tag. Use `.formatting_locale("vi-VN")`; a locale that only formats needs no message catalog.

### An invalid currency code

```text
the currency of the `price` field is an ISO 4217 code, such as "EUR", not "euro"
```

A money builder takes three ASCII letters. Use `.money("EUR")`; a column or an entry reports its own place.

## Plugins

### A plugin of another schema version

```text
the `reviews` plugin (Reviews) was built for schema version 2, but this Halogen's is version 1: update it to a release built for version 1
```

The plugin declares another wire contract. Choose a release whose `Plugin::SCHEMA` matches `halogen::schema::VERSION`.

### Two plugins share an ID

```text
the plugins Reviews and ProductReviews share the ID `reviews`: give each its own
```

Two plugins share one ID. Give each its own `Plugin::ID` and register each type once; a type registered twice reports "is added twice: add it once".

### A plugin module without a schema declaration

```text
the `reviews` plugin's asset module `/build/reviews.js` doesn't say which schema version its bundle was built for: list it, as in `.schema(1)`
```

The module doesn't say which version its bundle was built for. Add `.schema(halogen::schema::VERSION)` to its `AssetModule`.

### A plugin module with a different schema declaration

```text
the `reviews` plugin says its bundle was built for schema version 1, but its asset module `/build/reviews.js` lists version 2: rebuild the bundle with the `@halogenhq/core` of this Halogen, and set the plugin's `SCHEMA` and the module's `schema` to its version
```

The plugin and its module declare different versions. Rebuild against the matching core package, and set `Plugin::SCHEMA` and the module's `.schema(..)` to the same version.

### A component the plugin's modules don't list

```text
the `reviews` plugin's ProductResource renders the component `RatingStars`, which none of the plugin's asset modules for the renderer `react` or for custom elements lists: register it in one, and list it, as in `AssetModule::new::<React>(url).components(["RatingStars"])` or `AssetModule::new::<CustomElements>(url).components(["RatingStars"])`
```

The plugin renders a component that none of its modules for this renderer or for custom elements lists. Register and list it in one of them. [Build a plugin](../extending/build-a-plugin.md) covers these declarations.

## Several panels

### An invalid panel domain

```text
its domain `https://shop.example.com` isn't a host, such as `write.example.com`
```

The domain holds a scheme or another part that isn't the host. Pass `.domain("shop.example.com")`.

### Duplicate panel IDs

```text
two panels of the users `User` have the ID `admin`: give each its own with `.id::<W>()`
```

Two panels of one user type share an ID. Give each its own ID type, such as `.id::<Wholesale>()`.

### Duplicate paths and domains

```text
the panels `admin` and `wholesale` are both at `/admin`: give each its own path or domain
```

Two panels claim one path on one domain. Give each its own `.path(..)` or `.domain(..)`.

### An ID set after its pages

```text
`.id::<Wholesale>()` comes right after `Panel::new`, but its pages came before it, bound to the panel `admin`: call `.id` first
```

The pages were bound before the panel's ID changed. Move `.id::<Wholesale>()` right after `Panel::new(..)`; see [Run several panels](../panels/multiple-panels.md).

## Dashboards and record pages

### A widget restricted to a resource page on a dashboard

```text
ShopDashboard's widget `shop-overview` is placed on a resource's page with `on`, but a dashboard shows each of its widgets: leave `on` to a resource's header and footer widgets
```

A dashboard's widget carries a resource page's restriction. Remove `.on(..)` from it.

### A unique dashboard filter

```text
ShopDashboard's filters can't have `number`: a `unique` rule needs a table
```

A dashboard's filter has no model table to check uniqueness against. Remove `.unique()`.

### A record page takes a reserved slug

```text
PackingSlipPage takes the path of one of the record's own routes: give it another slug
```

The page would shadow one of the record's routes. Choose another slug, such as `packing-slip`.

### A record page uploads files

```text
PackingSlipPage can't show a file field: a record page takes no uploads, so its record's edit page edits the files
```

A record page takes no uploads. Move `FileUpload` to the resource's edit form.

### A record page needs a resource-only field

```text
PackingSlipPage can't show `customer_id`: a relationship select needs a resource of its records, which a page hasn't
```

The field needs routes or a model a record page doesn't have. Put the relationship select, dependent options or `.unique()` field on the resource's edit form.

### A conditional relation manager used as a page

```text
CustomerResource's relation page `orders` has `is_visible`, which a page of the record's sub-navigation can't follow: show it as a tab of `relation_managers` instead
```

The record's sub-navigation can't follow the manager's `is_visible`. Register it in `relation_managers` rather than `record_sub_navigation`.

### Duplicate sub-navigation pages

```text
OrderResource's sub-navigation lists `edit` twice
```

The record's navigation lists one page twice. Keep one entry in `record_sub_navigation`.

## Nested resources

### A nested resource needs live state

```text
OrderItemResource can't show `quantity`: its `after_state_updated` needs the form's state, which a nested resource's form doesn't send
```

A nested resource's form sends no live state. Remove `.after_state_updated(..)`.

### A nested resource needs an options route

```text
OrderItemResource can't show `product_id`: its options need a route of the resource's, which a nested resource hasn't
```

A nested resource has no route for relationship or dependent options. Use a field that needs neither, or register the resource outside the parent record.

### A nested resource runs form actions

```text
OrderItemResource's form can't run a form action on the server: a nested resource's form doesn't run them
```

A nested resource's form runs no form action on the server. Remove those actions.

### A nested resource uploads files

```text
OrderItemResource can't show a file field: a nested resource takes no uploads
```

A nested resource has no route for uploads. Remove `FileUpload`, or edit the files through a top-level resource.

### A nested resource edits cells

```text
OrderItemResource can't edit its records in its table: a nested resource's records are edited on their pages
```

A nested resource's records are edited on their pages. Replace the editable cells with display columns such as `TextColumn`.

### A nested slug shadows a record route

```text
OrderItemResource's slug `create` is one of its parent record's own routes: give it another
```

The slug collides with a route of the parent record. Give it another, such as `slug = "items"`.

## Common compile errors

### A resource over a struct that isn't a model

```text
error[E0277]: the trait bound `Draft: Model` is not satisfied
```

The type that `model = ..` names lacks Laravel for Rust's `#[model]` attribute, so it has no table, key or typed columns. Add `#[model]` to the struct, or name the model the resource manages, such as `model = Product`. Halogen's builders take the columns of every `#[model]` struct with no other declaration.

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

The builder takes a boolean column and receives text. Use a boolean column for `Toggle`, `Checkbox`, `Radio::boolean`, `ToggleButtons::boolean` or `IconColumn::boolean`, or choose a text component. A text input refuses `bool`, and a date component refuses `String`, with reports of the same shape.

### A policy without a method

```text
error[E0277]: `ProductPolicy` lacks a method that `#[halogen::resource]` authorizes with
```

The policy lacks an ability the resource authorizes with. Implement `view_any`, `create`, `update` and `delete`, and `restore` and `force_delete` for soft deletes. The methods may be async, and return `bool`, `Access` or a `laravel::Result` of either; see [Policy methods](../users-and-access/policies.md).

### An action of another resource

```text
error[E0277]: `MarkAsShipped` isn't an action of `ProductResource`
```

The action implements `Action<OrderResource>` and sits on products. Place it on orders, or implement it for the resource that shows it. An action without `#[derive(halogen::Action)]` reports "has no action name".

### A column of another model

```text
error[E0277]: `laravel::model::Column<Order, String>` isn't a column of `Product`
```

The builder receives another model's column. For a related value, use `TextColumn::relationship(Product::category, Category::name)`.
