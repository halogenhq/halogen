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

`#[halogen::resource]` generates a policy-guarded resource from an implementation block containing its form and table.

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

The macro declares `pub struct OrderResource` and implements `halogen::Resource`. Register it with `.resource::<OrderResource>()`. Registration builds its schema and collects configuration problems for the panel's boot report.

`form` and `table` are required. Other recognized methods configure resource behavior; ordinary methods stay available as application helpers. A near miss on a recognized name is a compile error:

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

Flags take no value: write `simple`, rather than `simple = true`. Duplicate arguments fail with "duplicate argument". Unknown arguments produce the accepted-name list.

### `model`

Select the Laravel for Rust `#[model]` struct whose typed columns bind the form and table, such as `Order::number`. The model needs no other declaration. Its route key determines record URLs, and an unparseable key answers `404`.

Boot rejects forms that can omit required create columns unless a [replacement create](replacing-writes.md) supplies the record itself.

### `policy`

Select the type providing resource abilities. The required methods depend on enabled operations; missing methods fail compilation. [Authorize a resource](authorization.md) lists them and their fallbacks.

### `user`

Override the user type used by policy methods and hooks when it differs from `crate::models::User`.

### `slug`

Set the resource's URL segment. Reserved or duplicate slugs prevent boot. [Set labels, URLs and navigation](labels-and-urls.md) lists the route boundaries.

### `model_label`, `plural_model_label`

Set singular and plural record names for headings, buttons and notifications. For `Order`, the defaults are "order" and "orders".

### `navigation_label`

Set navigation text independently of the model labels. The default for `Order` is **Orders**.

### `navigation_icon`

Set a typed [Lucide icon](https://lucide.dev/icons), such as `Icon::ShoppingCart`. String icon names fail compilation.

### `navigation_active_icon`

Set the icon used while a resource page is active.

### `navigation_group`

Join a value of the panel's group type, such as `Department::Sales`. That type derives `HasLabel`; strings aren't accepted.

### `navigation_parent_item`

Nest this navigation item beneath the named resource's item.

### `navigation_sort`

Order items within their group, lowest first. Unsorted items follow in registration order.

### `navigation`

Set `false` to hide the item without removing routes. Nested resources have no item and reject `navigation = true`.

### `cluster`

Join a [cluster](../panels/clusters.md), using its URL prefix, breadcrumb and sub-navigation. This can't be combined with a nested parent.

### `simple`

Use list modals for creation and editing, with no standalone Create or Edit page. See [Manage records in modals](simple-resources.md).

### `max_content_width`

Override the panel's content width for this resource, for example with `Width::Full`.

### `record_title_attribute`

Choose the column used for record display titles and relationship picker searches. Without one, display titles use the route key.

### `view`

Set `true` to authorize View through the policy's `view`. Otherwise View uses `update`. See [Add a View page](view-page.md).

### `version`

Choose an integer counter incremented by resource saves, such as `Order::lock_version`. [Handle concurrent edits](stale-saves.md) covers token selection and conflict handling.

### `without_version_check`

Disable update and action version comparisons. Combining it with `version` fails compilation.

### `soft_deletes`

Choose the nullable deletion timestamp. [Delete, trash and restore records](soft-deletes.md) covers the filter, policies and actions required to manage it.

### `database_transactions`

Override the panel's preferred transaction behavior. Operations needing atomic checks still require transactions. See [Errors and transactions](lifecycle-hooks.md#errors-and-transactions).

### `autosave`

Set the edit form's idle delay before saving, for example `Duration::from_secs(5)`. [Keep drafts and autosave](../forms/drafts-and-autosave.md) covers form behavior.

### `without_sticky_form_actions`

Place Create and Edit buttons below the form instead of in the sticky action bar.

### `input`

Name a struct deriving `halogen::Input` for [extra inputs](../forms/extra-inputs.md). Hooks receive these noncolumn values as typed data.

### `without_projection`

Serialize whole model records into page props instead of projecting the displayed attributes. Review the exposure described in [Security](../production/security.md).

### `without_activity_log`

Exclude resource writes, exports and imports from the [activity log](../realtime-and-collaboration/activity-log.md) and omit the record timeline.

### `discussions`

Add a [discussion](../realtime-and-collaboration/discussions.md) to Edit and View.

### `globally_searchable_attributes`

Opt into global search with typed columns, including belongs-to pairs such as `(Order::customer, Customer::name)`. [Make records findable from global search](global-search.md) covers access and query behavior.

### `global_search_results_limit`, `global_search_sort`, `split_global_search_terms`

Set the result cap, group position and term splitting. These arguments require `globally_searchable_attributes`; the limit must be positive.

### `parent`, `parent_relationship`

Declare both the parent resource and the child's belongs-to relation. [Nest a resource under its parent](nested-resources.md) describes routes and parent authorization.

### `tenant`, `tenant_ownership_relationship`

Declare a tenant type and ownership through a key column, a belongs-to parent owned by the tenant, or a belongs-to-many tenant relation. Supply both arguments together. [Multi-tenancy](../panels/tenancy.md) describes the available ownership forms.

### `without_tenant_scope`

Share this resource's records across tenants. It can't accompany `tenant`. Tenant panels require an ownership declaration or this explicit opt-out.

### `requires_tenant_subscription`

Override whether the tenant needs a subscription for these pages. See [Require a subscription](../panels/tenant-billing.md).

### `store`

Replace the model with a record store. The [store resource arguments](#a-resource-over-a-store) have a separate supported set.

## Functions

Only `form` and `table` are required. Schema-building functions are synchronous. Hooks, mutations, replacement writes, form locks and navigation badge queries may be async.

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

On resources declaring `input`, create and update hooks can receive that typed value immediately before the user argument.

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

Each header function takes and returns `Actions<Self>`. [Place actions on pages](../actions/placing-actions.md) describes placement constraints.

### Global search

| Function | Default |
|---|---|
| `modify_global_search_query(query: Builder<M>, search: &str) -> Builder<M>` | The query as it is |
| `global_search_result_title(record: &M) -> String` | The record's title |
| `global_search_result_details(record: &M) -> Vec<(&'static str, String)>` | None |
| `global_search_result_url(record: &M) -> Option<String>` | The View page the policy allows, else the edit page |
| `global_search_result_actions() -> Vec<UrlAction<M>>` | None |

These functions require global search attributes and stay synchronous.

### Other views, titles and access

| Function | Declares | Guide |
|---|---|---|
| `lenses() -> Vec<Lens<M>>`, with `#[lens("name")]` methods | Other tables of the records, at their own URLs | [Offer other views of a resource](lenses.md) |
| `record_title(record: &M) -> String` | A record's title, computed rather than read from one column | [Set labels, URLs and navigation](labels-and-urls.md) |
| `mcp() -> McpAccess<Self>` | What AI clients may read, write and run | [Serve an MCP server](../ai-and-apis/mcp-server.md) |
| `api() -> ApiAccess<Self>` | What the HTTP API exposes | [Serve an HTTP API](../ai-and-apis/http-api.md) |

Configure MCP access in the resource:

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

Register a configured resource with `Panel::configured_resource(OrderResource::with(config))`. Its configuration supplies the slug, labels and scope. `url_for(config)` targets that registration.

## What the macro generates

| Helper | Result |
|---|---|
| `url(ResourcePage<'_, K>)` | Absolute page URL in `Admin`, with a typed route key |
| `url_in::<P>(page)` | Page URL in panel `P` |
| `create_url_with(\|data\| ..)` | Create URL carrying typed initial values |
| `action_url::<A>(&key)` | List URL opening a record action modal |
| `scoped_query(user)` | Query inside resource and tenant scopes, excluding trash |

[Link to a resource's pages](linking.md) covers these destinations. The generated `ModelResource` implementation also exposes async `check(user, record, RecordAbility::Update)`, `check_create(user)` and `check_export(user)`, returning `laravel::Result<Access>`.

Generated row projections include attributes needed by page components and exclude model fields marked `#[serde(skip)]`. Import workflows and queue job types are generated beside the resource in the application crate. An order import's workflow is named `OrderResourceImport`.

## A resource over a store

Declare `store = ProductPhotos, policy = ProductPhotoPolicy` to use a store. Supported shared arguments are `policy`, `user`, `slug`, the model and navigation labels, `navigation_icon`, `navigation_group`, `navigation_sort`, `navigation`, `record_title_attribute`, `view`, `without_version_check`, `without_activity_log`, `max_content_width`, `without_sticky_form_actions`, `autosave`, `cluster` and `requires_tenant_subscription`.

| Store-only flag | Effect |
|---|---|
| `without_create_page` | Omit Create |
| `without_edit_page` | Omit Edit |
| `without_view_page` | Omit View |

Declare `form` and `table`. Optional functions are `infolist`, `rules`, `record_actions`, `toolbar_actions`, `edit_header_actions` and `view_header_actions`. Model-dependent declarations fail compilation. [Build a resource over other data](record-stores.md) describes capabilities and boot checks.

## Compile errors

The macro validates declarations during expansion. Each error points to the argument that needs correction.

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

Name the child’s belongs-to relation.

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

Choose a version column or disable checking, rather than declaring both.

`version = Order::lock_version`

### `tenant` with `without_tenant_scope`

```text
`without_tenant_scope` shares the records between every tenant, which `tenant` gives each record one of: remove one of them
```

Declare tenant ownership or explicitly share the records, rather than declaring both.

`without_tenant_scope`

### A column of another model

```text
`record_title_attribute` takes a column of `Order`, such as `record_title_attribute = Order::title`
```

Choose a column of the resource’s own model.

`record_title_attribute = Order::number`

## Testing

Use `assert_resource_smoke::<OrderResource>(&app, &admin, [&staff], factory)` to exercise resource pages and writes. Supply a fully authorized user and users whose abilities should be refused. [Test resource pages and writes](../testing/resources.md) covers focused assertions.

## See also

- Concept: [Resources](index.md)
- How-to: [Create a resource](create-a-resource.md)
- How-to: [Authorize a resource](authorization.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
