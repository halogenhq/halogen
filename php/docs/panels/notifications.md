# Notifications

Show a message after an action, keep messages for a user and reach the tabs they have open.

## Introduction

A notification is a short message for the user. You create one with a title:

```php preview="An info toast titled Saved."
use Halogen\Notification;

$notification = Notification::make('Saved');
```

There are three ways to deliver it:

- **As a toast**, for the person whose click caused it. It appears in a corner and goes away by itself.
- **To the bell**, for a message the user should find later. It stays in your database until they remove it.
- **To open tabs**, for something that just happened. The user sees a toast in every tab they have open.

You may change [how the message looks](#options) in the same way for all three.

## Showing a toast

### After an action

Most toasts come from an [action](../actions/index.md). Return one with `ActionResult::success`, or with `ActionResult::danger` if something went wrong:

```php title="app/Admin/Actions/MarkAsShipped.php"
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;

/** @extends Action<Order> */
final class MarkAsShipped extends Action
{
    public function ability(): string
    {
        return 'ship';
    }

    public function handle(Order $order): ActionResult
    {
        $order->forceFill(['status' => OrderStatus::Shipped, 'shipped_at' => now()])->save();

        return ActionResult::success("Order #{$order->number} shipped.");
    }
}
```

If you need more than a title, pass a whole notification to `ActionResult::notify`.

### From other code

In a hook or a handler, use the `send` method. In this example, someone saves a product that has no stock left:

```php title="app/Admin/ProductResource.php"
use App\Enums\ProductStatus;
use Halogen\Notification;
use Halogen\Schema\Status;
use Illuminate\Database\Eloquent\Model;

#[\Override]
public function afterSave(Model $product): void
{
    if ($product->status === ProductStatus::Active && $product->stock === 0) {
        Notification::make("{$product->name} is out of stock")
            ->body('The store shows it as sold out until you restock it.')
            ->status(Status::Warning)
            ->send();
    }
}
```

You may send several during one request. They appear on the next page, in the order you sent them.

Outside a request of the panel, such as in a queued job, there is no page to show it on, so `send` does nothing. Use the bell or a broadcast there.

If a save fails, the user sees a toast without any work of yours. You may [change its text](index.md#errors). Validation errors appear on the fields instead.

### Moving the toasts

By default, toasts appear at the bottom of the page, at the end of the line: on the right in English, and on the left in Arabic. You may move them using `notificationsPosition`:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Schema\NotificationsPosition;

->notificationsPosition(NotificationsPosition::TopCenter);
```

Choose the top or the bottom, and the start, the center or the end.

## Designing a notification

### Status

The status gives a notification its icon and color. By default it is an info message, and you may change that using `status`. Use success for something that worked:

```php preview="A success toast titled Order #10263 shipped."
use Halogen\Notification;
use Halogen\Schema\Status;

return Notification::make('Order #10263 shipped.')->status(Status::Success);
```

Use warning for something that needs attention soon:

```php preview="A warning toast titled Pulse Sport Earbuds is out of stock."
return Notification::make('Pulse Sport Earbuds is out of stock')->status(Status::Warning);
```

And danger for something that failed:

```php preview="A danger toast titled Order #10263 could not be shipped."
return Notification::make('Order #10263 could not be shipped')->status(Status::Danger);
```

### Body

You may add more text below the title using `body`:

```php preview="An info toast titled Stock received with the body Added 20 units of Pulse Sport Earbuds."
return Notification::make('Stock received')->body('Added 20 units of Pulse Sport Earbuds.');
```

If part of the text should stand out, use a `Markdown` instead. Halogen turns the Markdown into HTML on the server and removes anything unsafe, so you may include text that users wrote. In this example, the `color` method also gives the toast a colored background:

```php preview="An info-tinted Gift order toast with order number #10263 in bold in its body."
use Halogen\Form\Markdown;
use Halogen\Schema\Color;

return Notification::make('Gift order')
    ->body(Markdown::make('Order **#10263** asks for gift wrap.'))
    ->color(Color::Info);
```

### Icon

You may replace the icon of the status using `icon`, and its color using `iconColor`:

```php preview="An Order #10263 shipped toast with a truck icon in the primary color."
use Halogen\Schema\Icon;

return Notification::make('Order #10263 shipped')->icon(Icon::Truck)->iconColor(Color::Primary);
```

### Duration

By default, a toast closes by itself after five seconds. A danger one stays until the user closes it, since it often says that something wasn't saved. To choose the time yourself, use the `duration` method, in seconds:

```php
return Notification::make('Saved')->duration(10);
```

If the user must not miss a toast of another status, you may keep it open until they close it using `persistent`:

```php preview="A success toast titled Price list ready with a Download link and a close button."
use Halogen\NotificationAction;

return Notification::make('Price list ready')
    ->status(Status::Success)
    ->persistent()
    ->actions([NotificationAction::make('Download')->url('/admin/price-list.csv')]);
```

### Links and buttons

You may add actions below the message using `actions`. Each one has a label. It may open an address with `url`, close the toast with `close` or [run an action](#running-an-action-from-a-notification):

```php preview="A success toast titled Order #10263 created with a View order link and a Dismiss button."
return Notification::make('Order #10263 created')
    ->status(Status::Success)
    ->actions([
        NotificationAction::make('View order')->url('/admin/orders/10263'),
        NotificationAction::make('Dismiss')->button()->close(),
    ]);
```

An address may be a path of your application, or start with `https`, `http`, `mailto` or `tel`. Halogen refuses anything else.

By default, an action is a link. You may make it a `button` or an `iconButton`, and turn it back using `link`. You may also set its `icon` and `tooltip`, and open the address in another tab with `openUrlInNewTab`:

```php preview="A toast titled Order #10263 was cancelled with a Refund button and a printer icon in the primary color."
return Notification::make('Order #10263 was cancelled')->actions([
    NotificationAction::make('Refund')->url('/admin/orders/10263/edit')->button(),
    NotificationAction::make('Print')
        ->url('/admin/orders/10263/print')
        ->openUrlInNewTab()
        ->icon(Icon::Printer)
        ->iconButton()
        ->color(Color::Primary)
        ->tooltip('Print the order'),
]);
```

The `color` method changes a link or an icon button. A button keeps its neutral color. An icon button still needs a label, because people who use a screen reader hear it.

### Running an action from a notification

A button may also run an [action](../actions/index.md) of a resource on a record, using `runUrl`, which takes the address that the resource's own `runUrl` gives. The action must be one of the resource's record actions. In this example, the user ships the order without opening it:

```php
use App\Admin\Actions\MarkAsShipped;
use App\Admin\OrderResource;

Notification::make("Order #{$order->number} created")
    ->status(Status::Success)
    ->actions([
        NotificationAction::make('Ship now')
            ->button()
            ->runUrl(OrderResource::runUrl($order, MarkAsShipped::class))
            ->close(),
    ])
    ->send();
```

Halogen checks that the user may run the action when they press the button, and shows its result. The action's rate limit applies too. The first message stays open unless you add `close`.

It runs at once, without a confirmation or a form, so only use it for actions that need neither. An action that [requires a version](../actions/results-and-undo.md#requiring-the-version-the-user-saw) doesn't work here either, because a message doesn't say which version the user saw. `runUrl` throws an exception for it, and for an action with a form.

## Keeping notifications in the bell

A bell in the top bar shows how many messages the user hasn't read. It opens a list where they can read, mark and remove them. The list loads 20 messages at a time, the latest first.

The messages are in your database. To create the table, run this command:

```sh
php artisan make:notifications-table
```

It writes a migration. If you don't have a panel yet, `php artisan halogen:install --notifications` writes one with a bell and the migration.

If the keys of your users are UUIDs, write `uuidMorphs` in place of `morphs` in the migration, and `ulidMorphs` for ULIDs. Otherwise PostgreSQL refuses the messages.

Run `php artisan migrate`, then add the bell to the panel using `databaseNotifications`:

```php title="app/Providers/AdminPanelProvider.php"
->databaseNotifications();
```

Halogen uses the bell too. It tells users when an [import](../resources/importing.md), a [queued export](../resources/exporting.md) or a [queued action](../actions/queued-actions.md) is done, and when a colleague [mentions them](collaboration.md#discussions). A panel with one of these features needs the bell. Without it, the panel shows an error while `APP_DEBUG` is on.

### Sending to a user

You may store the notification for one user at once using the `sendToDatabase` method:

```php title="app/Notifications/StockAlerts.php"
use App\Admin\ProductResource;
use App\Models\Product;
use App\Models\User;
use Halogen\Notification;
use Halogen\NotificationAction;
use Halogen\Schema\Icon;
use Halogen\Schema\Status;

public static function lowStock(User $admin, Product $product): void
{
    Notification::make("{$product->name} is running low")
        ->body("{$product->stock} left in stock.")
        ->status(Status::Warning)
        ->icon(Icon::Package)
        ->actions([
            NotificationAction::make('Restock')->url(ProductResource::editUrl($product))->markAsRead(),
        ])
        ->sendToDatabase($admin);
}
```

This is how it looks:

```php preview="A warning toast titled Pulse Sport Earbuds is running low, with a package icon, 5 left in stock and a Restock link."
return Notification::make('Pulse Sport Earbuds is running low')
    ->body('5 left in stock.')
    ->status(Status::Warning)
    ->icon(Icon::Package)
    ->actions([
        NotificationAction::make('Restock')->url('/admin/products/pulse-sport-earbuds/edit')->markAsRead(),
    ]);
```

The link here also calls `markAsRead`, so the message counts as read once the user follows it. For the opposite, use `markAsUnread`. In this example, **Later** closes the toast, and the message still counts as unread in the bell:

```php
return Notification::make('Order #10263 needs a second look')->actions([
    NotificationAction::make('Open order')->url('/admin/orders/10263')->markAsRead(),
    NotificationAction::make('Later')->markAsUnread()->close(),
]);
```

### Sending to many users

If you write to a whole team, you may let the queue do the work using `queueToDatabase`:

```php title="app/Notifications/StockAlerts.php"
use App\Enums\Role;

public static function soldOut(Product $product): void
{
    Notification::make("{$product->name} sold out")
        ->status(Status::Danger)
        ->queueToDatabase(User::query()->where('role', Role::Admin)->get());
}
```

You need a running [queue worker](../production/queues-and-files.md). If you call it inside a database transaction, the messages go out once the transaction is saved.

Each user may read the message in their own language. Pass the title and the body as closures that call `__()`, and implement Laravel's `HasLocalePreference` on your `User` model. Halogen runs the closures once for each user, in the language they prefer.

### Using a Laravel notification

You may already have a Laravel notification that sends an email. To show it in the bell as well, send it over Laravel's `database` channel, with Halogen's type and a notification of Halogen's as its data:

```php title="app/Notifications/OrderCancelled.php"
use App\Models\Order;
use App\Models\User;
use Halogen\Notification as Message;
use Halogen\Schema\Status;
use Illuminate\Notifications\Messages\MailMessage;
use Illuminate\Notifications\Notification;

final class OrderCancelled extends Notification
{
    public function __construct(private readonly Order $order) {}

    /** @return list<string> */
    public function via(User $user): array
    {
        return ['mail', 'database'];
    }

    public function toMail(User $user): MailMessage
    {
        return (new MailMessage)->line("Order #{$this->order->number} was cancelled.");
    }

    public function databaseType(User $user): string
    {
        return Message::TYPE;
    }

    /** @return array<string, mixed> */
    public function toDatabase(User $user): array
    {
        return Message::make("Order #{$this->order->number} was cancelled")
            ->status(Status::Danger)
            ->toArray();
    }
}
```

### Refreshing the count

By default, the bell asks the server for the number of unread messages every 30 seconds. You may change this using `databaseNotificationsPollingInterval`:

```php title="app/Providers/AdminPanelProvider.php"
->databaseNotifications()
->databaseNotificationsPollingInterval(60);
```

To ask only when the user opens another page, use `withoutDatabaseNotificationsPolling`:

```php title="app/Providers/AdminPanelProvider.php"
->databaseNotifications()
->withoutDatabaseNotificationsPolling();
```

### Moving the bell

You may move the bell from the top bar to the sidebar, above the user menu, using `databaseNotificationsPosition`:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Schema\DatabaseNotificationsPosition;

->databaseNotifications()
->databaseNotificationsPosition(DatabaseNotificationsPosition::Sidebar);
```

### Removing old messages

The table grows over time. You may delete the messages that users have read with a scheduled task:

```php title="routes/console.php"
use Illuminate\Notifications\DatabaseNotification;
use Illuminate\Support\Facades\Schedule;

Schedule::call(fn () => DatabaseNotification::query()->where('read_at', '<', now()->subDays(90))->delete())
    ->name('prune-notifications')
    ->daily();
```

Messages that nobody has read stay, because the task looks at the date they were read.

### Testing

You may check who received a message without storing it:

```php title="tests/Feature/SoldOutTest.php"
use App\Enums\Role;
use App\Models\Product;
use App\Models\User;
use App\Notifications\StockAlerts;
use Illuminate\Support\Facades\Notification;
use Tests\TestCase;

it('tells the admins of a product that sold out', function () {
    /** @var TestCase $this */
    Notification::fake();
    $admin = User::factory()->create(['role' => Role::Admin]);
    $staff = User::factory()->create(['role' => Role::Staff]);
    $product = Product::query()->firstOrFail();

    StockAlerts::soldOut($product);

    $this->assertDatabaseNotificationSent($admin, "{$product->name} sold out");
    $this->assertDatabaseNotificationNotSent($staff);
});
```

## Reaching open tabs

A broadcast shows a toast in every tab where the user has the panel open, whichever page they are on. The panel must be [connected to a socket server](realtime.md#set-up):

```php title="app/Providers/AdminPanelProvider.php"
->databaseNotifications()
->broadcasting();
```

A user who has closed the panel never sees a broadcast. If the message matters, store it first, then send it with `broadcast`. The bell's count is updated at the same moment:

```php title="app/Notifications/LiveStock.php"
use App\Admin\ProductResource;
use App\Models\Product;
use App\Models\User;
use Halogen\Notification;
use Halogen\NotificationAction;
use Halogen\Schema\Icon;
use Halogen\Schema\Status;

/** Tells the admin that a product has five units or fewer left, at once and in their bell. */
public static function low(User $admin, Product $product): void
{
    $low = Notification::make("{$product->name} is running low")
        ->body("{$product->stock} left in stock.")
        ->status(Status::Warning)
        ->icon(Icon::Package)
        ->actions([
            NotificationAction::make('Restock')->url(ProductResource::editUrl($product))->markAsRead(),
        ]);

    $low->sendToDatabase($admin);
    $low->broadcast($admin);
}
```

If the broadcast fails, the stored message is still there.

Each broadcast goes to one user, on a channel that nobody else can read. To reach several, pass them all:

```php title="app/Notifications/LiveStock.php"
use App\Enums\Role;

/** Tells every admin who has the panel open that a product sold out. */
public static function soldOut(Product $product): void
{
    Notification::make("{$product->name} sold out")
        ->status(Status::Danger)
        ->broadcast(User::query()->where('role', Role::Admin)->get());
}
```

You may test a broadcast like this:

```php title="tests/Feature/LiveSoldOutTest.php"
use App\Enums\Role;
use App\Models\Product;
use App\Models\User;
use App\Notifications\LiveStock;
use Halogen\Events\NotificationBroadcast;
use Illuminate\Support\Facades\Event;
use Tests\TestCase;

it('shows the admins that a product sold out', function () {
    /** @var TestCase $this */
    Event::fake([NotificationBroadcast::class]);
    $admin = User::query()->where('role', Role::Admin)->firstOrFail();
    $product = Product::query()->firstOrFail();

    LiveStock::soldOut($product);

    $this->assertNotificationBroadcast($admin, "{$product->name} sold out");
});
```

## Available methods

These belong to a notification:

| Option | Method | Does |
|---|---|---|
| Title | `Notification::make` | Create a notification. |
| Status | `status` | Set its meaning, which gives the icon and color. |
| Body | `body` | Add plain text or Markdown. |
| Background | `color` | Give it a colored background. |
| Icon | `icon`, `iconColor` | Replace the icon or its color. |
| Time | `duration`, `persistent` | Close it after a time, or only when the user does. |
| Actions | `actions` | Add links and buttons. |
| Toast | `send` | Show it on the next page. |
| Bell | `sendToDatabase`, `queueToDatabase` | Store it at once or from the queue. |
| Open tabs | `broadcast` | Show it in every open tab of a user. |

These belong to an action of a notification:

| Option | Method | Does |
|---|---|---|
| Label | `NotificationAction::make` | Set the text. |
| Address | `url`, `openUrlInNewTab` | Open a page. |
| Record action | `runUrl` | Run an action of a resource. |
| Bell | `markAsRead`, `markAsUnread` | Change whether the message counts as read. |
| Closing | `close` | Close the toast. |
| Look | `button`, `link`, `iconButton`, `icon`, `color`, `tooltip` | Choose how it appears. |

These belong to the panel:

| Option | Method | Does |
|---|---|---|
| Toasts | `notificationsPosition` | Move the toasts. |
| Bell | `databaseNotifications`, `databaseNotificationsPosition` | Add the bell and place it. |
| Count | `databaseNotificationsPollingInterval`, `withoutDatabaseNotificationsPolling` | Choose how often the bell asks, or stop it. |
