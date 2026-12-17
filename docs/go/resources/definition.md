---
title: Resource definition
description: Look up a Go resource's setters, its hook functions, its URL helpers and the compile and boot errors that each one can raise.
type: reference
related:
  - resources/create-a-resource
  - resources/authorization
  - resources/scoping
  - resources/labels-and-urls
  - testing/resources
prerequisites:
  - resources
filament: Resource
---

`panels.NewResource[M]()` declares a [resource](index.md) over the model `M`, and returns a `*halogen.Resource[M, U]` for the user type that `halogen.For[U]()` names. Each setter returns the resource. The compiler checks the type of every function that a setter takes, and the panel's boot checks the rest.

## Usage

`Orders` finds orders by number or customer name. It versions each edit with `LockVersion` and puts orders first in Sales. The form edits the number and the customer, and the list sorts and searches by number.

::include[../../../go/examples/shop/docs/resources/definition/admin/orders.go#resources/definition/1]{meta='title="admin/orders.go"'}

`Panel.Resources(Orders())` registers it. `Register` binds the form, table and infolist over a probe of the model when the application boots, and returns every problem that it finds, joined.

**Binds to** a Laravel for Go model, a struct whose `ID` field holds its key, or a record store's row.

**Checked at boot:** each pointer is a field of the probe that the function receives. Each component fits its column, and the policy has every ability that the pages need. A pointer into another value gives:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its form: the form's component 1: a field of type string isn't a column of Order: pass a pointer to one of its columns' fields, such as &p.Name
```

## Settings [#arguments]

| Subject | Setters | Default |
|---|---|---|
| [Source](#record-source) | `panels.NewResource[M]`, `halogen.NewStoreResource` | Choose one |
| [Access](#policy-and-user) | `Policy`, the user type of `halogen.For[U]` | Policy required |
| [Names](#names) | `Slug`, `ModelLabel`, `PluralModelLabel`, `NavigationLabel` | Derived from the model or row |
| [Navigation](#navigation) | `NavigationIcon`, `NavigationActiveIcon`, `NavigationGroup`, `NavigationParentItem`, `NavigationSort`, `WithoutNavigation` | Shown, in registration order |
| [Pages](#page-shape) | `Simple`, `MaxContentWidth`, `WithoutStickyFormActions`, `WithoutCreatePage`, `WithoutEditPage`, `WithoutViewPage` | Full pages, the panel's width, sticky actions |
| [Identity](#record-identity) | `RecordTitleAttribute`, `RecordTitleFunc`, `Version`, `WithoutVersionCheck` | Route key, and `updated_at` or a hash |
| [Registrations](#registrations) | `Clone` | One registration |
| [Writes](#write-behaviour) | `WithoutDatabaseTransactions`, `Autosave`, `FormWithExtra`, `SoftDeletes` | The panel's transactions, no autosave, no extra input, no trash |
| [Exposure](#data-exposure) | `WithoutProjection`, `WithoutActivityLog`, `Discussions` | The fields the pages show, the panel's log, no discussions |
| [Search](#search) | `GloballySearchableAttributes`, `GlobalSearchResultsLimit`, `GlobalSearchSort`, `SplitGlobalSearchTerms`, `WithoutSplitGlobalSearchTerms` | Off, ten results, order zero, the panel's term splitting |
| [Hierarchy](#hierarchy-and-tenancy) | `Cluster`, `ParentResource`, `TenantOwnershipRelationship`, `WithoutTenantScope`, `RequiresTenantSubscription`, `WithoutTenantSubscription` | No parent or cluster, subscription as the panel sets it |

A setter that takes nothing, such as `Simple`, turns its feature on, and one whose name starts with `Without` turns a default off.

### Record source

`panels.NewResource[M]()` reads `M`'s columns through Laravel for Go's `db.Fields`, and its relationships through their `model` tags. For data that no table holds, `halogen.NewStoreResource` takes a [record store](record-stores.md) and a pointer to the row's key, and returns a `*halogen.StoreResource[R, U]` with the same setters.

### Policy and user

`Policy` takes a `halogen.Policy[M, U]`, whose fields are the application's abilities. `ViewAny`, `Create`, `Update` and `Delete` are required, and `View` falls back to `Update`. The others decide the features that read them, such as `Restore` and `ForceDelete` for the trash and `Reorder` for a reorderable table. [Authorize users and records](authorization.md) has the rest. `U` is the type that `halogen.For[U]()` names: every function that a setter takes reads the same user, and a resource of another user type doesn't compile on the panel.

### Names

The naming rule splits the model's type name into words: `OrderItem` gives **order item**, **Order Items** and `order-items`, and `OAuthClient` gives `o-auth-clients`. `ModelLabel`, `PluralModelLabel` and `NavigationLabel` take `i18n.Words`, plain words or a [catalog's label](../panels/languages.md#label-your-own-fields-from-a-catalog). Each label that you leave out comes from the type name.

`Slug` takes any string. The boot checks every slug, derived or set, for kebab case, and refuses two resources with one slug.

### Navigation

`NavigationIcon` and `NavigationActiveIcon` take a `schema.Icon`, such as `schema.IconShoppingCart`. The active icon is the resting one unless set. `NavigationGroup` takes the group's label, and `NavigationParentItem` another resource that the panel registers. Lower sorts come first, and items without one follow in registration order. `WithoutNavigation` hides the item and keeps the routes. [Set labels, URLs and navigation](labels-and-urls.md) has the details.

### Page shape

[`Simple`](simple-resources.md) creates and edits records in modals of the list, which have no page header, in place of the [Create](create-page.md) and [Edit](edit-page.md) pages. The [View](view-page.md) page shows unless `WithoutViewPage` leaves it out. The policy's `View` authorizes it, or `Update` without one. `WithoutCreatePage` and `WithoutEditPage` leave out the others. `MaxContentWidth` takes a `schema.Width` for the pages. `WithoutStickyFormActions` leaves the form's buttons at the end of the create and edit pages, out of the bar at the bottom of the window.

### Record identity

`RecordTitleAttribute` returns a pointer to the column that names each record in titles and messages, and on its card. [`RecordTitleFunc`](labels-and-urls.md#name-individual-records) composes the title it shows. The model's `RouteKeyName` method names the column in its URLs, as Laravel for Go's `model.RouteKey` reads it. `Version` takes an integer counter that guards [concurrent edits](stale-saves.md), and can't be combined with `WithoutVersionCheck`.

### Registrations

`Clone` returns a copy of the resource, which the panel [registers beside it](labels-and-urls.md#register-a-configured-resource) as another view of the same records. The setters after `Clone` change the copy alone, such as its slug, its labels and its `QueryFunc`. Global search shows each record once, under the registration that comes first.

### Write behaviour

`WithoutDatabaseTransactions` runs the resource's writes outside the transaction that the panel's `DatabaseTransactions` wraps them in. A write that needs one still runs in one: a save that sends its record's version, a create or a save that links records through a belongs-to-many field, and a save of a form that `FormLockedFunc` locks. `Autosave` takes the pause after which the edit page saves its form, such as `5 * time.Second`, under the checks and hooks of a save by hand. `FormWithExtra` adds fields that no column stores, which the hooks read with [`form.Extra[I](ctx)`](../forms/extra-inputs.md). [`SoftDeletes`](soft-deletes.md) returns a pointer to the nullable `DeletedAt` field, and needs `Restore` and `ForceDelete` in the policy.

### Data exposure

`WithoutProjection` sends whole records to the pages, so read [data exposure](../concepts/security.md) before you set it. `WithoutActivityLog` leaves the resource out of the [activity log](activity-log.md) and its timeline. `Discussions` gives each record a discussion on its View and edit pages, which the panel's `Discussions` store keeps.

### Search

`GloballySearchableAttributes` returns pointers to the columns that [global search](global-search.md) matches, and `halogen.GlobalSearchRelationship` reaches a related model's column. Every other search setter needs it first, and `GlobalSearchResultsLimit` needs a limit above zero.

### Hierarchy and tenancy

`Cluster` adds a [cluster's](../panels/clusters.md) prefix and sub-navigation. [`ParentResource`](nested-resources.md) takes the parent resource and a pointer to the child's belongs-to relationship. A nested resource can't be simple, trash its records or join a cluster.

`TenantOwnershipRelationship` names what holds a record's tenant, and `WithoutTenantScope` shares the records between every tenant: a resource in a [panel with tenants](../tenancy/index.md) takes one of the two. `RequiresTenantSubscription` and `WithoutTenantSubscription` override the panel's [billing](../tenancy/billing.md) check.

## Hooks

A hook is a setter that takes a function, and an unset hook does nothing. `M` is the model and `U` the user. A hook that reads the request or does I/O takes `ctx context.Context` first, and reads the user with `auth.User[U](ctx)`.

`Table` is required, and `Form` gives the create and edit pages their fields. The panel resolves the pointers in what `Form`, `Table`, a lens's `Table`, `Infolist`, `Export` and `Import` return, and the field that `RulesFunc` names, over a probe of the model.

### Page content and access

| Setter | Takes |
|---|---|
| `Form` | `func(p *M) *form.Form`, for Create and Edit |
| `FormWithExtra` | `func(p *M, in *I) *form.Form`, with the extra input `I` |
| `Table` | `func(p *M) *table.Table`, for the list |
| `Infolist` | `func(p *M) *entries.Infolist`, for View |
| `Lenses` | `*halogen.Lens[M, U]` values, the resource's [other lists](lenses.md) |
| `QueryFunc` | `func(query *model.Builder[M], user *U) *model.Builder[M]`, the scope |
| `RulesFunc` | A field, and `func(ctx, record *M) ([]validation.Rule, error)` |
| `FormLockedFunc` | `func(ctx, record *M) (string, error)`, with the refusal's reason |
| `RelationManagers` | `halogen.RelationManagerItem` values |
| `RecordSubNavigation` | `*halogen.SubNavigation[M, U]` |
| `HeaderWidgets`, `FooterWidgets` | `halogen.WidgetItem` values |
| `NavigationBadgeFunc` | `func(ctx, user *U) (*schema.NavigationBadge, error)` |
| `ParentNavigationBadgeFunc` | `func(ctx, user *U, parent *P) (*schema.NavigationBadge, error)`, for a nested resource |
| `RecordTitleFunc` | `func(ctx context.Context, record *M) string` |
| `PageHeadingFunc` | `func(ctx, halogen.RecordLessPage, *U) (schema.PageHeading, error)` |
| `RecordHeadingFunc` | `func(ctx, schema.Operation, *U, record *M) (schema.PageHeading, error)` |

`QueryFunc` receives a nil user for a guest of a resource that `GuestViewAny` opens. `PageHeadingFunc` words the list and the create page, and `RecordHeadingFunc` the edit and View pages with their record.

### Writes and feedback

| Setters | Function's arguments after `ctx` | Returns |
|---|---|---|
| `BeforeCreate` | None | `error` |
| `AfterCreate` | Created record | `error` |
| `BeforeSave`, `AfterSave` | Record | `error` |
| `BeforeDelete`, `AfterDelete` | Record | `error` |
| `BeforeReorder`, `AfterReorder` | Records in their order | `error` |
| `MutateBeforeCreate` | `*form.FormData[M]` | `error` |
| `MutateBeforeSave`, `MutateBeforeFill` | `*form.FormData[M]`, record | `error` |
| `CreateRecordFunc` | Validated record | `(*M, error)` |
| `SaveRecordFunc` | Stored record, `db.Values` | `error` |
| `DeleteRecordFunc` | Record | `error` |
| `CreatedNotificationFunc`, `SavedNotificationFunc` | Saved record | `(*halogen.Notification, error)` |
| `CreatePageRedirectFunc`, `EditPageRedirectFunc` | Saved record, with no `ctx` | `halogen.RedirectPage` |

An error from a [hook](lifecycle-hooks.md) or a [replaced write](replacing-writes.md) stops the write at its stage. Under the panel's `DatabaseTransactions`, an after hook's error rolls the write back too.

### Action placement

Each setter takes the place's `action.Item` values, and a list that you set replaces its [default actions](../actions/placing-actions.md).

| Setter | Default |
|---|---|
| `RecordActions` | A menu of Edit and Delete |
| `ToolbarActions` | Bulk Delete |
| `IndexHeaderActions` | Import and Export, when the resource has them and the toolbar doesn't |
| `CreateHeaderActions` | None |
| `EditHeaderActions` | View and Delete |
| `ViewHeaderActions` | Edit |
| `Export` | Off: a function that returns an `*export.Exporter` turns it on |
| `Import` | Off: a function that returns an `*imports.Importer` turns it on |

### Search results and client access

| Setter | Takes |
|---|---|
| `ModifyGlobalSearchQueryFunc` | `func(*model.Builder[M], string) *model.Builder[M]`, over the scoped query |
| `GlobalSearchResultTitleFunc` | `func(context.Context, *M) string` |
| `GlobalSearchResultDetailsFunc` | `func(ctx, *M) []halogen.GlobalSearchDetail` |
| `GlobalSearchResultURLFunc` | `func(*M) string` |
| `GlobalSearchResultActionsFunc` | `func(ctx, *M) ([]halogen.GlobalSearchAction, error)` |
| `AI` | `func(p *M) *ai.Access`, what AI clients reach |
| `API` | `func(p *M) *api.Access`, what scripts reach |

Without `AI`, the AI clients of a panel with an [MCP server](../integrations/mcp-server.md) read the resource's records and change none. Without `API`, the [HTTP API](../integrations/http-api.md) opens nothing. An action that an access opens must be one that the resource runs, such as `MarkAsShipped` among Shop's record actions:

::include[../../../go/examples/shop/docs/resources/definition/clients/orders.go#resources/definition/3]{meta='title="admin/orders.go"'}

Both clients read orders without their notes, and only AI clients may ship one. [Give clients scoped access](../integrations/access.md) covers the tokens that reach them.

## Resource values and helpers [#identity-and-generated-helpers]

`Panel.Resources` takes `halogen.PanelResource[U]` values, which only `NewResource` and `NewStoreResource` return, so a resource over another user type doesn't compile. A store resource's pages are those that its store implements: `StoreFinder`, `StoreCreator`, `StoreUpdater`, `StoreDeleter` and `StoreVersioner`. The boot refuses a page that the store can't serve.

The resource gives [typed links](linking.md): `IndexURL`, `CreateURL` with values to fill, `EditURL` and `ViewURL` in the request's panel, `IndexURLIn` and the others for another panel, `ActionURL[A]` for an action's modal and `RunURL[A]` for a notification that runs one. `Under` places a nested resource's URLs under a parent record. `ScopedQuery(ctx)` starts an application's own query from the records that the user reaches, and `Labels` returns the slug and the labels.

## Compile and boot errors [#compile-errors]

### A hook of another type [#hooks-on-an-inherent-impl]

```text
cannot use (func(ctx context.Context, customer *models.Customer) error literal) (value of type func(ctx context.Context, customer *models.Customer) error) as func(ctx context.Context, record *models.Order) error value in argument to panels.NewResource[models.Order]().AfterSave
```

Write the function over the resource's model, as `func(ctx context.Context, order *models.Order) error`.

### Misspelt hook

```text
panels.NewResource[models.Order]().BeforeSaving undefined (type *halogen.Resource[models.Order, models.User] has no field or method BeforeSaving)
```

Use the setter's name, `BeforeSave`, or keep your own function apart from the chain.

### Missing policy or table [#missing-source]

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its policy leaves out ViewAny, Create, Update and Delete: set each to the application's ability, such as Delete: policies.DeletePost, or to an ability that returns nil to allow every user whom the panel lets in
```

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: it has no table: give it one with Table
```

Give the resource its `Policy` and its `Table`.

### Model without a key [#invalid-model-type]

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's drafts resource: model: a model's key is its ID field, but main.Draft has no ID field
```

Give the model an `ID` field of its key's type, or pass the model that you meant.

### Unknown icon [#untyped-icon]

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource names the icon "cart", which isn't one of Lucide 1.89.0's: use a name that lucide.dev lists, or register a custom icon and name it with schema.CustomIcon
```

`NavigationIcon("cart")` compiles, since `"cart"` is an untyped constant, so the boot checks every icon against Lucide's names. Pass a constant of `schema.Icon`, such as `schema.IconShoppingCart`.

### Parent field without a relationship [#missing-parent-relationship]

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's order-items resource: its ParentResource: OrderItem.Order isn't a relationship: tag it model:"belongs_to" or another relationship's kind
```

Point `ParentResource` at the child's belongs-to field, tagged `model:"belongs_to"`. A relationship of another kind names it and its kind.

### Nested trash

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's order-items resource: a nested resource cannot use SoftDeletes
```

Remove `SoftDeletes`, or make the resource top-level to keep its records recoverable.

### Nested modal mode

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's order-items resource: a nested resource cannot be simple
```

Remove `Simple`, which keeps the child's own pages.

### Nested resource in a cluster [#nested-configuration]

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's order-items resource is nested under a parent's records and joins the cluster "Sales": its pages live under its parent record, so let its parent join the cluster instead
```

Put the parent in the cluster, and the child follows it.

### Page header in modals

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's categories resource: a simple resource creates and edits its records in its list's modals, which have no header, so it has no EditHeaderActions: remove it, or Simple to give the records their own pages
```

Put the actions on the rows to keep the modals, or remove `Simple` for full pages. `CreateHeaderActions` fails the same way.

### Two headings

`PageHeadingFunc` words the list and the create page, and `RecordHeadingFunc` the edit and View pages, so a resource may set both and the boot has nothing to refuse. Each page reads the one that covers it.

### Conflicting version settings

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its Version names the column that versions the records, which WithoutVersionCheck doesn't check: remove one of them
```

Keep `Version` to check a counter, or remove it to opt out.

### Conflicting tenant settings

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: it both names what holds its tenant and shares its records across tenants: keep TenantOwnershipRelationship or WithoutTenantScope
```

Records that a tenant owns keep `TenantOwnershipRelationship`. Shared records keep `WithoutTenantScope`.

### Foreign model column

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its record title attribute: a field of type string isn't a column of Order: pass a pointer to one of its columns' fields, such as &p.Name
```

Return a pointer into the function's own argument, such as `&o.Number`.

## Testing

`halogentest.AssertPanelBoots` runs these boot checks in a test, without a request. Then start with [smoke tests](../testing/smoke-tests.md), which cover the pages and writes the resource offers, and assert what each role may do, that keys out of scope are refused and that a stale version is caught.

## See also

- How-to: [Define and register a resource](create-a-resource.md)
- How-to: [Set labels, URLs and navigation](labels-and-urls.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
