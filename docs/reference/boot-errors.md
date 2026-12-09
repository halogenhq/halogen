---
title: Boot checks and errors
description: Every message that stops a panel from booting, quoted as Halogen prints it, with its cause and its fix, and the common compile errors.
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
- OrderResource and InvoiceResource share the slug `orders`, so only the first would be reachable: give each its own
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
OrderResource and InvoiceResource share the slug `orders`, so only the first would be reachable: give each its own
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

### A relationship select over a column no relation holds

```text
OrderResource's relationship select of `customer_id` writes a related record's key in a column that no `#[belongs_to]` relation of Order holds its key in: choose the relation's foreign key, as in `Select::relationship(Post::user_id, User::name)`
```

Bind the select to the foreign key of a `#[belongs_to]` relation, as `Select::relationship(Order::customer_id, Customer::name)` with `customer: BelongsTo<Customer>` on the model.

## Forms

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
ProductResource: `sku` has an invalid regex `[A-Z`: regex parse error: …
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

Add `Hidden::new(Product::image_names)` to the form next to the `FileUpload`.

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

The table names a method the resource doesn't have, or the resource has a method nothing names. Add the method, or the call. The same pair exists for `Sort::using` and `#[sort]`, `Table::search_using` and `#[search]`, `TernaryFilter::query` and `#[ternary]`, and `QueryFilter::new` and `#[filter]`.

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

### A page larger than the selection cap

```text
OrderResource can't show 2000 records a page: no page may hold more than the 1000 that a selection may. Lower the page size or raise `max_selectable_records`
```

### A client-side table the browser can't serve

```text
CategoryResource can't sort by `products_count` in the browser, which sorts a column by its own values: remove its sort's method or columns, or `client_side()`
```

A [client-side table](../tables/client-side.md) sends every record at once, at most its row cap, and sorts and searches in the browser. It refuses groups, a sort or search through a method, a search of a column it doesn't show, and a selection cap above its row cap.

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

### Social login without a login page

```text
it has a social login and no login page, where its buttons show: drop `without_login()`
```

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

The same check refuses a column that searches or sorts the tenant's column and a filter by it, since the list keeps to the request's tenant already.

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

See [Require a subscription](../panels/tenant-billing.md). A provider that bills another model than the tenants', and a billing slug that a resource or page takes, fail as well.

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
the panel's time zone: `Asia/Saigon City` isn't a time zone of the IANA database, such as `Asia/Ho_Chi_Minh`: …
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

### A component the plugin's modules don't list

```text
the `reviews` plugin's ProductResource renders the component `RatingStars`, which none of the plugin's asset modules for the renderer `react` or for custom elements lists: register it in one, and list it, as in `AssetModule::new::<React>(url).components(["RatingStars"])` or `AssetModule::new::<CustomElements>(url).components(["RatingStars"])`
```

A plugin's problems start with "the `reviews` plugin:", so you know whose they are. See [Build a plugin](../extending/build-a-plugin.md).

## Several panels

These stop the app rather than one panel:

```text
two panels of the users `User` have the ID `admin`: give each its own with `.id::<W>()`
```

```text
the panels `admin` and `wholesale` are both at `/admin`: give each its own path or domain
```

```text
`.id::<Wholesale>()` comes right after `Panel::new`, but its pages came before it, bound to the panel `admin`: call `.id` first
```

See [Run several panels](../panels/multiple-panels.md).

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
