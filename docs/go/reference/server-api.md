---
title: Server API and package map
description: Find the Go packages, builders and capability interfaces behind a panel, then inspect their signatures in your application.
type: reference
related:
  - reference/optional-features
  - getting-started/installation
  - concepts/type-safety
  - testing
prerequisites:
  - concepts/schema-and-renderers
---

Start with the declaration you want to change. A resource's access rule belongs to the root package, a price input to `form` and a sortable price column to `table`. The [schema and renderer](../concepts/schema-and-renderers.md) explain how the declarations reach the browser.

## The Go module [#the-crates]

The module path is `halogenhq.dev/halogen`. Its root package is `halogen`. Import subpackages by appending their names to that path. The application selects one module version for the builders, schema types and renderer package.

| Package | Responsibility |
|---|---|
| `halogen` | Panel registration, resource operations, pages and integration with Laravel |
| `react` | The renderer package and its embedded assets. List `react.New()` with the application packages and choose it with `Renderer` on the panel. |
| `schema` | The versioned document types, shared props, page props, enums such as `Operation`, `Status` and `IconAlias`, and `Nullable[T]` for values that distinguish absence from null |
| `console` | Application commands grouped by `console.Commands` |

## Server modules [#modules-of-halogen]

The paths below start at the module root. Use the public packages for application code.

| Package | What to look up |
|---|---|
| `action` | [Record, bulk, page and form actions](../actions/index.md), definitions, built-ins, results and the resource abilities that a panel-wide action checks |
| `activitylog` | The database log and its entries |
| `auth` | [Account flows](../users-and-access/index.md), registration, address verification, social login, impersonation and second factors |
| `collaboration` | `New` creates the draft store used by collaborative rich editors, over its `Document` and `Draft` types |
| `databasenotifications` | `New` creates the storage for the [notification drawer](../notifications/index.md) |
| `discussions` | `New` creates the message storage and recipient lookup for record and page discussions, with `ContextRef`, `NewMessage` and `StoredMessage`, and `NewChannel` returns the notification channel that delivers their mentions and replies |
| `doctor` | The report returned by a panel checkup |
| `entries` | [Infolists](../infolists/index.md) and their read-only entries |
| `export`, `export/xlsx` | Export columns, CSV and workbook output |
| `form` | [Fields](../forms/index.md), layouts, expressions, validation rules, `FileVisibility` and `FormData`, the record and input that the write hooks receive |
| `halogentest` | [Feature test helpers](../testing/index.md), contract checks, event assertions and `AssertStoreConforms` |
| `i18n` | Catalogs, labels, the request's locale and [time zone](../panels/time-zones.md) |
| `imports` | Column mapping and validation for imported records |
| `navigation` | Groups, links, the navigation builder and [menu items](../panels/user-menu.md) |
| `richcontent` | Rich-text blocks, mentions, merge tags and rendering |
| `savedviews` | `New` creates the storage of saved list settings and the changes to them |
| `table` | [Columns, filters and list controls](../tables/index.md) |
| `tenancy` | [Store membership](../tenancy/set-up.md), `Key`, `URL` and `BillingProvider[T]` |
| `widgets` | [Stats and charts](../widgets/index.md), the widget context and the resource pages a widget shows on |

## The root package [#the-crate-root]

Use `halogen.NewPanel` to build a Laravel package. It registers its own routes and checks its resources and pages together. The following groups are all in `halogenhq.dev/halogen`.

| Area | Entry points |
|---|---|
| Panel and appearance | `Panel`, `Renderer`, `NewColors`, `NewFormDefaults`, `CurrentPanel` |
| Models and policies | `NewResource`, `Policy`, `NewRelationManager`, `NewHasOneRelationManager` |
| Resource capabilities | `AnyResource`, `ResourceIdentity`, `ResourceSchema`, `ResourceNavigation`, `ResourceReads`, `ResourceWrites`, `ResourceAuthorization`, `ResourceGlobalSearch`, `ResourceTenancy`, `ResourceDiscussions` |
| Pages | `NewPage`, `NewRecordPage`, `NewCustomPage`, `PageHandler`, `PanelPage`, `Dashboard`, `NewCluster` |
| External records | `TableSource`, `NewStoreResource`, `StoreFinder`, `StoreCreator`, `StoreUpdater`, `StoreDeleter`, `StoreVersioner`, `Stored` |
| Messages and live updates | `NewNotification`, `NewNotificationAction`, [write and broadcast events](events.md) |
| Stores of optional features | `DiscussionStore`, `CollaborationDraftStore`, `DatabaseNotificationStore`, `SavedViewStore` |
| Extensions | `Plugin`, `NewRenderHook`, `NewAssetModule`, `NewEmbeddedAssetModule`, `ContentSecurityPolicy` |

A table source lists rows. A record store implements the interfaces for the operations it offers. For example, `StoreUpdater` receives the key, version, validated form data and user. It returns a `Stored` result so the caller can distinguish a save from a stale edit.

Each store of an optional feature is an interface of the root package that the panel's setter takes: `Discussions`, `CollaborationDrafts`, `DatabaseNotifications` and `SavedViews`. The package of the same name implements it over a database table, as `savedviews.New("saved_views")` does, and an application can pass its own implementation instead. An application's own `DiscussionStore` registers `discussions.NewChannel()` once, in its package or in `laravel.Options.NotificationChannels`, so that the queue can deliver the messages' notifications. A nil store, such as a `*savedviews.Views` left unset, leaves its feature off.

## Declarations and builders [#the-macros]

Pass a model and user type to `halogen.NewResource[models.Product, models.User]()`. In the form callback, `form.NewTextInput(&p.Name)` takes a pointer into the product supplied by the builder. The compiler checks the field type. Registration resolves the pointer to a column and reports invalid declarations together.

A page uses a data struct, an action implements the methods its constructor requires, and a catalog declares its keys with `i18n.NewCatalog`. Register storage implementations on the panel that uses them. See [optional capabilities](optional-features.md) for the application registrations.

## Reading the installed API [#reading-docsrs]

Run `go doc` in your application module to see the signatures selected by its dependencies. Start with a package, then name a type or a method.

```shell
go doc halogenhq.dev/halogen
go doc halogenhq.dev/halogen.Panel.Tenant
go doc halogenhq.dev/halogen.StoreUpdater
```

## See also

- How-to: [Install Halogen](../getting-started/installation.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
