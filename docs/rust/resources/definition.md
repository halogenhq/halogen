---
title: Resource definition
description: Look up resource macro arguments, recognized functions, generated helpers and configuration errors.
type: reference
related:
  - resources/create-a-resource
  - resources/authorization
  - resources/scoping
  - resources/labels-and-urls
  - testing/resources
prerequisites:
  - resources
filament: Resource
roadmap: [P55, P59]
---

`#[halogen::resource]` declares a record workflow and generates implementations of Halogen's resource capability traits.

## Usage

Declare typed form and table builders in one implementation:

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

The macro declares the resource struct. Register it with `Panel::resource::<OrderResource>()`. Registration builds schemas and collects configuration problems for the boot report.

**Binds to:** a Laravel for Rust model's columns and relations, or a record store's `Row` type.

**Compiles only on:** columns belonging to the declared model or row, component-specific column bounds and the policy methods required by enabled operations. Missing or mismatched types fail at their declaration.

Near-miss function names fail rather than silently leaving a scope or rule unused:

```text
`rule` isn't a function that the resource reads: did you mean `rules`?
```

## Arguments

| Subject | Argument | Value and default |
|---|---|---|
| [Record source](#record-source) | `model`, `store` | Model or store type; choose one. |
| [Policy and user](#policy-and-user) | `policy`, `user` | Required policy; user defaults to `crate::models::User`. |
| [Names](#names) | `slug`, `model_label`, `plural_model_label`, `navigation_label` | Strings derived from the declared model or row name. |
| [Navigation](#navigation) | `navigation_icon`, `navigation_active_icon`, `navigation_group`, `navigation_parent_item`, `navigation_sort`, `navigation` | Optional typed placement; navigation defaults true. |
| [Page shape](#page-shape) | `simple`, `view`, `max_content_width`, `without_sticky_form_actions` | Modal opt-in; separate view policy defaults false; panel width; sticky actions by default. |
| [Record identity](#record-identity) | `record_title_attribute`, `version`, `without_version_check` | Route-key title; timestamp or hash version unless an integer counter is declared. |
| [Registrations](#registrations) | `configuration` | A `ResourceConfiguration` type; one registration without it. |
| [Write behaviour](#write-behaviour) | `database_transactions`, `autosave`, `input`, `soft_deletes` | Panel preference; no autosave; no extra input; no trash. |
| [Data exposure](#data-exposure) | `without_projection`, `without_activity_log`, `discussions` | Projection and activity on; discussions off. |
| [Search](#search) | `globally_searchable_attributes`, `global_search_results_limit`, `global_search_sort`, `split_global_search_terms` | Opt-in attributes; ten results; position zero; table splitting. |
| [Hierarchy and tenancy](#hierarchy-and-tenancy) | `cluster`, `parent`, `parent_relationship`, `tenant`, `tenant_ownership_relationship`, `without_tenant_scope`, `requires_tenant_subscription` | Optional hierarchy and ownership; subscription follows panel. |

Flags take no value, such as `simple`. Boolean macro arguments such as `view = true` aren't builder setters. Duplicate arguments fail with a duplicate-argument error; unknown arguments list accepted names.

### Record source

`model` selects a `#[model]` struct and its typed columns. `store` selects a container-resolved record store. [Record stores](record-stores.md) documents the separate supported subset. A model needs no additional column declaration beside `#[model]`.

### Policy and user

The policy provides operation abilities. Enabled capabilities determine required methods; [resource authorization](authorization.md) lists their fallbacks. `user` changes the type used by hooks and policy methods.

### Names

Slugs and labels follow the [contract naming rule](../reference/routes.md), independent of language type paths. Slugs pluralize the final word; `OrderItem` gives `order-items`. Model labels join lowercase words; navigation capitalizes them. Explicit labels override derivation in singular, plural, navigation order.

Declared and derived resource slugs are checked at compilation. Boot checks kebab case and route uniqueness too. Names outside ASCII need an explicit valid slug. Rust OAuth identifiers use `Oauth*`, producing `oauth` as one derived word.

### Navigation

Icons and groups are typed, and parent items name a resource type. Active icons fall back to normal icons. Lower sort positions appear first, followed by unsorted items in registration order. `navigation = false` retains routes. [Labels, URLs and navigation](labels-and-urls.md) covers route collisions and badges.

### Page shape

`simple` replaces the Create and Edit pages with list modals, which have no page header. `view = true` uses a separate policy view method. `max_content_width` overrides the panel; `without_sticky_form_actions` places buttons beneath the form. See [Create](create-page.md), [Edit](edit-page.md), [View](view-page.md) and [modals](simple-resources.md) for page controls.

### Record identity

`record_title_attribute` selects the title and picker-search column; a `record_title` function composes the title instead, which each record carries to its pages. `version` chooses an integer save counter. `without_version_check` opts out and can't accompany a version column. See [record titles](labels-and-urls.md#name-individual-records) and [concurrent edits](stale-saves.md).

### Registrations

`configuration` names a type that implements `ResourceConfiguration` and `Default`. Each value configures one registration of the resource: its slug, labels and create page, and the third argument that `query` and `page_heading` may take. `Panel::resource` adds the default value's registration, and `Panel::configured_resource` adds another, as [registering a resource twice](labels-and-urls.md#register-a-configured-resource) shows. A nested resource and a store-backed resource take no configuration.

### Write behaviour

`database_transactions` overrides the panel preference, but operations requiring atomic checks still use transactions. `autosave` takes an idle `Duration`. `input` names typed extra values. `soft_deletes` requires a nullable timestamp and restore and force-delete policy methods. [Write hooks](lifecycle-hooks.md) and [trash handling](soft-deletes.md) cover their consequences.

### Data exposure

`without_projection` serializes complete records rather than selected attributes; review [security](../concepts/security.md) before exposing more data. `without_activity_log` excludes resource activity and timeline. `discussions` adds record discussion content.

### Search

Search attributes accept model columns and belongs-to and related-column pairs. Limits must be positive; tuning arguments require attributes. Hooks remain synchronous because they build queries or read loaded records. [Global search](global-search.md) owns limits and authorization.

### Hierarchy and tenancy

A cluster supplies a URL prefix and sub-navigation. Nested resources require both `parent` and `parent_relationship`; they reject simple mode, soft deletes, clusters and configurations. Tenant type and ownership declaration appear together; `without_tenant_scope` explicitly shares records instead. Subscription overrides follow [tenant billing](../tenancy/billing.md).

## Functions

`form` and `table` are required. Schema-building functions are synchronous. Hooks, replacement writes, locks, page headings and badge queries may be async where their signatures support it. `C` below is the resource's `configuration` type, whose argument a function takes third only when the resource declares one.

### Page content and access

| Function | Input and output | Purpose |
|---|---|---|
| `form` | `Form<M> -> Form<M>` | Create and Edit fields. |
| `table` | `Table<M> -> Table<M>` | List columns and controls. |
| `infolist` | `Infolist<M> -> Infolist<M>` | View entries. |
| `query` | `Builder<M>, &U, &C -> Builder<M>` | Record boundary, for the registration. |
| `rules` | `&U, Option<&M> -> Rules<M>` | User- and record-dependent validation. |
| `form_locked` | `&M, &U -> Option<String>` | Reason to refuse form saves. |
| `relation_managers` | `RelationManagers<Self> -> RelationManagers<Self>` | Related tables. |
| `record_sub_navigation` | `SubNavigation<Self> -> SubNavigation<Self>` | Record destinations. |
| `header_widgets`, `footer_widgets` | `Widgets<U> -> Widgets<U>` | Contextual summaries. |
| `navigation_badge` | `&U -> Result<Option<Badge>>` | Deferred navigation count. |
| `record_title` | `&M -> String` | The record's title, which its pages, actions and toasts show. |
| `page_heading` | `HeadingPage<'_, M>, &U, &C -> Result<PageHeading>` | A page's title, heading, subheading and last breadcrumb. |

Marked `#[filter]`, `#[ternary]`, `#[tab]`, `#[search]` and `#[sort]` methods provide the named table query operations. [Tables](../tables/index.md) gives their signatures and registration. [Labels, URLs and navigation](labels-and-urls.md) shows `record_title` and `page_heading`.

### Writes and feedback

| Functions | Inputs and result |
|---|---|
| `before_create`, `after_create` | User; created record and user. |
| `before_save`, `after_save` | Stored or saved record and user. |
| `before_delete`, `after_delete` | Record and user. |
| `mutate_before_create` | Mutable data and user. |
| `mutate_before_save`, `mutate_before_fill` | Mutable data, record and user. |
| `create_record` | Valid data and user, returning model. |
| `save_record` | Stored record, valid data and user, returning model. |
| `delete_record` | Record and user, returning unit. |
| `create_page_redirect`, `edit_page_redirect` | Saved record, returning typed `ResourcePage`. |
| `created_notification`, `saved_notification` | Saved record, returning optional `Notification`. |

Hooks and writes return through `laravel::Result`; page redirects and notifications are synchronous. With `input`, create and update hooks may take the typed extra input immediately before the user. [Replacement writes](replacing-writes.md) and [lifecycle hooks](lifecycle-hooks.md) explain sequencing.

### Action placement

| Function | Builder and default |
|---|---|
| `record_actions` | `Actions<Self>`; Edit and Delete. |
| `toolbar_actions` | `BulkActions<Self>`; bulk delete. |
| `index_header_actions` | `Actions<Self>`; configured import and export. |
| `create_header_actions` | `Actions<Self>`; none. Not on a simple resource. |
| `edit_header_actions` | `Actions<Self>`; View and Delete. Not on a simple resource. |
| `view_header_actions` | `Actions<Self>`; Edit. |
| `export` | `ExportAction<M>`; absent without declaration. |
| `import` | `ImportAction<M>`; absent without declaration. |

Each takes and returns its builder. Custom header functions replace defaults. [Action placement](../actions/placing-actions.md) defines supported action kinds.

### Search results and client access

| Function | Result |
|---|---|
| `modify_global_search_query` | Builder after scope and terms. |
| `global_search_result_title` | Record display title. |
| `global_search_result_details` | `Vec<(Label, String)>`. |
| `global_search_result_url` | Optional URL override. |
| `global_search_result_actions` | URL actions. |
| `lenses` and `#[lens]` query methods | Dedicated table views. |
| `mcp`, `api` | Typed client exposure declarations. |

A resource declares what clients beyond the browser reach:

```rust,ignore {title="src/admin/resources/orders.rs"}
impl OrderResource {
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

[API access](../integrations/http-api.md) and [MCP access](../integrations/mcp-server.md) govern exposure beyond the browser.

## Capability traits and generated helpers

`Resource<U>` exposes identity, navigation, schema, reads, authorization and actions through dedicated capability traits. Optional traits cover writes, imports, exports, global search, tenancy, activity and discussions. A capability absent from a resource returns no implementation rather than promising an operation it can't perform.

Generated helpers include typed `url`, `url_in::<P>`, `create_url_with`, `action_url::<A>` and `scoped_query`. A resource with a `configuration` also gets `with_configuration`, which builds the resource for `Panel::configured_resource`, and `configured_url` and `configured_url_in::<P>`, which link to that registration's pages. `ModelResource` exposes typed create, update and export checks. Generated import workflow and job types live in the application crate. [Linking](linking.md) covers URL behaviour and panel registration errors.

Store-backed declarations support form and table, optional infolist, rules and action hooks, and page opt-outs. Model-only hooks and arguments fail compilation. Their boot check compares exposed operations to store capabilities.

[Resource API](https://docs.rs/halogen/latest/halogen/trait.Resource.html).

## Compile errors

### Missing source

```text
missing `model`: expected `#[halogen::resource(model = Post, policy = PostPolicy)]`
```

Supply the model or store and its policy.

### Invalid model type

```text
error[E0277]: the trait bound `Draft: Model` is not satisfied
```

Select a Laravel for Rust model or add its `#[model]` declaration.

### Untyped icon

```text
`navigation_icon` takes an `Icon`, such as `navigation_icon = Icon::Users`
```

Use a typed icon such as `Icon::Users`.

### Missing parent relationship

```text
a nested resource names the relation to its parent: `parent = MeetupResource, parent_relationship = AgendaItem::meetup`
```

Declare the child's belongs-to relationship beside its parent resource.

### Nested trash

```text
a nested resource deletes its records for good: remove `soft_deletes`
```

Remove soft deletes from the nested declaration.

### Nested modal mode

```text
a nested resource's records have their own create and edit pages: remove `simple`
```

Use full pages for a nested resource.

### Nested configuration

```text
a nested resource lives under its parent record's pages, which the panel registers once: remove `configuration`
```

Register a nested resource once, under its parent.

### Page header in modals

```text
a simple resource creates and edits its records in its list's modals, which have no header, so it has no `edit_header_actions`: remove it, or remove `simple` to give the records their own pages
```

Move the actions to `record_actions`, or give the records their own pages.

### Third argument without a configuration

```text
`query` takes the resource's configuration third, which needs `#[halogen::resource(.., configuration = Shelf)]`: `fn query(query: Builder<Order>, user: &User, shelf: &Shelf) -> Builder<Order>`
```

Declare `configuration`, or remove the third argument. `page_heading` fails the same way.

### Conflicting version settings

```text
`version` names the column that versions the records, which `without_version_check` doesn't check: remove one of them
```

Choose a counter or disable checks, rather than both.

### Conflicting tenant settings

```text
`without_tenant_scope` shares the records between every tenant, which `tenant` gives each record one of: remove one of them
```

Choose ownership or the explicit sharing opt-out.

### Foreign model column

```text
`record_title_attribute` takes a column of `Order`, such as `record_title_attribute = Order::title`
```

Use a column of this resource's model.

## Testing

Use resource smoke assertions for page and write coverage and focused tests for policies, scope and concurrency. [Test resource pages and writes](../testing/resources.md) describes the helpers and their typed inputs.

## See also

- How-to: [Define and register a resource](create-a-resource.md)
- How-to: [Set labels, URLs and navigation](labels-and-urls.md)
- Explanation: [What the compiler and boot check catch](../concepts/type-safety.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
