---
title: Server API and package map
description: Locate Rust builders, inspect a resource, validate or save records as a user, and choose the store traits and macros your panel needs.
type: reference
related:
  - concepts/writes
  - resources/authorization
  - reference/optional-features
  - testing/reference
prerequisites:
  - concepts/schema-and-renderers
roadmap: [P56]
---

Use [`ResourceIdentity`](#the-crate-root) to inspect a registration and [`UserRecords`](#records-for-one-user) to work with its records under a user's permissions.

## The crates

Depend on `halogen` and your renderer at the same release. Follow the links to each crate's API on docs.rs.

| Crate                                                                     | Where you use it                                                                                                         |
| ------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| [`halogen`](https://docs.rs/halogen/latest/halogen/)                      | Import panel types, resource traits, builders, macros and test helpers from here.                                        |
| [`halogen-react`](https://docs.rs/halogen-react/latest/halogen_react/)    | Select the embedded renderer with `.renderer::<React>()`. Use `HalogenServiceProvider::<React>` for its generator stubs. |
| [`halogen-schema`](https://docs.rs/halogen-schema/latest/halogen_schema/) | Refer to the versioned schema, page props and enums through `halogen::schema`.                                           |
| [`halogen-macros`](https://docs.rs/halogen-macros/latest/halogen_macros/) | Use the [attributes, derives and macros](#the-macros) that `halogen` re-exports.                                         |

## Server modules [#modules-of-halogen]

Each module below starts at `halogen::`. For example, import a price input from `halogen::form` and a sortable price column from `halogen::table`.

| Module                                                  | Look here for                                                                                                      |
| ------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| [`form`](../forms/index.md)                             | Fields, layouts, expressions, rules, `FormData` and [`Secret`](../forms/text-input.md#secret)                      |
| [`table`](../tables/index.md)                           | Columns, filters, tabs, sorting, grouping and `TableSource`                                                        |
| [`entries`](../infolists/index.md)                      | Read-only values in an infolist                                                                                    |
| [`action`](../actions/index.md)                         | Built-in and custom actions on records, selections, pages, panels and forms, plus `ActionGroup` and `ActionResult` |
| [`relation_manager`](../resources/relation-managers.md) | Lists and actions for the records related to an owner                                                              |
| [`global_search`](../resources/global-search.md)        | Search across the panel's resources                                                                                |
| [`widgets`](../widgets/index.md)                        | The `Widget` derive, stats, charts, tables, trends, partitions and custom widgets                                  |
| [`cluster`](../panels/clusters.md)                      | `Cluster` and its description in `ClusterInfo`                                                                     |
| [`custom`](../extending/index.md)                       | Your fields, columns, filters, entries, layouts and custom page handlers                                           |
| [`i18n`](../panels/languages.md)                        | `Catalog`, `Label` and the request's locale and time zone                                                          |
| [`auth`](../users-and-access/index.md)                  | Login, registration, password resets, email changes, impersonation, social login and second factors                |
| [`tenancy`](../tenancy/index.md)                        | Tenant ownership and the active tenant                                                                             |
| [`csp`](../deployment/csp.md)                           | `Directive` for `Panel::content_security_policy` and plugin sources                                                |
| `mail`                                                  | Sign-in codes, email change messages and discussion notifications                                                  |

#### Records and integrations

| Module                                                                   | Look here for                                                                                                                                                                        |
| ------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| [`records`](#records-for-one-user)                                       | Queries, writes and action runs on behalf of a user                                                                                                                                  |
| [`store`](#the-stores)                                                   | Record and feature stores and the rows they exchange                                                                                                                                 |
| [`events`](events.md)                                                    | Security and write events, including `FieldChange` and the `ActionChange` you report with `action::changed`                                                                          |
| [`activity_log`](../resources/activity-log.md)                           | Activity entries, queries and pages                                                                                                                                                  |
| [`export`](../resources/exports.md), [`import`](../resources/imports.md) | File formats and column declarations for each direction                                                                                                                              |
| [`broadcast`](../realtime/index.md)                                      | Realtime channels and events                                                                                                                                                         |
| [`collaboration`](../realtime/collaborative-editing.md)                  | Shared documents and editor drafts                                                                                                                                                   |
| [`discussions`](../realtime/discussions.md)                              | Threads on records and pages                                                                                                                                                         |
| [`rich_content`](../forms/rich-editor.md)                                | Custom blocks, mentions, merge tags and `render`                                                                                                                                     |
| [`api`](../integrations/http-api.md)                                     | The panel's HTTP API and the operations each resource exposes                                                                                                                        |
| [`ai`](../integrations/resource-access.md)                               | Resource access, tools for the assistant and [MCP](../integrations/mcp-server.md), [tokens and grants](../integrations/access.md) and enterprise identity in `ai::oauth::enterprise` |
| [`assistant`](../integrations/assistant.md)                              | The panel assistant and its [providers](../integrations/providers.md)                                                                                                                |
| [`screens`](../integrations/screens.md)                                  | Screens users can save, share and pin                                                                                                                                                |
| [`testing`](../testing/reference.md)                                     | Clients, assertions and fakes for feature tests                                                                                                                                      |

Generated code uses `halogen::json` for JSON types and `halogen::macro_support` for implementation details. The latter falls outside the public API's compatibility guarantees.

#### Records for one user

In a handler, `halogen::panel::<User>().await?` returns the request's panel. Call `AnyPanel::records` with the acting user and resource path. The resulting `UserRecords` applies the resource's policy and query scope in the active tenant. A tenant-owned resource returns no records outside a tenant.

For a nested resource, include the parent's key, as in `panel.records(&user, "orders/1042/items").await?`.

Shop's courier webhook runs the shipping action as the staff member who handed over the order. The action decides whether that person can ship it.

::include[../../../rust/examples/shop/docs/reference/src/server_api.rs#reference/server-api/1]{meta='title="src/couriers.rs"'}

| Call on `UserRecords`          | Result on success                                                                                    |
| ------------------------------ | ---------------------------------------------------------------------------------------------------- |
| `schema()`                     | An `ExposedSchema` with fields, filters, sorts, actions and JSON Schemas for create and update input |
| `list(query)`                  | A `RecordList` of up to 50 records. Pass `next` as the next `ListQuery`'s `cursor` within an hour.   |
| `read(key)`                    | `RecordValues` with the route key, title, visible attributes, version and related records            |
| `create(values)`               | A `WrittenRecord` with the saved route key and optional title                                        |
| `update(key, version, values)` | A `WrittenRecord` after saving the supplied fields. Omitted fields keep their values.                |
| `delete(key, version)`         | `()` after the resource's `DeleteAction` deletes the record                                          |
| `run(name, target, input)`     | A `RunResult` for `RunTarget::Record`, `RunTarget::Records` or `RunTarget::Resource`                 |

#### Validation without a write

Pass values by form field name. Check `schema.create_requires` for required fields that only a panel page can fill, such as an upload. `UserRecords::check_create(values)` and `UserRecords::check_update(key, version, values)` check the policy, form rules and related records without writing. Both return `Result<(), ResourceError>`. An update check also respects the form lock.

**`check_update` doesn't compare the version.** Pass the version from `read` to `update` to catch a concurrent edit. Even after a successful check, `update` can return `ResourceError::Stale`. Passing `None` skips that comparison.

Use `check_delete(key, version)` to check a deletion without deleting the record. `check_run(name, &target, input)` checks an action and returns its `ExposedAction` without running it.

#### Errors in a handler

Propagate a `ResourceError` with `?` to use the panel's response.

| Variant     | HTTP status and reason                                                                    |
| ----------- | ----------------------------------------------------------------------------------------- |
| `NotFound`  | `404` for a missing operation or record, including a record outside the user's scope      |
| `Forbidden` | `403` with the policy's message if it supplied one                                        |
| `Invalid`   | `422` with errors by field                                                                |
| `Stale`     | `409` for a version conflict. Inspect `StaleRecord` for the available version and values. |
| `Refused`   | `409` with the reason a form lock, hook or action stopped the call                        |
| `Failed`    | The underlying error's status                                                             |

## The crate root

Import the following types and functions directly from `halogen`.

| Task                         | Root exports                                                                                                                                                              |
| ---------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Register or find a panel     | `Panel`, `AnyPanel`, `panel`, `PanelId`, `Admin`, `is_panel`, `HalogenServiceProvider`, `is_session_read_only`                                                            |
| Identify the user and tenant | `PanelUser`, `any_user`, `user_name`, `Tenant`, `HasTenants`, `BillingProvider`                                                                                           |
| Authorize a call             | `PolicyAbility`, `PanelAbility`, `AbilitySubject`, `AuthorizeWith`, `IntoAbility`, `NamedAbility`, `ByName`, `Unnamed`                                                    |
| Define a resource            | `Resource`, `ModelResource`, `ResourceConfiguration`, `ResourceHooks`, `RelationManagerHooks`, `StoreHooks`, `ResourceAbility`, `RecordAbility`                           |
| Scope and save records       | `Lens`, `ModelQuery`, `SoftDeletes`, `reaches_nothing`, `CreateWrite`, `SaveWrite`, `DeleteWrite`, `ReplacedCreate`, `ReplacedSave`, `ReplacedDelete`                     |
| Declare actions              | `Action`, `ActionDefinition`, `ActionResult`, `BulkAction`, `BulkCollectionAction`, `Input`, `RowPatch`, `Skip`, `Fail`                                                   |
| Build pages and links        | `PanelPage`, `Page`, `PageStore`, `RecordPage`, `NestedResource`, `PageOptions`, `PageTable`, `Dashboard`, `Cluster`, `ResourcePage`, `RecordLessPage`, `RedirectPage`    |
| Arrange navigation           | `NavigationGroup`, `NavigationItem`, `NavigationParent`, `NavigationBuilder`, `MenuItem`, `Badge`, `Sidebar`, `SubNavigation`, `SubNavigationPage`                        |
| Style a panel                | `Icon`, `IconAlias`, `IconSet`, `Color`, `Colors`, `Font`, `Theme`, `ThemeColor`, `ThemeMode`, `Density`, `Width`, `ScreenSize`                                           |
| Position controls            | `UserMenuPosition`, `SubNavigationPosition`, `NotificationsPosition`, `DatabaseNotificationsPosition`, `Key`, `KeyBinding`                                                |
| Send notifications           | `Notification`, `NotificationAction`, `Status`, `Database`, `DatabaseNotificationPage`, `NotifiableKey`                                                                   |
| Share views and discussions  | `NewSavedView`, `SavedViewChanges`, `DiscussionChannel`, `DiscussionReason`                                                                                               |
| Extend the panel             | `Plugin`, `plugin`, `Placement`, `AssetModule`, `ModuleTarget`, `RendererId`, `Renderer`, `CustomElements`, `RenderHook`, `HookComponent`, `HookPage`, `HookRegistration` |

#### Resource identity

Import `Resource` to call `identity()` on a registration. A plugin can also iterate over `AnyPanel::resources()`. Each `ResourceIdentity` describes one registration, so two registrations of the same model can have different slugs.

| Methods                                               | What you learn                                                               |
| ----------------------------------------------------- | ---------------------------------------------------------------------------- |
| `slug()`, `list_path()`                               | The URL segment and list path under the panel                                |
| `model_label()`, `plural_model_label()`               | Singular and plural labels in the request's locale                           |
| `model()`, `parent_model()`                           | The model's `TypeId` and the parent's, if nested                             |
| `record_route_key_name()`, `record_title_attribute()` | The attributes used for links and titles                                     |
| `record_key(&record)`, `record_title(&record)`        | The key and title for this `ErasedRecord`                                    |
| `cluster()`, `is_simple()`                            | The registration's cluster and whether it uses a simple resource             |
| `default_registration_slug()`                         | The slug for a configurable resource's default configuration, when available |

Use `ErasedRecord::downcast_ref` to recover the model. A type mismatch reports the resource and both types and gives a handler a `500`. For a model query, start with the resource's [`scoped_query`](../resources/scoping.md).

`Panel::resources_with` gives a plugin each identity and a `ResourceAdditions`. Add actions, `PanelColumn` values or a [`PanelFilter`](../resources/list-page.md#add-a-filter) backed by the plugin's own query. The `ColumnValues` callback computes a page of values by route key. Retrieve a registered plugin with `halogen::plugin::<P>().await?`.

#### Builders and bounds

- `ResourceConfiguration` customizes one registration. A `Lens` gives its records another list at `{resource}/lenses/{name}`. Use `reaches_nothing` to return an empty query.
- A setter such as `visible_for` accepts a policy method or a `NamedAbility` through `IntoAbility`. Wrap a method path in `ability!` to let `Panel::authorize_with` identify the ability by name.
- A `ResourcePage` identifies a link destination. For [page headings](../resources/labels-and-urls.md#word-the-page-headings), `page_heading` receives a `RecordLessPage` for List or Create. `record_heading` receives the operation and record for Edit or View.
- `PanelPage` declares the user, slug, title, cluster and navigation item. Implement it alongside a [custom page](../pages/custom-pages.md) or [dashboard](../widgets/dashboards.md). The page macro supplies it for schema pages.
- Register an [icon set](../panels/icons.md#icon-sets) with `Panel::icon_set` to supply custom drawings and icons for aliases.

A builder's bounds check its column at compile time. Look up `ModelColumn`, `HasRelation`, `HoldsValue`, `IntoModelColumns` and `MorphColumn` for the traits behind those checks.

| Values                   | Column types and bounds                                                                          |
| ------------------------ | ------------------------------------------------------------------------------------------------ |
| Text and choices         | `Text`, `TextInputValue`, `Code`, `Searchable`, `EnumColumn`, `TextList`, `TextMap`, `LocaleMap` |
| Numbers and flags        | `Numeric`, `Boolean`, `SliderValue`, `Ternary`, `Position`                                       |
| Dates and times          | `DateTime`, `Time`, `TimeOfDay`                                                                  |
| Files and editor content | `FilePath`, `FileNames`, `RichContent`                                                           |

## The stores

For a [resource over external data](../resources/record-stores.md), implement `halogen::store::RecordStore` and declare `store = ..` on the resource. A [schema page with its own storage](../pages/schema-pages.md#read-and-save-through-a-store) uses `halogen::PageStore`.

For a panel feature, `halogen:install` generates the model and migration. Put the derive after `#[model(..)]` and pass the model as `S` to the panel method. The traits live in `halogen::store` and the derives in `halogen`.

| Derive                      | Optional attribute                                                             | Panel method                    |
| --------------------------- | ------------------------------------------------------------------------------ | ------------------------------- |
| `DatabaseNotificationStore` | `#[database_notification(user = ..)]`                                          | `database_notifications::<S>()` |
| `ActivityLogStore`          | `#[activity_log(user = ..)]`                                                   | `activity_log::<S>()`           |
| `DiscussionStore`           | `#[discussion(user = .., search = [User::name])]`                              | `discussions::<S>()`            |
| `CollaborationDraftStore`   | None                                                                           | `collaboration_drafts::<S>()`   |
| `SavedViewStore`            | `#[saved_view(user = ..)]`                                                     | `saved_views::<S>()`            |
| `ConversationStore`         | `#[conversation(user = .., messages = ..)]`                                    | `conversations::<S>()`          |
| `ScreenStore`               | `#[screen(user = ..)]`                                                         | `screens::<S>()`                |
| `AccessTokenStore`          | `#[access_token(user = ..)]`                                                   | `access_tokens::<S>()`          |
| `OauthStore`                | `#[oauth(user = .., consents = .., codes = .., tokens = .., identities = ..)]` | `oauth::<S>()`                  |

The derives default to `crate::models::User` for `user` and `crate::models::ConversationMessage` for `messages`. On the client model, `OauthStore` also implements `EnterpriseIdentityStore`. Its related models default to `OauthConsent`, `OauthAuthorizationCode`, `OauthToken` and `OauthIdentity` in `crate::models`.

For a test double, implement the trait on your own model. Check the trait's `has_table` method when supporting `halogen:doctor`.

## The macros

Choose the macro by the item you declare. Import unqualified derives in the table from `halogen`.

| Item                    | Macro and purpose                                                                                                                                                     |
| ----------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Model or store resource | [`#[halogen::resource(..)]`](../resources/definition.md) on `impl ResourceHooks` or `impl StoreHooks` generates the resource type and its operations.                 |
| Relation manager        | `#[halogen::relation_manager(..)]` on `impl RelationManagerHooks` declares the manager.                                                                               |
| Schema or record page   | `#[halogen::page(..)]` reads `impl Page` or `impl RecordPage`.                                                                                                        |
| Policy method           | `halogen::ability!(..)` gives the method a name for the panel's ability list and authorization hooks.                                                                 |
| Cluster                 | `#[derive(Cluster)]` with `#[cluster(..)]` declares a [cluster](../panels/clusters.md) on a unit struct.                                                              |
| Action or widget        | `#[derive(Action)]` or `#[derive(halogen::widgets::Widget)]` gives the struct its wire name.                                                                          |
| Form input              | Derive `Input` on an action's input, filter data or repeater item to use its serde field names.                                                                       |
| Table row               | Derive `Row` for a `TableSource` row. Keep `Secret` out of the row.                                                                                                   |
| Builder blocks          | Derive `Blocks` on the block enum to use its serde tags.                                                                                                              |
| Enum options            | `HasLabel`, `HasColor`, `HasIcon`, `HasDescription` and `HasOptions` supply the values a select, badge or filter shows. Labels and descriptions can use catalog keys. |
| Messages                | Derive `halogen::i18n::Catalog` on your message keys to use them as `Label` values.                                                                                   |
| Feature models          | Use the [store derives](#the-stores) on the models that hold the feature's rows.                                                                                      |
| User model              | Import `HasAppAuthentication`, `HasAppAuthenticationRecovery`, `HasEmailAuthentication` and `HasPasskeys` from `halogen::auth` for the factors you offer.             |

## Reading docs.rs

Select the version in `Cargo.lock`. Check the item's trait implementations and bounds as well as its methods. The default features are `xlsx`, `generators` and `passkeys`.

| To find                         | Enable                   |
| ------------------------------- | ------------------------ |
| `Table::search_engine`          | `search`                 |
| `testing::FakeIdentityProvider` | `testing`                |
| `testing::FakeAuthenticator`    | `testing` and `passkeys` |
| `testing::assert_custom_props`  | `contract-checks`        |

To read the API with the features your application enables, run this in its workspace.

```shell
cargo doc --open -p halogen
```

## See also

- **How-to** [Scope a resource's queries](../resources/scoping.md)
- **Explanation** [How writes work](../concepts/writes.md)
- **Reference** [Optional features](optional-features.md)
- **Testing** [Test resource pages and writes](../testing/resources.md)
