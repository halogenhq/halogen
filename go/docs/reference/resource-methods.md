# Resource Methods

Look up every option of a resource and the page that explains it.

## Introduction

A resource gives your team pages to manage one kind of record. This one lists the orders of a store and lets people find, create and edit them:

```go title="admin/orders.go" preview="An Orders list that spans the whole width of the page, with a search field and a sortable Number column."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders is the customers' orders, which the team ships from the list.
func Orders() *Resource[models.Order] {
	return panels.NewResource[models.Order]().
		Policy(Policy[models.Order]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Version(func(o *models.Order) *int64 { return &o.LockVersion }).
		NavigationIcon(schema.IconShoppingCart).
		NavigationGroup("Sales").
		NavigationSort(1).
		MaxContentWidth(schema.WidthFull).
		GloballySearchableAttributes(func(o *models.Order) []any {
			return []any{
				&o.Number,
				&o.Customer.Name,
			}
		}).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewTextInput(&o.Number).
					Prefix("#").
					Required().
					MaxLength(20).
					Unique(),
				form.NewSelect(&o.CustomerID).
					Relationship(&o.Customer, &o.Customer.Name).
					Searchable().
					Required(),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Sortable().Searchable())
		})
}

```

This page lists every option you may add. The first column of each table leads to the page that explains the option, with an example.

Each option is a method of the resource that `panels.NewResource` returns. The `panels` variable is `halogen.For[models.User]()`, which gives every resource your user type. For [data of your own](../resources/custom-data-sources.md), call the function `halogen.NewStoreResource` instead. It returns a `StoreResource`, which has the same methods where they make sense. If you combine options that don't fit together, your application tells you when it starts.

## Choosing the records

These options connect the resource to your data and say who may use it:

| Option | Method | Does |
|---|---|---|
| [Model](../resources/index.md#generating-a-resource) | `NewResource` | Choose the model whose records it manages. |
| [Another source](../resources/custom-data-sources.md) | `NewStoreResource` | Read and save records that aren't in your database. |
| [Policy](../users/policies.md) | `Policy` | Decide who may see and change the records. |
| [User](../users/authorization.md) | `For` | Name the user model.  |
| [Scope](../users/authorization.md#scoping) | `Scope`, `QueryFunc` | Choose the records that each user reaches. |
| [Same scope elsewhere](../users/authorization.md#reuse-the-scope-in-your-own-code) | `ScopedQuery` | Call it to start a query of your own from those records. |
| [Trash](../resources/deleting-records.md) | `SoftDeletes` | Keep deleted records so that they can be restored. |
| [All columns](../production/security.md#sending-whole-records) | `WithoutProjection` | Send whole records to the browser. |

:::warning
By default, the browser receives only the values that a page shows, with the record's key in the address and its title. Without the projection, it receives every column of the record, including the ones you don't display.
:::

## Naming the resource

These options choose its words, its address and its place in the menu:

| Option | Method | Does |
|---|---|---|
| [Address](../resources/labels-and-urls.md) | `Slug` | Change the last part of the URL. |
| [Names](../resources/labels-and-urls.md) | `ModelLabel`, `PluralModelLabel` | Change what one record and several are called. |
| [Menu label](../resources/labels-and-urls.md) | `NavigationLabel` | Use another name in the menu. |
| [Icon](../resources/labels-and-urls.md#arranging-the-sidebar) | `NavigationIcon`, `NavigationActiveIcon` | Choose the icon, and another for the open page. |
| [Place](../resources/labels-and-urls.md#arranging-the-sidebar) | `NavigationGroup`, `NavigationSort`, `NavigationParentItem` | Put the item in a group, in an order or under another item. |
| [Count](../resources/labels-and-urls.md#showing-a-count) | `NavigationBadgeFunc` | Show a number beside the item. |
| [No menu item](../resources/labels-and-urls.md#hiding-an-item) | `WithoutNavigation` | Leave the resource out of the menu. |
| [Cluster](../resources/labels-and-urls.md#sharing-a-url-prefix) | `Cluster` | Group the resource with other pages. |
| [Record name](../resources/labels-and-urls.md#name-individual-records) | `RecordTitleAttribute`, `RecordTitleFunc` | Name each record by a column, or in your code. |
| [Headings](../resources/labels-and-urls.md#changing-page-headings) | `PageHeadingFunc`, `RecordHeadingFunc` | Change the title at the top of a page. |
| [Related records](../resources/record-pages.md#linking-to-the-related-records) | `RelationURL`, `RelationURLIn` | Link to a manager's page of a record. |
| [Second copy](../resources/labels-and-urls.md#registering-the-same-resource-twice) | `Clone` | Register the resource again with other settings. |

You may read the names back with `Labels`. In a plugin, use [`Placement`](../panels/navigation.md#letting-the-application-choose) to let the application choose the place in the menu.

## Building the pages

These options decide what each page shows:

| Option | Method | Does |
|---|---|---|
| [List](../tables/index.md) | `Table` | Choose the columns, filters and tabs. |
| [Form](../forms/index.md) | `Form` | Choose the fields for creating and editing. |
| [View page](../infolists/index.md) | `Infolist` | Choose what the View page shows. |
| [Lenses](../resources/lenses.md) | `Lenses` | Add other lists of the same records. |
| [Modals](../resources/listing-records.md#simple-resources) | `Simple` | Create and edit without leaving the list. |
| [Fewer pages](../resources/index.md#leaving-out-pages) | `WithoutCreatePage`, `WithoutEditPage`, `WithoutViewPage` | Leave out a page. |
| [Width](../resources/listing-records.md#making-room-for-more-columns) | `MaxContentWidth` | Make the pages wider or narrower. |
| [Widgets](../widgets/dashboards.md#resource-widgets) | `HeaderWidgets`, `FooterWidgets` | Show figures above or below a page. |
| [Next and previous](../resources/viewing-records.md#hiding-the-navigation-buttons) | `WithoutRecordNavigation` | Hide the buttons that move through the list. |
| [Save buttons](../forms/drafts-and-autosave.md#keeping-the-buttons-at-the-end-of-the-form) | `WithoutStickyFormActions` | Keep the buttons at the end of the form. |
| [Discussions](../panels/collaboration.md#turning-it-on-for-a-resource) | `Discussions` | Let your team comment on a record. |
| [Answers in a discussion](../panels/collaboration.md#assistant) | `ai.Access.DiscussionFields` | Let the assistant answer there. |

A resource with a form needs a table too. If you leave out a page, also remove the actions that open it. Your application won't start while an action leads to a missing page.

## Adding actions

These options place [buttons](../actions/index.md) on the pages. If you list your own, the built-in ones aren't added, so include the ones you want to keep:

| Option | Method | Does |
|---|---|---|
| [On each row](../resources/listing-records.md#choosing-actions-for-a-row-or-selection) | `RecordActions` | Replace the default menu, which has Edit and Delete, with your own actions. |
| [On a selection](../resources/listing-records.md#choosing-actions-for-a-row-or-selection) | `ToolbarActions` | Replace the Delete button for selected records. |
| [Above the list](../resources/listing-records.md#adding-actions-to-the-header) | `IndexHeaderActions` | Add buttons to the list page. |
| [Above the Create form](../resources/creating-records.md#adding-a-link-above-the-form) | `CreateHeaderActions` | Add buttons to the Create page. |
| [Above the Edit form](../resources/editing-records.md) | `EditHeaderActions` | Add buttons to the Edit page. |
| [Above a record](../resources/viewing-records.md#adding-actions-above-the-record) | `ViewHeaderActions` | Add buttons to the View page. |
| [Export](../resources/exporting.md) | `Export` | Let users download the records. |
| [Import](../resources/importing.md) | `Import` | Let users upload records from a file. |
| [Import with a question](../resources/importing.md#asking-for-the-value) | `ImportWithExtra` | Ask for a value that the file doesn't have. |

## Connecting related records

These options show records that belong to another one:

| Option | Method | Does |
|---|---|---|
| [Relation managers](../resources/managing-relationships.md) | `RelationManagers` | Show tables of related records under the form. |
| [Form in a tab](../resources/managing-relationships.md#placing-the-form-in-a-tab) | `CombineRelationManagersWithFormTabs` | Show the form and the tables as tabs of one row. |
| [Record pages](../resources/record-pages.md#adding-the-page-to-the-sub-navigation) | `RecordSubNavigation` | Add more pages for one record. |
| [Parent](../resources/nested-resources.md#nesting-a-resource-under-its-parent) | `ParentResource` | Put the resource under a record of another one. |
| [Count on the parent](../resources/nested-resources.md#showing-a-count) | `ParentNavigationBadgeFunc` | Show how many records the parent has. |

## Saving records

These options run your code around a save, or change how it works:

| Option | Method | Does |
|---|---|---|
| [Rules](../forms/validation.md#depending-on-the-user-or-the-record) | `RulesFunc` | Check values depending on the user or the record. |
| [Lock](../resources/editing-records.md#locking-the-form) | `FormLockedFunc` | Stop changes to some records. |
| [Extra values](../resources/lifecycle-hooks.md#reading-extra-input) | `FormWithExtra` | Ask for values that aren't columns of the model. |
| [Before the form](../resources/lifecycle-hooks.md#changing-the-values-a-form-shows) | `MutateBeforeFill` | Change the values that the form starts with. |
| [Submitted values](../resources/lifecycle-hooks.md#change-the-forms-values-before-theyre-written) | `MutateBeforeCreate`, `MutateBeforeSave` | Change the values before they are saved. |
| [Before](../resources/lifecycle-hooks.md#running-checks-before-a-write) | `BeforeCreate`, `BeforeSave`, `BeforeDelete`, `BeforeReorder` | Run a check, and stop if it fails. |
| [After](../resources/lifecycle-hooks.md#working-with-the-saved-record) | `AfterCreate`, `AfterSave`, `AfterDelete`, `AfterReorder` | Work with the record once it is saved. |
| [Replace](../resources/lifecycle-hooks.md#replacing-writes) | `CreateRecordFunc`, `SaveRecordFunc`, `DeleteRecordFunc` | Save or delete in a way of your own. |
| [Next page](../resources/creating-records.md#choosing-where-to-go-after-creation) | `CreatePageRedirectFunc`, `EditPageRedirectFunc` | Choose the page that opens after a save. |
| [Message](../resources/creating-records.md#changing-the-confirmation) | `CreatedNotificationFunc`, `SavedNotificationFunc` | Change the confirmation, or leave it out. |
| [Transactions](../resources/lifecycle-hooks.md#rolling-back-a-failed-write) | `WithoutDatabaseTransactions` | Choose another setting than the panel's. |
| [Autosave](../resources/editing-records.md#saving-automatically) | `Autosave` | Save the Edit page as the user types. |

Two people may edit the same record. These options decide [what happens then](../resources/editing-records.md#stale-saves), and what the history keeps:

| Option | Method | Does |
|---|---|---|
| [Version](../resources/editing-records.md#counting-saves) | `Version` | Count the saves in a column, to notice every conflict. |
| [No check](../resources/editing-records.md#allowing-one-save-to-overwrite-another) | `WithoutVersionCheck` | Let the last save win. |
| [No history](../resources/activity-log.md#leaving-a-resource-out) | `WithoutActivityLog` | Leave the resource out of the activity log. |
| [Restore](../resources/activity-log.md#restoring-an-earlier-value) | `Restorable` | Bring back an earlier value from the log. |

## Finding records

These options put the records in the panel's [global search](../resources/global-search.md):

| Option | Method | Does |
|---|---|---|
| [Fields](../resources/global-search.md#choosing-what-to-search) | `GloballySearchableAttributes` | Choose the columns to search. |
| [Whole phrase](../resources/global-search.md#matching-the-whole-phrase) | `WithoutSplitGlobalSearchTerms` | Look for the typed text as one phrase. |
| [Each word](../resources/global-search.md#matching-the-whole-phrase) | `SplitGlobalSearchTerms` | Look for each word on its own. This is the default. |
| [Number and order](../resources/global-search.md#limiting-and-ordering-the-results) | `GlobalSearchResultsLimit`, `GlobalSearchSort` | Limit the results, and place the group among the others. |
| [Closest first](../resources/global-search.md#finding-the-closest-record-first) | `RankGlobalSearchResults` | Put exact matches first, then the ones that start with the search. |
| [Query](../resources/global-search.md#limiting-and-ordering-the-results) | `ModifyGlobalSearchQueryFunc` | Narrow or order the records. |
| [Title and link](../resources/global-search.md#changing-the-title-and-link) | `GlobalSearchResultTitleFunc`, `GlobalSearchResultURLFunc` | Change what a result says and where it leads. |
| [Details](../resources/global-search.md#adding-details) | `GlobalSearchResultDetailsFunc` | Add facts under the title. |
| [Buttons](../resources/global-search.md#adding-more-links) | `GlobalSearchResultActionsFunc` | Add more links to a result. |

## Working with tenants

These options matter in a panel with [several stores](../users/tenancy.md):

| Option | Method | Does |
|---|---|---|
| [Tenant](../users/tenancy.md#ownership) | `Tenant` on the panel | Name the model that owns the records. |
| [Owner](../users/tenancy.md#ownership) | `TenantOwnershipRelationship` | Choose the relationship that leads to the store. |
| [Shared records](../users/tenancy.md#by-every-store) | `WithoutTenantScope` | Show the records in every store. |
| [Subscription](../users/tenant-domains-and-billing.md#choosing-which-pages-need-it) | `RequiresTenantSubscription`, `WithoutTenantSubscription` | Choose another setting than the panel's. |

## Opening the resource to AI and scripts

By default, a resource is closed to the assistant, to [AI apps](../ai-and-api/resource-access.md) and to the [HTTP API](../ai-and-api/http-api.md). In this example, AI may read orders and ship them, and a script may read them. Neither receives the notes:

```go title="admin/orders.go"
import (
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/api"

	"shop/admin"
	"shop/models"
)

// Orders lets AI clients read the orders and run Mark as shipped, and
// scripts read them, never with their notes.
func Orders() *Resource[models.Order] {
	return admin.Orders().
		AI(func(o *models.Order) *ai.Access {
			return ai.NewReadAccess().
				Action[admin.MarkAsShipped]().
				WithoutFields(&o.Notes).
				Description("The shop's orders, which the team ships.")
		}).
		API(func(o *models.Order) *api.Access {
			return api.NewReadAccess().WithoutFields(&o.Notes)
		})
}

```

Add the action to the resource's row actions as well, since a client can only run an action that the resource has.

| Option | Method | Does |
|---|---|---|
| [AI](../ai-and-api/resource-access.md) | `AI` | Choose what the assistant and AI apps may read, write and run. |
| [HTTP API](../ai-and-api/http-api.md#opening-a-resource) | `API` | Choose what scripts may read, write and run. |

To send or accept a type of your own, call `Representation` or `Input` on the access that `API` returns. See [choosing the fields yourself](../ai-and-api/http-api.md#choosing-the-fields-yourself).

### Serving a resource without pages

If only scripts and AI apps use the records, you may [leave out the table and the form](../ai-and-api/http-api.md#serve-a-resource-without-pages). The resource itself then says what its records look like:

| Option | Method | Does |
|---|---|---|
| What they read | `Representation` | Send this type. A resource without pages always needs it. |
| What they send | `Input` | Accept this type. You need it to let them create or change records. |

A resource with a table can't have either of these two.

## Using the resource in your code

These methods build a link to a page of the resource:

| Option | Method | Does |
|---|---|---|
| [Pages](../resources/labels-and-urls.md#linking) | `IndexURL`, `CreateURL`, `ViewURL`, `EditURL` | Link to a page. |
| [Another panel](../resources/labels-and-urls.md#choosing-a-panel) | `IndexURLIn`, `CreateURLIn`, `ViewURLIn`, `EditURLIn` | Link to a page of another panel. |
| [Filled form](../resources/labels-and-urls.md#prefill) | `CreateURL` | Open the Create form with values in it. |
| [Action](../resources/labels-and-urls.md#opening-an-action) | `ActionURL` | Link to the list with the modal of an action open. The link never runs the action. |
| [Run an action](../panels/notifications.md#running-an-action-from-a-notification) | `RunURL` | Run an action that asks for nothing, from a notification. |
| [Second copy](../resources/labels-and-urls.md#registering-the-same-resource-twice) | `IndexURL` and the others, on the copy | Link to a page of a resource you registered again. |
| [Nested resource](../resources/nested-resources.md#linking-from-elsewhere) | `Under` | Name the parent record first. |

To ask what a user may do, call your policy's functions. To read or change records as one user, use the panel's [`Records`](panel-methods.md#reading-a-panel-in-your-code) method.
