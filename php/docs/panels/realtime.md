# Realtime

Keep lists, forms and dashboards up to date while several people work in the panel.

## Introduction

If several people work in the panel, one of them may be looking at an order that another has just shipped. Turn on broadcasting, and open pages hear about the change and update themselves:

```php title="app/Providers/AdminPanelProvider.php"
->broadcasting();
```

This changes several things at once:

- A list shows a button that says how many records changed, and reloads when the user presses it.
- When a colleague saves, an open form updates the fields the user hasn't touched, and keeps what they typed.
- Counts in the sidebar stay up to date, and so do the widgets that you [connect to a model](#widgets).
- [Notifications](notifications.md#broadcast) may reach every tab that a user has open.
- Users see [who else has a record open](#presence).

Halogen never broadcasts the values of a record. It only says which records changed, who changed them and whether they were deleted. Each page then loads them again for its own user, so nobody receives a record they may not see.

## Setting up the server

Pages stay connected over a WebSocket to a server called Reverb, which is a package of Laravel's.

Install it with its two config files:

```bash
composer require laravel/reverb
php artisan reverb:install
```

The second command also adds the connection to your `.env` file. It looks like this:

```ini
BROADCAST_CONNECTION=reverb
REVERB_APP_ID=shop
REVERB_APP_KEY=shop-key
REVERB_APP_SECRET=shop-secret
REVERB_HOST=localhost
REVERB_PORT=8080
REVERB_SCHEME=http
```

Your application and Reverb must have the same ID, key and secret. Start Reverb and a [queue worker](../production/queues-and-files.md) beside your application:

```bash
php artisan reverb:start
php artisan queue:work
```

To see it work, open the panel in two tabs and ship an order in one of them. You may also send yourself a notification, which should appear in both:

```php title="app/Admin/ShippingNews.php"
use App\Models\Order;
use App\Models\User;
use Halogen\Notification;
use Halogen\Schema\Status;

final class ShippingNews
{
    /** Tells the admin who took the order that it left the warehouse. */
    public static function shipped(Order $order, User $admin): void
    {
        Notification::make("Order #{$order->number} shipped")
            ->status(Status::Success)
            ->broadcast($admin);
    }
}
```

If nothing arrives, check that the worker is running, then read about the connection in [Laravel's documentation](https://laravel.com/docs/broadcasting).

## Going to production

On your server, use the public address of Reverb. It should be encrypted, like the rest of your site:

```ini
REVERB_HOST=ws.example.com
REVERB_PORT=443
REVERB_SCHEME=https
```

Halogen adds this address to the panel's security policy. If a proxy in front of your application has a policy of its own, allow the address there under `connect-src`. In Reverb, allow the address of every panel, including the ones of your tenants.

Before a page may listen, it asks your application at `POST /admin/broadcasting/auth`. Make sure your proxy passes that request on with its cookies. In a panel with tenants, the tenant is part of the address, as in `/admin/acme/broadcasting/auth`.

The queue worker must run in production as well. If a broadcast fails, the record is saved all the same.

:::warning
The secret is for your server only. Never send it to the browser.
:::

## Updating lists

### Refreshing without asking

By default, the user decides when a list reloads, so rows don't move while they read. If your team works through a list together, you may reload it at once using the `autoRefresh` method:

```php title="app/Admin/OrderResource.php"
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
            TextColumn::make($order->number)->prefix('#')->searchable(),
            TextColumn::make($order->status)->badge(),
        ])
            // The team ships from this list together, and each sees the others' work go.
            ->autoRefresh();
    }
}
```

The list keeps its search, filters, order and page.

### Following changes outside the panel

Halogen knows about everything that is saved in the panel. It can't know about an order that a customer places in your store. To tell it, send an event of your own on a private channel:

```php title="app/Events/OrderPlaced.php"
use Illuminate\Broadcasting\PrivateChannel;
use Illuminate\Contracts\Broadcasting\ShouldBroadcast;

/** A customer placed an order at the storefront's checkout. */
final readonly class OrderPlaced implements ShouldBroadcast
{
    public function __construct(public int $orderId) {}

    public function broadcastOn(): PrivateChannel
    {
        return new PrivateChannel('storefront.orders');
    }
}
```

Then let the table listen for it using `liveOnChannel`:

```php title="app/Admin/OrderResource.php"
use App\Events\OrderPlaced;

public function table(Columns $order): Table
{
    return Table::make([
        TextColumn::make($order->number),
        TextColumn::make($order->status)->badge(),
    ])
        // Orders arrive from the storefront while the team works the list.
        ->liveOnChannel(OrderPlaced::class, 'storefront.orders');
}
```

:::warning
Everyone who may list these records receives the event, so only put the ID in it.
:::

In a panel with tenants, the channel's name must contain `{tenant}`, so that each tenant only hears its own events. You can't start a name with `halogen.` or `halogen-`.

### Asking at intervals

If your panel has no socket server, you may reload the list at intervals using `poll`:

```php title="app/Admin/ProductResource.php" preview="A Products list with a pause button above it."
public function table(Columns $product): Table
{
    return Table::make([
        TextColumn::make($product->name),
        TextColumn::make($product->stock),
    ])->poll(30)->pollingToggle();
}
```

The shortest interval is one second.

The `pollingToggle` method adds a button, so that a user may pause it while they read. The browser remembers it. It only works together with `poll`.

If the panel uses broadcasting but no socket server is set up, a list without an interval asks every 15 seconds. It doesn't do so when a connection that worked is lost.

Once the panel is connected to a socket server, its lists follow events instead, and the interval and the button have no effect. For changes that Halogen can't see, such as stock that another system updates, [send an event](#following-changes-outside-the-panel).

## Updating widgets

A widget reloads when records of a model change, if you name the model using `live`. In this example, the overview and the chart of orders by status follow the orders:

```php title="app/Admin/ShopDashboard.php"
use App\Admin\Widgets\OrdersByStatus;
use App\Admin\Widgets\RevenuePerWeek;
use App\Admin\Widgets\ShopOverview;
use App\Models\Order;
use Halogen\Dashboard;

final class ShopDashboard extends Dashboard
{
    public function ability(): string
    {
        return 'open-admin';
    }

    public function widgets(): array
    {
        return [
            ShopOverview::make()->eager()->live(Order::class),
            OrdersByStatus::make()->live(Order::class),
            RevenuePerWeek::make(),
        ];
    }
}
```

A table widget follows its own records without it. For numbers that don't come from a resource, use `poll` on the widget.

## Updating counts in the sidebar

A [count in the sidebar](navigation.md#showing-a-count) follows the records of its resource, so there is nothing to add:

```php title="app/Admin/OrderResource.php"
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\HasNavigationBadge;
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Schema\NavigationBadge;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Order> */
final class OrderResource extends Resource implements HasNavigationBadge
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
            TextColumn::make($order->number),
        ]);
    }

    public function navigationBadge(): ?NavigationBadge
    {
        $pending = $this->scopedQuery()->where('status', OrderStatus::Pending)->count();

        return $pending === 0 ? null : new NavigationBadge((string) $pending, Color::Warning);
    }
}
```

## Seeing who else is here

If two people have the same record open, each of them sees the picture and name of the other. You may choose what appears using `userNameUsing` and `userAvatarUsing`:

```php title="app/Providers/AdminPanelProvider.php"
use App\Models\User;

->broadcasting()
->userNameUsing(fn (User $user): string => "{$user->name} ({$user->role->name})")
->userAvatarUsing(fn (User $user): string => "/avatars/{$user->id}.png");
```

You may also show which field a colleague is in. Reverb allows it by default, with this setting:

```ini
REVERB_APP_ACCEPT_CLIENT_EVENTS_FROM=members
```

Only the name of the field is sent, never what someone types. A field that a policy or a condition may hide is never shown this way. Without this setting, users still see who has the record open.

### When a colleague saves

If a colleague saves the record that you are editing, the fields you haven't touched take their values. Your own typing stays. If you both changed the same field, **Review changes** lets you choose. The page about [editing records](../resources/editing-records.md#stale-saves) explains this further.

If someone deletes the record, the page says so.

To write in the same text at the same time, use [collaborative editing](collaboration.md).

## Available methods

These methods keep open pages up to date.

| Option | Method | Does |
|---|---|---|
| Broadcasting | `broadcasting` | Tell open pages about changes. |
| List | `autoRefresh` | Reload the list without asking the user. |
| Your own event | `liveOnChannel` | Follow changes outside the panel. |
| Interval | `poll`, `pollingToggle` | Reload at intervals, and let users pause it. |
| Widget | `live`, `poll` | Reload a widget when a model changes, or at intervals. |
| Identity | `userNameUsing`, `userAvatarUsing` | Choose how colleagues appear. |
