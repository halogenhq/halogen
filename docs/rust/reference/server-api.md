---
title: Server API and package map
description: Find the Rust crates, the modules of halogen, its root exports, the stores and the macros behind a panel.
type: reference
related:
  - reference/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
roadmap: [P56]
---

Find an item by the declaration it belongs to: a resource's hooks are in the crate root, a price input in `halogen::form` and a sortable price column in `halogen::table`. The [API documentation](https://docs.rs/halogen/latest/halogen/) gives each item's signature, bounds and feature gates.

## The crates

The Rust edition is four crates, in the Cargo workspace under `rust/`. An application depends on `halogen` and on its renderer's crate, at one release.

| Crate | What it holds | docs.rs |
|---|---|---|
| `halogen` | What an application writes: panels, resources, forms, tables, actions, widgets, pages, plugins and tests. It re-exports the schema and the macros. | [docs.rs/halogen](https://docs.rs/halogen/latest/halogen/) |
| `halogen-react` | `React`, the renderer that `.renderer::<React>()` chooses and `HalogenServiceProvider::<React>` hands the generators, with the bundle that it embeds | [docs.rs/halogen-react](https://docs.rs/halogen-react/latest/halogen_react/) |
| `halogen-schema` | The versioned schema that the builders write and a renderer draws, with each page's props. `halogen` re-exports it as `halogen::schema`. | [docs.rs/halogen-schema](https://docs.rs/halogen-schema/latest/halogen_schema/) |
| `halogen-macros` | The attribute, derive and function-like macros, which read their arguments with darling and serde's attributes as serde does. `halogen` re-exports each, so an application never depends on this crate. | [docs.rs/halogen-macros](https://docs.rs/halogen-macros/latest/halogen_macros/) |

## Server modules [#modules-of-halogen]

`halogen`'s modules follow the panel's areas.

| Module | What it holds |
|---|---|
| `halogen` (root) | The panel, its ID types, resources, pages, dashboards, clusters, plugins, tenants, renderers, icon sets and the types that the builders share. See [The crate root](#the-crate-root). |
| `halogen::action` | Record, bulk, page, panel and form actions, the built-in actions, `ActionGroup`, `ActionResult`, outcomes, and `changed`, which reports what a run on one record changed beyond its columns. See [Actions](../actions/index.md). |
| `halogen::activity_log` | The activity log's entries, queries and pages. See [Keep an activity log](../resources/activity-log.md). |
| `halogen::ai` | What each resource opens to AI, the tools that the assistant and MCP clients call, scopes and grants, personal access tokens, and the OAuth server with its enterprise-managed grant in `halogen::ai::oauth::enterprise`. See [Choose what each resource opens to AI](../integrations/resource-access.md), [Serve an MCP server](../integrations/mcp-server.md) and [Give AI clients access](../integrations/access.md). |
| `halogen::api` | The panel's HTTP API and what a resource opens to it. See [Serve an HTTP API](../integrations/http-api.md). |
| `halogen::assistant` | The in-panel assistant and its providers. See [Add the in-panel assistant](../integrations/assistant.md) and [Choose the assistant's provider](../integrations/providers.md). |
| `halogen::auth` | The login and password-reset pages as types, registration, email change, impersonation, social login and multi-factor authentication. See [Users and access](../users-and-access/index.md). |
| `halogen::broadcast` | The realtime events and channels of a panel that broadcasts. See [Realtime and collaboration](../realtime/index.md). |
| `halogen::cluster` | The `Cluster` trait, and `ClusterInfo`, a cluster with its type erased, which a page's `PanelPage::CLUSTER`, a page's registration and a resource's configuration name. See [Group resources in a cluster](../panels/clusters.md). |
| `halogen::collaboration` | The documents and drafts of a collaborative rich editor. See [Write rich text together](../realtime/collaborative-editing.md). |
| `halogen::csp` | `Directive`, the directives of the Content Security Policy that `Panel::content_security_policy` and a plugin add sources to. See [Content Security Policy](../deployment/csp.md). |
| `halogen::custom` | Custom fields, columns, entries, filters and layouts, whose components are yours, and custom pages with their typed handlers. See [Extending Halogen](../extending/index.md). |
| `halogen::discussions` | Discussions on records and pages. See [Discuss records and pages](../realtime/discussions.md). |
| `halogen::entries` | Infolists and their entries. See [Infolists](../infolists/index.md). |
| `halogen::events` | The write and security events, with `FieldChange`, a form field's change, and `ActionChange`, what an action reports with `action::changed`. See [Events](events.md). |
| `halogen::export` | Exports, their columns and formats. See [Export records](../resources/exports.md). |
| `halogen::form` | Forms, fields, layout components, expressions, rules, `FormData` and [`Secret`](../forms/text-input.md#secret). See [Forms](../forms/index.md). |
| `halogen::global_search` | The panel's global search. See [Make records findable from global search](../resources/global-search.md). |
| `halogen::i18n` | Catalogs, the `Catalog` derive, `Label`, which every setter of shown words takes, and the request's locale and time zone. See [Translate a panel](../panels/languages.md). |
| `halogen::import` | Imports and their columns. See [Import records](../resources/imports.md). |
| `halogen::json` | The JSON types that generated code names, so that your crate needn't depend on `serde` or `serde_json` |
| `halogen::macro_support` | What the macros' generated code calls. The API documentation hides it, the versions' promise leaves it out, and your code never names it. |
| `halogen::mail` | The emails that the panel sends: the sign-in code, an email change's verification and notice, and a discussion's email |
| `halogen::records` | A resource's records as one user reaches them, for the application's own code. See below. |
| `halogen::relation_manager` | Relation managers. See [Manage related records](../resources/relation-managers.md). |
| `halogen::rich_content` | A rich editor's custom blocks, mentions and merge tags, and `render`. See [`RichEditor`](../forms/rich-editor.md). |
| `halogen::schema` | The `halogen-schema` crate: the wire's types, the page components and the enums that the builders take |
| `halogen::screens` | The screens that the assistant composes, which a user may save, share and pin. See [Save and share the assistant's screens](../integrations/screens.md). |
| `halogen::store` | Every store's trait but a schema page's, with the rows that they read and write. See [The stores](#the-stores). |
| `halogen::table` | Tables, columns, filters, tabs, groups, sorts and `TableSource`. See [Tables](../tables/index.md). |
| `halogen::tenancy` | Tenants, their ownership and the request's tenant. See [Multi-tenancy](../tenancy/index.md). |
| `halogen::testing` | Request helpers and assertions for feature tests. See [`halogen::testing`](../testing/reference.md). |
| `halogen::widgets` | Stats, chart, table and custom widgets, the `Widget` derive, trends and partitions. See [Dashboards and widgets](../widgets/index.md). |

`halogen::panel::<User>().await?` gives the request's panel, and its `records` opens a resource's records for a user. A job, a webhook or a custom page then reads, writes and runs actions through the resource's policy, query scope, form, hooks and events, as the panel's pages do. Here a courier's webhook ships an order, and the order's action decides whether the member of staff may:

::include[../../../rust/examples/shop/docs/reference/src/server_api.rs#reference/server-api/1]{meta='title="src/couriers.rs"'}

| `UserRecords` | Does |
|---|---|
| `schema()` | Describes the fields, filters, sorts and actions that the user has, with the JSON Schema of each value |
| `list(ListQuery)` | Reads a page of at most 50 records, with the cursor of the next page, which lasts an hour |
| `read(key)` | Reads a record as its View page shows it, with its version |
| `create(values)`, `update(key, version, values)` | Saves values by field name. An update leaves the other fields as they are. |
| `delete(key, version)` | Deletes a record as `DeleteAction` does |
| `run(name, RunTarget, input)` | Runs an action on a record, on a selection or on the resource as a whole |
| `check_create`, `check_update`, `check_delete`, `check_run` | Answer what the call would, and write nothing. `check_update` leaves the version to the update. |

A `version` that the record has moved past stops the write, and `None` skips the comparison. A nested resource's records are those of one parent, as `records(&user, "orders/1042/items")`. On a panel with tenants, the records are those of the request's tenant.

Each refusal is a `ResourceError`, which `?` in a handler turns into the response that a page gives:

| Variant | Response |
|---|---|
| `NotFound` | `404` |
| `Forbidden` | `403`, with the policy's message |
| `Invalid` | `422`, with the messages by field |
| `Stale` | `409`, with the current version |
| `Refused` | `409`, with a locked form's or a hook's reason |
| `Failed` | The error's own status |

## The crate root

The root exports the builders, traits and shared enums that most code uses.

`#[halogen::resource]` declares a resource, a type that implements `Resource<U>`, which the panel registers. With `halogen::Resource` in scope, its `identity()` says who the resource is: `PostResource::new().identity().slug()` reads its slug. `AnyPanel::resources` gives the identity of each resource of a panel, and `Panel::resources_with` and the actions that a plugin adds to every resource receive one too.

| `ResourceIdentity` | Gives |
|---|---|
| `slug()`, `list_path()` | The resource's URL segment, and the path of its list under the panel |
| `model_label()`, `plural_model_label()` | Its names in the request's locale |
| `model()`, `parent_model()` | The `TypeId` of its model, and of its parent's for a nested resource |
| `record_route_key_name()`, `record_title_attribute()` | The attributes that hold a record's route key and its title |
| `record_title(&record)`, `record_key(&record)` | The title and the key of a record |
| `cluster()`, `is_simple()` | Its place in the panel and its kind |
| `default_registration_slug()` | The slug of a configurable resource's registration with its configuration's `Default` |

A plugin reads another plugin's resource through its identity, while how the panel reads, writes and draws a resource stays in the code that the macro generates. To reach a resource's records, query its model from [`scoped_query`](../resources/scoping.md), or open them for a user with [`AnyPanel::records`](#modules-of-halogen).

`record_title` and `record_key` take an `ErasedRecord`, which `downcast_ref` reads back as its model. Reading it as another type returns an error that names the resource and both types, and a request answers that error with a `500`.

| Group | Items |
|---|---|
| Panels | `Panel`, `AnyPanel`, `panel`, `PanelId`, `Admin`, `is_panel`, `PanelUser`, `any_user`, `user_name`, `HalogenServiceProvider`, `is_session_read_only` |
| Abilities | `PolicyAbility`, `PanelAbility`, `AbilitySubject`, `AuthorizeWith`, `IntoAbility`, `NamedAbility`, `ByName`, `Unnamed` |
| Resources | `ResourceHooks`, `RelationManagerHooks`, `StoreHooks`, `ModelResource`, `ResourceConfiguration`, `ResourceAbility`, `RecordAbility`, `ResourcePage`, `RecordLessPage`, `RedirectPage`, `Lens`, `SoftDeletes`, `ModelQuery`, `ReplacedCreate`, `CreateWrite`, `ReplacedSave`, `SaveWrite`, `ReplacedDelete`, `DeleteWrite`, `reaches_nothing` |
| A panel's additions | `ResourceAdditions`, `PanelColumn`, `ColumnValues`, `PanelFilter` |
| A resource's identity | `Resource`, `ResourceIdentity`, `ErasedRecord` |
| Pages | `PanelPage`, `Page`, `PageStore`, `RecordPage`, `NestedResource`, `PageOptions`, `PageTable`, `SubNavigation`, `SubNavigationPage`, `Dashboard`, `Cluster` |
| Actions | `Action`, `ActionDefinition`, `ActionResult`, `BulkAction`, `BulkCollectionAction`, `Input`, `RowPatch`, `Skip`, `Fail` |
| Navigation | `NavigationGroup`, `NavigationItem`, `NavigationParent`, `NavigationBuilder`, `MenuItem`, `Badge`, `Sidebar` |
| Look | `Icon`, `IconAlias`, `IconSet`, `Color`, `Colors`, `Font`, `Theme`, `ThemeColor`, `ThemeMode`, `Density`, `Width`, `ScreenSize`, `UserMenuPosition`, `SubNavigationPosition`, `NotificationsPosition`, `DatabaseNotificationsPosition` |
| Enums | `HasLabel`, `HasColor`, `HasIcon`, `HasDescription`, `HasOptions`, `EnumColumn` |
| Keys | `Key`, `KeyBinding` |
| Notifications | `Notification`, `NotificationAction`, `Status`, `Database`, `DatabaseNotificationPage`, `NotifiableKey` |
| Saved views and discussions | `NewSavedView`, `SavedViewChanges`, `DiscussionChannel`, `DiscussionReason` |
| Tenancy | `Tenant`, `HasTenants`, `BillingProvider` |
| Extending | `Plugin`, `plugin`, `Placement`, `AssetModule`, `ModuleTarget`, `RendererId`, `RenderHook`, `HookComponent`, `HookPage`, `HookRegistration`, `Renderer`, `CustomElements` |
| Column kinds | `ModelColumn`, `HasRelation`, `Text`, `Numeric`, `Boolean`, `DateTime`, `Time`, `TimeOfDay`, `TextList`, `TextMap`, `LocaleMap`, `FilePath`, `FileNames`, `RichContent`, `Code`, `Searchable`, `TextInputValue`, `SliderValue`, `Ternary`, `Position`, `MorphColumn`, `HoldsValue`, `IntoModelColumns` |

The column kinds cover every model of the framework, with nothing more to declare. A component that a column's kind can't hold fails to compile through its bounds.

`ResourceHooks`, `RelationManagerHooks` and `StoreHooks` are the hooks of a resource, a relation manager and a resource over a store, each a trait whose `impl` the attribute goes on. `ResourceConfiguration` configures one registration of a resource that a panel registers more than once. `Lens` is another list of a resource's records, at `{resource}/lenses/{name}`, which the resource's `lenses` gives.

`ResourcePage` names one page of a resource, with the record of an Edit or View page, which a typed link leads to. A resource's `page_heading` takes a `RecordLessPage` and words the List and Create pages, and its `record_heading` takes the `Operation` and the record of the Edit and View pages. [Labels, URLs and navigation](../resources/labels-and-urls.md#word-the-page-headings) shows both. `reaches_nothing` narrows a query to no record, as a resource's `query` answers a guest it doesn't admit.

A setter that takes an ability, such as a field's `visible_for`, takes a policy method or a `NamedAbility`. `ability!(PostPolicy::view_fee)` writes one, which the panel lists among its abilities and its `authorize_with` hooks answer by its name. `IntoAbility` accepts both, and its markers `ByName` and `Unnamed` tell them apart.

`Panel::resources_with` hands its closure each resource's `ResourceIdentity` and a `ResourceAdditions`, on which a plugin adds actions, `PanelColumn`s and `PanelFilter`s to every list. A [`PanelFilter`](../resources/list-page.md#add-a-filter) keeps the records whose keys a query of the plugin's own tables selects. `halogen::plugin::<P>().await?` returns the plugin `P` of the request's panel, from a handler or a component's props. A plugin keeps a `Placement` for its resources and pages: the application's cluster, or else a sidebar group. `halogen::user_name(&user).await?` gives the name that the request's panel shows for a user, as its user menu does.

`PanelPage` is what every page of the panel declares the same way: its user, its slug, its cluster, its title, navigation label and navigation group, which are methods that return a `Label`, and its sidebar item's constants. A schema page's comes from `#[halogen::page]`, and a [custom page](../pages/custom-pages.md) and a [dashboard](../widgets/dashboards.md) implement it beside their own trait. `Cluster` takes the same names and types for its title and its navigation item.

An `IconSet` is a crate's drawings of custom icons, with the icon that it gives each `IconAlias`, which `Panel::icon_set` adds. See [Icon sets](../panels/icons.md#icon-sets).

## The stores

`halogen::store` holds every store's trait but `PageStore`, which the crate root exports beside `Page`. A feature's table is a `#[model]` that derives the trait of the same name, written after `#[model(..)]`, and `halogen:install` writes it with its migration. The panel's setter takes the model, and each store's `has_table`, which `halogen:doctor` asks, defaults to the model's table on the model's connection.

| Trait | Derive and its attribute | Panel |
|---|---|---|
| `RecordStore` | Implemented by hand, for a [resource over other data](../resources/record-stores.md), `store = ..` | The resource over it |
| `PageStore` | Implemented by hand, for a [schema page over `store = ..`](../pages/schema-pages.md#read-and-save-through-a-store) | The page over it |
| `DatabaseNotificationStore` | `#[derive(halogen::DatabaseNotificationStore)]`, with an optional `#[database_notification(user = ..)]` | `database_notifications::<S>()` |
| `ActivityLogStore` | `#[derive(halogen::ActivityLogStore)]`, with an optional `#[activity_log(user = ..)]` | `activity_log::<S>()` |
| `DiscussionStore` | `#[derive(halogen::DiscussionStore)]`, with an optional `#[discussion(user = .., search = [User::name])]` | `discussions::<S>()` |
| `CollaborationDraftStore` | `#[derive(halogen::CollaborationDraftStore)]`, with no attribute | `collaboration_drafts::<S>()` |
| `SavedViewStore` | `#[derive(halogen::SavedViewStore)]`, with an optional `#[saved_view(user = ..)]` | `saved_views::<S>()` |
| `ConversationStore` | `#[derive(halogen::ConversationStore)]`, with an optional `#[conversation(user = .., messages = ..)]` | `conversations::<S>()` |
| `ScreenStore` | `#[derive(halogen::ScreenStore)]`, with an optional `#[screen(user = ..)]` | `screens::<S>()` |
| `AccessTokenStore` | `#[derive(halogen::AccessTokenStore)]`, with an optional `#[access_token(user = ..)]` | `access_tokens::<S>()` |
| `OauthStore` and `EnterpriseIdentityStore` | `#[derive(halogen::OauthStore)]` on the clients' model, with an optional `#[oauth(user = .., consents = .., codes = .., tokens = .., identities = ..)]` | `oauth::<S>()` |

`user` names the panel's user model and defaults to `crate::models::User`, so an application whose users are `User` leaves it out. `ConversationStore`'s `messages` names the messages' model, `crate::models::ConversationMessage` by default. `OauthStore`'s other arguments name the models of the consents, the authorization codes, the tokens and the identities linked to an organization's identity provider, which default to `OauthConsent`, `OauthAuthorizationCode`, `OauthToken` and `OauthIdentity` in `crate::models`. A test's fake of a store implements the trait by hand on a `#[model]` of its own.

## The macros

An application invokes every macro through `halogen`. The resource and page macros emit the declaration that the panel reads, the cluster, widget and action derives give their types stable wire names, and each store's derive implements its trait. A misspelt argument is darling's "Unknown field", with the closest name it knows.

| Macro | Goes on |
|---|---|
| `#[halogen::resource(..)]` | A resource's `impl ResourceHooks`, or over a store its `impl StoreHooks`. It emits the resource's type and the code that reads its model. See [`#[halogen::resource]`](../resources/definition.md). |
| `#[halogen::page(..)]` | A schema page's `impl Page`, whose `PanelPage` it implements, or a record page's `impl RecordPage` |
| `#[halogen::relation_manager(..)]` | A relation manager's `impl RelationManagerHooks` |
| `halogen::ability!(..)` | The path of a policy method that a setter takes, which it names for the panel's list and hooks |
| `#[derive(halogen::Cluster)]` with `#[cluster(..)]` | A cluster's unit struct. See [Group resources in a cluster](../panels/clusters.md). |
| `#[derive(halogen::Action)]` | An action's struct, which it gives its wire name |
| `#[derive(halogen::widgets::Widget)]` | A widget's struct, which it gives its wire name |
| `#[derive(halogen::Input)]` | The input struct of an action, a filter's form, a dashboard's filters or a repeater's item, whose keys follow serde's names |
| `#[derive(halogen::Row)]` | A row of a `TableSource`, which holds no [`Secret`](../forms/text-input.md#secret) |
| `#[derive(halogen::Blocks)]` | The enum of a `Builder`'s blocks, whose tags follow serde's names |
| `#[derive(HasLabel, HasColor, HasIcon, HasDescription, HasOptions)]` | An enum whose variants a select, a badge or a filter shows. `HasLabel` gives each variant its `Label`, words or a catalog's key, which reads in the request's locale, and turns a variant into a `Label`, which names a navigation group. `HasDescription` gives a variant its description the same way, as `#[description(Newsroom::VisibilityPublic)]`. |
| `#[derive(halogen::i18n::Catalog)]` | An enum of the application's message keys, each of which is a `Label` |
| `#[derive(DatabaseNotificationStore)]`, `SavedViewStore`, `ActivityLogStore`, `DiscussionStore`, `CollaborationDraftStore`, `ConversationStore`, `ScreenStore`, `AccessTokenStore`, `OauthStore` | The model that `halogen:install` writes for each store. See [The stores](#the-stores). |
| `#[derive(HasAppAuthentication, HasAppAuthenticationRecovery, HasEmailAuthentication, HasPasskeys)]`, from `halogen::auth` | The user model, for multi-factor authentication |

## Reading docs.rs

Pick the release that your lock file resolves, then read a type's methods and its trait implementations with their bounds. docs.rs builds `halogen` with its default features, `xlsx`, `generators` and `passkeys`. Three features add items that it doesn't show: `search` adds `Table::search_engine`, `testing` adds the test kit's `FakeIdentityProvider` and `FakeAuthenticator`, and `contract-checks` adds `assert_custom_props`. A local build shows the features that your `Cargo.toml` turns on:

```shell
cargo doc --open -p halogen
```

The guides teach the workflows, and the API documentation states each bound and error.

## See also

- **How-to** [Deploy a panel](../deployment/deployment.md)
- **Explanation** [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
- **Reference** [Console commands](commands.md)
- **Testing** [Set up tests](../testing/set-up.md)
