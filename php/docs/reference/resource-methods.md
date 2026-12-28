# Resource Methods

Look up every option of a resource and the page that explains it.

## Introduction

A resource gives your team pages to manage one kind of record. This one lists the orders of a store and lets people find, create and edit them:

```php title="app/Admin/OrderResource.php" preview="An Orders list that spans the whole width of the page, with a search field and a sortable Number column."
use App\Models\Order;
use Halogen\Attributes\Navigation;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\GlobalSearch\GlobalSearch;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Schema\Width;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Order> */
#[Navigation(icon: Icon::ShoppingCart, group: 'Sales')]
final class OrderResource extends Resource
{
    public function recordTitle(Columns $order): Column
    {
        return $order->number;
    }

    public function maxContentWidth(): Width
    {
        return Width::Full;
    }

    public function globalSearch(Columns $order): GlobalSearch
    {
        return GlobalSearch::make([$order->number, $order->customer->name]);
    }

    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->number)->prefix('#')->required()->maxLength(20)->unique(),
            Select::relationship($order->customer->name)->searchable()->required(),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->sortable()->searchable(),
        ]);
    }
}
```

This page lists every option you may add. The first column of each table leads to the page that explains the option, with an example.

Each option is a method that you write in the class of your resource. Only the model and a store of your own are properties. A method that starts with `is` or `has` answers `true` or `false`, so return `false` from `hasCreatePage` to leave out the Create page. An empty cell means that Halogen for Laravel PHP has no such option.

For [data of your own](../resources/custom-data-sources.md), name a store in `$recordStore`. If you combine options that don't fit together, the panel's test and `halogen:cache` tell you.

## Choosing the records

These options connect the resource to your data and say who may use it:

| Option | Method | Does |
|---|---|---|
| [Model](../resources/index.md#generating-a-resource) | `$model` | Choose the model whose records it manages. |
| [Another source](../resources/custom-data-sources.md) | `$recordStore` | Read and save records that aren't in your database. |
| [Policy](../users/policies.md) | The model's policy | Decide who may see and change the records. |
| [User](../users/authorization.md) | The user model | Name the user model. It is the model of the panel's guard. |
| [Scope](../users/authorization.md#scoping) | `query` | Choose the records that each user reaches. |
| [Same scope elsewhere](../users/authorization.md#reuse-the-scope-in-your-own-code) | `scopedQuery` | Call it to start a query of your own from those records. |
| [Trash](../resources/deleting-records.md) | The model's `SoftDeletes` | Keep deleted records so that they can be restored. |

:::warning
By default, the browser receives only the values that a page shows, with the record's key in the address and its title. 
:::

## Naming the resource

These options choose its words, its address and its place in the menu:

| Option | Method | Does |
|---|---|---|
| [Address](../resources/labels-and-urls.md) | `#[Slug]`, `slug` | Change the last part of the URL. |
| [Names](../resources/labels-and-urls.md) | `modelLabel`, `pluralModelLabel` | Change what one record and several are called. |
| [Menu label](../resources/labels-and-urls.md) | `navigationLabel` | Use another name in the menu. |
| [Icon](../resources/labels-and-urls.md#arranging-the-sidebar) | `#[Navigation]`, `navigationIcon`, `navigationActiveIcon` | Choose the icon, and another for the open page. |
| [Place](../resources/labels-and-urls.md#arranging-the-sidebar) | `#[Navigation]`, `navigationGroup`, `navigationSort`, `navigationParentItem` | Put the item in a group, in an order or under another item. |
| [Count](../resources/labels-and-urls.md#showing-a-count) | `navigationBadge` | Show a number beside the item. |
| [No menu item](../resources/labels-and-urls.md#hiding-an-item) | `hasNavigation` | Leave the resource out of the menu. |
| [Cluster](../resources/labels-and-urls.md#sharing-a-url-prefix) | `cluster` | Group the resource with other pages. |
| [Record name](../resources/labels-and-urls.md#name-individual-records) | `recordTitle`, `recordTitleUsing` | Name each record by a column, or in your code. |
| [Headings](../resources/labels-and-urls.md#changing-page-headings) | `pageHeading`, `recordHeading` | Change the title at the top of a page. |
| [Related records](../resources/record-pages.md#linking-to-the-related-records) | `relationUrl` | Link to a manager's page of a record. |
| [Second copy](../resources/labels-and-urls.md#registering-the-same-resource-twice) | A class that extends it | Register the resource again with other settings. |

## Building the pages

These options decide what each page shows:

| Option | Method | Does |
|---|---|---|
| [List](../tables/index.md) | `table` | Choose the columns, filters and tabs. |
| [Form](../forms/index.md) | `form` | Choose the fields for creating and editing. |
| [View page](../infolists/index.md) | `infolist` | Choose what the View page shows. |
| [Lenses](../resources/lenses.md) | `lenses` | Add other lists of the same records. |
| [Modals](../resources/listing-records.md#simple-resources) | `isSimple` | Create and edit without leaving the list. |
| [Fewer pages](../resources/index.md#leaving-out-pages) | `hasCreatePage`, `hasEditPage`, `hasViewPage` | Leave out a page. |
| [Width](../resources/listing-records.md#making-room-for-more-columns) | `maxContentWidth` | Make the pages wider or narrower. |
| [Widgets](../widgets/dashboards.md#resource-widgets) | `headerWidgets`, `footerWidgets` | Show figures above or below a page. |
| [Next and previous](../resources/viewing-records.md#hiding-the-navigation-buttons) | `hasRecordNavigation` | Hide the buttons that move through the list. |
| [Save buttons](../forms/drafts-and-autosave.md#keeping-the-buttons-at-the-end-of-the-form) | `hasStickyFormActions` | Keep the buttons at the end of the form. |
| [Discussions](../panels/collaboration.md#turning-it-on-for-a-resource) | `hasDiscussions` | Let your team comment on a record. |
| [Answers in a discussion](../panels/collaboration.md#assistant) | `AiAccess::discussionFields` | Let the assistant answer there. |

A resource with a form needs a table too. If you leave out a page, also remove the actions that open it. The panel doesn't start while an action leads to a missing page.

## Adding actions

These options place [buttons](../actions/index.md) on the pages. If you list your own, the built-in ones aren't added, so include the ones you want to keep:

| Option | Method | Does |
|---|---|---|
| [On each row](../resources/listing-records.md#choosing-actions-for-a-row-or-selection) | `recordActions` | Replace the default menu, which has Edit and Delete, with your own actions. |
| [On a selection](../resources/listing-records.md#choosing-actions-for-a-row-or-selection) | `toolbarActions` | Replace the Delete button for selected records. |
| [Above the list](../resources/listing-records.md#adding-actions-to-the-header) | `indexHeaderActions` | Add buttons to the list page. |
| [Above the Create form](../resources/creating-records.md#adding-a-link-above-the-form) | `createHeaderActions` | Add buttons to the Create page. |
| [Above the Edit form](../resources/editing-records.md) | `editHeaderActions` | Add buttons to the Edit page. |
| [Above a record](../resources/viewing-records.md#adding-actions-above-the-record) | `viewHeaderActions` | Add buttons to the View page. |
| [Export](../resources/exporting.md) | `export` | Let users download the records. |
| [Import](../resources/importing.md) | `import` | Let users upload records from a file. |
| [Import with a question](../resources/importing.md#asking-for-the-value) | `import` | Ask for a value that the file doesn't have. |

## Connecting related records

These options show records that belong to another one:

| Option | Method | Does |
|---|---|---|
| [Relation managers](../resources/managing-relationships.md) | `relationManagers` | Show tables of related records under the form. |
| [Form in a tab](../resources/managing-relationships.md#placing-the-form-in-a-tab) | `hasCombinedRelationManagers` | Show the form and the tables as tabs of one row. |
| [Record pages](../resources/record-pages.md#adding-the-page-to-the-sub-navigation) | `recordSubNavigation` | Add more pages for one record. |
| [Parent](../resources/nested-resources.md#nesting-a-resource-under-its-parent) | `parentRelationship` | Put the resource under a record of another one. |
| [Count on the parent](../resources/nested-resources.md#showing-a-count) | `navigationBadge` | Show how many records the parent has. |

## Saving records

These options run your code around a save, or change how it works:

| Option | Method | Does |
|---|---|---|
| [Rules](../forms/validation.md#depending-on-the-user-or-the-record) | A field's `rules` | Check values depending on the user or the record. |
| [Lock](../resources/editing-records.md#locking-the-form) | `formLocked` | Stop changes to some records. |
| [Extra values](../resources/lifecycle-hooks.md#reading-extra-input) | The form's `input`, `onInputs` | Ask for values that aren't columns of the model. |
| [Before the form](../resources/lifecycle-hooks.md#changing-the-values-a-form-shows) | `mutateBeforeFill` | Change the values that the form starts with. |
| [Submitted values](../resources/lifecycle-hooks.md#change-the-forms-values-before-theyre-written) | `mutateBeforeCreate`, `mutateBeforeSave` | Change the values before they are saved. |
| [Before](../resources/lifecycle-hooks.md#running-checks-before-a-write) | `beforeCreate`, `beforeSave`, `beforeDelete`, `beforeReorder` | Run a check, and stop if it fails. |
| [After](../resources/lifecycle-hooks.md#working-with-the-saved-record) | `afterCreate`, `afterSave`, `afterDelete`, `afterReorder` | Work with the record once it is saved. |
| [Replace](../resources/lifecycle-hooks.md#replacing-writes) | `createRecord`, `saveRecord`, `deleteRecord` | Save or delete in a way of your own. |
| [Next page](../resources/creating-records.md#choosing-where-to-go-after-creation) | `createPageRedirect`, `editPageRedirect` | Choose the page that opens after a save. |
| [Message](../resources/creating-records.md#changing-the-confirmation) | `createdNotification`, `savedNotification` | Change the confirmation, or leave it out. |
| [Transactions](../resources/lifecycle-hooks.md#rolling-back-a-failed-write) | Always on | Choose another setting than the panel's. |
| [Autosave](../resources/editing-records.md#saving-automatically) | `autosave` | Save the Edit page as the user types. |

Two people may edit the same record. These options decide [what happens then](../resources/editing-records.md#stale-saves), and what the history keeps:

| Option | Method | Does |
|---|---|---|
| [Version](../resources/editing-records.md#counting-saves) | `version` | Count the saves in a column, to notice every conflict. |
| [No check](../resources/editing-records.md#allowing-one-save-to-overwrite-another) | `hasVersionCheck` | Let the last save win. |
| [No history](../resources/activity-log.md#leaving-a-resource-out) | `hasActivityLog` | Leave the resource out of the activity log. |
| [Restore](../resources/activity-log.md#restoring-an-earlier-value) | `isRestorable` | Bring back an earlier value from the log. |

## Finding records

These options put the records in the panel's [global search](../resources/global-search.md):

| Option | Method | Does |
|---|---|---|
| [Fields](../resources/global-search.md#choosing-what-to-search) | `globalSearch` | Choose the columns to search. |
| [Whole phrase](../resources/global-search.md#matching-the-whole-phrase) | `withoutSplitTerms` | Look for the typed text as one phrase. |
| [Each word](../resources/global-search.md#matching-the-whole-phrase) | `splitTerms` | Look for each word on its own. This is the default. |
| [Number and order](../resources/global-search.md#limiting-and-ordering-the-results) | `limit`, `sort` | Limit the results, and place the group among the others. |
| [Closest first](../resources/global-search.md#finding-the-closest-record-first) | `rankResults` | Put exact matches first, then the ones that start with the search. |
| [Query](../resources/global-search.md#limiting-and-ordering-the-results) | `queryUsing` | Narrow or order the records. |
| [Title and link](../resources/global-search.md#changing-the-title-and-link) | `titleUsing`, `urlUsing` | Change what a result says and where it leads. |
| [Details](../resources/global-search.md#adding-details) | `detailsUsing` | Add facts under the title. |
| [Buttons](../resources/global-search.md#adding-more-links) | `actions` | Add more links to a result. |

## Working with tenants

These options matter in a panel with [several stores](../users/tenancy.md):

| Option | Method | Does |
|---|---|---|
| [Tenant](../users/tenancy.md#ownership) | `tenant` on the panel | Name the model that owns the records. |
| [Owner](../users/tenancy.md#ownership) | `tenantOwnershipRelationship` | Choose the relationship that leads to the store. |
| [Shared records](../users/tenancy.md#by-every-store) | `isScopedToTenant` | Show the records in every store. |
| [Subscription](../users/tenant-domains-and-billing.md#choosing-which-pages-need-it) | `requiresTenantSubscription` | Choose another setting than the panel's. |

## Opening the resource to AI and scripts

By default, a resource is closed to the assistant, to [AI apps](../ai-and-api/resource-access.md) and to the [HTTP API](../ai-and-api/http-api.md). In this example, AI may read orders and ship them, and a script may read them. Neither receives the notes:

```php title="app/Admin/OrderResource.php"
use App\Admin\Actions\MarkAsShipped;
use Halogen\Ai\AiAccess;
use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Columns;

public function ai(Columns $order): AiAccess
{
    return AiAccess::read()
        ->action(MarkAsShipped::class)
        ->withoutFields([$order->notes])
        ->description('The shop\'s orders, which the team ships.');
}

public function api(Columns $order): ApiAccess
{
    return ApiAccess::read()->withoutFields([$order->notes]);
}
```

Add the action to the resource's row actions as well, since a client can only run an action that the resource has.

| Option | Method | Does |
|---|---|---|
| [AI](../ai-and-api/resource-access.md) | `ai` | Choose what the assistant and AI apps may read, write and run. |
| [HTTP API](../ai-and-api/http-api.md#opening-a-resource) | `api` | Choose what scripts may read, write and run. |

To send or accept a type of your own, call `representation` or `input` on the access that `api` returns. See [choosing the fields yourself](../ai-and-api/http-api.md#choosing-the-fields-yourself).

### Serving a resource without pages

If only scripts and AI apps use the records, you may [leave out the table and the form](../ai-and-api/http-api.md#serve-a-resource-without-pages). The resource itself then says what its records look like:

| Option | Method | Does |
|---|---|---|
| What they read | `represent` | Send this type. A resource without pages always needs it. |
| What they send | `$input` | Accept this type. You need it to let them create or change records. |

A resource with a table can't have either of these two.

## Using the resource in your code

These methods build a link to a page of the resource:

| Option | Method | Does |
|---|---|---|
| [Pages](../resources/labels-and-urls.md#linking) | `indexUrl`, `createUrl`, `viewUrl`, `editUrl` | Link to a page. |
| [Another panel](../resources/labels-and-urls.md#choosing-a-panel) | The `panel` argument of each | Link to a page of another panel. |
| [Filled form](../resources/labels-and-urls.md#prefill) | `createUrl` | Open the Create form with values in it. |
| [Action](../resources/labels-and-urls.md#opening-an-action) | `route` | Link to the list with the modal of an action open. The link never runs the action. |
| [Run an action](../panels/notifications.md#running-an-action-from-a-notification) | `runUrl` | Run an action that asks for nothing, from a notification. |
| [Second copy](../resources/labels-and-urls.md#registering-the-same-resource-twice) | `indexUrl` and the others, on the copy | Link to a page of a resource you registered again. |
| [Nested resource](../resources/nested-resources.md#linking-from-elsewhere) | The `parent` argument | Name the parent record first. |

To ask what a user may do, use Laravel's gate. To read or change records as one user, use the [`UserRecords`](panel-methods.md#reading-a-panel-in-your-code) class.
