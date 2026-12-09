---
title: Rust API (docs.rs)
description: The four Halogen crates, the modules of the halogen crate, what its root re-exports, and how to read them on docs.rs.
type: reference
related:
  - reference/cargo-features
  - reference/schema
  - core-concepts/type-safety
  - reference/index
---

Halogen's Rust API is four crates, published together under one version. docs.rs builds each from the code, so its signatures, bounds and feature gates are always those of the release you read. These docs explain what an option does in the panel; docs.rs gives its exact signature.

## The crates

| Crate | You use it for | docs.rs |
|---|---|---|
| `halogen` | Everything an application writes: panels, resources, forms, tables, actions, widgets, pages, plugins, tests. It re-exports the schema and macros where an application needs them. | [docs.rs/halogen](https://docs.rs/halogen/latest/halogen/) |
| `halogen-react` | Its one type, `React`, the renderer that `.renderer::<React>()` chooses. It embeds the React bundle that draws the panel. | [docs.rs/halogen-react](https://docs.rs/halogen-react/latest/halogen_react/) |
| `halogen-schema` | The versioned schema types that the builders produce and the renderer draws, and the props of each page. `halogen` re-exports it as `halogen::schema`. | [docs.rs/halogen-schema](https://docs.rs/halogen-schema/latest/halogen_schema/) |
| `halogen-macros` | The attribute and derive macros. `halogen` re-exports each of them, so an application never depends on this crate. | [docs.rs/halogen-macros](https://docs.rs/halogen-macros/latest/halogen_macros/) |

An application lists `halogen` and `halogen-react` in its `Cargo.toml`, and nothing else of Halogen's. [Installation](../getting-started/installation.md) shows the lines.

## Modules of `halogen`

| Module | What it holds |
|---|---|
| `halogen` (root) | The panel, its ID types, the traits of resources, pages, dashboards, plugins, tenants and renderers, and the types the builders share. See [The crate root](#the-crate-root). |
| `halogen::action` | Actions, bulk actions, resource actions, form actions, the built-in actions, `ActionGroup`, `ActionResult` and outcomes. See [Actions](../actions/index.md). |
| `halogen::activity_log` | The activity log's store and its entries. See [Keep an activity log](../realtime-and-collaboration/activity-log.md). |
| `halogen::auth` | The login pages as types, registration, the profile, email change, impersonation, social login and multi-factor authentication. See [Users and access](../users-and-access/index.md). |
| `halogen::broadcast` | The realtime events and channels of a panel that broadcasts. See [Realtime and collaboration](../realtime-and-collaboration/index.md). |
| `halogen::cluster` | Clusters of resources and pages. See [Group resources in a cluster](../panels/clusters.md). |
| `halogen::collaboration` | The shared drafts of a collaborative rich editor. See [Write rich text together](../realtime-and-collaboration/collaborative-editing.md). |
| `halogen::csp` | The panel's Content Security Policy and its directives. See [Content Security Policy](../production/csp.md). |
| `halogen::custom` | Custom fields, columns, entries, widgets and pages, whose components are yours. Needs the `custom-components` feature. See [Extending Halogen](../extending/index.md). |
| `halogen::discussions` | Discussions on records and pages. See [Discuss records and pages](../realtime-and-collaboration/discussions.md). |
| `halogen::entries` | Infolists and their entries. See [Infolists](../infolists/index.md). |
| `halogen::events` | The write and security events. See [Events](events.md). |
| `halogen::export` | Exports and their columns. See [Export records](../resources/exports.md). |
| `halogen::form` | Forms, fields, layout components, conditions, rules and `FormData`. See [Forms](../forms/index.md). |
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
| `halogen::tenancy` | Tenants, their ownership and the request's tenant. See [Multi-tenancy](../panels/tenancy.md). |
| `halogen::testing` | Request helpers and assertions for feature tests. See [`halogen::testing`](../testing/reference.md). |
| `halogen::widgets` | Stats, chart and table widgets, trends and partitions. See [Dashboards and widgets](../dashboards-and-widgets/index.md). |
| `halogen::ai` | Scopes, personal access tokens and the OAuth server for AI clients. See [Give AI clients access](../ai-and-apis/access.md). |
| `halogen::mcp` | The panel's MCP server and each resource's AI access. See [Serve an MCP server](../ai-and-apis/mcp-server.md). |
| `halogen::api` | The panel's HTTP API. See [Serve an HTTP API](../ai-and-apis/http-api.md). |
| `halogen::composition` | Resolves AI-composed screens from the panel's declared resources and widgets. See [The in-panel assistant](../ai-and-apis/assistant.md). |
| `halogen::assistant` | The in-panel assistant and its provider. See [Add the in-panel assistant](../ai-and-apis/assistant.md). |

## The crate root

The root re-exports what most files name, so a resource's `use` lines stay short:

| Group | Items |
|---|---|
| Panels | `Panel`, `PanelId`, `Admin`, `is_panel`, `any_user`, `HalogenServiceProvider` |
| Resources | `Resource`, `ModelResource`, `ResourceAbility`, `RecordAbility`, `ResourcePage`, `RedirectPage`, `SoftDeletes`, `ParentRecord`, `HeadingPage`, `CreateUsing`, `CreateWrite`, `SaveUsing`, `SaveWrite`, `DeleteUsing`, `DeleteWrite` |
| Pages | `Page`, `PanelPage`, `RecordPage`, `NestedResource`, `PageOptions`, `PageTable`, `SubNavigation`, `SubNavigationPage`, `Dashboard`, `Cluster` |
| Actions | `Action`, `ActionDefinition`, `ActionResult`, `BulkAction`, `BulkCollectionAction`, `Input`, `RowPatch`, `Skip`, `Fail` |
| Navigation | `NavigationGroup`, `NavigationItem`, `NavigationBuilder`, `MenuItem`, `Badge`, `Sidebar` |
| Look | `Icon`, `IconAlias`, `Color`, `Colors`, `Font`, `ThemeColor`, `ThemeMode`, `Density`, `Width`, `ScreenSize`, `UserMenuPosition`, `SubNavigationPosition`, `NotificationsPosition`, `DatabaseNotificationsPosition` |
| Enums | `HasLabel`, `HasColor`, `HasIcon`, `HasDescription`, `HasOptions`, `EnumColumn` |
| Keys | `Key`, `KeyBinding` |
| Notifications | `Notification`, `NotificationAction`, `Status`, `Database`, `DatabaseNotificationStore`, `DatabaseNotificationPage`, `NotifiableKey` |
| Stores | `SavedViewStore`, `NewSavedView`, `SavedViewChanges`, `DiscussionStore`, `DiscussionChannel`, `DiscussionReason` |
| Tenancy | `Tenant`, `HasTenants`, `BillingProvider` |
| Extending | `Plugin`, `AssetModule`, `ModuleTarget`, `RenderHook`, `HookComponent`, `HookRegistration`, `Renderer`, `CustomElements`, `TS` |
| Column kinds | `ModelColumn`, `HasRelation`, `Text`, `Numeric`, `Boolean`, `DateTime`, `Time`, `TextList`, `TextMap`, `FilePath`, `FileNames`, `RichContent`, `Code`, `Searchable`, `TextInputValue`, `SliderValue`, `Ternary`, `IntoModelColumns` |

`TS`, `HookComponent` and `HookRegistration` need the `custom-components` feature.

The column kinds are the traits that decide which builders compile on which column. When the compiler rejects `Toggle::new(Product::name)`, it says "a boolean component can't show a column of type `String`", and its note lists the components that take a `bool`.

## The macros

`halogen` re-exports every macro of `halogen-macros`:

| Macro | Goes on |
|---|---|
| `halogen::columns!(Product)` | After a `#[model]` struct, once per model that a resource, filter or relation names |
| `#[halogen::resource(..)]` | The `impl` block of a resource. See [`#[halogen::resource]`](../resources/resource-attribute.md). |
| `#[halogen::page(..)]` | The `impl` block of a schema page or a record page |
| `#[halogen::cluster(..)]` | A cluster's unit struct |
| `#[halogen::relation_manager(..)]` | The `impl` block of a relation manager |
| `#[derive(halogen::Action)]` | An action's struct, which gives it its wire name |
| `#[derive(halogen::Input)]` | The input struct of an action, a filter's form, a dashboard's filters or a repeater's item |
| `#[derive(halogen::Row)]` | A row of a `TableSource` |
| `#[derive(halogen::Blocks)]` | The enum of a `Builder`'s blocks |
| `#[derive(HasLabel, HasColor, HasIcon, HasDescription, HasOptions)]` | An enum whose variants a select, a badge or a filter shows |
| `#[derive(halogen::i18n::Catalog)]` | An enum of the application's message keys |
| `#[halogen::database_notification(..)]`, `#[halogen::saved_view(..)]`, `#[halogen::activity_log(..)]`, `#[halogen::discussion(..)]`, `#[halogen::collaboration_draft(..)]` | The model that `halogen:install` writes for each store |
| `#[derive(HasAppAuthentication, HasAppAuthenticationRecovery, HasEmailAuthentication, HasPasskeys)]` | The user model, for multi-factor authentication |

## Reading docs.rs

- **Start from the type you hold.** A builder's page lists its methods. `TextInput`'s are on [`halogen::form::TextInput`](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html), where shared field options appear alongside the input-specific methods.
- **Methods that compile only on some columns** carry a bound on the column's value, such as `C::Value: Boolean` on `Toggle::new`, or sit in an `impl` block of their own, such as `TextInput<M, V, Masked>`. The bound names the column kind that takes the method.
- **Feature gates** control which items the build includes. docs.rs builds `halogen` with its default features and the PostgreSQL driver, so `SearchMode::Engine`, behind `search`, isn't listed there. [Cargo features](cargo-features.md) lists every gate.
- **Examples in these docs** show the builder in a resource or page. Use its docs.rs method list to check the exact argument and return types.

Run `cargo doc --open -p halogen` to read the version in your `Cargo.lock` offline.

## See also

- Reference: [Cargo features](cargo-features.md)
- Reference: [Schema](schema.md)
- Concept: [What the compiler and the boot check catch](../core-concepts/type-safety.md)
- Reference: [`halogen::testing`](../testing/reference.md)
