---
title: Resource definition
description: Look up the resource macro's arguments, the hooks of ResourceHooks, the generated helpers and the configuration errors.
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

`#[halogen::resource]` declares a [resource](index.md) on its `impl halogen::ResourceHooks`. It implements the traits through which the panel builds the resource's pages, authorizes each request and reads and writes its records, and the compiler checks each hook of the `impl` against the trait.

## Usage

The attribute goes on `impl halogen::ResourceHooks for OrderResource`. This declaration finds orders by number or customer name, versions each edit with `Order::lock_version` and puts orders first in Sales. Its form edits the number and the customer, and its list sorts and searches by number.

::include[../../../rust/examples/shop/docs/resources/src/definition.rs#resources/definition/1]{meta='title="src/admin/resources/orders.rs" preview="An Orders list that spans the whole width of the page, with a New order button, a search field and a sortable Number column."'}

The macro declares the struct too. `Panel::resource::<OrderResource>()` registers it, and the panel builds its schemas and collects its configuration errors at boot.

**Binds to** a Laravel for Rust model's columns and relations, or a record store's `Row`.

**Compiles only on** that model or row, with columns that meet each component's bounds, a policy that has the methods its pages need, and hooks with the trait's names and signatures. A misspelt hook gives:

```text
error[E0407]: method `rule` is not a member of trait `halogen::ResourceHooks`
```

## Arguments

| Subject | Arguments | Default |
|---|---|---|
| [Source](#record-source) | `model`, `store` | Choose one |
| [Access](#policy-and-user) | `policy`, `user` | Policy required, user `crate::models::User` |
| [Names](#names) | `slug`, `model_label`, `plural_model_label`, `navigation_label` | Derived from model or row |
| [Navigation](#navigation) | `navigation`, `navigation_icon`, `navigation_active_icon`, `navigation_group`, `navigation_parent_item`, `navigation_sort` | Visible with no explicit placement |
| [Pages](#page-shape) | `simple`, `max_content_width`, `without_sticky_form_actions` | Full pages, panel width, sticky actions |
| [Identity](#record-identity) | `record_title_attribute`, `version`, `without_version_check` | Route key and timestamp or hash |
| [Registrations](#registrations) | `configuration` | One registration |
| [Writes](#write-behaviour) | `database_transactions`, `autosave`, `input`, `soft_deletes` | Panel transaction setting, no autosave, no extra input, no trash |
| [Exposure](#data-exposure) | `without_projection`, `without_activity_log`, `discussions` | Selected fields, panel logging, no discussions |
| [Search](#search) | `globally_searchable_attributes`, `global_search_results_limit`, `global_search_sort`, `split_global_search_terms` | Off until configured, ten results, position zero, table term splitting |
| [Hierarchy](#hierarchy-and-tenancy) | `cluster`, `parent`, `parent_relationship`, `tenant`, `tenant_ownership_relationship`, `without_tenant_scope`, `requires_tenant_subscription` | No parent or cluster, subscription follows panel |

A flag such as `simple` stands alone, and a boolean argument such as `navigation = false` takes its value. The macro refuses an argument given twice, and for an unknown one it suggests the closest name it accepts.

### Record source

A `#[model]` brings its typed columns. For data that no model holds, `store` names a [record store](record-stores.md), which the container resolves, and the attribute goes on `impl halogen::StoreHooks`.

### Policy and user

The operations the resource offers decide which methods its [policy](authorization.md) implements. `user` sets the type that the policy's methods and the hooks take.

### Names

The [naming rule](../reference/routes.md) splits the declared name into words: `OrderItem` gives **order item**, **Order Items** and `order-items`, and `OauthClient` gives `oauth-clients`. The label arguments override the singular, the plural and the navigation label with words or a [catalog key](../panels/languages.md#label-your-own-fields-from-a-catalog).

The macro checks declared slugs and those derived from the model, so a name in another script needs a slug of its own. The boot check covers kebab case and collisions, values that only exist at run time included.

### Navigation

An icon is a variant of `Icon`. `navigation_group` takes the group's label, usually a variant of an enum that derives `HasLabel`, as `Department::Sales`. A parent item names another resource. The active icon is the resting one unless set. Lower sort positions come first, and unsorted items follow in registration order. `navigation = false` hides the item and keeps its routes. [Navigation and badges](labels-and-urls.md) has the details.

### Page shape

[`simple`](simple-resources.md) creates and edits records in modals of the list, which have no page header, in place of the [Create](create-page.md) and [Edit](edit-page.md) pages. The [View](view-page.md) page takes no argument: the policy's `view` authorizes it, or `update` when the policy has none. `max_content_width` sets the pages' width, and `without_sticky_form_actions` puts the form's actions below it.

### Record identity

`record_title_attribute` names the column that titles a record and that pickers search. The [`record_title` hook](labels-and-urls.md#name-individual-records) composes the title it shows. `version` names an integer counter that guards [concurrent edits](stale-saves.md), and it can't be combined with `without_version_check`.

### Registrations

A configuration type implements `ResourceConfiguration` and `Default`, and each value may change the slug, the labels and whether records can be created. `Panel::resource` registers the default, and `Panel::configured_resource` [each other value](labels-and-urls.md#register-a-configured-resource). The hooks that take the configuration, `query`, `page_heading` and `record_heading`, receive the registration's value. Nested resources and store resources take no configuration.

### Write behaviour

`database_transactions` overrides the panel's choice of whether writes run in a transaction. A check that has to be atomic runs in one either way. `autosave` takes the length of the pause after which a form saves itself, such as `Duration::from_secs(5)`. `input` names a typed value that the create and save hooks take beside the form's data. [Soft deletes](soft-deletes.md) need a nullable timestamp column and the abilities to restore and to delete for good.

### Data exposure

`without_projection` serializes whole records, so read [data exposure](../concepts/security.md) before you set it. `without_activity_log` leaves the resource out of the [activity log](activity-log.md) and its timeline. `discussions` turns on record discussions.

### Search

Searchable attributes are columns, or pairs of a belongs-to relation and a column of the related model. [Global search](global-search.md) needs its attributes before any other search argument or its hooks, and a result limit above zero.

### Hierarchy and tenancy

A [cluster](../panels/clusters.md) adds its prefix and its sub-navigation. A [nested resource](nested-resources.md) names its parent and the relationship to it, and can't be simple, trash its records, join a cluster or take a configuration.

`tenant` and the ownership relationship go together. `without_tenant_scope` shares the records between every tenant. [Billing](../tenancy/billing.md) covers the subscription check.

## Hooks

Each hook is a method of `ResourceHooks` with a default. The attribute declares the trait's associated types from its arguments: `Input` from `input`, `Configuration` from `configuration` and `Parent`, the parent resource's model, from `parent`, each `()` without it. In the signatures, `M` is the model and `U` the user.

`form` and `table` are required. The attribute reads `form`, `table`, `lenses`, `infolist`, `export` and `rules` for the columns and relations they name. The [table's queries](../tables/index.md) that no column holds are closures in `table` itself: a query filter's, a tab's, a search's and a named sort's `query_with`. Any other function of the resource goes in an `impl` of its own.

### Page content and access

| Method | Inputs and return value |
|---|---|
| `form` | `Form<M> -> Form<M>` for Create and Edit |
| `table` | `Table<M> -> Table<M>` for List |
| `infolist` | `Infolist<M> -> Infolist<M>` for View |
| `lenses` | `Vec<Lens<M>>`, the resource's [other lists](lenses.md) |
| `query` | `Builder<M>`, `Option<&U>` and `&Self::Configuration` return the scoped builder |
| `rules` | `&U, Option<&M> -> Rules<M>` |
| `form_locked` | `async`, `&M, &U -> Option<String>` with the refusal reason |
| `relation_managers` | Takes and returns `RelationManagers<Self>` |
| `record_sub_navigation` | Takes and returns `SubNavigation<Self>` |
| `header_widgets`, `footer_widgets` | Take and return `Widgets<U>` |
| `navigation_badge` | `async`, `&U, &Self::Parent -> laravel::Result<Option<Badge>>` |
| `record_title` | `&M -> String` |
| `page_heading` | `async`, `RecordLessPage`, user and configuration return `laravel::Result<PageHeading>` |
| `record_heading` | `async`, `ResourcePage<'_, M>`, user and configuration return `laravel::Result<PageHeading>` |

`query` receives `None` for a guest, and a resource that no guest reaches returns `halogen::reaches_nothing(query)` for one. `page_heading` words the list and the create page without reading a record. `record_heading` words every page, the edit and View pages with their record, so a resource writes one of the two.

### Writes and feedback

| Methods | Arguments in order | Success value |
|---|---|---|
| `before_create` | Extra input, user | `()` |
| `after_create` | Created record, extra input, user | `()` |
| `before_save`, `after_save` | Stored or saved record, extra input, user | `()` |
| `before_delete`, `after_delete` | Record, user | `()` |
| `before_reorder`, `after_reorder` | Records in their order, user | `()` |
| `mutate_before_create` | Mutable form data, extra input, user | `()` |
| `mutate_before_save` | Mutable form data, record, extra input, user | `()` |
| `mutate_before_fill` | Mutable form data, record, user | `()` |
| `create_record` | Validated data, user | Created record |
| `save_record` | Stored record, validated data, user | Saved record |
| `delete_record` | Record, user | `()` |
| `create_page_redirect`, `edit_page_redirect` | Saved record | `ResourcePage` |
| `created_notification`, `saved_notification` | Saved record | `Option<Notification>` |

[Hooks](lifecycle-hooks.md) and [replacement writes](replacing-writes.md) are `async` and return `laravel::Result`. The extra input is `&Self::Input`, `&()` without `input`. Redirects and notifications return their value as it is.

### Action placement

Each method takes and returns the builder it names, and a placement you write replaces its [default actions](../actions/placing-actions.md).

| Method | Builder | Default |
|---|---|---|
| `record_actions` | `Actions<Self>` | Edit and Delete |
| `toolbar_actions` | `BulkActions<Self>` | Bulk delete |
| `index_header_actions` | `Actions<Self>` | Configured imports and exports |
| `create_header_actions` | `Actions<Self>` | Empty |
| `edit_header_actions` | `Actions<Self>` | View and Delete |
| `view_header_actions` | `Actions<Self>` | Edit |
| `export` | `ExportAction<M>` | Off |
| `import` | `ImportAction<M>` | Off |

### Search results and client access

| Method | Result |
|---|---|
| `modify_global_search_query` | Builder after scope and search terms |
| `global_search_result_title` | Display string |
| `global_search_result_details` | `Vec<(Label, String)>` |
| `global_search_result_url` | Optional destination |
| `global_search_result_actions` | URL actions |
| `mcp`, `api` | Client access declarations |

The global search's hooks build a query or read the record already loaded, so they aren't `async`. Client access takes `halogen::mcp::McpAccess`, `halogen::api::ApiAccess` and `crate::admin::actions::MarkAsShipped`. Both methods go in the resource's hooks, which register the action.

::include[../../../rust/examples/shop/samples/roadmap/resources/definition.rs#resources/definition/3]{meta='title="src/admin/resources/orders.rs"'}

Both clients read orders without their notes, and only the [MCP client](../integrations/mcp-server.md) may run the shipping action. The [HTTP API](../integrations/http-api.md) exposes nothing until a resource says so.

## Capability traits and generated helpers

`Resource<U>` hands the panel the resource's identity, navigation, schema, reads, authorization and actions. Its optional capabilities, writes, imports, exports, search, tenancy, activity and discussions, return `None` where the resource lacks them.

The macro generates [typed links](linking.md): `url`, `url_in::<P>`, `create_url_with` and `action_url::<A>`. A configured resource adds `with_configuration`, `configured_url` and `configured_url_in::<P>`. An application's own queries start from `scoped_query`.

`ModelResource` exposes the typed create, update and export checks. Import workflows and their jobs live in your application's crate. A store resource's [`StoreHooks`](record-stores.md#register-the-resource) have the hooks above that read no model's table, and the boot check makes sure its store offers every operation its pages expose.

## Compile errors

### Hooks on an inherent impl

```text
`#[halogen::resource]` goes on an `impl` of `halogen::ResourceHooks`, as `impl halogen::ResourceHooks for PostResource`
```

Write the hooks as an `impl halogen::ResourceHooks for OrderResource`.

### Misspelt hook

```text
error[E0407]: method `rule` is not a member of trait `halogen::ResourceHooks`
```

Use the hook's name, which the compiler suggests, or move your own function into an `impl OrderResource` of its own.

### Missing source

```text
missing `model`: expected `#[halogen::resource(model = Post, policy = PostPolicy)]`
```

Name one source, `model` or `store`, and the policy.

### Invalid model type

```text
error[E0277]: the trait bound `Draft: Model` is not satisfied
```

Name a type that Laravel for Rust's `#[model]` declares.

### Untyped icon

```text
`navigation_icon` takes an `Icon`, such as `navigation_icon = Icon::Users`
```

Pass a variant of `Icon`, such as `Icon::Users`.

### Missing parent relationship

```text
a nested resource names the relation to its parent: `parent = MeetupResource, parent_relationship = AgendaItem::meetup`
```

Set `parent_relationship` to the child's belongs-to relation.

### Nested trash

```text
a nested resource deletes its records for good: remove `soft_deletes`
```

Remove `soft_deletes`, or make the resource top-level to keep its records recoverable.

### Nested modal mode

```text
a nested resource's records have their own create and edit pages: remove `simple`
```

Remove `simple`, which keeps the child's own pages.

### Nested configuration

```text
a nested resource lives under its parent record's pages, which the panel registers once: remove `configuration`
```

Register the child once, under its parent.

### Page header in modals

```text
a simple resource creates and edits its records in its list's modals, which have no header, so it has no `edit_header_actions`: remove it, or remove `simple` to give the records their own pages
```

Put the actions on the rows to keep the modals, or remove `simple` for full pages.

### Two headings

```text
`record_heading` words every page of the resource, the list and the create page too: remove `page_heading`
```

Keep `page_heading` to word the list and the create page without a record, or `record_heading` to word every page.

### Conflicting version settings

```text
`version` names the column that versions the records, which `without_version_check` doesn't check: remove one of them
```

Keep `version` to check a counter, or remove it to opt out.

### Conflicting tenant settings

```text
`without_tenant_scope` shares the records between every tenant, which `tenant` gives each record one of: remove one of them
```

Records that a tenant owns keep `tenant` and drop the sharing flag. Shared records keep the flag and drop the ownership.

### Foreign model column

```text
`record_title_attribute` takes a column of `Order`, such as `record_title_attribute = Order::title`
```

Name a column of the resource's model, such as `Order::number`.

## Testing

Start with [smoke tests](../testing/smoke-tests.md), which cover the pages and writes the resource offers. Then assert what each role may do, that keys out of scope are refused and that a stale version is caught.

## See also

- How-to: [Define and register a resource](create-a-resource.md)
- How-to: [Set labels, URLs and navigation](labels-and-urls.md)
- Explanation: [What the compiler and boot check catch](../concepts/type-safety.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
