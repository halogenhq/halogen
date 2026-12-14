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

`#[halogen::resource]` defines a [resource](index.md) and implements the traits the panel uses to build pages, authorize requests and work with records.

## Usage

Put the attribute on `impl OrderResource`. This declaration searches by number or customer name, tracks edits with `Order::lock_version` and places orders first in Sales. The form edits the number and customer. The list sorts and searches by number.

::include[../../../rust/examples/shop/src/docs/resources/definition.rs#resources/definition/1]{meta='title="src/admin/resources/orders.rs" preview="An Orders list that spans the whole width of the page, with a New order button, a search field and a sortable Number column."'}

The macro declares the struct. Register it with `Panel::resource::<OrderResource>()`. The panel builds the schemas and collects configuration errors at boot.

**Binds to** a Laravel for Rust model's columns and relations or a record store's `Row`.

**Compiles only on** the selected model or row, with columns that meet each component's bounds and a policy that supplies the required methods.

The macro checks method names too. For example, a misspelled validation hook gives this diagnostic.

```text
`rule` isn't a function that the resource reads: did you mean `rules`?
```

## Arguments

| Subject | Arguments | Default |
|---|---|---|
| [Source](#record-source) | `model`, `store` | Choose one |
| [Access](#policy-and-user) | `policy`, `user` | Policy required, user `crate::models::User` |
| [Names](#names) | `slug`, `model_label`, `plural_model_label`, `navigation_label` | Derived from model or row |
| [Navigation](#navigation) | `navigation`, `navigation_icon`, `navigation_active_icon`, `navigation_group`, `navigation_parent_item`, `navigation_sort` | Visible with no explicit placement |
| [Pages](#page-shape) | `simple`, `view`, `max_content_width`, `without_sticky_form_actions` | Full pages, shared Update check, panel width, sticky actions |
| [Identity](#record-identity) | `record_title_attribute`, `version`, `without_version_check` | Route key and timestamp or hash |
| [Registrations](#registrations) | `configuration` | One registration |
| [Writes](#write-behaviour) | `database_transactions`, `autosave`, `input`, `soft_deletes` | Panel transaction setting, no autosave, extra input or trash |
| [Exposure](#data-exposure) | `without_projection`, `without_activity_log`, `discussions` | Selected fields, panel logging, no discussions |
| [Search](#search) | `globally_searchable_attributes`, `global_search_results_limit`, `global_search_sort`, `split_global_search_terms` | Off until configured, ten results, position zero, table term splitting |
| [Hierarchy](#hierarchy-and-tenancy) | `cluster`, `parent`, `parent_relationship`, `tenant`, `tenant_ownership_relationship`, `without_tenant_scope`, `requires_tenant_subscription` | No parent or cluster, subscription follows panel |

Write flags such as `simple` alone. Boolean arguments such as `view = true` take a value. The macro rejects duplicates and lists accepted names for an unknown argument.

### Record source

A `#[model]` already supplies typed columns. For other data, set `store` to a container-resolved [record store](record-stores.md).

### Policy and user

The enabled operations determine which methods the [policy](authorization.md) must implement. Set `user` to change the type passed to policy methods and hooks.

### Names

The [naming rule](../reference/routes.md) splits the declared name into words. `OrderItem` gives **order item**, **Order Items** and `order-items`. `OauthClient` gives `oauth-clients`. Override labels in singular, plural and navigation order.

The macro checks declared and derived model slugs. Supply a valid slug for a non-ASCII name. Boot checks kebab case and collisions, including runtime values.

### Navigation

Supply typed icons and groups. A parent item names another resource. An active item inherits its normal icon unless overridden. Lower sort positions come first. Unsorted items follow in registration order. `navigation = false` leaves routes active. See [navigation and badges](labels-and-urls.md).

### Page shape

Use [`simple`](simple-resources.md) for modal [Create](create-page.md) and [Edit](edit-page.md) forms without page headers. Set `view = true` for a separate [View](view-page.md) ability. Override page width with `max_content_width` or move actions below the form with `without_sticky_form_actions`.

### Record identity

`record_title_attribute` selects a title and picker search column. A [record title function](labels-and-urls.md#name-individual-records) can compose the display text. Choose an integer counter with `version` for [concurrent edits](stale-saves.md). It conflicts with `without_version_check`.

### Registrations

Implement `ResourceConfiguration` and `Default` for the configuration type. Each value can change the slug, labels and creation access. `Panel::resource` uses the default. Add [other registrations](labels-and-urls.md#register-a-configured-resource) with `Panel::configured_resource`. Nested and store resources reject configurations.

### Write behaviour

Override the panel transaction preference with `database_transactions`. Required atomic checks still run in a transaction. `autosave` takes an idle `Duration`. `input` names extra typed data. [Soft deletes](soft-deletes.md) require a nullable timestamp and both recovery and permanent deletion abilities.

### Data exposure

Review [data exposure](../concepts/security.md) before using `without_projection`, which serializes full records. `without_activity_log` omits [activity](activity-log.md) and the timeline. Enable record discussions with `discussions`.

### Search

Declare columns or pairs of a belongs-to relation and a related column. [Global search](global-search.md) requires attributes before tuning and a positive result limit. Its synchronous hooks build queries or read loaded data.

### Hierarchy and tenancy

A [cluster](../panels/clusters.md) adds a prefix and sub-navigation. [Nesting](nested-resources.md) requires a parent and relationship. It excludes simple mode, trash, clusters and configurations.

Declare tenant type and ownership together. Use `without_tenant_scope` for shared records. See [billing](../tenancy/billing.md) for subscription checks.

## Functions

Implement `form` and `table` synchronously. In the signatures below, `M` is the model or row and `U` the user. Only configured resources can take `&C` as a third argument.

### Page content and access

| Method | Inputs and return value |
|---|---|
| `form` | `Form<M> -> Form<M>` for Create and Edit |
| `table` | `Table<M> -> Table<M>` for List |
| `infolist` | `Infolist<M> -> Infolist<M>` for View |
| `query` | `Builder<M>, &U` and optional `&C` return the scoped builder |
| `rules` | `&U, Option<&M> -> Rules<M>` |
| `form_locked` | `&M, &U -> Option<String>` with the refusal reason |
| `relation_managers` | Takes and returns `RelationManagers<Self>` |
| `record_sub_navigation` | Takes and returns `SubNavigation<Self>` |
| `header_widgets`, `footer_widgets` | Take and return `Widgets<U>` |
| `navigation_badge` | User and, for nested resources, parent. Returns an optional badge. |
| `record_title` | `&M -> String` |
| `page_heading` | `ResourcePage<'_, M>`, user and optional configuration return `laravel::Result<PageHeading>` |

Badge, heading and lock checks can be async. Use `#[filter]`, `#[ternary]`, `#[tab]`, `#[search]` and `#[sort]` for named [table queries](../tables/index.md).

### Writes and feedback

| Methods | Arguments in order | Success value |
|---|---|---|
| `before_create` | User | `()` |
| `after_create` | Created record, user | `()` |
| `before_save`, `after_save` | Stored or saved record, user | `()` |
| `before_delete`, `after_delete` | Record, user | `()` |
| `mutate_before_create` | Mutable form data, user | `()` |
| `mutate_before_save`, `mutate_before_fill` | Mutable form data, record, user | `()` |
| `create_record` | Validated data, user | Created record |
| `save_record` | Stored record, validated data, user | Saved record |
| `delete_record` | Record, user | `()` |
| `create_page_redirect`, `edit_page_redirect` | Saved record | `ResourcePage` |
| `created_notification`, `saved_notification` | Saved record | `Option<Notification>` |

[Hooks](lifecycle-hooks.md) and [replacement writes](replacing-writes.md) wrap results in `laravel::Result` and can be async. Redirects and notifications return directly. Create and save hooks can take declared extra input immediately before the user.

### Action placement

Each method takes and returns the named builder. Custom placements replace the [default actions](../actions/placing-actions.md).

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
| `lenses`, `#[lens]` | Alternate tables and their queries |
| `mcp`, `api` | Client access declarations |

Import `halogen::mcp::McpAccess`, `halogen::api::ApiAccess` and `crate::admin::actions::MarkAsShipped`. Put both methods inside the attributed resource implementation that registers the action.

::include[../../../rust/examples/shop/samples/roadmap/resources/definition.rs#resources/definition/3]{meta='title="src/admin/resources/orders.rs"'}

Both clients can read orders without notes. Only the [MCP client](../integrations/mcp-server.md) gets the shipping action. The [HTTP API](../integrations/http-api.md) exposes nothing by default.

## Capability traits and generated helpers

`Resource<U>` groups identity, navigation, schema, reads, authorization and actions. Optional capabilities return `None` when unavailable. They cover writes, imports, exports, search, tenancy, activity and discussions.

Use [typed links](linking.md) through `url`, `url_in::<P>`, `create_url_with` and `action_url::<A>`. Configured resources add `with_configuration`, `configured_url` and `configured_url_in::<P>`. Start application queries with `scoped_query`.

`ModelResource` exposes typed create, update and export checks. Import workflows and jobs live in your application crate. Store resources support form, table, infolist, rules, actions and page opt-outs. Boot verifies the store supports the exposed operations.

## Compile errors

### Missing source

```text
missing `model`: expected `#[halogen::resource(model = Post, policy = PostPolicy)]`
```

Declare exactly one source and name its policy.

### Invalid model type

```text
error[E0277]: the trait bound `Draft: Model` is not satisfied
```

Use a type with a Laravel for Rust `#[model]` declaration.

### Untyped icon

```text
`navigation_icon` takes an `Icon`, such as `navigation_icon = Icon::Users`
```

Pass an icon variant such as `Icon::Users`.

### Missing parent relationship

```text
a nested resource names the relation to its parent: `parent = MeetupResource, parent_relationship = AgendaItem::meetup`
```

Set `parent_relationship` to the child's belongs-to relation.

### Nested trash

```text
a nested resource deletes its records for good: remove `soft_deletes`
```

Drop `soft_deletes` or use a top-level resource for recoverable records.

### Nested modal mode

```text
a nested resource's records have their own create and edit pages: remove `simple`
```

Drop `simple` to keep the child's full pages.

### Nested configuration

```text
a nested resource lives under its parent record's pages, which the panel registers once: remove `configuration`
```

Keep one child registration under its parent.

### Page header in modals

```text
a simple resource creates and edits its records in its list's modals, which have no header, so it has no `edit_header_actions`: remove it, or remove `simple` to give the records their own pages
```

Use row actions for modal editing or switch to full pages.

### Third argument without a configuration

```text
`query` takes the resource's configuration third, which needs `#[halogen::resource(.., configuration = Shelf)]`: `fn query(query: Builder<Order>, user: &User, shelf: &Shelf) -> Builder<Order>`
```

Match the third parameter to the declared configuration or omit it. The same rule applies to `page_heading`.

### Conflicting version settings

```text
`version` names the column that versions the records, which `without_version_check` doesn't check: remove one of them
```

Keep `version` for counter checks. Remove it if opting out.

### Conflicting tenant settings

```text
`without_tenant_scope` shares the records between every tenant, which `tenant` gives each record one of: remove one of them
```

Remove the sharing flag for tenant-owned records. For shared records, omit the ownership declaration.

### Foreign model column

```text
`record_title_attribute` takes a column of `Order`, such as `record_title_attribute = Order::title`
```

Choose a column on the resource model, such as `Order::number`.

## Testing

Start with [smoke tests](../testing/smoke-tests.md) for enabled pages and writes. Add focused assertions for each role, out-of-scope keys and stale versions.

## See also

- How-to: [Define and register a resource](create-a-resource.md)
- How-to: [Set labels, URLs and navigation](labels-and-urls.md)
- Explanation: [What the compiler and boot check catch](../concepts/type-safety.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
