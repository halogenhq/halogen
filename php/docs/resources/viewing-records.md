# Viewing Records

Show a record read-only, give readers their own permission and move through a filtered list.

## Introduction

The View page lets your team read a record without opening it for editing. By default, it shows the fields of your `form` method, read-only:

```php title="app/Admin/OrderResource.php" preview="The View page for order 10263 with a read-only Number field and an Edit button."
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
}
```

## Letting someone read a record they can't edit

By default, only users who may `update` a record can view it. To let others read it, add a `view` ability to the policy.

For example, everyone on the team may read a shipped order, but only an admin may change it:

```php title="app/Policies/OrderPolicy.php"
use App\Models\Order;
use App\Models\User;
use Illuminate\Auth\Access\Response;

final class OrderPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, Order $order): bool
    {
        return true;
    }

    public function create(User $user): bool
    {
        return true;
    }

    public function update(User $user, Order $order): bool
    {
        return $user->isAdmin() || $order->status->isOpen();
    }

    public function delete(User $user, Order $order): Response
    {
        return $user->isAdmin()
            ? Response::allow()
            : Response::deny('Only an admin deletes an order.');
    }
}
```

The **Edit** button only appears for someone who may edit that order.

## Choosing what to show

A form often isn't the best way to read a record. You may give View its own layout, called an [infolist](../infolists/index.md), using the `infolist` method. Here the packing team sees the customer, the dates and each item:

```php title="app/Admin/OrderResource.php" preview="Order 10263 with a Shipped badge, the customer, total, dates, destination, two items and delivery notes."
use App\Models\Order;
use App\Models\OrderItem;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\RepeatableEntry;
use Halogen\Entries\TextEntry;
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

    public function infolist(Columns $order): Infolist
    {
        return Infolist::make([
            TextEntry::relationship($order->customer->name)->label('Customer'),
            TextEntry::enum($order->status)
                ->badge(),
            TextEntry::make($order->total)->money('USD'),
            TextEntry::make($order->placed_at)->label('Placed')->dateTime(),
            TextEntry::make($order->shipping_country)->label('Ships to'),
            TextEntry::make($order->shipped_at)->dateTime()->placeholder('Not shipped yet'),
            RepeatableEntry::relationship($order->items)
                ->label('Items')
                ->grid(2)
                ->schema(OrderItem::class, fn (Columns $item): array => [
                    TextEntry::make($item->quantity),
                    TextEntry::make($item->unit_price)->label('Each')->money('USD'),
                ])
                ->columnSpanFull(),
            TextEntry::make($order->notes)->placeholder('No notes')->columnSpanFull(),
        ])->columns(2);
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
}
```

Create and Edit keep using the form.

View is as wide as the [form](../forms/layout.md#limiting-the-width-of-the-form), so the page doesn't move when someone opens Edit. It takes the whole page when its sections sit side by side, or when it also shows [related records](managing-relationships.md), widgets or [tabs](record-pages.md).

## Adding actions above the record

By default, the header offers **Edit**, unless the record's [tabs](record-pages.md) already lead to the Edit page. You may replace the header's actions using the `viewHeaderActions` method. This example adds a link to the packing slip and keeps the Edit action beside it:

```php title="app/Admin/OrderResource.php" preview="Order 10263 with Packing slip and Edit buttons above the order number."
use App\Models\Order;
use Halogen\Action\EditAction;
use Halogen\Action\UrlAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Order> */
final class OrderResource extends Resource
{
    public function recordTitle(Columns $order): Column
    {
        return $order->number;
    }

    public function viewHeaderActions(Columns $order): array
    {
        return [
            // The store's site renders the slip for printing.
            UrlAction::make('Packing slip')
                ->icon(Icon::Printer)
                ->urlUsing(fn (Order $order): string => "/orders/{$order->number}/packing-slip")
                ->openUrlInNewTab(),
            EditAction::make(),
        ];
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
}
```

`UrlAction::make` makes a button that opens a link, and `urlUsing` builds its address from the record. The `openUrlInNewTab` method keeps the order open.

You may also put an [action](../actions/index.md) that changes the order here.

## Opening a record in a modal

If someone only needs a quick look at a record, you may let them stay on the list. Add a View action to the row's menu using `recordActions`, and call its `inModal` method:

```php title="app/Admin/CategoryResource.php" preview="The open row menu for Headphones offering View, Edit and Delete."
use App\Models\Category;
use Halogen\Action\ActionGroup;
use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Action\ViewAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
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
        ]);
    }

    public function table(Columns $category): Table
    {
        return Table::make([
            TextColumn::make($category->name)->searchable(),
        ])->recordActions([
            ActionGroup::make([
                ViewAction::make()->inModal(),
                EditAction::make(),
                DeleteAction::make(),
            ]),
        ]);
    }
}
```

In a [simple resource](listing-records.md#simple-resources), Create and Edit already open in modals. View still has its own page, even when this action opens a modal.

## Moving through the list

When someone opens an order from the list, they can go to the **Next record** (`J`) or the **Previous record** (`K`) without returning to it. This works on View and Edit, and continues onto the next page of the list.

The address of the page remembers the tab, search, filters, grouping, sort and [lens](lenses.md) in its [`list` parameter](../shared/records-and-queries.md), so the user may reload the page or share the link. Without this parameter, the buttons don't appear. They also don't appear on a [record store](custom-data-sources.md).

A user only moves between records they can reach in their tenant and [scope](../users/authorization.md). View skips orders they can't view, and Edit skips orders they can't update. If about 100 records in a row are skipped, Halogen stops looking in that direction.

### Reading your position

The header shows a position such as **2 of 40**. If there are more than 10,000 records, it leaves out the total. If the record is past the first 10,000, it leaves out the position too.

You may set a lower limit using the `countLimit` method on the [table](../tables/index.md). It applies to both numbers:

```php title="app/Admin/CustomerResource.php"
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$countedInPart = Table::make([
    TextColumn::make($customer->name),
])->countLimit(10_000);
```

If an order leaves the **Pending** tab while it's open, it has no position, but the user can still move to the records around it. For searches ordered by relevance, sorts with a function of your own and orders that the `query` method sets, they can only move through the first 1,000 records.

### Hiding the navigation buttons

If your team handles one record at a time, you may hide both buttons by returning `false` from `hasRecordNavigation`. You can then use `J` and `K` as shortcuts for your own actions:

```php title="app/Admin/CustomerResource.php"
public function hasRecordNavigation(): bool
{
    return false;
}
```

## Available methods

These methods control how your team reads a record.

| Option | Method | Does |
|---|---|---|
| Permission | `view`, `update` | Allow reading separately or use the edit permission. |
| Default layout | `form` | Show the form read-only. |
| Summary | `infolist` | Give View its own layout. |
| Header | `viewHeaderActions` | Choose the buttons above the record. |
| Link | `UrlAction`, `urlUsing`, `openUrlInNewTab` | Open a link built from the record. |
| Row | `recordActions`, `ViewAction`, `inModal` | Open View over the list. |
| Position | `countLimit` | Limit how far the table counts. |
| Navigation | `hasRecordNavigation` | Remove both buttons and their shortcuts. |
