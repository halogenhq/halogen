---
title: Server API and package map
description: Locate the server crates, modules, public exports and capability traits.
type: reference
related:
  - reference/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
roadmap: [P56]
---

This page maps the server's crates and modules to the parts of a panel that they build. The [published API documentation](https://docs.rs/halogen/latest/halogen/) gives each item's exact signature, bounds and feature gates.

## The crates

Four crates make up the server, all in the Cargo workspace under `rust/`. An application depends on `halogen` and on its renderer, at the same product release.

| Crate | You use it for | docs.rs |
|---|---|---|
| `halogen` | Everything an application writes: panels, resources, forms, tables, actions, widgets, pages, plugins and tests. It re-exports the schema and the macros where an application needs them. | [docs.rs/halogen](https://docs.rs/halogen/latest/halogen/) |
| `halogen-react` | Its one type, `React`, the renderer that `.renderer::<React>()` chooses, which embeds the React bundle that draws the panel. | [docs.rs/halogen-react](https://docs.rs/halogen-react/latest/halogen_react/) |
| `halogen-schema` | The versioned schema types that the builders produce and the renderer draws, and each page's props. `halogen` re-exports it as `halogen::schema`. | [docs.rs/halogen-schema](https://docs.rs/halogen-schema/latest/halogen_schema/) |
| `halogen-macros` | The attribute and derive macros, which read their arguments with darling and serde's attributes as serde does. `halogen` re-exports each of them, so an application never depends on this crate. | [docs.rs/halogen-macros](https://docs.rs/halogen-macros/latest/halogen_macros/) |

## Server modules [#modules-of-halogen]

`halogen`'s modules follow the panel's areas. Each row names what the module holds and links the guide that uses it. `macro_support` serves the code that the macros generate, and an application never names it.

| Module | What it holds |
|---|---|
| `halogen` (root) | The panel, its ID types, the traits of resources and their capabilities, pages, dashboards, clusters, plugins, tenants and renderers, and the types the builders share. See [The crate root](#the-crate-root). |
| `halogen::action` | Actions, bulk actions, resource actions, page actions, form actions, the built-in actions, `ActionGroup`, `ActionResult` and outcomes. See [Actions](../actions/index.md). |
| `halogen::activity_log` | The activity log's entries, queries and pages. See [Keep an activity log](../resources/activity-log.md). |
| `halogen::auth` | The login pages as types, registration, the profile, email change, impersonation, social login and multi-factor authentication. See [Users and access](../users-and-access/index.md). |
| `halogen::broadcast` | The realtime events and channels of a panel that broadcasts. See [Realtime and collaboration](../realtime/index.md). |
| `halogen::cluster` | `ClusterInfo`, a cluster with its type erased, which a custom page's or a dashboard's `PanelPage::CLUSTER`, a page's registration and a resource's configuration name. See [Group resources in a cluster](../panels/clusters.md). |
| `halogen::collaboration` | The documents and drafts of a collaborative rich editor. See [Write rich text together](../realtime/collaborative-editing.md). |
| `halogen::csp` | `Directive`, the directives of the Content Security Policy that `Panel::content_security_policy` and a plugin's add sources to. See [Content Security Policy](../deployment/csp.md). |
| `halogen::custom` | Custom fields, columns, entries, filters and layouts, whose components are yours, and custom pages with their typed handlers. See [Extending Halogen](../extending/index.md). |
| `halogen::discussions` | Discussions on records and pages. See [Discuss records and pages](../realtime/discussions.md). |
| `halogen::entries` | Infolists and their entries. See [Infolists](../infolists/index.md). |
| `halogen::events` | The write and security events. See [Events](events.md). |
| `halogen::export` | Exports and their columns. See [Export records](../resources/exports.md). |
| `halogen::form` | Forms, fields, layout components, expressions, rules and `FormData`. See [Forms](../forms/index.md). |
| `halogen::global_search` | The panel's global search. See [Make records findable from global search](../resources/global-search.md). |
| `halogen::i18n` | Catalogs, `Label`, which every setter of shown words takes, and the request's locale and time zone. See [Translate a panel](../panels/languages.md). |
| `halogen::import` | Imports and their columns. See [Import records](../resources/imports.md). |
| `halogen::json` | The JSON types that generated code names, so your crate needn't depend on `serde_json`. |
| `halogen::macro_support` | What the macros' generated code calls. Your code never names it. |
| `halogen::mail` | The emails the panel sends, such as the sign-in code. |
| `halogen::relation_manager` | Relation managers. See [Manage related records](../resources/relation-managers.md). |
| `halogen::rich_content` | A rich editor's custom blocks, mentions and merge tags, and `render`. See [`RichEditor`](../forms/rich-editor.md). |
| `halogen::store` | Every store's trait: record stores, for a resource over data that isn't a model's table (see [Build a resource over other data](../resources/record-stores.md)), and the tables of the panel's features, which their derives implement. See [The stores](#the-stores). |
| `halogen::table` | Tables, columns, filters, tabs, groups, sorts and `TableSource`. See [Tables](../tables/index.md). |
| `halogen::tenancy` | Tenants, their ownership and the request's tenant. See [Multi-tenancy](../tenancy/index.md). |
| `halogen::testing` | Request helpers and assertions for feature tests. See [`halogen::testing`](../testing/reference.md). |
| `halogen::widgets` | Stats, chart, table and custom widgets, trends and partitions. See [Dashboards and widgets](../widgets/index.md). |
| `halogen::ai` | Scopes, personal access tokens and the OAuth server for AI clients. See [Give AI clients access](../integrations/access.md). |
| `halogen::mcp` | The panel's MCP server and each resource's AI access. See [Serve an MCP server](../integrations/mcp-server.md). |
| `halogen::api` | The panel's HTTP API. See [Serve an HTTP API](../integrations/http-api.md). |
| `halogen::composition` | Resolves AI-composed screens from the panel's declared resources and widgets. See [The in-panel assistant](../integrations/assistant.md). |
| `halogen::assistant` | The in-panel assistant and its provider. See [Add the in-panel assistant](../integrations/assistant.md). |

## The crate root

The root exports the builders, traits and shared enums that most code uses. `Resource<U>` hands out one object per capability, and calling a capability's method needs its trait in scope, such as `ResourceImports`. A capability method that reads one record takes it as an `ErasedRecord`, which gives back the resource's model, or answers a `500` whose message names the resource and both types.

The model-column and relation traits cover every model of the framework, with nothing more to declare. A component that a column's kind can't hold fails to compile through its bounds.

| Group | Items |
|---|---|
| Panels | `Panel`, `PanelId`, `Admin`, `is_panel`, `any_user`, `HalogenServiceProvider` |
| Resources | `ResourceHooks`, `RelationManagerHooks`, `StoreHooks`, `ModelResource`, `ResourceConfiguration`, `ResourceAbility`, `RecordAbility`, `ResourcePage`, `RecordLessPage`, `RedirectPage`, `SoftDeletes`, `ParentRecord`, `ReplacedCreate`, `CreateWrite`, `ReplacedSave`, `SaveWrite`, `ReplacedDelete`, `DeleteWrite`, `reaches_nothing` |
| Resource capabilities | `Resource`, `ResourceIdentity`, `ResourceNavigation`, `ResourceSchema`, `ResourceReads`, `ResourceAuthorization`, `ResourceActions`, `ResourceWrites`, `ResourceExports`, `ResourceImports`, `ResourceGlobalSearch`, `ResourceTenancy`, `ResourceActivityLog`, `ResourceDiscussions`, `ErasedRecord` |
| Pages | `PanelPage`, `Page`, `RecordPage`, `NestedResource`, `PageOptions`, `PageTable`, `SubNavigation`, `SubNavigationPage`, `Dashboard`, `Cluster` |
| Actions | `Action`, `ActionDefinition`, `ActionResult`, `BulkAction`, `BulkCollectionAction`, `Input`, `RowPatch`, `Skip`, `Fail` |
| Navigation | `NavigationGroup`, `NavigationItem`, `NavigationParent`, `NavigationBuilder`, `MenuItem`, `Badge`, `Sidebar` |
| Look | `Icon`, `IconAlias`, `Color`, `Colors`, `Font`, `ThemeColor`, `ThemeMode`, `Density`, `Width`, `ScreenSize`, `UserMenuPosition`, `SubNavigationPosition`, `NotificationsPosition`, `DatabaseNotificationsPosition` |
| Enums | `HasLabel`, `HasColor`, `HasIcon`, `HasDescription`, `HasOptions`, `EnumColumn` |
| Keys | `Key`, `KeyBinding` |
| Notifications | `Notification`, `NotificationAction`, `Status`, `Database`, `DatabaseNotificationPage`, `NotifiableKey` |
| Saved views and discussions | `NewSavedView`, `SavedViewChanges`, `DiscussionChannel`, `DiscussionReason` |
| Tenancy | `Tenant`, `HasTenants`, `BillingProvider` |
| Extending | `Plugin`, `AssetModule`, `ModuleTarget`, `RendererId`, `RenderHook`, `HookComponent`, `HookRegistration`, `Renderer`, `CustomElements` |
| Column kinds | `ModelColumn`, `HasRelation`, `Text`, `Numeric`, `Boolean`, `DateTime`, `Time`, `TextList`, `TextMap`, `FilePath`, `FileNames`, `RichContent`, `Code`, `Searchable`, `TextInputValue`, `SliderValue`, `Ternary`, `IntoModelColumns` |

`ResourceHooks`, `RelationManagerHooks` and `StoreHooks` are the hooks of a resource, a relation manager and a resource over a store, each a trait whose `impl` the attribute goes on. `ResourceConfiguration` configures one registration of a resource that a panel registers more than once. `ResourcePage` names one page of a resource, with the record of an Edit or View page: a typed link leads to one, and a resource's `record_heading` words one. `page_heading` takes a `RecordLessPage` and words the List and Create pages alone. [Labels, URLs and navigation](../resources/labels-and-urls.md) shows both. `reaches_nothing` narrows a query to no record, as a resource's `query` answers a guest it doesn't admit.

`PanelPage` is what every page of the panel declares the same way: its user, its slug, its cluster, its title, navigation label and navigation group, which are methods that return a `Label`, and its sidebar item's constants. A schema page's comes from `#[halogen::page]`, and a [custom page](../pages/custom-pages.md) and a [dashboard](../widgets/dashboards.md) implement it beside their own trait. `Cluster` takes the same names and types for its title and its navigation item.

## The stores

`halogen::store` is where every store's trait lives. A feature's table is a `#[model]` that derives the trait of the same name, written after `#[model(..)]`, which `halogen:install` writes with its migration. Each `has_table`, which `halogen:doctor` asks, defaults to the model's table on the model's connection, and the panel's setter takes the model.

| Trait | Derive and its attribute | Panel |
|---|---|---|
| `RecordStore` | Implemented by hand, for a resource over `store = ..` | The resource over it |
| `DatabaseNotificationStore` | `#[derive(halogen::DatabaseNotificationStore)]`, `#[database_notification(user = User)]` | `database_notifications::<S>()` |
| `ActivityLogStore` | `#[derive(halogen::ActivityLogStore)]`, `#[activity_log(user = User)]` | `activity_log::<S>()` |
| `DiscussionStore` | `#[derive(halogen::DiscussionStore)]`, `#[discussion(user = User, search = [User::name])]` | `discussions::<S>()` |
| `CollaborationDraftStore` | `#[derive(halogen::CollaborationDraftStore)]` | `collaboration_drafts::<S>()` |
| `SavedViewStore` | `#[derive(halogen::SavedViewStore)]`, `#[saved_view(user = User)]` | `saved_views::<S>()` |
| `AccessTokenStore` | `#[derive(halogen::AccessTokenStore)]`, `#[access_token(user = User)]` | `access_tokens::<S>()` |
| `OauthStore` and `EnterpriseIdentityStore` | `#[derive(halogen::OauthStore)]`, `#[oauth(user = User, consents = .., codes = .., tokens = .., identities = ..)]` | `oauth::<S>()` |

`user` names the panel's user model, `crate::models::User` by default. A test's fake of a store implements the trait by hand on a `#[model]` of its own.

## The macros

An application invokes every macro through `halogen`. The resource and page macros generate the capability implementations, the cluster, widget and action derives give their types stable wire names, and each store's derive implements its trait. A misspelt argument is darling's "Unknown field", with the closest name it knows.

| Macro | Goes on |
|---|---|
| `#[halogen::resource(..)]` | A resource's `impl ResourceHooks`, or over a store its `impl StoreHooks`. See [`#[halogen::resource]`](../resources/definition.md). |
| `#[halogen::page(..)]` | A schema page's `impl Page`, whose `PanelPage` it implements, or a record page's `impl RecordPage` |
| `#[derive(halogen::Cluster)]` with `#[cluster(..)]` | A cluster's unit struct. See [Group resources in a cluster](../panels/clusters.md). |
| `#[halogen::relation_manager(..)]` | A relation manager's `impl RelationManagerHooks` |
| `#[derive(halogen::Action)]` | An action's struct, which gives it its wire name |
| `#[derive(halogen::Input)]` | The input struct of an action, a filter's form, a dashboard's filters or a repeater's item, whose keys follow serde's names |
| `#[derive(halogen::Row)]` | A row of a `TableSource` |
| `#[derive(halogen::Blocks)]` | The enum of a `Builder`'s blocks, whose tags follow serde's names |
| `#[derive(HasLabel, HasColor, HasIcon, HasDescription, HasOptions)]` | An enum whose variants a select, a badge or a filter shows. `HasLabel` also turns a variant into a `Label`, which names a navigation group. |
| `#[derive(halogen::i18n::Catalog)]` | An enum of the application's message keys, each of which is a `Label` |
| `#[derive(DatabaseNotificationStore)]`, `SavedViewStore`, `ActivityLogStore`, `DiscussionStore`, `CollaborationDraftStore`, `AccessTokenStore`, `OauthStore` | The model that `halogen:install` writes for each store. See [The stores](#the-stores). |
| `#[derive(HasAppAuthentication, HasAppAuthenticationRecovery, HasEmailAuthentication, HasPasskeys)]` | The user model, for multi-factor authentication |

## Reading docs.rs

Pick the release that your lock file resolves, then read the type's methods and its implementations with their bounds. The capability traits document the methods that a resource's macro generates. For the items behind other feature gates, build the documentation locally. The guides teach the workflows, and the API documentation states each bound and error.

```shell
cargo doc --open -p halogen
```

## See also

- How-to: [Deploy a panel](../deployment/deployment.md)
- Testing: [Set up tests](../testing/set-up.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
