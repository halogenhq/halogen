# Tabs & Saved Views

Give a queue its own tab and let people save the way they like to see a list.

## Introduction

Your team may open the orders list several times a day to find what needs packing. You may give such a queue a tab above the table. Pass a list of tabs to `tabs` and make each one with `Tab::make`:

```php title="app/Admin/OrderResource.php" preview="The Pending tab open between All and Shipped, with one pending order."
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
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
        return Form::make([TextInput::make($order->number)->required()]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([TextColumn::make($order->number)->searchable()])->tabs([
            Tab::make('all'),
            Tab::make('pending')->filter($order->status, OrderStatus::Pending),
            Tab::make('shipped')->filter($order->status, OrderStatus::Shipped),
        ]);
    }
}
```

These tabs are the same for everyone. If people want to keep a search or a sort of their own, let them [save a view](#saved-views).

## Choosing a tab's records

A tab without a condition shows every record. To show the records with one value, pass the column and the value to `filter`. For the records without a value, pass `null`.

If you need more than one value, pass a list. You may combine conditions, and a record must meet all of them. This tab holds the orders that still have to leave the warehouse:

```php title="app/Admin/OrderResource.php" preview="A Waiting to ship tab over two orders."
use App\Enums\OrderStatus;
use Halogen\Table\Tab;

Tab::make('to_ship')
    ->label('Waiting to ship')
    ->filter($order->status, [OrderStatus::Pending, OrderStatus::Processing])
    ->filter($order->shipped_at, null),
```

For any other condition, add it to the query using `queryUsing`. These tabs keep the values between two bounds:

```php title="app/Admin/OrderResource.php"
use Illuminate\Database\Eloquent\Builder;

Tab::make('medium')
    ->label('$100 to $500')
    ->queryUsing(fn (Builder $query) => $query->where('total', '>=', 100)->where('total', '<', 500)),
Tab::make('large')
    ->label('$500 and more')
    ->queryUsing(fn (Builder $query) => $query->where('total', '>=', 500)),
```

### Changing the query yourself

Some conditions depend on the time or on the user. In that case, change the query for each request using the same method. This tab shows the orders that have waited for more than three days:

```php title="app/Admin/OrderResource.php"
Tab::make('late')
    ->filter($order->shipped_at, null)
    ->queryUsing(fn (Builder $query) => $query->where('placed_at', '<', now()->subDays(3))),
```

You may also read the signed-in user with `Auth::user()`, to show the orders assigned to them, for example.

## Naming and counting

By default, a tab's text comes from its name. For example, `needs_review` becomes "Needs review". You may write your own using `label` and add an `icon`.

To show how many records are waiting, use `badgeCount`. The badge is gray unless you choose a `badgeColor`, and it stays gray while the tab is empty:

```php title="app/Admin/OrderResource.php" preview="A Pending tab with a clock and an amber count of 1."
use App\Enums\OrderStatus;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Table\Tab;

Tab::make('pending')
    ->filter($order->status, OrderStatus::Pending)
    ->icon(Icon::Clock)
    ->badgeCount()
    ->badgeColor(Color::Warning),
```

Halogen counts all the tabs in one query after the page opens, so a slow count doesn't hold up the list. If the table has a [count limit](sorting-and-pagination.md#limiting-the-count), a badge stops there too. If the query fails, the tabs show no badges and Laravel reports the error.

## Opening another tab first

By default, the list opens on the first tab. To open another one, pass its name to `defaultTab`:

```php title="app/Admin/OrderResource.php" preview="The All tab open after the Pending tab, over three orders and their statuses."
use App\Enums\OrderStatus;
use Halogen\Table\Tab;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$orders = Table::make([TextColumn::make($order->number), TextColumn::make($order->status)])
    ->tabs([
        Tab::make('pending')->filter($order->status, OrderStatus::Pending),
        Tab::make('all'),
    ])
    ->defaultTab('all');
```

Use the tab's name here, not its label. If no tab has that name, the panel doesn't start.

The address of the page holds the open tab, so you may link to it from anywhere in your app, as in `/admin/orders?tab=pending`.

## Testing a tab

You may test that a tab holds the right records by opening it in a test:

```php title="tests/Feature/PendingTabTest.php"
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('holds the pending orders in the Pending tab', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $pending = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();
    $shipped = Order::query()->where('status', OrderStatus::Shipped)->firstOrFail();
    $tab = $this->panel()->resource(OrderResource::class)->tab('pending');

    $tab->search($pending->number)->index()->assertCanSeeTableRecords($pending);
    $tab->search($shipped->number)->index()->assertCanNotSeeTableRecords($shipped);
});
```

## Saving views

A saved view lets someone return to a list the way they left it. It keeps the search, filters, sort, grouping, tab, page size and column layout under a name. Your team finds their views in the **Views** menu:

```php title="app/Admin/OrderResource.php" preview="The open Views menu with Highest totals as the user’s default view and By country shared with the team."
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$totals = Table::make([
    TextColumn::make($order->number)->searchable(),
    TextColumn::make($order->shipping_country)->label('Ships to')->sortable(),
    TextColumn::make($order->total)->money('USD')->sortable(),
]);
```

The menu sits at the end of the tabs, or beside **Display** if the list has none. On a phone, it's under **Display**.

While a view is open, the menu shows its name. If the user changes the list, **Edited** shows beside the name. They may save the change into the view, or choose the view again to undo it.

The person who saved a view may rename, update or delete it. They may also make it the view that the list opens with. A link with a query string still opens what the link says.

If you remove a column or a filter from the table, a view that used it still works. Halogen leaves that part out.

### Setting up the store

Halogen keeps views in your database. The installer writes a panel that keeps them, and the migration when you pass `--saved-views`:

```sh
php artisan halogen:install --saved-views
```

If you have a panel already, publish the migration alone:

```sh
php artisan vendor:publish --tag=halogen-saved-views-migrations
```



Then create the table:

```sh
php artisan migrate
```

Finally, turn the views on for your panel using `savedViews`:

```php title="app/Providers/AdminPanelProvider.php"
->savedViews();
```

Every list in the panel then has a **Views** menu, and the [command palette](../panels/command-palette.md) finds the views from any page. The palette leaves out the views of a relation manager and of a [nested resource](../resources/nested-resources.md), whose list shows the records of one parent.

### Testing a view

You may save a view in a test. This one makes a view the default and checks that the list opens with it:

```php title="tests/Feature/DefaultViewTest.php"
use App\Admin\OrderResource;
use App\Enums\Role;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;

it('opens the list with the default view', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());

    $this->panel()->resource(OrderResource::class)->tab('pending')
        ->saveView('To pack', isDefault: true)
        ->assertRedirect('/admin/orders');

    get('/admin/orders')->assertRedirect('/admin/orders?tab=pending');
});
```

To change or delete a view, use `updateView` and `deleteView`.

### Sharing views with the team

By default, only the person who saved a view sees it. To let people share theirs, add `shareViews` to the resource's policy. Here, only admins may do so:

```php title="app/Policies/OrderPolicy.php"
public function shareViews(User $user): bool
{
    return $user->isAdmin();
}
```

Everyone who can open the list sees a shared view and may save a copy. Only the person who made the view can change it. If your panel has [tenants](../users/tenancy.md), a view stays within its own tenant.

## Leaving a list without views

If a list needs no views, you may remove the menu using `withoutSavedViews`.

With or without saved views, the browser remembers each user's last search, filters, sort and page. If a user has a default view, the list opens with that instead. To open the list fresh each time, use `withoutQueryPersistence`:

```php title="app/Admin/CustomerResource.php"
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$customers = Table::make([TextColumn::make($customer->name)])
    ->withoutSavedViews()
    ->withoutQueryPersistence();
```

## Available methods

| Option | Method | Does |
|---|---|---|
| Tabs | `tabs`, `Tab::make` | Show tabs above the table in the order you list them. |
| First tab | `defaultTab` | Open a tab other than the first. |
| Text | `label`, `icon` | Change a tab's text and add an icon. |
| One value | `filter` | Keep the records with this value. |

| Query | `queryUsing` | Change the query for the user or the time. |
| Count | `badgeCount`, `badgeColor` | Show the number of records and color its badge. |
| Views | `savedViews` | Let people save views on the panel's lists. |
| Sharing | `shareViews` | Decide who may share a view. |
| No views | `withoutSavedViews` | Remove the menu from one table. |
| No memory | `withoutQueryPersistence` | Forget the last search, filters, sort and page. |
