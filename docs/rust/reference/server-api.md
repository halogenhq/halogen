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
---

Use the [published API documentation](https://docs.rs/halogen/latest/halogen/) for exact signatures, bounds and feature gates; the package map below locates each area.

## The crates

Keep `halogen` and its renderer on matching product releases. The schema crate defines Rust wire types and the macro crate generates declarations; each is part of the Cargo workspace under `rust/`.

| Crate | You use it for | docs.rs |
|---|---|---|
| `halogen` | Everything an application writes: panels, resources, forms, tables, actions, widgets, pages, plugins, tests. It re-exports the schema and macros where an application needs them. | [docs.rs/halogen](https://docs.rs/halogen/latest/halogen/) |
| `halogen-react` | Its one type, `React`, the renderer that `.renderer::<React>()` chooses. It embeds the React bundle that draws the panel. | [docs.rs/halogen-react](https://docs.rs/halogen-react/latest/halogen_react/) |
| `halogen-schema` | The versioned schema types that the builders produce and the renderer draws, and the props of each page. `halogen` re-exports it as `halogen::schema`. | [docs.rs/halogen-schema](https://docs.rs/halogen-schema/latest/halogen_schema/) |
| `halogen-macros` | The attribute and derive macros. `halogen` re-exports each of them, so an application never depends on this crate. | [docs.rs/halogen-macros](https://docs.rs/halogen-macros/latest/halogen_macros/) |

## Server modules [#modules-of-halogen]

Modules follow the panel's areas. The tables identify public entry points, with links to the guides that apply them. `macro_support` belongs to generated code and is not an application extension point.

| Module | What it holds |
|---|---|
| `halogen` (root) | The panel, its ID types, the traits of resources and their capabilities, pages, dashboards, plugins, tenants and renderers, and the types the builders share. See [The crate root](#the-crate-root). |
| `halogen::action` | Actions, bulk actions, resource actions, form actions, the built-in actions, `ActionGroup`, `ActionResult` and outcomes. See [Actions](../actions/index.md). |
| `halogen::activity_log` | The activity log's store and its entries. See [Keep an activity log](../resources/activity-log.md). |
| `halogen::auth` | The login pages as types, registration, the profile, email change, impersonation, social login and multi-factor authentication. See [Users and access](../users-and-access/index.md). |
| `halogen::broadcast` | The realtime events and channels of a panel that broadcasts. See [Realtime and collaboration](../realtime/index.md). |
| `halogen::cluster` | Clusters of resources and pages. See [Group resources in a cluster](../panels/clusters.md). |
| `halogen::collaboration` | The shared drafts of a collaborative rich editor. See [Write rich text together](../realtime/collaborative-editing.md). |
| `halogen::csp` | The panel's Content Security Policy and its directives. See [Content Security Policy](../deployment/csp.md). |
| `halogen::custom` | Custom fields, columns, entries, widgets and pages, whose components are yours. See [Extending Halogen](../extending/index.md). |
| `halogen::discussions` | Discussions on records and pages. See [Discuss records and pages](../realtime/discussions.md). |
| `halogen::entries` | Infolists and their entries. See [Infolists](../infolists/index.md). |
| `halogen::events` | The write and security events. See [Events](events.md). |
| `halogen::export` | Exports and their columns. See [Export records](../resources/exports.md). |
| `halogen::form` | Forms, fields, layout components, expressions, rules and `FormData`. See [Forms](../forms/index.md). |
| `halogen::global_search` | The panel's global search. See [Make records findable from global search](../resources/global-search.md). |
| `halogen::i18n` | Catalogs, labels, the request's locale and time zone. See [Translate a panel](../panels/languages.md). |
| `halogen::import` | Imports and their columns. See [Import records](../resources/imports.md). |
| `halogen::json` | The JSON types that generated code names, so your crate needn't depend on `serde_json`. |
| `halogen::macro_support` | What the macros' generated code calls. Your code never names it. |
| `halogen::mail` | The emails the panel sends, such as the sign-in code. |
| `halogen::relation_manager` | Relation managers. See [Manage related records](../resources/relation-managers.md). |
| `halogen::rich_content` | A rich editor's custom blocks, mentions and merge tags, and `render`. See [`RichEditor`](../forms/rich-editor.md). |
| `halogen::store` | Record stores, for a resource over data that isn't a model's table. See [Build a resource over other data](../resources/record-stores.md). |
| `halogen::table` | Tables, columns, filters, tabs, groups, sorts and `TableSource`. See [Tables](../tables/index.md). |
| `halogen::tenancy` | Tenants, their ownership and the request's tenant. See [Multi-tenancy](../tenancy/index.md). |
| `halogen::testing` | Request helpers and assertions for feature tests. See [`halogen::testing`](../testing/reference.md). |
| `halogen::widgets` | Stats, chart and table widgets, trends and partitions. See [Dashboards and widgets](../widgets/index.md). |
| `halogen::ai` | Scopes, personal access tokens and the OAuth server for AI clients. See [Give AI clients access](../integrations/access.md). |
| `halogen::mcp` | The panel's MCP server and each resource's AI access. See [Serve an MCP server](../integrations/mcp-server.md). |
| `halogen::api` | The panel's HTTP API. See [Serve an HTTP API](../integrations/http-api.md). |
| `halogen::composition` | Resolves AI-composed screens from the panel's declared resources and widgets. See [The in-panel assistant](../integrations/assistant.md). |
| `halogen::assistant` | The in-panel assistant and its provider. See [Add the in-panel assistant](../integrations/assistant.md). |

## The crate root

The root exports commonly used builders, traits and shared enums. `Resource<U>` exposes capability objects; direct method calls need the corresponding capability trait in scope, such as `ResourceImports`. A capability method that reads one record takes it as an `ErasedRecord`, which gives the resource's model back or answers a `500` that names the resource and both types.

Model-column and relation traits cover every framework model without an extra declaration. Column-kind bounds reject incompatible components at compilation.

| Group | Items |
|---|---|
| Panels | `Panel`, `PanelId`, `Admin`, `is_panel`, `any_user`, `HalogenServiceProvider` |
| Resources | `ModelResource`, `ResourceConfiguration`, `ResourceAbility`, `RecordAbility`, `ResourcePage`, `RecordLessPage`, `RedirectPage`, `SoftDeletes`, `ParentRecord`, `ReplacedCreate`, `CreateWrite`, `ReplacedSave`, `SaveWrite`, `ReplacedDelete`, `DeleteWrite` |
| Resource capabilities | `Resource`, `ResourceIdentity`, `ResourceNavigation`, `ResourceSchema`, `ResourceReads`, `ResourceAuthorization`, `ResourceActions`, `ResourceWrites`, `ResourceExports`, `ResourceImports`, `ResourceGlobalSearch`, `ResourceTenancy`, `ResourceActivityLog`, `ResourceDiscussions`, `ErasedRecord` |
| Pages | `Page`, `PanelPage`, `RecordPage`, `NestedResource`, `PageOptions`, `PageTable`, `SubNavigation`, `SubNavigationPage`, `Dashboard`, `Cluster` |
| Actions | `Action`, `ActionDefinition`, `ActionResult`, `BulkAction`, `BulkCollectionAction`, `Input`, `RowPatch`, `Skip`, `Fail` |
| Navigation | `NavigationGroup`, `NavigationItem`, `NavigationBuilder`, `MenuItem`, `Badge`, `Sidebar` |
| Look | `Icon`, `IconAlias`, `Color`, `Colors`, `Font`, `ThemeColor`, `ThemeMode`, `Density`, `Width`, `ScreenSize`, `UserMenuPosition`, `SubNavigationPosition`, `NotificationsPosition`, `DatabaseNotificationsPosition` |
| Enums | `HasLabel`, `HasColor`, `HasIcon`, `HasDescription`, `HasOptions`, `EnumColumn` |
| Keys | `Key`, `KeyBinding` |
| Notifications | `Notification`, `NotificationAction`, `Status`, `Database`, `DatabaseNotificationStore`, `DatabaseNotificationPage`, `NotifiableKey` |
| Stores | `SavedViewStore`, `NewSavedView`, `SavedViewChanges`, `DiscussionStore`, `DiscussionChannel`, `DiscussionReason` |
| Tenancy | `Tenant`, `HasTenants`, `BillingProvider` |
| Extending | `Plugin`, `AssetModule`, `ModuleTarget`, `RenderHook`, `HookComponent`, `HookRegistration`, `Renderer`, `CustomElements` |
| Column kinds | `ModelColumn`, `HasRelation`, `Text`, `Numeric`, `Boolean`, `DateTime`, `Time`, `TextList`, `TextMap`, `FilePath`, `FileNames`, `RichContent`, `Code`, `Searchable`, `TextInputValue`, `SliderValue`, `Ternary`, `IntoModelColumns` |

`ResourceConfiguration` configures one registration of a resource that a panel registers more than once. `ResourcePage` names a page of a resource, with the record of the Edit and View pages: a typed link leads to one, and a resource's `page_heading` words one, or only the List and Create pages when it takes a `RecordLessPage`. [Labels, URLs and navigation](../resources/labels-and-urls.md) shows both.

## The macros

Invoke macros through `halogen`. Resource and page macros generate their capability implementations. Widget and action derives supply stable names; storage macros implement the corresponding store contract.

| Macro | Goes on |
|---|---|
| `#[halogen::resource(..)]` | The `impl` block of a resource. See [`#[halogen::resource]`](../resources/definition.md). |
| `#[halogen::page(..)]` | The `impl` block of a schema page or a record page |
| `#[halogen::cluster(..)]` | A cluster's unit struct |
| `#[halogen::relation_manager(..)]` | The `impl` block of a relation manager |
| `#[derive(halogen::Action)]` | An action's struct, which gives it its wire name |
| `#[derive(halogen::Input)]` | The input struct of an action, a filter's form, a dashboard's filters or a repeater's item |
| `#[derive(halogen::Row)]` | A row of a `TableSource` |
| `#[derive(halogen::Blocks)]` | The enum of a `Builder`'s blocks |
| `#[derive(HasLabel, HasColor, HasIcon, HasDescription, HasOptions)]` | An enum whose variants a select, a badge or a filter shows |
| `#[derive(halogen::i18n::Catalog)]` | An enum of the application's message keys |
| `#[halogen::database_notification(..)]`, `#[halogen::saved_view(..)]`, `#[halogen::activity_log(..)]`, `#[halogen::discussion(..)]`, `#[halogen::collaboration_draft(..)]`, `#[halogen::access_token(..)]`, `#[halogen::oauth_store(..)]` | The model that `halogen:install` writes for each store |
| `#[derive(HasAppAuthentication, HasAppAuthenticationRecovery, HasEmailAuthentication, HasPasskeys)]` | The user model, for multi-factor authentication |

## Reading docs.rs

Select the release matching your lock file, then open the type's methods and bounded implementations. Capability traits document generated resource methods. Generate local documentation for additional feature gates. The guide supplies workflows, while the API documentation supplies complete bounds and error contracts.

```shell
cargo doc --open -p halogen
```

## See also

- How-to: [Deploy a panel](../deployment/deployment.md)
- Testing: [Set up tests](../testing/set-up.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
