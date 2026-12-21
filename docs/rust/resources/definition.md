---
title: Resource definition
description: Look up the resource macro's arguments, the hooks of ResourceHooks, the generated helpers and the configuration errors.
type: reference
related:
  - resources/create-a-resource
  - users-and-access/authorization
  - resources/labels-and-urls
  - testing/resources
prerequisites:
  - resources
filament: Resource
roadmap: [P55]
---

`#[halogen::resource]` declares a [resource](index.md) on an `impl halogen::ResourceHooks` block. It implements the traits through which the panel builds the resource's pages, authorizes each request, and reads and writes its records. The compiler checks each hook of the block against the trait, and the panel's boot checks what only exists at run time.

## Usage

The attribute goes on `impl halogen::ResourceHooks for OrderResource`. This declaration finds orders by number or customer name, versions each edit with `Order::lock_version` and puts orders first in Sales. Its form edits the number and the customer, and its list sorts and searches by number.

::include[../../../rust/examples/shop/docs/resources/src/definition.rs#resources/definition/1]{meta='title="src/admin/resources/orders.rs" preview="An Orders list that spans the whole width of the page, with a New order button, a search field and a sortable Number column."'}

The macro declares the `OrderResource` struct too. `Panel::resource::<OrderResource>()` registers it, and the panel builds its schemas and collects its configuration errors at boot.

**Binds to** a Laravel Rust model's columns and relations, or a record store's row.

**Compiles only on** that model or row, with columns that meet each component's bounds, a policy that has the methods its pages need, and hooks with the trait's names and signatures. A misspelt hook gives:

```text
error[E0407]: method `rule` is not a member of trait `halogen::ResourceHooks`
```

## Arguments

| Subject | Arguments | Default |
|---|---|---|
| [Source](#record-source) | `model`, `store` | Name one |
| [Access](#policy-and-user) | `policy`, `user` | Policy required, user `crate::models::User` |
| [Names](#names) | `slug`, `model_label`, `plural_model_label`, `navigation_label` | Derived from the model or row |
| [Navigation](#navigation) | `navigation`, `navigation_icon`, `navigation_active_icon`, `navigation_group`, `navigation_parent_item`, `navigation_sort` | Shown, in registration order |
| [Pages](#page-shape) | `simple`, `max_content_width`, `without_sticky_form_actions`, `without_record_navigation`, and for a store `without_create_page`, `without_edit_page`, `without_view_page` | Full pages, the panel's width, sticky actions, previous and next records |
| [Identity](#record-identity) | `record_title_attribute`, `version`, `without_version_check` | Route key, and `updated_at` or a hash |
| [Registrations](#registrations) | `configuration` | One registration |
| [Writes](#write-behaviour) | `database_transactions`, `autosave`, `input`, `soft_deletes` | The panel's transactions, no autosave, no extra input, no trash |
| [Exposure](#data-exposure) | `without_projection`, `without_activity_log`, `discussions` | The fields the pages show, the panel's log, no discussions |
| [Search](#search) | `globally_searchable_attributes`, `global_search_results_limit`, `global_search_sort`, `split_global_search_terms` | Off, ten results, order zero, the table's term splitting |
| [Hierarchy](#hierarchy-and-tenancy) | `cluster`, `parent`, `parent_relationship`, `tenant`, `tenant_ownership_relationship`, `without_tenant_scope`, `requires_tenant_subscription` | No parent or cluster, subscription as the panel sets it |

A flag such as `simple` stands alone, and a boolean argument such as `navigation = false` takes its value. The macro refuses an argument given twice, and for an unknown one it suggests the closest name it accepts, as in ``Unknown field: `soft_delete`. Did you mean `soft_deletes`?``.

### Record source

`model` names a type that Laravel Rust's `#[model]` declares, and brings its typed columns. For data that no model holds, `store` names a [record store](record-stores.md), which the container resolves, and the attribute goes on `impl halogen::StoreHooks`.

A store resource takes no argument that reads a model's table. The macro refuses `version`, `input`, `parent`, `soft_deletes`, `database_transactions`, `without_projection`, `discussions` and the global search's arguments on one, and it takes no tenant ownership.

### Policy and user

`policy` names the resource's [policy](../../users-and-access/authorization.md), and the operations that the resource offers decide which methods it implements. The View page asks its `view`, or `update` when the policy has none. `user` sets the panel's user type that the policy's methods and the hooks take.

### Names

The [naming rule](../reference/routes.md) splits the declared name into words: `OrderItem` gives **order item**, **Order Items** and `order-items`, and `OauthClient` gives `oauth-clients`. The label arguments override the singular, the plural and the navigation label with words or a [catalog key](../../panels/languages.md#label-your-own-fields-from-a-catalog).

The macro checks declared slugs and those derived from the model, so a name in another script needs a slug of its own. The boot checks kebab case and collisions, values that only exist at run time included.

### Navigation

An icon is a variant of `Icon`, and the active icon is the resting one unless set. `navigation_group` takes the group's label, usually a variant of an enum that derives `HasLabel`, as `Department::Sales`. `navigation_parent_item` names another resource of the panel. Lower sorts come first, and items without one follow in registration order. `navigation = false` hides the item and keeps its routes. [Set labels, URLs and navigation](labels-and-urls.md) has the details.

### Page shape

[`simple`](simple-resources.md) creates and edits records in modals of the list, which have no page header, in place of the [Create](create-page.md) and [Edit](edit-page.md) pages. A model's resource always has a [View](view-page.md) page. A store resource leaves out a page with `without_create_page`, `without_edit_page` or `without_view_page`. `max_content_width` takes a `Width` for the pages, and `without_sticky_form_actions` leaves the form's buttons at the end of the create and edit pages, out of the bar at the bottom of the window. `without_record_navigation` leaves out the [previous and next records](view-page.md#move-through-the-list) of the list that a record's page was opened from. A resource that declares neither `form` nor `table` has no pages at all: `representation` names the type that its records read as, and it reaches its users through the HTTP API, the MCP server and the application's own code, as [Serve a resource without pages](../../integrations/http-api.md#serve-a-resource-without-pages) shows.

### Record identity

`record_title_attribute` names the column that titles each record in headings, breadcrumbs, toasts and global search results, the route key without it. The [`record_title` hook](labels-and-urls.md#name-individual-records) composes the title it shows. `version` names an integer counter that guards [concurrent edits](stale-saves.md), and it can't be combined with `without_version_check`. Without `version`, a record's version is its `updated_at`, or a hash of the edit page's fields.

### Registrations

`configuration` names a type that implements `ResourceConfiguration`, which requires `Default`. Each value may change the registration's slug, labels, cluster, navigation group, icon and sort, and whether it creates records. `Panel::resource` registers the default value, and `Panel::configured_resource` [each other value](labels-and-urls.md#register-a-configured-resource). The hooks that take the configuration, `query`, `configured_table`, `index_header_actions`, `page_heading` and `record_heading`, receive the registration's value. A nested resource takes no configuration.

### Write behaviour

`database_transactions` overrides the panel's choice of whether writes run in a transaction, and a check that has to be atomic runs in one either way. `autosave` takes a length of time, such as `Duration::from_secs(5)`, after which the edit page [saves its form](../../forms/drafts-and-autosave.md) on its own. `input` names a typed value that the create and save hooks take beside the form's data, from the form's [extra inputs](../../forms/field-basics.md#extra-inputs). On a resource without pages, it is the whole of what a write takes, which validates itself and fills the record. [`soft_deletes`](soft-deletes.md) names a nullable timestamp column, and needs the policy's abilities to restore and to delete for good.

### Data exposure

`without_projection` sends whole records to the pages, so read [data exposure](../concepts/security.md) before you set it. `without_activity_log` leaves the resource out of the [activity log](activity-log.md) and its timeline. `discussions` gives each record a [discussion](../../panels/collaboration.md#discussions) on its View and edit pages, which the panel's `discussions` store keeps.

### Search

`globally_searchable_attributes` lists the columns that [global search](global-search.md) matches: the model's, or pairs of a `#[belongs_to]` relation and a column of the related model. Every other search argument and the global search's hooks need it, and `global_search_results_limit` is at least 1.

### Hierarchy and tenancy

`cluster` adds a [cluster's](../../panels/navigation.md#clusters) prefix and sub-navigation. A [nested resource](nested-resources.md) names its `parent` and its `parent_relationship`, the child's `#[belongs_to]` relation. It can't be simple, trash its records, join a cluster, take a configuration or declare lenses.

`tenant` and `tenant_ownership_relationship` go together, and `without_tenant_scope` shares the records between every tenant: a resource in a [panel with tenants](../../users-and-access/tenancy.md) takes one of the two. `requires_tenant_subscription` overrides the panel's [billing](../../users-and-access/tenant-pages.md#billing) check.

## Hooks

Each hook is a method of `ResourceHooks`, and every one has a default. `table` gives the resource its pages, and `form` gives the create and edit pages their fields. A resource with neither has no pages, and refuses a hook that builds or words one, such as `infolist` or `relation_managers`. The attribute declares the trait's associated types from its arguments: `Input` from `input`, `Configuration` from `configuration` and `Parent`, the parent resource's model, from `parent`, each `()` without it. In the signatures, `M` is the model and `U` the user.

The attribute reads `form`, `table`, `configured_table`, `lenses`, `infolist`, `export` and `rules` for the columns and relations they name. The [table's queries](../tables/index.md) that no column holds are closures in `table` itself: a query filter's, a tab's, a search's and a named sort's `query_with`. Any other function of the resource goes in an `impl` of its own.

### Page content and access

| Method | Inputs and return value |
|---|---|
| `form` | `Form<M> -> Form<M>` for Create and Edit |
| `table` | `Table<M> -> Table<M>` for the list |
| `configured_table` | `Table<M>` and `&Self::Configuration` return a registration's list, `table`'s by default |
| `infolist` | `Infolist<M> -> Infolist<M>` for View, which shows the form read-only without it |
| `lenses` | `Vec<Lens<M>>`, the resource's [other lists](lenses.md) |
| `query` | `Builder<M>`, `Option<&U>` and `&Self::Configuration` return the [scoped](../../users-and-access/authorization.md#scoping) builder |
| `rules` | `&U, Option<&M> -> Rules<M>` |
| `form_locked` | `async`, `&M, &U -> Option<String>` with the refusal's reason |
| `relation_managers` | Takes and returns `RelationManagers<Self>` |
| `record_sub_navigation` | Takes and returns `SubNavigation<Self>` |
| `header_widgets`, `footer_widgets` | Take and return `Widgets<U>` |
| `navigation_badge` | `async`, `&U, &Self::Parent -> laravel::Result<Option<Badge>>` |
| `record_title` | `&M -> String` |
| `page_heading` | `async`, `RecordLessPage`, user and configuration return `laravel::Result<PageHeading>` |
| `record_heading` | `async`, `Operation`, `&M`, user and configuration return `laravel::Result<PageHeading>` |

`query` receives `None` for a guest, and a resource that no guest reaches returns `halogen::reaches_nothing(query)` for one. `page_heading` words the list and the create page, and `record_heading` the edit and View pages with their record.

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
| `create_record` | Validated form data, user | Created record |
| `save_record` | Stored record, validated form data, user | Saved record |
| `delete_record` | Record, user | `()` |
| `create_page_redirect`, `edit_page_redirect` | Saved record | `ResourcePage` |
| `created_notification`, `saved_notification` | Saved record | `Option<Notification>` |

[Hooks](lifecycle-hooks.md) and [replaced writes](replacing-writes.md) are `async` and return `laravel::Result`. A create or save hook runs inside the write's transaction when the write has one, and its error stops the write. The extra input is `&Self::Input`, `&()` without `input`. Without a redirect hook, Create leads to the record's edit page, or the list when the user may not edit it, and Edit stays. Without a notification hook, the page toasts **Created.** or **Saved.**, and a hook that returns `None` toasts nothing.

### Action placement

Each method takes and returns the builder it names, and a placement you write replaces its [default actions](../../actions/placing-actions.md). `index_header_actions` takes the registration's configuration after the builder, `&()` without one.

| Method | Builder | Default |
|---|---|---|
| `record_actions` | `Actions<Self>` | A menu of Edit and Delete |
| `toolbar_actions` | `BulkActions<Self>` | Bulk Delete |
| `index_header_actions` | `Actions<Self>` | Import and Export, when the resource has them and the toolbar doesn't |
| `create_header_actions` | `Actions<Self>` | None |
| `edit_header_actions` | `Actions<Self>` | View and Delete |
| `view_header_actions` | `Actions<Self>` | Edit |
| `export` | `ExportAction<M>` | Off |
| `import` | `ImportAction<M>` | Off |

### Search results and client access

| Method | Result |
|---|---|
| `modify_global_search_query` | `Builder<M>, &str -> Builder<M>`, over the scoped query and the search's text |
| `global_search_result_title` | `&M -> String`, the record's title by default |
| `global_search_result_details` | `&M -> Vec<(Label, String)>` |
| `global_search_result_url` | `&M -> Option<String>`, in place of the edit or View page |
| `global_search_result_actions` | `Vec<UrlAction<M>>`, the links beside each result |
| `ai` | `AiAccess<Self>`, what AI clients reach |
| `api` | `ApiAccess<Self>`, what the HTTP API opens |

The global search's hooks build a query or read the record already loaded, so they aren't `async`. Without `ai`, the AI clients of a panel with an [MCP server](../../integrations/mcp-server.md) read the resource's records under the policy and change none. Without `api`, the [HTTP API](../../integrations/http-api.md) opens nothing. `halogen::ai::AiAccess` and `halogen::api::ApiAccess` describe what each opens, and an action that one opens is one that the resource runs, such as Shop's `MarkAsShipped`:

::include[../../../rust/examples/shop/samples/roadmap/resources/definition.rs#resources/definition/3]{meta='title="src/admin/resources/orders.rs"'}

Both clients read orders without their notes, and only AI clients may ship one. [Give clients scoped access](../../integrations/access.md) covers the tokens that reach them.

## Identity and generated helpers

The macro implements `Resource<U>`, whose `identity()` gives the resource's slug, labels, model and place in the panel. The [server API](../reference/server-api.md#the-crate-root) lists what an identity answers.

The macro generates [typed links](linking.md): `url`, `url_in::<P>`, `create_url_with` and `action_url::<A>`. A configured resource adds `with_configuration`, `configured_url` and `configured_url_in::<P>`. An application's own queries start from `scoped_query`, which a resource that lists its own records has.

`ModelResource` gives the resource's policy checks to an action, `check`, `check_create` and `check_export`, beside `page_url` and `delete`. A store resource's [`StoreHooks`](record-stores.md#register-the-resource) have the hooks above that read no model's table, and the boot checks that its store offers every operation that its pages expose.

## Compile errors

### Hooks on an inherent impl

```text
`#[halogen::resource]` goes on an `impl` of `halogen::ResourceHooks`, as `impl halogen::ResourceHooks for PostResource`
```

Write the hooks in an `impl halogen::ResourceHooks for OrderResource`.

### Misspelt hook

```text
error[E0407]: method `rule` is not a member of trait `halogen::ResourceHooks`
```

Use the hook's name, which the compiler suggests, or move your own function into an `impl OrderResource` of its own.

### Missing or doubled source [#missing-source]

```text
Missing field `model`
```

```text
a resource stands on a `model` or a `store`, not both: remove one of them
```

Name one source, `model` or `store`, and the `policy`, which gives ``Missing field `policy` `` without it.

### A form without a table [#form-without-table]

```text
`#[halogen::resource]` needs `fn table(table: Table<Order>) -> Table<Order>` beside `fn form`: a resource has its pages with its table, and declares neither without pages
```

```text
a resource without `fn form` and `fn table` has no pages, so its records read as the type that `representation = ..` names, which `From<&Order>` builds, or give it a table
```

Give the resource its `table`, or neither hook and a `representation`. A resource without pages refuses a hook that builds or words a page, and an argument that places one, such as `navigation_icon`:

```text
a resource without pages has nothing for `infolist` to build or word: remove it
```

### Invalid model type

```text
error[E0277]: the trait bound `Draft: Model` is not satisfied
```

Name a type that Laravel Rust's `#[model]` declares.

### Untyped icon

```text
`navigation_icon` takes an `Icon`, such as `navigation_icon = Icon::Users`
```

Pass a variant of `Icon`, such as `Icon::ShoppingCart`.

### Missing parent relationship

```text
a nested resource names the relation to its parent: `parent = MeetupResource, parent_relationship = AgendaItem::meetup`
```

Set `parent_relationship` to the child's `#[belongs_to]` relation.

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

### Nested configuration or cluster [#nested-configuration]

```text
a nested resource lives under its parent record's pages, which the panel registers once: remove `configuration`
```

```text
a nested resource lives under its parent record and joins no cluster: remove `cluster`
```

Register the child once, under its parent, and put the parent in the cluster.

### Page header in modals

```text
a simple resource creates and edits its records in its list's modals, which have no header, so it has no `edit_header_actions`: remove it, or remove `simple` to give the records their own pages
```

Put the actions on the rows to keep the modals, or remove `simple` for full pages. `create_header_actions` fails the same way.

### Two headings

`page_heading` words the list and the create page, and `record_heading` the edit and View pages, so a resource may write both and the attribute has nothing to refuse. Each page reads the one that covers it.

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

`halogen::testing::assert_panel_boots` runs the panel's boot checks in a test, without a request. Then start with [smoke tests](../testing/smoke-tests.md), which cover the pages and writes that the resource offers, and assert what each role may do, that keys out of scope are refused and that a stale version is caught.

## See also

- How-to: [Define and register a resource](create-a-resource.md)
- How-to: [Set labels, URLs and navigation](labels-and-urls.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
