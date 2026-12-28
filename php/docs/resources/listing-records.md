# Listing Records

Help your team find records, work from the list and use the same actions and filters on several resources.

## Introduction

The list is the page your team sees when they choose a resource in the sidebar. The `table` method chooses its columns.

You may put tabs above the table using the `tabs` method. Give each tab a filter. A tab without one, such as **All**, shows every order the user may see:

```php title="app/Admin/OrderResource.php" preview="An Orders list with All, Pending and Shipped tabs above three searchable order numbers."
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\Tab;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Order> */
final class OrderResource extends Resource
{
    public function recordTitle(Columns $order): Column
    {
        return $order->number;
    }

    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->number)->required()->maxLength(20),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->searchable(),
        ])->tabs([
            Tab::make('all'),
            Tab::make('pending')->icon(Icon::Clock)->filter($order->status, OrderStatus::Pending),
            Tab::make('shipped')->icon(Icon::Truck)->filter($order->status, OrderStatus::Shipped),
        ]);
    }
}
```

A tab keeps the same columns. If you need different columns as well, give the resource a [lens](lenses.md).

The tables section covers [columns](../tables/columns.md), [search](../tables/searching.md) and showing a count on each [tab](../tables/tabs-and-saved-views.md).

## Adding actions to the header

Some actions apply to the whole list, so your team shouldn't have to select a row first. You may put them above the table using `indexHeaderActions`. For example, an admin may cancel every order that has waited more than two weeks for payment:

```php title="app/Policies/OrderPolicy.php"
use App\Enums\Role;
use App\Models\User;
use Illuminate\Auth\Access\Response;

public function cancelUnpaid(User $user): Response
{
    return $user->role === Role::Admin
        ? Response::allow()
        : Response::deny('Only an admin cancels unpaid orders.');
}
```

```php title="app/Admin/Actions/CancelUnpaidOrders.php"
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;
use Halogen\Action\ResourceAction;
use Halogen\Schema\Icon;

/**
 * Cancels the orders whose payment hasn't cleared in two weeks.
 *
 * @extends ResourceAction<Order, NoInput>
 */
final class CancelUnpaidOrders extends ResourceAction
{
    public function __construct(private readonly OrderResource $orders) {}

    public function ability(): string
    {
        return 'cancelUnpaid';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Cancel unpaid orders')->icon(Icon::CircleX)->requiresConfirmation();
    }

    public function handle(): ActionResult
    {
        $count = $this->orders->scopedQuery()
            ->where('status', OrderStatus::Pending)
            ->where('placed_at', '<', now()->subWeeks(2))
            ->update(['status' => OrderStatus::Cancelled]);

        return ActionResult::success("Cancelled {$count} unpaid orders.");
    }
}
```

```php title="app/Admin/OrderResource.php" preview="An Orders list with Cancel unpaid orders above the search box and three order numbers."
use App\Admin\Actions\CancelUnpaidOrders;
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Order> */
final class OrderResource extends Resource
{
    public function recordTitle(Columns $order): Column
    {
        return $order->number;
    }

    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->number)->required()->maxLength(20),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->searchable(),
        ]);
    }

    public function indexHeaderActions(): array
    {
        return [CancelUnpaidOrders::class];
    }
}
```

The [action](../actions/index.md) checks who may run it and asks for confirmation. Start its query with `scopedQuery`, so it only changes orders the user can reach. The search and the selected tab don't narrow this query.

### Keeping Import and Export

If you set up [imports and exports](exporting.md), both actions appear in the header.

When you replace the header, both actions stay, after your own. List them to choose their order or their place:

```php title="app/Admin/OrderResource.php"
use Halogen\Action\ExportAction;
use Halogen\Action\ImportAction;

public function indexHeaderActions(): array
{
    return [ExportAction::make(), ImportAction::make()];
}
```

### Choosing actions for a row or selection

By default, each row's menu offers **Edit** and **Delete**, and the toolbar offers **Delete** when someone selects records. You may replace these lists using the `recordActions` and `toolbarActions` methods.

For example, a resource that [keeps deleted records](deleting-records.md) can offer **Restore** in both places:

```php title="app/Admin/CustomerResource.php" preview="The Customers list with Ethan Carter selected and Restore, Delete and Delete permanently buttons above the table."
use Halogen\Action\ActionGroup;
use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\EditAction;
use Halogen\Action\ForceDeleteAction;
use Halogen\Action\ForceDeleteBulkAction;
use Halogen\Action\RestoreAction;
use Halogen\Action\RestoreBulkAction;
use Halogen\Table\TrashedFilter;

public function table(Columns $customer): Table
{
    return Table::make([
        TextColumn::make($customer->name)->description($customer->email)->searchable(),
    ])
        ->filters([TrashedFilter::make()->label('Deleted customers')])
        ->recordActions([
            ActionGroup::make([
                EditAction::make(),
                DeleteAction::make(),
                RestoreAction::make(),
                ForceDeleteAction::make(),
            ]),
        ])
        ->toolbarActions([
            DeleteBulkAction::make(),
            RestoreBulkAction::make(),
            ForceDeleteBulkAction::make(),
        ]);
}
```

## Showing a summary

You may show [widgets](../widgets/index.md) above the table using the `headerWidgets` method, and below it using `footerWidgets`. A resource's widgets appear on its record pages too. To keep one on the list, use the `on` method:

```php title="app/Admin/OrderResource.php"
use App\Admin\Widgets\OrdersByStatus;
use App\Admin\Widgets\RevenuePerWeek;
use App\Models\Order;
use Halogen\Action\Page;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Order> */
final class OrderResource extends Resource
{
    public function recordTitle(Columns $order): Column
    {
        return $order->number;
    }

    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->number)->required()->maxLength(20),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->searchable(),
        ]);
    }

    public function headerWidgets(): array
    {
        return [OrdersByStatus::make()->on(Page::Index)];
    }

    public function footerWidgets(): array
    {
        return [RevenuePerWeek::make()->on(Page::Index)];
    }
}
```

## Explaining an empty list

When a list has no records, you may tell your team what to expect. Use `emptyStateHeading`, `emptyStateDescription` and `emptyStateIcon` to change the message and its icon:

```php title="app/Admin/OrderResource.php" preview="An empty Orders list with a shopping cart, No orders yet and a message about checkout."
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$orders = Table::make([TextColumn::make($order->number)])
    ->emptyStateHeading('No orders yet')
    ->emptyStateDescription('Orders show here once a customer checks out.')
    ->emptyStateIcon(Icon::ShoppingCart);
```

If the user can do something to fill the list, you may offer an action there using the `emptyStateActions` method. The action must be in the list's header too. For example, an admin may sync the supplier's catalog:

```php title="app/Admin/ProductResource.php"
use App\Admin\Actions\SyncSupplierCatalog;
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    public function form(Columns $product): Form
    {
        return Form::make([TextInput::make($product->name)->required()]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([TextColumn::make($product->name)])
            ->emptyStateActions(SyncSupplierCatalog::class);
    }

    public function indexHeaderActions(): array
    {
        return [SyncSupplierCatalog::class];
    }
}
```

```php title="app/Admin/Actions/SyncSupplierCatalog.php"
use App\Models\Product;
use App\Services\SupplierCatalog;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;
use Halogen\Action\ResourceAction;
use Halogen\Schema\Icon;

/** @extends ResourceAction<Product, NoInput> */
final class SyncSupplierCatalog extends ResourceAction
{
    public function __construct(private readonly SupplierCatalog $catalog) {}

    public function ability(): string
    {
        return 'create';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Sync supplier catalog')->icon(Icon::RefreshCw);
    }

    public function handle(): ActionResult
    {
        $synced = $this->catalog->sync();

        return ActionResult::success("{$synced} products synced as drafts.");
    }
}
```

## Making room for more columns

A resource's pages use the panel's content width. If your table has many columns, you may let them fill the window using the `maxContentWidth` method:

```php title="app/Admin/OrderResource.php" preview="The Orders list using the full page width for the Number column."
use Halogen\Schema\Width;

public function maxContentWidth(): Width
{
    return Width::Full;
}
```

To change the title, subheading or last breadcrumb, use [page headings](labels-and-urls.md#name-individual-records).

## Creating and editing in modals

If the form is short, your team may not need to leave the list. The `isSimple` method opens Create and Edit in modals over the table:

```php title="app/Admin/CategoryResource.php" preview="The Categories list with the actions menu open for Headphones, offering Edit and Delete."
use App\Models\Category;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Form\TreeSelect;
use Halogen\Resource;
use Halogen\Schema\Derive;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Category> */
final class CategoryResource extends Resource
{
    public function isSimple(): bool
    {
        return true;
    }

    public function recordTitle(Columns $category): Column
    {
        return $category->name;
    }

    public function form(Columns $category): Form
    {
        return Form::make([
            TextInput::make($category->name)->required()->maxLength(255),
            TextInput::make($category->slug)
                ->deriveFrom($category->name, Derive::Slug)
                ->required()
                ->maxLength(255)
                ->unique(),
            TreeSelect::relationship($category->parent->name, $category->parent->parent_id)
                ->label('Parent')
                ->nullable()
                ->ignoreRecord(),
        ]);
    }

    public function table(Columns $category): Table
    {
        return Table::make([
            TextColumn::make($category->name)->sortable()->searchable(),
            TextColumn::make($category->slug),
        ]);
    }
}
```

If validation fails, the modal stays open so the user can correct the fields. Saving refreshes the list.

The modals are as wide as the [form](editing-records.md#adjusting-the-form-width), if you set its width. They have no header actions. [Links to Create and Edit](labels-and-urls.md#linking) open the same modals. View keeps its own page.

By default, the create form has a second button that saves the record and starts another. You may remove it by calling `withoutCreateAnother` on the table.

### Sliding the form in from the side

To open the Edit form in a side panel, use the `slideOver` method on the Edit action. You may set its width using `modalWidth`:

```php title="app/Admin/CategoryResource.php"
use App\Models\Category;
use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Width;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Category> */
final class CategoryResource extends Resource
{
    public function isSimple(): bool
    {
        return true;
    }

    public function recordTitle(Columns $category): Column
    {
        return $category->name;
    }

    public function form(Columns $category): Form
    {
        return Form::make([TextInput::make($category->name)->required()]);
    }

    public function table(Columns $category): Table
    {
        return Table::make([TextColumn::make($category->name)])->recordActions([
            EditAction::make()->slideOver()->modalWidth(Width::Lg),
            DeleteAction::make(),
        ]);
    }
}
```

## Extending several resources

If several lists need the same action, column or filter, you may add it once using the `resourcesUsing` method on the panel. Halogen calls your function for each resource, so you may choose which ones to change by their slug, class or model.

Give each action, column and filter a name that the resource and its lenses don't already use.

### Adding a column and a row action

In this example, your team can flag any record for an admin, and the customers list shows how often each customer changed:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\Actions\FlagForAdmin;
use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Resource;
use Halogen\ResourceAdditions;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->databaseNotifications()
            ->activityLog()
            ->resourcesUsing(function (Resource $resource, ResourceAdditions $additions): void {
                // An order's items list under their order, which is what an admin looks at.
                if ($resource->parentResource() !== null) {
                    return;
                }
                $additions->addRecordActions([FlagForAdmin::class]);
                if ($resource->slug() === 'customers') {
                    $additions->addColumns([
                        TextColumn::loaded('changes', self::changes(...))
                            ->label('Changes')
                            ->placeholder('0')
                            ->toggleableHiddenByDefault(),
                    ]);
                }
            });
    }

    /**
     * How many changes the activity log holds for each listed customer.
     *
     * @param  Collection<int, Model>  $customers
     * @return array<int>
     */
    private static function changes(Collection $customers): array
    {
        return ActivityLogEntry::query()
            ->where('resource', 'customers')
            ->whereIn('record_key', $customers->modelKeys())
            ->pluck('record_key')
            ->countBy()
            ->all();
    }
}
```

```php title="app/Admin/Actions/FlagForAdmin.php"
use App\Enums\Role;
use App\Models\User;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Notification;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;

/**
 * Asks the shop's admins to look at a record that seems wrong, from any list.
 *
 * @extends Action<Model>
 */
final class FlagForAdmin extends Action
{
    public function ability(): string
    {
        return 'view';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Flag for an admin')->icon(Icon::Flag);
    }

    public function handle(Model $record): ActionResult
    {
        self::flag($record);

        return ActionResult::success('The admins will take a look.');
    }

    public static function flag(Model $record): void
    {
        /** @var int|string $key */
        $key = $record->getRouteKey();
        $what = class_basename($record)." {$key}";

        Notification::make(Auth::user()?->name." flagged {$what}")
            ->sendToDatabase(User::query()->where('role', Role::Admin)->get());
    }
}
```

`addColumns` adds the column, and `TextColumn::loaded` loads its values for a whole page of records at once. Your function receives the listed records and returns the value of each by its key. The `label` method sets the heading, and `placeholder` shows a zero when there is no value. The `toggleable` method lets the user hide the column, and `toggleableHiddenByDefault` starts with it hidden.

You may add any column that you'd put in a `table` method.

`addRecordActions` adds an action to each row. Set its `$model` to `Model::class` to let it run on the records of any resource. In this example, `ability` lets anyone who can view a record flag it.

### Offering actions in other places

You may also add an action to the list's header, to a record's page or to a selection:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\Actions\FlagSelection;
use App\Admin\Actions\RequestReview;

->databaseNotifications()
->resourcesUsing(fn (Resource $resource, ResourceAdditions $additions) => $additions
    ->addHeaderActions([RequestReview::class])
    ->addRecordHeaderActions([FlagForAdmin::class])
    ->addBulkActions([FlagSelection::class]));
```

```php title="app/Admin/Actions/RequestReview.php"
use App\Enums\Role;
use App\Models\User;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\ResourceAction;
use Halogen\Notification;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Str;

/** @extends ResourceAction<Model> */
final class RequestReview extends ResourceAction
{
    public function ability(): string
    {
        return 'viewAny';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Request review');
    }

    public function handle(): ActionResult
    {
        $records = Str::plural(class_basename($this->model()));

        Notification::make(Auth::user()?->name." asked you to review {$records}")
            ->sendToDatabase(User::query()->where('role', Role::Admin)->get());

        return ActionResult::success('Review requested.');
    }
}
```

```php title="app/Admin/Actions/FlagSelection.php"
use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Illuminate\Database\Eloquent\Model;

/** @extends BulkAction<Model> */
final class FlagSelection extends BulkAction
{
    public function ability(): string
    {
        return 'view';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->atomic()
            ->successNotificationTitle('Records flagged')
            ->failureNotificationTitle('Could not flag the selection');
    }

    public function handle(Model $record): void
    {
        FlagForAdmin::flag($record);
    }
}
```

- `addHeaderActions` takes a `ResourceAction`, which runs on the whole list. Its `model` method returns the model of the list that it runs on.
- `addRecordHeaderActions` puts a record action above an individual record.
- `addBulkActions` takes a `BulkAction`, which runs on the selected records. Halogen checks each record separately and reports the ones it refused.

If an error on one record should undo the changes to the others, use the `atomic` method. It needs a resource with a model.

You may change the messages your team sees using `successNotificationTitle` and `failureNotificationTitle`.

### Filtering by related records

You may add a filter to the resources you choose using `addFilters` with `SelectFilter::query`. This filter finds products by their tags:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\ProductResource;
use App\Models\Tag;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Resource;
use Halogen\ResourceAdditions;
use Halogen\Table\SelectFilter;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Collection;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->resourcesUsing(function (Resource $resource, ResourceAdditions $additions): void {
                if ($resource instanceof ProductResource) {
                    $additions->addFilters([
                        SelectFilter::query('tagged')
                            ->label('Tagged')
                            ->placeholder('Choose tags')
                            ->alwaysVisible()
                            ->multiple()
                            ->searchResultsUsing(self::tagsMatching(...))
                            ->optionLabelsUsing(self::tagLabels(...))
                            ->queryUsing(fn (Builder $products, array $tags) => $products->whereHas('tags', fn (Builder $query) => $query->whereKey($tags))),
                    ]);
                }
            });
    }

    /**
     * The first 50 tags whose name holds the search, by name.
     *
     * @return array<string>
     */
    private static function tagsMatching(string $search): array
    {
        return self::labels(Tag::query()->whereLike('name', "%{$search}%")->orderBy('name')->limit(50)->get());
    }

    /**
     * The chosen tags that still exist.
     *
     * @param  list<string>  $ids
     * @return array<string>
     */
    private static function tagLabels(array $ids): array
    {
        return self::labels(Tag::query()->findMany($ids));
    }

    /**
     * @param  Collection<int, Tag>  $tags
     * @return array<string>
     */
    private static function labels(Collection $tags): array
    {
        return $tags->mapWithKeys(fn (Tag $tag): array => [$tag->id => $tag->name])->all();
    }
}
```

Your `queryUsing` function narrows the list's query. Here it keeps the products that have one of the chosen tags.

The `multiple` method lets the user choose several tags. The `alwaysVisible` method keeps the filter on the page, so the user doesn't have to pick it from **Add filter** first.

The `searchResultsUsing` method finds tags as the user types. You also need `optionLabelsUsing`, which returns the names of tags that are already chosen, such as when someone follows a link to the filtered list.

If there are only a few choices, you may pass their values and labels to `options` instead:

```php title="app/Providers/AdminPanelProvider.php"
private static function featuredTags(): SelectFilter
{
    return SelectFilter::query('tagged')
        ->options(['1' => 'Wireless', '4' => 'Gift idea'])
        ->queryUsing(fn (Builder $products, array $tags) => $products->whereHas('tags', fn (Builder $query) => $query->whereKey($tags)));
}
```

## Available methods

These methods arrange the list and extend the resources on a panel.

| Option | Method | Does |
|---|---|---|
| List | `table`, `tabs` | Define columns and switch between subsets. |
| Header | `indexHeaderActions` | Run an action without a record. |
| Scope | `scopedQuery` | Query the records this user can reach. |
| Files | `ImportAction`, `ExportAction` | Place the file actions in a header of your own. |
| Rows | `recordActions`, `toolbarActions` | Choose row and bulk actions. |
| Summaries | `headerWidgets`, `footerWidgets`, `on` | Put widgets above or below the list. |
| Empty list | `emptyStateHeading`, `emptyStateDescription`, `emptyStateIcon`, `emptyStateActions` | Explain an empty table and offer a header action. |
| Width | `maxContentWidth` | Change the width of the resource's pages. |
| Modals | `isSimple`, `slideOver`, `modalWidth` | Create and edit over the list. |
| Repeat entry | `withoutCreateAnother` | Hide **Create and add another**. |
| Several resources | `resourcesUsing` | Extend each resource on the panel. |
| Column | `addColumns`, `TextColumn::loaded` | Load values for the listed records. |
| Visibility | `toggleable`, `toggleableHiddenByDefault` | Let users choose when the column appears. |
| List action | `addHeaderActions`, `ResourceAction` | Act on a list. |
| Record action | `addRecordActions`, `addRecordHeaderActions`, `Action` | Act on a row or record page. |
| Selection | `addBulkActions`, `BulkAction`, `atomic` | Act on the selected records, all or none if you choose. |
| Permission | `ability` | Choose the policy check. |
| Feedback | `successNotificationTitle`, `failureNotificationTitle` | Set the result messages. |
| Filter | `addFilters`, `SelectFilter::query` | Filter the list by related records. |
| Text | `label`, `placeholder` | Set column or filter text. |
| Choices | `multiple`, `alwaysVisible`, `promoted`, `options` | Allow several values, keep the filter visible, put it beside the search or supply choices. |
| Search | `searchResultsUsing`, `optionLabelsUsing` | Search for choices and name the chosen ones. |
