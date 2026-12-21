---
title: Server API and package map
description: Find Rust imports, inspect panel registrations, check or run writes as a user, and match store derives to panel methods.
type: reference
related:
  - panels/configuration
  - resources/definition
  - concepts/writes
  - reference/optional-features
  - test-and-deploy/set-up-tests
prerequisites:
  - concepts/schema-and-renderers
roadmap: [P56]
---

Choose the entry point by what you need from the panel.

| Task                                     | Start here                                    |
| ---------------------------------------- | --------------------------------------------- |
| Register a panel or declare a resource   | [Crate root](#the-crate-root)                 |
| Find a builder or integration            | [Server modules](#modules-of-halogen)         |
| Inspect a resource's labels and URLs     | [Resource identity](#resource-identity)       |
| Read, validate or change data for a user | [Records for one user](#records-for-one-user) |
| Connect a feature to your models         | [Store traits and derives](#the-stores)       |

## The crates

Use the same release of `halogen` and the renderer. The crate names below link to their API documentation.

| Cargo package                                                             | How your application uses it                                                                                                                             |
| ------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`halogen`](https://docs.rs/halogen/latest/halogen/)                      | Import panel types, builders, traits, macros and the test kit.                                                                                           |
| [`halogen-react`](https://docs.rs/halogen-react/latest/halogen_react/)    | Import `halogen_react::React` for `.renderer::<React>()` and `HalogenServiceProvider::<React>`. The crate embeds the browser bundle and generator stubs. |
| [`halogen-schema`](https://docs.rs/halogen-schema/latest/halogen_schema/) | Use `halogen::schema` for the wire types, page props and enums.                                                                                          |
| [`halogen-macros`](https://docs.rs/halogen-macros/latest/halogen_macros/) | Use the [macros](#the-macros) through their exports in `halogen`.                                                                                        |

## Server modules [#modules-of-halogen]

Prefix each module with `halogen::`. For example, a product's price input uses `halogen::form::TextInput` and its list column uses `halogen::table::TextColumn`.

| Module                                                  | What to import                                                                                |
| ------------------------------------------------------- | --------------------------------------------------------------------------------------------- |
| [`form`](../../forms/index.md)                             | Fields, layouts, expressions, rules, `FormData` and [`Secret`](../../forms/text-input.md#secret) |
| [`table`](../../tables/index.md)                           | Columns, filters, tabs, groups, sorts and `TableSource`                                       |
| [`entries`](../../infolists/index.md)                      | An infolist and its read-only entries                                                         |
| [`action`](../../actions/index.md)                         | Built-in actions, action traits, `ActionGroup` and `ActionResult`                             |
| [`relation_manager`](../../resources/relation-managers.md) | Related lists and actions for an owner record                                                 |
| [`global_search`](../../resources/global-search.md)        | Providers and results for panel searches                                                      |
| [`widgets`](../../widgets/index.md)                        | `Widget`, stats, charts, trends, partitions and table widgets                                 |
| [`cluster`](../../panels/navigation.md#clusters)                      | `Cluster` and its metadata, `ClusterInfo`                                                     |
| [`custom`](../../extending/index.md)                       | Custom components, pages and handlers                                                         |
| [`i18n`](../../panels/languages.md)                        | `Catalog`, `Label` and request locale and time zone helpers                                   |
| [`auth`](../../users-and-access/index.md)                  | Account pages, verification, social login, second factors and impersonation                   |
| [`tenancy`](../../users-and-access/tenancy.md)                        | Tenant membership, keys and URLs                                                              |
| [`csp`](../../test-and-deploy/security.md#csp)                           | `Directive` for `Panel::content_security_policy`                                              |
| `mail`                                                  | Messages for sign-in codes, email changes and discussions                                     |

#### Records and integrations

| Module                                                                   | What to look up                                                                                            |
| ------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------- |
| [`records`](#records-for-one-user)                                       | `UserRecords`, query and input types, results and errors                                                   |
| [`store`](#the-stores)                                                   | Storage traits and the data they exchange                                                                  |
| [`events`](events.md)                                                    | Security and write events, `FieldChange` and the `ActionChange` you pass to `action::changed`              |
| [`activity_log`](../../resources/activity-log.md)                           | Activity entries, queries and pages                                                                        |
| [`export`](../../resources/exports.md), [`import`](../../resources/exports.md) | Column mappings and file formats                                                                           |
| [`broadcast`](../../panels/realtime.md)                                      | Channels and events for live updates                                                                       |
| [`collaboration`](../../panels/collaboration.md#collaborative-editing)                  | Collaborative documents and drafts                                                                         |
| [`discussions`](../../panels/collaboration.md#discussions)                              | Threads on pages and records                                                                               |
| [`rich_content`](../../forms/rich-editor.md)                                | Rendering, custom blocks, mentions and merge tags                                                          |
| [`api`](../../integrations/http-api.md)                                     | HTTP server settings and resource exposure                                                                 |
| [`ai`](../../integrations/resource-access.md)                               | AI access, [MCP tools](../../integrations/mcp-server.md), [credentials and grants](../../integrations/access.md) |
| [`assistant`](../../integrations/assistant.md)                              | Assistant settings and [providers](../../integrations/assistant.md#providers)                                           |
| [`screens`](../../integrations/screens.md)                                  | Saved screens, sharing and pins                                                                            |
| [`testing`](https://docs.rs/halogen/latest/halogen/testing/)                                     | Clients, assertions and fakes                                                                              |

Use `halogen::json` for JSON maps and values. Leave `halogen::macro_support` to generated code. Its items fall outside the public API's compatibility guarantees.

#### Records for one user

In a handler, `halogen::panel::<User>().await?` resolves the panel. Call `AnyPanel::records` with the acting user and a resource path relative to the panel. Use `"orders"` for the order resource. If you register items as a nested resource, include the parent key, as in `"orders/10263/items"`.

The returned `UserRecords` applies the resource's [scope](../../users-and-access/authorization.md) and [policies](../../users-and-access/authorization.md). A tenant-owned resource has no records outside an active tenant.

Shop's courier webhook receives an order number. It runs the shipping action as the staff member who handed over the parcel, so the action checks that member's permission.

::include[../../../rust/examples/shop/docs/reference/src/server_api.rs#reference/server-api/1]{meta='title="src/couriers.rs"'}

Await each call. The result types below live in `halogen::records`.

| Call                           | Successful result                                                                                                            |
| ------------------------------ | ---------------------------------------------------------------------------------------------------------------------------- |
| `schema()`                     | `ExposedSchema` describes fields, filters, sorts, actions and the accepted create and update input.                          |
| `list(query)`                  | `RecordList` contains up to 50 rows. To continue, set `cursor` on a `ListQuery` to the returned `next` value within an hour. |
| `read(key)`                    | `RecordValues` contains the key, title, visible attributes, version and related records.                                     |
| `create(values)`               | `WrittenRecord` gives the saved key and optional title.                                                                      |
| `update(key, version, values)` | `WrittenRecord` identifies the saved record. Omitted fields keep their values.                                               |
| `delete(key, version)`         | `()` after the resource's `DeleteAction` succeeds.                                                                           |
| `run(name, target, input)`     | `RunResult` for an action on `RunTarget::Record`, `RunTarget::Records` or `RunTarget::Resource`.                             |

#### Validation without a write

Use form field names as the keys of the input map. Read `create_requires` on the schema first. A required upload, for example, needs the panel's form.

| Call                                 | What it checks without performing the operation                             |
| ------------------------------------ | --------------------------------------------------------------------------- |
| `check_create(values)`               | Create permission, form rules and related records                           |
| `check_update(key, version, values)` | Update permission, the form lock, rules and related records                 |
| `check_delete(key, version)`         | Whether the delete action can proceed                                       |
| `check_run(name, &target, input)`    | The action, target and modal input. Returns the `ExposedAction` on success. |

The first three return `Result<(), ResourceError>`. **A successful update check can still lead to a stale save.** Only `update` compares the submitted version with the stored version. Pass the version from `read` to catch a concurrent edit. `None` skips the comparison.

#### Errors in a handler

Match on `ResourceError` to handle a refusal yourself, or use `?` in a handler returning `laravel::Result`.

| Variant     | HTTP response                                                                         |
| ----------- | ------------------------------------------------------------------------------------- |
| `NotFound`  | `404` for an unavailable operation, missing record or record outside the user's scope |
| `Forbidden` | `403` with the policy's message when supplied                                         |
| `Invalid`   | `422` with field errors for a JSON request                                            |
| `Stale`     | `409` for a version conflict. `StaleRecord` carries the available version and values. |
| `Refused`   | `409` with the reason the form, hook or action refused the operation                  |
| `Failed`    | The underlying Laravel error determines the response.                                 |

## The crate root

Import these names directly from `halogen`.

| Task                                | Exports                                                                                                                                                                   |
| ----------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Register and locate a panel         | `Panel`, `AnyPanel`, `PanelId`, `Admin`, `HalogenServiceProvider`, `panel`, `is_panel`, `is_session_read_only`                                                            |
| Identify its users and tenants      | `PanelUser`, `any_user`, `user_name`, `Tenant`, `HasTenants`, `BillingProvider`                                                                                           |
| Check abilities                     | `PolicyAbility`, `PanelAbility`, `AbilitySubject`, `AuthorizeWith`, `IntoAbility`, `NamedAbility`, `ByName`, `Unnamed`                                                    |
| Declare resources                   | `Resource`, `ResourceIdentity`, `ModelResource`, `ResourceConfiguration`, `ResourceHooks`, `StoreHooks`, `RelationManagerHooks`, `ResourceAbility`, `RecordAbility`       |
| Scope records                       | `Lens`, `ModelQuery`, `SoftDeletes`, `reaches_nothing`                                                                                                                    |
| Replace persistence                 | `CreateWrite`, `SaveWrite`, `DeleteWrite`, `ReplacedCreate`, `ReplacedSave`, `ReplacedDelete`                                                                             |
| Define actions                      | `Action`, `BulkAction`, `BulkCollectionAction`, `ActionDefinition`, `Input`, `ActionResult`, `RowPatch`, `Skip`, `Fail`                                                   |
| Build pages                         | `PanelPage`, `Page`, `PageStore`, `RecordPage`, `PageOptions`, `PageTable`, `Dashboard`, `Cluster`                                                                        |
| Link pages and records              | `NestedResource`, `ResourcePage`, `RecordLessPage`, `RedirectPage`, `SubNavigation`, `SubNavigationPage`                                                                  |
| Build navigation                    | `NavigationBuilder`, `NavigationGroup`, `NavigationItem`, `NavigationParent`, `MenuItem`, `Badge`, `Sidebar`                                                              |
| Set appearance                      | `Icon`, `IconAlias`, `IconSet`, `Color`, `Colors`, `Font`, `Theme`, `ThemeColor`, `ThemeMode`, `Density`, `Width`, `ScreenSize`, `EnvironmentIndicator`                   |
| Place controls and assign shortcuts | `UserMenuPosition`, `SubNavigationPosition`, `NotificationsPosition`, `DatabaseNotificationsPosition`, `Key`, `KeyBinding`                                                |
| Send notifications                  | `Notification`, `NotificationAction`, `Status`, `Database`, `DatabaseNotificationPage`, `NotifiableKey`                                                                   |
| Share views and discussions         | `NewSavedView`, `SavedViewChanges`, `DiscussionChannel`, `DiscussionReason`                                                                                               |
| Extend the panel                    | `Plugin`, `plugin`, `Placement`, `AssetModule`, `ModuleTarget`, `RendererId`, `Renderer`, `CustomElements`, `RenderHook`, `HookComponent`, `HookPage`, `HookRegistration` |

#### Resource identity

Call `Resource::identity` on one registration or iterate over `AnyPanel::resources()` to inspect them all. A model can have several registrations. Use the slug to tell them apart.

| Methods on `ResourceIdentity`                         | Information                                                                          |
| ----------------------------------------------------- | ------------------------------------------------------------------------------------ |
| `slug()`, `list_path()`                               | URL segment and path under the panel. A lens adds `/lenses/{name}` to the list path. |
| `model_label()`, `plural_model_label()`               | Localized singular and plural labels                                                 |
| `model()`, `parent_model()`                           | Model type ID and optional parent type ID                                            |
| `record_route_key_name()`, `record_title_attribute()` | Key column and optional title column                                                 |
| `record_key(&record)`, `record_title(&record)`        | Values for an `ErasedRecord`                                                         |
| `cluster()`, `is_simple()`                            | Cluster membership and whether the resource uses modals for writes                   |
| `default_registration_slug()`                         | Default configuration's slug, when available                                         |

Use `ErasedRecord::downcast_ref` to borrow the concrete model. A mismatch reports the resource and both types and produces a `500` in a handler. For a model query, use the resource's [`scoped_query`](../../users-and-access/authorization.md).

A plugin can use `Panel::resources_with` to select registrations by identity. It receives `ResourceAdditions` for actions, `PanelColumn` values and [`PanelFilter`](../../resources/pages.md#extend-several-lists) queries. The `ColumnValues` callback supplies a page of values by route key. To retrieve a registered plugin, call `halogen::plugin::<P>().await?`.

#### Builders and bounds

Use `ResourceConfiguration` to vary a registration. A `Lens` supplies another list for its records. Return `reaches_nothing` for an empty query.

A setter such as `visible_for` accepts a policy method or a `NamedAbility` through `IntoAbility`. Wrap the method path in `ability!` so `Panel::authorize_with` can identify the check by name.

Use `ResourcePage` for a destination. For [headings](../../resources/labels-and-urls.md#name-individual-records), `page_heading` takes a `RecordLessPage` for List or Create. On Edit and View, `record_heading` takes the operation and loaded record. Both hooks on `ResourceHooks` also receive the user and configuration.

Implement `PanelPage` alongside a [custom page](../../panels/pages.md#custom-pages) or [dashboard](../../widgets/dashboards.md) to declare its user, slug, title, cluster and navigation. The page macro supplies it for schema pages. Register [icon sets](../../panels/branding.md#icon-sets) with `Panel::icon_set`.

For a type error on a column, first check `ModelColumn`, `HasRelation`, `HoldsValue`, `IntoModelColumns` or `MorphColumn`. Then check the value bound on the builder.

| Value                    | Root exports                                                                                                                  |
| ------------------------ | ----------------------------------------------------------------------------------------------------------------------------- |
| Text and choices         | `Text`, `TextInputValue`, `Code`, `StandardCode`, `Searchable`, `EnumColumn`, `TextList`, `TextMap`, `TextPairs`, `LocaleMap` |
| Numbers and flags        | `Numeric`, `Boolean`, `SliderValue`, `Ternary`, `Position`                                                                    |
| Dates and times          | `DateTime`, `Time`, `TimeOfDay`                                                                                               |
| Files and editor content | `FilePath`, `FileNames`, `RichContent`                                                                                        |

## The stores

For an [external record source](../../resources/record-stores.md), implement `halogen::store::RecordStore` and set `store` on the resource. A [schema page with its own storage](../../panels/pages.md#read-and-save-through-a-store) uses `halogen::PageStore`.

For a panel feature, [`halogen:install`](commands.md#halogeninstall) can generate the models and migrations. Place the derive after `#[model(..)]`. Import the derive from `halogen` and the corresponding trait from `halogen::store`. Pass the model as `S`.

| Derive                      | Panel method                    | Optional attribute                                                             |
| --------------------------- | ------------------------------- | ------------------------------------------------------------------------------ |
| `DatabaseNotificationStore` | `database_notifications::<S>()` | `#[database_notification(user = ..)]`                                          |
| `ActivityLogStore`          | `activity_log::<S>()`           | `#[activity_log(user = ..)]`                                                   |
| `DiscussionStore`           | `discussions::<S>()`            | `#[discussion(user = .., search = [User::name])]`                              |
| `CollaborationDraftStore`   | `collaboration_drafts::<S>()`   | None                                                                           |
| `SavedViewStore`            | `saved_views::<S>()`            | `#[saved_view(user = ..)]`                                                     |
| `ConversationStore`         | `conversations::<S>()`          | `#[conversation(user = .., messages = ..)]`                                    |
| `ScreenStore`               | `screens::<S>()`                | `#[screen(user = ..)]`                                                         |
| `AccessTokenStore`          | `access_tokens::<S>()`          | `#[access_token(user = ..)]`                                                   |
| `OauthStore`                | `oauth::<S>()`                  | `#[oauth(user = .., consents = .., codes = .., tokens = .., identities = ..)]` |

The default user is `crate::models::User`. Conversations use `crate::models::ConversationMessage` by default. If you supply a test double, check whether its trait uses `has_table` for `halogen:doctor`.

Deriving `halogen::OauthStore` on your client model implements both `halogen::store::OauthStore` and `halogen::store::EnterpriseIdentityStore`. The related models default to `OauthConsent`, `OauthAuthorizationCode`, `OauthToken` and `OauthIdentity` under `crate::models`. Look in `halogen::ai::oauth::enterprise` for the grant configuration, including `EnterpriseAuthorization`.

## The macros

Choose the macro by the item you declare. Unqualified derives in this table come from `halogen`.

| Item                                         | Declaration                                                                                                                                                                |
| -------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [Model resource](../../resources/definition.md) | Place `#[halogen::resource(..)]` on `impl ResourceHooks`. For a record store use `impl StoreHooks`.                                                                        |
| Relation manager                             | Place `#[halogen::relation_manager(..)]` on `impl RelationManagerHooks`.                                                                                                   |
| Schema or record page                        | Place `#[halogen::page(..)]` on `impl Page` or `impl RecordPage`.                                                                                                          |
| Policy method                                | Use `halogen::ability!(..)` to name the ability.                                                                                                                           |
| [Cluster](../../panels/navigation.md#clusters)             | Derive `Cluster` on a unit struct and configure it with `#[cluster(..)]`.                                                                                                  |
| Action or widget                             | Derive `Action` or `halogen::widgets::Widget` to give the type its wire name.                                                                                              |
| Action input, filter data or repeater item   | Derive `Input` to use the struct's serde field names.                                                                                                                      |
| `TableSource` row                            | Derive `Row` and keep `Secret` fields out of the row.                                                                                                                      |
| Builder block enum                           | Derive `Blocks` to use the enum's serde tags.                                                                                                                              |
| Options                                      | Derive `HasLabel`, `HasColor`, `HasIcon`, `HasDescription` or `HasOptions` for enum variants.                                                                              |
| Message keys                                 | Derive `halogen::i18n::Catalog` to use keys as `Label` values.                                                                                                             |
| Feature model                                | Choose a [store derive](#the-stores).                                                                                                                                      |
| User model                                   | Choose the factors you offer from `halogen::auth`. Its derives include `HasAppAuthentication`, `HasAppAuthenticationRecovery`, `HasEmailAuthentication` and `HasPasskeys`. |

## Reading docs.rs

Select the release in your `Cargo.lock` and check the feature gates on the item and its trait implementations. The default features are `xlsx`, `generators` and `passkeys`.

| Item under `halogen`            | Required features        |
| ------------------------------- | ------------------------ |
| `table::Table::search_engine`   | `search`                 |
| `testing::FakeIdentityProvider` | `testing`                |
| `testing::FakeAuthenticator`    | `testing` and `passkeys` |
| `testing::assert_custom_props`  | `contract-checks`        |

To browse the API with your application's feature selection, run this command in its workspace.

```shell
cargo doc --open -p halogen
```

## See also

- **Reference** [Panel configuration](../../panels/configuration.md)
- **Explanation** [How writes work](../concepts/writes.md)
- **Reference** [Optional features](optional-features.md)
- **Testing** [Exercise resource pages and writes](../../test-and-deploy/test-resources.md)
