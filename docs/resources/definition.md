---
title: Resource definition
description: Choose a record source, bind a policy and configure the pages, writes and clients that use the resource.
type: reference
related:
  - resources
  - resources/pages
  - resources/labels-and-urls
  - resources/lifecycle-hooks
  - resources/record-stores
filament: Resource
api:
  rust: halogen::ResourceHooks
  go: halogenhq.dev/halogen.Resource
---

A resource binds one record source to a policy and declares how people and clients use those records.

::include[../../rust/examples/shop/docs/resources/src/definition.rs#resources/definition/1]{meta='title="src/admin/resources/orders.rs" preview="An Orders list that spans the whole width of the page, with a search field and a sortable Number column."'}

::include[../../go/examples/shop/docs/resources/definition/admin/orders.go#resources/definition/1]{meta='title="admin/orders.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Source | `model`, `store` | `NewResource`, `NewStoreResource` | Choose a model or a [record store](record-stores.md). |
| [Access](../users-and-access/authorization.md) | `policy`, `user` | `Policy`, `For` | Use the panel's user type. |
| [Scope](../users-and-access/authorization.md) | `query`, `scoped_query` | `QueryFunc`, `ScopedQuery` | Narrow reads and reuse the restriction in your own queries. |
| [Pages](pages.md) | `table`, `form`, `infolist` | `Table`, `Form`, `Infolist` | List records, edit fields and choose what View shows. |
| [Record navigation](pages.md#move-through-the-list) | `without_record_navigation` | `WithoutRecordNavigation` | Hide previous and next records on View and Edit. |
| [Extra input](../rust/forms/extra-inputs.md) | `input` | `FormWithExtra` | Pass values outside the model to hooks. |
| Validation | `rules` | `RulesFunc` | Add rules for the user or record. |
| Row actions | `record_actions` | `RecordActions` | Replace the Edit and Delete menu. |
| Selection | `toolbar_actions` | `ToolbarActions` | Replace bulk Delete. |
| Other lists | `lenses` | `Lenses` | Declare [lenses](lenses.md). |
| Related records | `relation_managers` | `RelationManagers` | Show [related tables](relation-managers.md). |
| Record pages | `record_sub_navigation` | `RecordSubNavigation` | Link [destinations](record-pages.md) for a record. |
| Registration | `configuration`, `configured_table` | `Clone`, `Table` | Vary the [list and navigation](labels-and-urls.md) by registration. |
| Projection | `without_projection` | `WithoutProjection` | Send whole records. Check for [private fields](../rust/concepts/security.md) first. |
| Discussions | `discussions` | `Discussions` | Open a [thread](../panels/collaboration.md) on Edit and View. |
| [Ownership](../users-and-access/tenancy.md) | `tenant`, `tenant_ownership_relationship`, `without_tenant_scope` | `TenantOwnershipRelationship`, `WithoutTenantScope` | Name the tenant relationship or share records across tenants. |
| [Billing](../users-and-access/tenant-pages.md) | `requires_tenant_subscription` | `RequiresTenantSubscription`, `WithoutTenantSubscription` | Override the panel's subscription requirement. |
| Clients | `ai`, `api` | `AI`, `API` | Set AI and HTTP access independently. |

## Choose the page structure

:::rust
Put `#[halogen::resource]` on an implementation of `ResourceHooks` for a model or `StoreHooks` for a store. The macro declares the resource type. Keep your own functions in a separate implementation. The user defaults to `crate::models::User`.

Read the registration's `identity()` for its slug and labels. Actions can use `ModelResource` to check policy abilities with `check`, `check_create` and `check_export`, link with `page_url` and delete with `delete`.
:::

:::go
Start with `halogen.For[U]()` and build the resource with the panel's user type. Register the finished value. Check the error from registration for invalid bindings and incompatible options.

Read `Labels()` for the slug and labels. Omit individual routes with `WithoutCreatePage`, `WithoutEditPage` or `WithoutViewPage`. Remove actions that need those pages.
:::

A form needs a table. To [serve a resource without pages](../rust/integrations/http-api.md#serve-a-resource-without-pages), omit both. Provide a :rust[`representation`]:go[`Representation`] for reads and :rust[`input`]:go[`Input`] for writes.

## Choose what to configure

Use [labels and URLs](labels-and-urls.md) for names, navigation and registrations. Set headers, widgets, modals and redirects on [resource pages](pages.md). [Lifecycle hooks](lifecycle-hooks.md) control writes and version checks. Configure [global search](global-search.md), [soft deletes](soft-deletes.md), [file transfers](exports.md) and [activity history](activity-log.md) separately.

## Set client access

AI clients start with read access under the policy. The HTTP API starts closed. Register **Mark as shipped** as a record action before exposing it to AI clients. Both clients omit order notes here.

::include[../../rust/examples/shop/docs/resources/src/definition.rs#resources/definition/3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/definition/clients/orders.go#resources/definition/3]{meta='title="admin/orders.go"'}
