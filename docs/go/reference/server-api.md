---
title: Server API and package map
description: Find the Go packages, builders and resource types behind a panel, then inspect their signatures in your application.
type: reference
related:
  - reference/optional-features
  - getting-started/installation
  - concepts/type-safety
  - test-and-deploy
prerequisites:
  - concepts/schema-and-renderers
---

Find the package by the declaration you want to change: a resource's access rule is in the root package, a price input in `form` and a sortable price column in `table`. [The schema and the renderer](../concepts/schema-and-renderers.md) explain how a declaration reaches the browser.

## The Go module [#the-crates]

The module is `halogenhq.dev/halogen`, and its root package is `halogen`. Each other package's import path is the module path followed by its directory. One module version gives the application its builders, schema types, commands and renderer package together.

| Package | What it holds |
|---|---|
| `halogen` | The panel, resources, [relation managers](../../resources/relation-managers.md), pages and their registration with Laravel |
| `react` | The React renderer and its embedded bundle. `Renderer(react.New())` on the panel chooses it, and the panel registers it. |
| `schema` | The wire's types: the schema, shared props, page props, enums such as `Operation`, `Status`, `IconAlias` and `FileVisibility`, and `Nullable[T]` for a value that tells absence from `null` |
| `console` | Halogen's [commands](commands.md), which `console.New[U]()` registers as a package |

## Server modules [#modules-of-halogen]

Each path below is relative to the module. Application code imports these packages, and never the module's `internal` ones. A package links only what it imports, so an application that writes and reads no workbook leaves out `export/xlsx`, `imports/xlsx` and their library.

| Package | What to look up |
|---|---|
| `accounts` | [Account flows](../../users-and-access/index.md): login, registration, password reset, email verification and change, impersonation, social login and second factors |
| `action` | [Record, bulk, page and form actions](../../actions/index.md), definitions, built-ins, results, the resource abilities that a panel-wide action checks, and `Changed` with `NewChange`, which report what a run on one record changed beyond its form |
| `activitylog` | `New`, which keeps the [activity log](../../resources/activity-log.md) in a table: it writes the entries and reads them for the timelines and the Activity page |
| `ai` | What each resource [opens to AI](../../integrations/resource-access.md), through `ai.NewAccess` or `ai.NewReadAccess`, [scopes, grants and personal access tokens](../../integrations/access.md), and the [OAuth server](../../integrations/oauth.md), through which AI clients and scripts act as a user |
| `api` | [The panel's HTTP API](../../integrations/http-api.md), which `api.New` configures, and what each resource opens to it through `api.NewAccess` or `api.NewReadAccess` |
| `assistant` | [The in-panel assistant](../../integrations/assistant.md), which `assistant.New` configures, its [providers](../../integrations/assistant.md), and `NewConversations` and `NewScreens`, which keep its conversations and [saved screens](../../integrations/screens.md) in tables |
| `collaboration` | `New`, which keeps the drafts of the collaborative rich editors in a table, with its `Document` and `Draft` types |
| `databasenotifications` | `New`, which keeps the notifications of the [notification drawer](../../panels/notifications.md) in a table |
| `discussions` | `New`, which keeps the messages of the record and page discussions in a table and finds their recipients, with `ContextRef`, `Message` and `StoredMessage`, and `NewChannel`, the notification channel that delivers their mentions and replies |
| `entries` | [Infolists](../../infolists/index.md) and their read-only entries |
| `export`, `export/xlsx` | [Export](../../resources/exports.md) columns, the CSV format and the Excel workbook |
| `form` | [Fields](../../forms/index.md), layouts, expressions, validation rules, [`Secret`](../../forms/text-input.md#secret) and `FormData`, the record and input that the write hooks receive |
| `halogentest` | [Feature test helpers](../../test-and-deploy/index.md): the assertions of a list that `ReadList` returns, contract checks, event assertions, `AssertResourceBoots`, `ResourceSchema`, `AssertStoreConforms`, `AssertIconSetConforms` and the clients of the [MCP server](../../test-and-deploy/test-extensions.md#mcp) and the [HTTP API](../../test-and-deploy/test-extensions.md#http-api) |
| `halogentest/conformance` | The runners of the [HTTP cases](https://pkg.go.dev/halogenhq.dev/halogen/halogentest/conformance) and the other suites that test Halogen itself |
| `i18n` | [Catalogs and labels](../../panels/languages.md), `Words`, which a setter of shown words takes, and the request's locale and [time zone](../../panels/languages.md#time-zones) |
| `imports`, `imports/xlsx` | [Import](../../resources/exports.md) columns, mapping and validation, `IsRun`, which tells an import's workflow run, and `WorkbookReader`, which `Panel.WorkbookImports` takes and `imports/xlsx` implements |
| `mcp` | [The panel's MCP server](../../integrations/mcp-server.md), which `mcp.New` configures |
| `navigation` | Groups, items, the navigation builder and [menu items](../../panels/navigation.md#user-menu) |
| `richcontent` | [Rich-text](../../forms/rich-editor.md) blocks, mentions, merge tags, extensions and rendering |
| `savedviews` | `New`, which keeps the users' saved views of the lists in a table |
| `table` | [Columns, filters and list controls](../../tables/index.md) |
| `tenancy` | [Store membership](../../users-and-access/tenancy.md#set-up), `Key`, `URL` and `BillingProvider[T]` |
| `widgets` | [Stats and charts](../../widgets/index.md), the widget context and the resource pages a widget shows on |

## The root package [#the-crate-root]

`halogen.NewPanel` builds a Laravel package, which registers the panel's own routes and checks its resources and pages together as it registers. Every entry point below is in `halogenhq.dev/halogen`.

| Area | Entry points |
|---|---|
| Panel and appearance | `NewPanel`, `Panel`, `Renderer`, `NewColors`, `NewFont`, `NewTheme`, `NewThemeColor`, `NewSidebar`, `NewFormDefaults`, `NewIconSet`, `IconSet` |
| Constructors for the panel's users | `For`, whose `Typed` value has `NewResource`, `NewLens`, `NewRelationManager`, `NewHasOneRelationManager`, `NewRecordPage`, `NewSubNavigation`, `NewDashboard`, `NewRenderHook`, `CurrentPanel`, and `Panel`, which finds a panel by its ID |
| Models, policies and relations | `Resource`, `Policy`, `PolicyAbility`, `PanelAbility`, `RelationManager`, and `NewRelationGroup`, a tab that groups relation managers |
| The panel's resources | `PanelResource`, which `Panel.Resources`, `Panel.ResourcesFunc`, `RenderHook.Resources` and `NavigationParentItem` take, and `ResourceAdditions` with `NewPanelColumn` and `NewPanelFilter`, which `ResourcesFunc` adds to each resource |
| [Records for one user](#records-for-one-user) | `Panel.Records`, which opens `UserRecords`, with its queries, inputs and results and `StaleRecordError` |
| Pages | `NewPage`, `PageStore`, which [`Page.Store`](../../panels/pages.md#read-and-save-through-a-store) takes, `RecordPage`, `NewCustomPage`, `PageHandler`, `PanelPage`, `Dashboard`, `NewCluster`, `Placement`, `PageURL` |
| External records | `TableSource`, `NewSourceTable`, `NewStoreResource`, `StoreResource`, `StoreFinder`, `StoreCreator`, `StoreUpdater`, `StoreDeleter`, `StoreExister`, `StoreVersioner`, `Stored` |
| Global search | `GlobalSearchProvider`, which [`Panel.GlobalSearchProviders`](../../resources/global-search.md) takes, and the `GlobalSearchGroup` and `GlobalSearchResult` that it answers |
| Messages and live updates | `NewNotification`, `NewNotificationAction`, and the [write and broadcast events](events.md), whose `FieldChange` and `ActionChange` give what a write changed |
| Stores of optional features | `ActivityLogStore`, `DiscussionStore`, `CollaborationDraftStore`, `DatabaseNotificationStore`, `SavedViewStore`, `ConversationStore`, `ScreenStore` |
| AI and script access | `MCPServer`, `AIAccess`, `APIServer`, `APIAccess` and `AssistantSettings`, which the constructors of `mcp`, `ai`, `api` and `assistant` return, for `Panel.MCP`, `Resource.AI`, `Panel.API`, `Resource.API` and `Panel.Assistant` |
| Extensions | `Plugin`, `PluginBooter`, `PluginInstaller`, `PluginSettings`, `PluginOf`, `RenderHook`, `HookPage`, `NewAssetModule`, `NewEmbeddedAssetModule`, `CustomElements`, `RendererID` |
| Requests | `IsSessionReadOnly`, `UserNameOf`, `OriginOf` |
| Browser protections | `Directive` and its constants, such as `DirectiveImgSrc`, which [`Panel.ContentSecurityPolicy`](../../test-and-deploy/security.md#csp) takes |

`PanelResource[U]` is what a panel of users `U` lists. `NewResource` and `NewStoreResource` are the only ways to make one, and the method that carries `U` is unexported, so `Resources` refuses a resource of another user type at compile time. A `PanelResource` offers `Labels`, its slug and [labels](../../resources/labels-and-urls.md), which a plugin or a `ResourcesFunc` picks a resource out by.

`ResourcesFunc` hands its function each resource and its `ResourceAdditions`, on which a plugin adds actions, `PanelColumn`s and `PanelFilter`s to every list. A [`PanelFilter`](../../resources/pages.md#extend-several-lists) keeps the records whose keys a query of the plugin's own tables selects.

A `Resource` keeps its builder methods, its URL helpers (`IndexURL`, `CreateURL`, `EditURL`, `ViewURL`, their `In` forms, `ActionURL` and `RunURL`), `ScopedQuery`, `Under` and `Clone`. The panel reads everything else of it, such as its lists, finds, writes and policy checks, through methods of its own. A test reaches a resource's boot and schema through `halogentest.AssertResourceBoots` and `halogentest.ResourceSchema`.

A table source lists rows, and a [record store](../../resources/record-stores.md) implements one interface per operation it offers. `StoreUpdater`, for one, receives the key, the version, the validated form data and the user, and returns a `Stored` that tells a save from a stale edit. `NewStoreResource` returns a `StoreResource`, whose setters are the ones a store serves: a query scope, soft deletes, global search, relation managers, exports, imports, tenant ownership and the other features that read a model's table aren't among them.

`NewIconSet` returns the `IconSet` of a module's drawings of custom icons, with the icon that it gives each `schema.IconAlias`, which `Panel.IconSet` adds. See [Icon sets](../../panels/branding.md#icon-sets).

#### Records for one user

`panels.Panel(ctx, "admin")` finds the panel for code outside its requests, such as a webhook's handler, a command or a job. Call `Panel.Records` with the acting user and a resource path relative to the panel. Use `"orders"` for the order resource. If you register items as a nested resource, include the parent key, as in `"orders/10263/items"`.

The returned `UserRecords` applies the resource's [scope](../../users-and-access/authorization.md#scoping) and [policies](../../users-and-access/authorization.md). A tenant-owned resource has no records outside an active tenant, which `Panel.InTenant` enters.

Shop's courier webhook receives an order number. It runs the shipping action as the staff member who handed over the parcel, so the action checks that member's permission.

::include[../../../go/examples/shop/docs/reference/server-api/couriers/ship.go#reference/server-api/1]{meta='title="couriers/ship.go"'}

Each call takes the context first and returns an error last. The result types below are in the root package.

| Call | Successful result |
|---|---|
| `Schema(ctx)` | `ExposedSchema` describes fields, filters, sorts, actions and the accepted create and update input. |
| `List(ctx, query)` | `RecordList` contains up to 50 rows. To continue, set `Cursor` on a `ListQuery` to the returned `Next` within an hour. |
| `Read(ctx, key)` | `RecordValues` contains the key, title, visible attributes, version and related records. |
| `Create(ctx, values)` | `WrittenRecord` gives the saved key and title. |
| `Update(ctx, key, version, values)` | `WrittenRecord` identifies the saved record. Omitted fields keep their values. |
| `Delete(ctx, key, version)` | A nil error after the resource's Delete action succeeds |
| `Run(ctx, name, target, input)` | `RunResult` for an action on the record of `RunTarget.Key`, on the records of `RunTarget.Selection`, or on no record for the zero `RunTarget` |

#### Validation without a write

Use form field names as the keys of the input map. Read `CreateRequires` on the schema first. A required upload, for example, needs the panel's form.

| Call | What it checks without performing the operation |
|---|---|
| `CheckCreate(ctx, values)` | Create permission, form rules and related records |
| `CheckUpdate(ctx, key, version, values)` | Update permission, the form lock, rules and related records |
| `CheckDelete(ctx, key, version)` | Whether the Delete action can proceed |
| `CheckRun(ctx, name, target, input)` | The action, target and modal input. Returns the `ExposedAction` on success. |

**A successful update check can still lead to a stale save.** Only `Update` compares the submitted version with the stored version. Pass the version from `Read` to catch a concurrent edit. The zero `schema.RecordVersion` skips the comparison.

#### Errors in a handler

Return the error from a handler, which answers it as below, or match it with `errors.AsType` and `web.StatusOf`.

| Error | HTTP response |
|---|---|
| A `web` error with status 404 | `404` for an unavailable operation, missing record or record outside the user's scope |
| `*auth.Denial` | `403` with the policy's message when supplied |
| `*web.InputError` | `422` with field errors for a JSON request |
| `*halogen.StaleRecordError` | `409` for a version conflict. `Version` and `Values` carry what the record holds. |
| A `web` error with status 409 | `409` with the reason the form, hook or action refused the operation |
| Any other | The error's own status, or `500` |

## The stores

The store of each optional feature is an interface of the root package, which the panel's setter of the feature takes:

| Interface | Panel setter | Implemented over a table by |
|---|---|---|
| `ActivityLogStore` | `ActivityLog` | `activitylog.New[models.User]("activity_log")` |
| `DiscussionStore` | `Discussions` | `discussions.New[models.User]("halogen_discussion_messages")` |
| `CollaborationDraftStore` | `CollaborationDrafts` | `collaboration.New("halogen_collaboration_drafts")` |
| `DatabaseNotificationStore` | `DatabaseNotifications` | `databasenotifications.New("notifications")` |
| `SavedViewStore` | `SavedViews` | `savedviews.New("saved_views")` |
| `ConversationStore` | `Conversations` | `assistant.NewConversations("halogen_conversations")` |
| `ScreenStore` | `Screens` | `assistant.NewScreens("halogen_screens")` |

`halogen:install` writes each of these values with its table's migration, and an application may pass its own implementation. A `DiscussionStore` of the application's own registers `discussions.NewChannel()` once, in its package or in `laravel.Options.NotificationChannels`, which lets the queue deliver the messages' notifications. A nil store leaves its feature off.

The AI credentials are concrete types of `ai`: `Panel.AccessTokens` takes `ai.NewAccessTokens("halogen_access_tokens")`, and `Panel.OAuth` takes `ai.NewOAuthServer("halogen_oauth")`.

## Declarations and builders [#the-macros]

`halogen.For[models.User]()` returns the constructors of what a panel shows its users, which the panel's package keeps as [`panels`](../getting-started/installation.md#define-panel-entry), so `panels.NewResource[models.Product]()` takes the model's type alone. In the form's callback, `form.NewTextInput(&p.Name)` takes a pointer to a field of the product that the builder hands it, so the compiler checks the field's type. At registration the panel resolves each pointer to its column and reports every invalid declaration together.

A page declares its data as a struct, an action implements the methods its constructor asks for, and a catalog declares its keys with `i18n.NewCatalog`. A setter of shown words has a type parameter `T i18n.Words`, so it takes a string or a catalog's `i18n.Label`. A store is registered on the panel that uses it, and [optional capabilities](optional-features.md) lists what the application registers.

## Reading the installed API [#reading-docsrs]

`go doc`, run in your application's module, shows the signatures of the versions its dependencies select. Name a package first, then a type or a method in it.

```shell
go doc halogenhq.dev/halogen
go doc halogenhq.dev/halogen.Panel.Tenant
go doc halogenhq.dev/halogen.StoreResource
```

## See also

- **How-to** [Install Halogen](../getting-started/installation.md)
- **Explanation** [Types, boot checks and request checks](../concepts/type-safety.md)
- **Reference** [Console commands](commands.md)
- **Testing** [Test resource pages and writes](../../test-and-deploy/test-resources.md)
