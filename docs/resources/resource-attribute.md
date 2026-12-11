---
title: "#[halogen::resource]"
description: Look up resource macro arguments, recognized functions, generated helpers and configuration errors.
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

`#[halogen::resource]` generates a policy-guarded resource from an implementation block that holds its form and table.

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="An Orders list that spans the whole width of the page, with a New order button, a search field and a sortable Number column."}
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

The macro declares `pub struct OrderResource` and implements `halogen::Resource`. Register it with `.resource::<OrderResource>()`. Registration builds its schema and adds its configuration problems to the panel's boot report.

`form` and `table` are required. The other recognized methods configure the resource's behavior, and any other method stays an ordinary helper of your application. A near miss on a recognized name is a compile error:

```text
`rule` isn't a function that the resource reads: did you mean `rules`?
```

## Arguments

| Argument | Value | Default |
|---|---|---|
| [`model`](#model) | Model type | Required unless using `store` |
| [`policy`](#policy) | Policy type | Required |
| [`user`](#user) | User type | `crate::models::User` |
| [`slug`](#slug) | String | Plural model name in kebab case |
| [`model_label`, `plural_model_label`](#model_label-plural_model_label) | Strings | Humanized model names |
| [`navigation_label`](#navigation_label) | String | Capitalized plural label |
| [`navigation_icon`](#navigation_icon) | `Icon` | None |
| [`navigation_active_icon`](#navigation_active_icon) | `Icon` | Normal icon |
| [`navigation_group`](#navigation_group) | Typed group | None |
| [`navigation_parent_item`](#navigation_parent_item) | Resource type | None |
| [`navigation_sort`](#navigation_sort) | `i32` | Registration order after sorted items |
| [`navigation`](#navigation) | Boolean | `true` |
| [`cluster`](#cluster) | Cluster type | None |
| [`simple`](#simple) | Flag | Off |
| [`max_content_width`](#max_content_width) | `Width` | Panel width |
| [`record_title_attribute`](#record_title_attribute) | Typed column | Route key supplies titles |
| [`view`](#view) | Boolean | `false` |
| [`version`](#version) | Integer column | `updated_at`, then projection hash |
| [`without_version_check`](#without_version_check) | Flag | Off |
| [`soft_deletes`](#soft_deletes) | `Option<Timestamp>` column | None |
| [`database_transactions`](#database_transactions) | Boolean | Panel preference |
| [`autosave`](#autosave) | `Duration` | None |
| [`without_sticky_form_actions`](#without_sticky_form_actions) | Flag | Off |
| [`input`](#input) | Type deriving `Input` | None |
| [`without_projection`](#without_projection) | Flag | Off |
| [`without_activity_log`](#without_activity_log) | Flag | Off |
| [`discussions`](#discussions) | Flag | Off |
| [`globally_searchable_attributes`](#globally_searchable_attributes) | Column list | No global search |
| [`global_search_results_limit`, `global_search_sort`, `split_global_search_terms`](#global_search_results_limit-global_search_sort-split_global_search_terms) | `u64`, `i32`, boolean | 10, 0, table splitting |
| [`parent`, `parent_relationship`](#parent-parent_relationship) | Resource type and belongs-to relation | Not nested |
| [`tenant`, `tenant_ownership_relationship`](#tenant-tenant_ownership_relationship) | Tenant type and ownership column or relation | Undeclared ownership |
| [`without_tenant_scope`](#without_tenant_scope) | Flag | Off |
| [`requires_tenant_subscription`](#requires_tenant_subscription) | Boolean | Panel requirement |
| [`store`](#store) | Record store type | None |

Flags take no value: write `simple`, rather than `simple = true`. A duplicate argument fails with "duplicate argument", and an unknown one lists the accepted names.

### `model`

Select the Laravel for Rust `#[model]` struct whose typed columns bind the form and the table, such as `Order::number`. The model needs no other declaration. Its route key builds the record URLs, and a key that doesn't parse answers `404`.

The boot refuses a form that can leave out a column a create requires, unless a [replacement create](replacing-writes.md) writes the record itself.

### `policy`

Select the type that provides the resource's abilities. The methods it needs depend on the operations the resource offers, and a missing method fails to compile. [Authorize a resource](authorization.md) lists them with their fallbacks.

### `user`

Name the user type of the policy's methods and the hooks when it isn't `crate::models::User`.

### `slug`

Set the resource's URL segment. A reserved or duplicate slug stops the boot. [Set labels, URLs and navigation](labels-and-urls.md) lists the route boundaries.

### `model_label`, `plural_model_label`

Set the singular and plural names of a record for headings, buttons and notifications. For `Order`, they're "order" and "orders" by default. Headings show the label as you write it: the Create page of `Order` is headed **Create order**.

### `navigation_label`

Set the sidebar item's text apart from the model labels. For `Order`, it's **Orders** by default. The global search heads the resource's group of results with it too.

### `navigation_icon`

Set a typed [Lucide icon](https://lucide.dev/icons), such as `Icon::ShoppingCart`. A string icon name fails to compile.

### `navigation_active_icon`

Set the icon the item shows while one of the resource's pages is open.

### `navigation_group`

Join a value of the panel's group type, such as `Department::Sales`. That type derives `HasLabel`; a string isn't accepted.

### `navigation_parent_item`

Nest the item under the named resource's item.

### `navigation_sort`

Order the items within their group, lowest first. Unsorted items follow in registration order.

### `navigation`

Set `false` to hide the item and keep the routes. A nested resource has no item and refuses `navigation = true`.

### `cluster`

Join a [cluster](../panels/clusters.md), under its URL prefix, breadcrumb and sub-navigation. A nested resource can't join one.

### `simple`

Create and edit in the list's modal, with no Create or Edit page of its own. See [Manage records in modals](simple-resources.md).

### `max_content_width`

Override the panel's content width for the resource, for example with `Width::Full`.

### `record_title_attribute`

Choose the column that titles a record and that relationship pickers search. Without one, a record's title is its route key.

### `view`

Set `true` to authorize the View page through the policy's `view`. Otherwise View follows `update`. See [Add a View page](view-page.md).

### `version`

Choose an integer counter that the resource's saves increment, such as `Order::lock_version`. [Handle concurrent edits](stale-saves.md) covers how the token is chosen and how a conflict shows.

### `without_version_check`

Turn off the version comparison of updates and actions. Combining it with `version` fails to compile.

### `soft_deletes`

Choose the nullable deletion timestamp. [Delete, trash and restore records](soft-deletes.md) covers the filter, policy methods and actions that manage it.

### `database_transactions`

Override the panel's preference for transactions. Operations that need atomic checks still require them. See [Errors and transactions](lifecycle-hooks.md#errors-and-transactions).

### `autosave`

Set how long the edit form waits idle before it saves, for example `Duration::from_secs(5)`. [Keep drafts and autosave](../forms/drafts-and-autosave.md) covers the form's behavior.

### `without_sticky_form_actions`

Place the Create and Edit buttons under the form instead of in the sticky action bar.

### `input`

Name a struct that derives `halogen::Input` for [extra inputs](../forms/extra-inputs.md). The hooks receive these values that no column holds as typed data.

### `without_projection`

Serialize whole records into the page props instead of projecting the attributes the pages show. Review the exposure that [Security](../production/security.md) describes first.

### `without_activity_log`

Leave the resource's writes, exports and imports out of the [activity log](../realtime-and-collaboration/activity-log.md), and its records' pages without a timeline.

### `discussions`

Add a [discussion](../realtime-and-collaboration/discussions.md) to the Edit and View pages.

### `globally_searchable_attributes`

Opt into the global search with typed columns, including belongs-to pairs such as `(Order::customer, Customer::name)`. [Make records findable from global search](global-search.md) covers access and query behavior.

### `global_search_results_limit`, `global_search_sort`, `split_global_search_terms`

Set the cap of results, the group's position and how the search splits its terms. These arguments need `globally_searchable_attributes`, and the limit must be positive.

### `parent`, `parent_relationship`

Declare the parent resource and the child's belongs-to relation together. [Nest a resource under its parent](nested-resources.md) describes the routes and the parent's authorization.

### `tenant`, `tenant_ownership_relationship`

Declare the tenant type and the ownership: through a key column, a belongs-to parent that the tenant owns, or a belongs-to-many relation to the tenants. Supply both arguments together. [Multi-tenancy](../panels/tenancy.md) describes each form of ownership.

### `without_tenant_scope`

Share the resource's records between tenants. It can't accompany `tenant`. A panel with tenants requires an ownership declaration or this explicit opt-out.

### `requires_tenant_subscription`

Override whether the tenant needs a subscription for the resource's pages. See [Require a subscription](../panels/tenant-billing.md).

### `store`

Replace the model with a record store. The [store resource arguments](#a-resource-over-a-store) are a separate set.

## Functions

Only `form` and `table` are required. Functions that build a schema are synchronous. Hooks, writes, replacement writes, form locks and navigation badge queries may be async.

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
| `create_record(data, user)`, `save_record(record, data, user)`, `delete_record(record, user)` | Perform the write in place of the model | [Replace a write](replacing-writes.md) |
| `create_page_redirect(record)`, `edit_page_redirect(record)` | Where a save goes, a `ResourcePage` | [Customize the Create and Edit pages](create-and-edit-pages.md) |
| `created_notification(record)`, `saved_notification(record)` | The save's toast, an `Option<Notification>` | [Customize the Create and Edit pages](create-and-edit-pages.md) |

On a resource that declares `input`, the create and update hooks can receive that typed value right before the user argument.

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

Each header function takes and returns `Actions<Self>`. [Place actions on pages](../actions/placing-actions.md) describes where each one may go.

### Global search

| Function | Default |
|---|---|
| `modify_global_search_query(query: Builder<M>, search: &str) -> Builder<M>` | The query as it is |
| `global_search_result_title(record: &M) -> String` | The record's title |
| `global_search_result_details(record: &M) -> Vec<(Label, String)>` | None; each label is words or a catalog's key |
| `global_search_result_url(record: &M) -> Option<String>` | The View page the policy allows, else the edit page |
| `global_search_result_actions() -> Vec<UrlAction<M>>` | None |

These functions need the global search's attributes and stay synchronous. The results come as a group under the resource's [`navigation_label`](#navigation_label).

### Other views, titles and access

| Function | Declares | Guide |
|---|---|---|
| `lenses() -> Vec<Lens<M>>`, with `#[lens("name")]` methods | Other tables of the records, at their own URLs | [Offer other views of a resource](lenses.md) |
| `record_title(record: &M) -> String` | A record's title, computed rather than read from one column | [Set labels, URLs and navigation](labels-and-urls.md) |
| `mcp() -> McpAccess<Self>` | What AI clients may read, write and run | [Serve an MCP server](../ai-and-apis/mcp-server.md) |
| `api() -> ApiAccess<Self>` | What the HTTP API exposes | [Serve an HTTP API](../ai-and-apis/http-api.md) |

Configure a record's title and the AI and API access in the resource:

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

Register a configured resource with `Panel::configured_resource(OrderResource::with(config))`. Its configuration supplies the slug, the labels and the scope, and `url_for(config)` leads to that registration.

## What the macro generates

| Helper | Result |
|---|---|
| `url(ResourcePage<'_, K>)` | The page's absolute URL in `Admin`, with a typed route key |
| `url_in::<P>(page)` | The page's URL in panel `P` |
| `create_url_with(\|data\| ..)` | The create URL, carrying typed initial values |
| `action_url::<A>(&key)` | The list's URL, opening a record action's modal |
| `scoped_query(user)` | The query inside the resource's and the tenant's scopes, without the trash |

[Link to a resource's pages](linking.md) covers these destinations. The generated `ModelResource` implementation also exposes the async `check(user, record, RecordAbility::Update)`, `check_create(user)` and `check_export(user)`, which return `laravel::Result<Access>`.

The generated row projections include the attributes the page's components need and leave out the model's fields marked `#[serde(skip)]`. Import workflows and queued job types are generated beside the resource in your application's crate: an order import's workflow is `OrderResourceImport`.

## A resource over a store

Declare `store = ProductPhotos, policy = ProductPhotoPolicy` to build the resource over a store. It takes these shared arguments: `policy`, `user`, `slug`, the model and navigation labels, `navigation_icon`, `navigation_group`, `navigation_sort`, `navigation`, `record_title_attribute`, `view`, `without_version_check`, `without_activity_log`, `max_content_width`, `without_sticky_form_actions`, `autosave`, `cluster` and `requires_tenant_subscription`.

| Store-only flag | Effect |
|---|---|
| `without_create_page` | Leaves out the Create page |
| `without_edit_page` | Leaves out the Edit page |
| `without_view_page` | Leaves out the View page |

Declare `form` and `table`. The optional functions are `infolist`, `rules`, `record_actions`, `toolbar_actions`, `edit_header_actions` and `view_header_actions`, and a declaration that needs a model fails to compile. [Build a resource over other data](record-stores.md) describes the store's capabilities and boot checks.

## Compile errors

The macro checks the declarations as it expands them, and each error points at the argument to correct.

### No `model`

```text
missing `model`: expected `#[halogen::resource(model = Post, policy = PostPolicy)]`
```

Supply the model and policy types.

`#[halogen::resource(model = Order, policy = OrderPolicy)]`

### A `model` that isn't a model

```text
error[E0277]: the trait bound `Draft: Model` is not satisfied
```

The type named by `model` lacks Laravel for Rust's `#[model]` attribute. Add `#[model]` to its struct, or name the model the resource manages.

`model = Order`

### A string for an icon

```text
`navigation_icon` takes an `Icon`, such as `navigation_icon = Icon::Users`
```

Use a typed icon.

`navigation_icon = Icon::Users`

### `parent` without `parent_relationship`

```text
a nested resource names the relation to its parent: `parent = MeetupResource, parent_relationship = AgendaItem::meetup`
```

Name the child's belongs-to relation.

`parent = OrderResource, parent_relationship = OrderItem::order`

### `soft_deletes` on a nested resource

```text
a nested resource deletes its records for good: remove `soft_deletes`
```

Remove the soft-delete declaration from the nested resource.

### `simple` on a nested resource

```text
a nested resource's records have their own create and edit pages: remove `simple`
```

Remove the simple-resource flag from the nested resource.

### `version` with `without_version_check`

```text
`version` names the column that versions the records, which `without_version_check` doesn't check: remove one of them
```

Choose a version column or turn the check off, rather than both.

`version = Order::lock_version`

### `tenant` with `without_tenant_scope`

```text
`without_tenant_scope` shares the records between every tenant, which `tenant` gives each record one of: remove one of them
```

Declare the tenant's ownership or share the records explicitly, rather than both.

`without_tenant_scope`

### A column of another model

```text
`record_title_attribute` takes a column of `Order`, such as `record_title_attribute = Order::title`
```

Choose a column of the resource's own model.

`record_title_attribute = Order::number`

## Testing

Use `assert_resource_smoke::<OrderResource>(&app, &admin, [&staff], factory)` to run through the resource's pages and writes, with a fully authorized user and the users whose abilities the policy refuses. [Test resource pages and writes](../testing/resources.md) covers the focused assertions.

## See also

- Concept: [Resources](index.md)
- How-to: [Create a resource](create-a-resource.md)
- How-to: [Authorize a resource](authorization.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
