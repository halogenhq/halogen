---
title: "#[halogen::resource]"
description: Every argument of the resource macro and every function a resource's impl may declare, with its default and what the macro generates.
type: reference
related:
  - resources/index
  - resources/create-a-resource
  - resources/authorization
  - testing/resources
prerequisites:
  - resources
filament: Resource
roadmap: [P49, P50, P55, P59]
---

`#[halogen::resource]` turns an `impl` block into a resource: a model's list, pages and writes in the panel, under its policy.

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, Select, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Icon, Width};

use crate::admin::Department;
use crate::models::{Customer, Order, OrderPolicy};

/// The customers' orders, which the team ships from the list.
#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number,
    version = Order::lock_version,
    navigation_icon = Icon::ShoppingCart,
    navigation_group = Department::Sales,
    navigation_sort = 1,
    max_content_width = Width::Full,
    globally_searchable_attributes = [Order::number, (Order::customer, Customer::name)]
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number).prefix("#").required().max_length(20).unique(),
            Select::relationship(Order::customer_id, Customer::name)
                .searchable()
                .required(),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).sortable().searchable(),))
    }
}
# fn main() {}
```

From the block, the macro declares `pub struct OrderResource` and implements `halogen::Resource` for it. `.resource::<OrderResource>()` registers it with the panel, which builds its form, table and action lists once, at registration, and doesn't boot when one of them is wrong, reporting every problem together.

The block must declare `form` and `table`. The macro recognizes its other functions by name; any other function is the resource's own, for its code to call. A name close to a recognized one fails to compile, so a misspelt `query` never drops a scope without a word:

```text
`rule` isn't a function that the resource reads: did you mean `rules`?
```

## Arguments

| Argument | Takes | When omitted |
|---|---|---|
| [`model`](#model) | a model type | Required, unless `store` stands in its place |
| [`policy`](#policy) | a policy type | Required |
| [`user`](#user) | a user type | `crate::models::User` |
| [`slug`](#slug) | `"text"` | The model's name, plural, in kebab case |
| [`model_label`, `plural_model_label`](#model_label-plural_model_label) | `"text"` | From the model's name |
| [`navigation_label`](#navigation_label) | `"text"` | The plural label, capitalized |
| [`navigation_icon`](#navigation_icon) | an `Icon` | None |
| [`navigation_group`](#navigation_group) | a value of the panel's group type | None |
| [`navigation_sort`](#navigation_sort) | an `i32` | After the sorted items, in registration order |
| [`navigation`](#navigation) | `true` or `false` | `true` |
| [`cluster`](#cluster) | a `#[halogen::cluster]` type | None |
| [`simple`](#simple) | a flag | Off |
| [`max_content_width`](#max_content_width) | a `Width` | The panel's |
| [`record_title_attribute`](#record_title_attribute) | a column | None |
| [`view`](#view) | `true` or `false` | `false` |
| [`version`](#version) | an integer column | `updated_at`, or a hash of the record |
| [`without_version_check`](#without_version_check) | a flag | Off |
| [`soft_deletes`](#soft_deletes) | an `Option<Timestamp>` column | None |
| [`database_transactions`](#database_transactions) | `true` or `false` | The panel's `database_transactions()` |
| [`autosave`](#autosave) | a `Duration` | None |
| [`without_sticky_form_actions`](#without_sticky_form_actions) | a flag | Off |
| [`input`](#input) | a type that derives `halogen::Input` | None |
| [`without_projection`](#without_projection) | a flag | Off |
| [`without_activity_log`](#without_activity_log) | a flag | Off |
| [`discussions`](#discussions) | a flag | Off |
| [`globally_searchable_attributes`](#globally_searchable_attributes) | a list of columns | Not searched |
| [`global_search_results_limit`, `global_search_sort`, `split_global_search_terms`](#global_search_results_limit-global_search_sort-split_global_search_terms) | `u64`, `i32`, `bool` | 10, 0, the table's splitting |
| [`parent`, `parent_relationship`](#parent-parent_relationship) | a resource, a `#[belongs_to]` relation | Not nested |
| [`tenant`, `tenant_ownership_relationship`](#tenant-tenant_ownership_relationship) | a tenant model, a column or relation | Not owned |
| [`without_tenant_scope`](#without_tenant_scope) | a flag | Off |
| [`requires_tenant_subscription`](#requires_tenant_subscription) | `true` or `false` | The panel's |
| [`store`](#store) | a record store type | None |

A flag takes no value: `simple`, never `simple = true`. An argument given twice fails to compile with "duplicate argument", and an unknown one lists every argument the macro takes.

### `model`

The model the resource puts in the panel, whose columns `halogen::columns!` has typed. Its route key names its records in URLs, as `#[model(route_key = "number")]` makes an order's `/admin/orders/10263/edit`; a key that doesn't parse as the route key's type answers `404`. A create writes every column that is neither an `Option` nor `#[default]`, and the boot fails a form that could leave one out, unless the resource [replaces its create](replacing-writes.md).

### `policy`

The type whose methods authorize every read and write: `view_any`, `create`, `update`, `delete`, `view` with `view = true`, `restore` and `force_delete` with `soft_deletes`, and the optional `export` and `import`. See [Authorize a resource](authorization.md).

### `user`

The panel's user type, which every hook and policy method receives. A resource in a panel of another user type names it.

### `slug`

The resource's segment of the URL, as `slug = "photos"`. It can't be one of the panel's own paths, and the panel doesn't boot when two resources, pages or clusters share one. See [Set labels, URLs and navigation](labels-and-urls.md).

### `model_label`, `plural_model_label`

The words for one record and for several, "order" and "orders" from `Order`, which headings, buttons and toasts use: **New order**, "Order saved".

### `navigation_label`

The sidebar item's text, "Orders" unless set.

### `navigation_icon`

One of the [Lucide icons](https://lucide.dev/icons), typed: `Icon::ShoppingCart`. A string fails to compile.

### `navigation_group`

The sidebar group of the resource's item, a value of the panel's own type of groups, as `Department::Sales`, which `halogen::HasLabel` names. A string fails to compile.

### `navigation_sort`

The item's place in its group, lowest first. Items without one come after, in the order the panel registers them.

### `navigation`

`navigation = false` leaves the resource out of the sidebar; its pages stay reachable by their URLs. A nested resource has no item, and `navigation = true` beside `parent` fails to compile.

### `cluster`

Joins a [cluster](../panels/clusters.md): the resource lives under the cluster's path and item, as `/admin/catalog/categories`. A nested resource joins none.

### `simple`

The list creates and edits the records in a modal, and the resource has no create or edit page. See [Manage records in modals](simple-resources.md).

### `max_content_width`

How wide the resource's pages are, as `Width::Full` for a list with many columns.

### `record_title_attribute`

The column that names a record in headings, breadcrumbs, toasts, the global search and the command palette's recent records, and that attach and associate pickers search, as `Order::number`.

### `view`

`view = true` lets the policy's `view` authorize the View page; otherwise its `update` does. See [Add a View page](view-page.md).

### `version`

An integer column that counts the record's saves, as `version = Order::lock_version`, which every save increments. See [Handle concurrent edits](stale-saves.md).

### `without_version_check`

Saves without comparing versions, last write wins. `version` and `without_version_check` together fail to compile.

### `soft_deletes`

A nullable time column, as `soft_deletes = Customer::deleted_at`, which puts deleted records in the trash. See [Delete, trash and restore records](soft-deletes.md).

### `database_transactions`

Decides for this resource whether its writes run in a database transaction, whatever the panel's `database_transactions()` says. See [Run code before and after a write](lifecycle-hooks.md#errors-and-transactions).

### `autosave`

The edit page saves once the user has stopped changing the form for this long, as `autosave = Duration::from_secs(5)`. See [Keep drafts and autosave](../forms/drafts-and-autosave.md).

### `without_sticky_form_actions`

Puts the create and edit forms' buttons under the form, rather than in a bar along the bottom of the window.

### `input`

A struct that derives `halogen::Input`, as `input = OrderInput`, whose fields are the form's [extra inputs](../forms/extra-inputs.md): values no column holds, which the write hooks receive typed.

### `without_projection`

Sends the pages whole records, serialized as the model serializes them, rather than only the columns they show. See [Security](../production/security.md).

### `without_activity_log`

Leaves the resource's writes, exports and imports out of the panel's [activity log](../realtime-and-collaboration/activity-log.md), with no timeline on its records.

### `discussions`

Gives each record a [discussion](../realtime-and-collaboration/discussions.md) on its View and edit pages.

### `globally_searchable_attributes`

The columns the panel's global search finds the records by, as `[Order::number, (Order::customer, Customer::name)]`. See [Make records findable from global search](global-search.md).

### `global_search_results_limit`, `global_search_sort`, `split_global_search_terms`

The most records of the resource a search returns, the place of its group among the others, and whether the search splits the text into words. Each needs `globally_searchable_attributes`.

### `parent`, `parent_relationship`

Nest the resource under another's records, as `parent = OrderResource, parent_relationship = OrderItem::order`, with its pages below the parent's URL. Both or neither. See [Nest a resource under its parent](nested-resources.md).

### `tenant`, `tenant_ownership_relationship`

Give each record to a tenant, as `tenant = Store, tenant_ownership_relationship = Order::store_id`: a column of the tenant's key, a `#[belongs_to]` relation to a parent a tenant owns, or a `#[belongs_to_many]` relation to the tenants. Both or neither. A panel with tenants requires them, or `without_tenant_scope`. See [Multi-tenancy](../panels/tenancy.md).

### `without_tenant_scope`

Shares the records between every tenant of a panel with tenants. Beside `tenant`, it fails to compile.

### `requires_tenant_subscription`

Decides for the resource's pages whether the tenant needs its subscription, whatever the panel's `requires_tenant_subscription()` says. See [Require a subscription](../panels/tenant-billing.md).

### `store`

Stands the resource on a record store rather than a model, with its own set of arguments. See [`store = ..`](#a-resource-over-a-store) below.

## Functions

Each function is optional but `form` and `table`. Only the functions that may query the database can be `async`: the hooks, the changes to the form's data, the replaced writes, `form_locked` and `navigation_badge`. The others describe the resource and run nothing.

### What the pages show

| Function | Declares | Guide |
|---|---|---|
| `form(form: Form<M>) -> Form<M>` | The create and edit forms, or a simple resource's modal | [Forms](../forms/index.md) |
| `table(table: Table<M>) -> Table<M>` | The list's columns, filters, search, tabs and pagination | [Tables](../tables/index.md) |
| `infolist(infolist: Infolist<M>) -> Infolist<M>` | The View page's entries, in place of the read-only form | [Infolists](../infolists/index.md) |
| `relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self>` | The edit and View pages' related lists | [Manage related records](relation-managers.md) |
| `record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self>` | A record's pages | [Add pages under a record](record-pages.md) |
| `header_widgets(widgets: Widgets<U>) -> Widgets<U>`, `footer_widgets` | Widgets above and below the pages | [Add widgets to a resource's pages](widgets.md) |
| `navigation_badge(user: &U) -> laravel::Result<Option<Badge>>` | The badge on the sidebar item | [Set labels, URLs and navigation](labels-and-urls.md) |

### Who reaches what

| Function | Declares | Guide |
|---|---|---|
| `query(query: Builder<M>, user: &U) -> Builder<M>` | The records the user may reach | [Scope the records a user sees](scoping.md) |
| `rules(user: &U, record: Option<&M>) -> Rules<M>` | Rules besides the fields' own, which may read the user and the record | [Authorize a resource](authorization.md) |
| `form_locked(record: &M, user: &U) -> Option<String>` | Why a record's form is locked, or `None` | [Customize the Create and Edit pages](create-and-edit-pages.md) |
| `#[filter("name")]`, `#[ternary("name")]`, `#[tab("name")]`, `#[search("name")]`, `#[sort("name")]` methods | What the table's filter, ternary filter, tab, search or sort of that name does to the query | [Tables](../tables/index.md) |

### Writes

| Function | Runs | Guide |
|---|---|---|
| `before_create(user)`, `after_create(record, user)` | Around a create | [Run code before and after a write](lifecycle-hooks.md) |
| `before_save(record, user)`, `after_save(record, user)` | Around an update | [Run code before and after a write](lifecycle-hooks.md) |
| `before_delete(record, user)`, `after_delete(record, user)` | Around a delete | [Run code before and after a write](lifecycle-hooks.md) |
| `mutate_before_create(data, user)`, `mutate_before_save(data, record, user)` | Change the form's valid values before the write | [Run code before and after a write](lifecycle-hooks.md#change-the-forms-values-before-theyre-written) |
| `mutate_before_fill(data, record, user)` | Change the values a page shows a record with | [Run code before and after a write](lifecycle-hooks.md#change-what-the-form-shows) |
| `create_using(data, user)`, `save_using(record, data, user)`, `delete_using(record, user)` | Perform the write in place of the model | [Replace a write](replacing-writes.md) |
| `create_page_redirect(record)`, `edit_page_redirect(record)` | Where a save goes, a `ResourcePage` | [Customize the Create and Edit pages](create-and-edit-pages.md) |
| `created_notification(record)`, `saved_notification(record)` | The save's toast, an `Option<Notification>` | [Customize the Create and Edit pages](create-and-edit-pages.md) |

On a resource with `input`, the hooks around a create or an update may take the extra inputs as the argument before the user.

### Actions

| Function | Lists | Default |
|---|---|---|
| `record_actions(actions: Actions<Self>) -> Actions<Self>` | Each row's actions | **Edit** and **Delete** in a menu |
| `toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self>` | The bulk actions and the toolbar's | A bulk delete |
| `index_header_actions` | The list's header | The export and the import the resource configures |
| `create_header_actions` | The create page's header | None |
| `edit_header_actions` | The edit page's header | **View** and **Delete** |
| `view_header_actions` | The View page's header | **Edit** |
| `export(action: ExportAction<M>) -> ExportAction<M>` | The list's export | None; see [Export records](exports.md) |
| `import(action: ImportAction<M>) -> ImportAction<M>` | The list's import | None; see [Import records](imports.md) |

The header functions each take and return an `Actions<Self>`. See [Place actions on pages](../actions/placing-actions.md).

### Global search

| Function | Default |
|---|---|
| `modify_global_search_query(query: Builder<M>, search: &str) -> Builder<M>` | The query as it is |
| `global_search_result_title(record: &M) -> String` | The record's title |
| `global_search_result_details(record: &M) -> Vec<(&'static str, String)>` | None |
| `global_search_result_url(record: &M) -> Option<String>` | The View page the policy allows, else the edit page |
| `global_search_result_actions() -> Vec<UrlAction<M>>` | None |

See [Make records findable from global search](global-search.md).

### Other views, titles and access

| Function | Declares | Guide |
|---|---|---|
| `lenses() -> Vec<Lens<M>>`, with `#[lens("name")]` methods | Other tables of the records, at their own URLs | [Offer other views of a resource](lenses.md) |
| `record_title(record: &M) -> String` | A record's title, computed rather than read from one column | [Set labels, URLs and navigation](labels-and-urls.md) |
| `mcp() -> McpAccess<Self>` | What AI clients may read, write and run | [Serve an MCP server](../ai-and-apis/mcp-server.md) |
| `api() -> ApiAccess<Self>` | What the HTTP API exposes | [Serve an HTTP API](../ai-and-apis/http-api.md) |

```rust,ignore {title="src/admin/resources/orders.rs"}
impl OrderResource {
    /// "Order #10263 for Olivia Martin", in headings, breadcrumbs and toasts.
    fn record_title(order: &Order) -> String {
        format!("Order #{} for {}", order.number, order.customer.name)
    }

    /// Agents read the orders and run Mark as shipped, never the notes.
    fn mcp() -> McpAccess<Self> {
        McpAccess::read()
            .action::<MarkAsShipped>()
            .without_fields([Order::notes])
            .description("The shop's orders, which the team ships.")
    }

    /// Scripts read the orders; the API opens nothing by default.
    fn api() -> ApiAccess<Self> {
        ApiAccess::read().without_fields([Order::notes])
    }
}
```

A resource registered twice with a configuration takes `Panel::configured_resource(OrderResource::with(config))`, which changes its slug, labels and scope, and `OrderResource::url_for(config)` links to that registration.

## What the macro generates

Beside the `Resource` implementation, the macro gives the resource:

| Item | Gives |
|---|---|
| `url(page: ResourcePage<'_, K>)` | The absolute URL of a page in the panel `Admin`, the key typed as the route key |
| `url_in::<P>(page)` | The same in the panel whose ID type is `P` |
| `create_url_with(\|data\| ..)` | The create page's URL with fields filled |
| `action_url::<A>(&key)` | The list's URL with the action's modal open on a record |
| `scoped_query(user)` | A query of the records the user reaches through the resource: its `query` scope, the request's tenant, nothing from the trash |

`halogen::ModelResource`, which the macro implements too, answers the policy's questions for your own code: `check(user, record, RecordAbility::Update)`, `check_create(user)` and `check_export(user)`, each an `async` function that returns a `laravel::Result<Access>`. See [Link to a resource's pages](linking.md) for the URLs.

The macro also types each page's props from the table's columns and the form's fields, so a page receives only what it shows: a column the resource doesn't show stays on the server, and so does a model field marked `#[serde(skip)]`.

With an import, the macro generates the import's workflow, `OrderResourceImport`, and its jobs, beside the resource in your crate. A queued export, a queued action and the import each get their job generated there too, since a queue job can't be generic.

## A resource over a store

`#[halogen::resource(store = ProductPhotos, policy = ProductPhotoPolicy)]` puts a record store's records in the panel. It takes `store`, `policy`, `user`, `slug`, `model_label`, `plural_model_label`, `navigation_label`, `navigation_icon`, `navigation_group`, `navigation_sort`, `navigation`, `record_title_attribute`, `view`, `without_version_check`, `without_activity_log`, `max_content_width`, `without_sticky_form_actions`, `autosave`, `cluster` and `requires_tenant_subscription`, and three of its own:

| Argument | Does |
|---|---|
| `without_create_page` | Leaves the Create page out, for a store that doesn't create |
| `without_edit_page` | Leaves the edit page out, for a store that doesn't update |
| `without_view_page` | Leaves the View page out |

Its block declares `form` and `table`, and may declare `infolist`, `rules`, `record_actions`, `toolbar_actions`, `edit_header_actions` and `view_header_actions`. Anything that stands on a model fails to compile. See [Build a resource over other data](record-stores.md).

## Compile errors

The macro checks its arguments as it expands, so each of these fails `cargo check` with the message shown:

| Mistake | Message |
|---|---|
| No `model` | ``missing `model`: expected `#[halogen::resource(model = Post, policy = PostPolicy)]` `` |
| A string for an icon | `` `navigation_icon` takes an `Icon`, such as `navigation_icon = Icon::Users` `` |
| `parent` without `parent_relationship` | ``a nested resource names the relation to its parent: `parent = MeetupResource, parent_relationship = AgendaItem::meetup` `` |
| `soft_deletes` on a nested resource | `` a nested resource deletes its records for good: remove `soft_deletes` `` |
| `simple` on a nested resource | `` a nested resource's records have their own create and edit pages: remove `simple` `` |
| `version` with `without_version_check` | `` `version` names the column that versions the records, which `without_version_check` doesn't check: remove one of them `` |
| `tenant` with `without_tenant_scope` | `` `without_tenant_scope` shares the records between every tenant, which `tenant` gives each record one of: remove one of them `` |
| A column of another model | `` `record_title_attribute` takes a column of `Order`, such as `record_title_attribute = Order::title` `` |

## Testing

`assert_resource_smoke::<OrderResource>(&app, &admin, [&staff], factory)` walks a resource through its list, pages and writes as a user who holds every ability, and checks the refusals for the others. [Test resource pages and writes](../testing/resources.md) covers it and the typed requests for each page.

## See also

- Concept: [Resources](index.md)
- How-to: [Create a resource](create-a-resource.md)
- How-to: [Authorize a resource](authorization.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
