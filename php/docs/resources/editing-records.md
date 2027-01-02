# Editing Records

Change the Edit page, save a section on its own and handle two people editing the same record.

## Introduction

When someone opens a record for editing, Halogen checks the policy's `update` ability and fills the [resource's form](index.md) with the record's values. Create uses the same form, but you may [show different fields](../forms/conditional-fields.md) on each page.

By default, the Edit page offers **View** and **Delete** above the form. If the record's [tabs](record-pages.md) already lead to the View page, there is no **View** button. You may replace these actions using the `editHeaderActions` method. For example, your team may cancel an order while it's still open:

```php title="app/Admin/OrderResource.php"
use App\Admin\Actions\CancelOrder;
use App\Models\Order;
use Halogen\Action\DeleteAction;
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

    public function editHeaderActions(Columns $order): array
    {
        return [CancelOrder::class, DeleteAction::make()];
    }
}
```

```php title="app/Admin/Actions/CancelOrder.php"
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;
use Halogen\Schema\Icon;

/** @extends Action<Order, NoInput> */
final class CancelOrder extends Action
{
    public function ability(): string
    {
        return 'cancel';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::CircleX)->requiresConfirmation();
    }

    public function handle(Order $order): ActionResult
    {
        $order->forceFill(['status' => OrderStatus::Cancelled])->save();

        return ActionResult::success("Order #{$order->number} cancelled.");
    }
}
```

```php title="app/Policies/OrderPolicy.php" preview="Order 10265 with a Cancel order button and a menu above the Number field."
use App\Models\User;
use Illuminate\Auth\Access\Response;

public function cancel(User $user, Order $order): Response
{
    return $order->status->isOpen()
        ? Response::allow()
        : Response::deny('Only a pending or processing order is cancelled.');
}
```

Your list replaces the default one, so include **Delete** if you want to keep it. Here the policy checks the order's status before letting someone cancel it.

## Locking the form

Sometimes your team needs to open a record that nobody should change, such as a delivered order. The `formLocked` method returns the reason, which Halogen shows above a read-only form:

```php title="app/Admin/OrderResource.php" preview="Order 10042 with a warning that it was delivered above read-only Shipping country and Notes fields."
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;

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
            TextInput::make($order->shipping_country)->required()->maxLength(100),
            Textarea::make($order->notes)->nullable()->rows(3),
        ]);
    }

    public function formLocked(Model $order): ?string
    {
        return match ($order->status) {
            OrderStatus::Delivered => "This order was delivered, so it can't change.",
            OrderStatus::Cancelled => "This order was cancelled, so it can't change.",
            default => null,
        };
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->searchable(),
        ]);
    }
}
```

Return `null` to let the user edit the order.

What if the order is delivered while someone is typing? Halogen checks the lock again when they save, and refuses the save with a `409` response. The lock only covers the form. [Actions](../actions/index.md) still check their own permissions.

## Saving one section

If your team often changes one part of a long form, you may give that section its own Save button. Add `SaveSectionAction` to the section's `footerActions`:

```php title="app/Admin/ProductResource.php" preview="Pulse Sport Earbuds with a Save button beneath Price and Stock in the Pricing and inventory section."
use App\Models\Product;
use Halogen\Action\SaveSectionAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\RichEditor;
use Halogen\Form\Section;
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
        return Form::make([
            Section::make('Details')->schema([
                TextInput::make($product->name)->required()->maxLength(255),
                RichEditor::make($product->description)->nullable(),
            ]),
            Section::make('Pricing & inventory')
                ->columns(2)
                ->footerActions([SaveSectionAction::make()])
                ->schema([
                    TextInput::make($product->price)->prefix('$')->required()->minValue(0),
                    TextInput::make($product->stock)->required()->minValue(0)->suffix('units'),
                ]),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->searchable(),
        ]);
    }
}
```

The button only saves the fields in its section. Halogen validates them, runs the [save hooks](lifecycle-hooks.md) and checks for [conflicting edits](#stale-saves). The page stays open and keeps what the user typed in the other sections.

## Adding your own buttons

You may add a button that saves the form with some fields set, such as **Publish** beside **Save**. See [drafts and publishing](drafts-and-publishing.md).

## Adjusting the form width

By default, a form is up to [48 rem wide](../forms/layout.md#limiting-the-width-of-the-form). You may change this using the `maxWidth` method:

```php title="app/Admin/CustomerResource.php" preview="A form for Ethan Carter with Name, Email and Country in a limited width."
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Schema\Width;

$narrow = Form::make([
    TextInput::make($customer->name)->required()->maxLength(255),
    TextInput::make($customer->email)->email()->required()->unique(),
    TextInput::make($customer->country)->required()->maxLength(100),
])->maxWidth(Width::FourXl);
```

The form width and the [position of the buttons](creating-records.md#arranging-the-form) apply to both Create and Edit.

## Choosing where to go after saving

By default, the Edit page stays open. To open another page, such as the list, use the `editPageRedirect` method on the resource:

```php title="app/Admin/CustomerResource.php"
use Halogen\RedirectPage;
use Illuminate\Database\Eloquent\Model;

public function editPageRedirect(Model $customer): RedirectPage
{
    return RedirectPage::Index;
}
```

You may set the default for every resource using the `resourceEditPageRedirect` method on the panel. A resource's own choice wins over it:

```php title="app/Providers/AdminPanelProvider.php"
->resourceCreatePageRedirect(RedirectPage::View)
->resourceEditPageRedirect(RedirectPage::Index);
```

If the user opened the record from a list, they may press `J` to [open the next record](viewing-records.md#move-through-the-list) instead.

## Changing the confirmation

After a save, Halogen shows a notification. You may write your own. For example, a team that edits both drafts and published products may want to know when customers can see a change:

```php title="app/Admin/ProductResource.php" preview="A Product saved notification saying Pulse Sport Earbuds is live in the store."
use Halogen\Notification;
use Halogen\Schema\Status;

public static function saved(string $name, bool $isActive): Notification
{
    return Notification::make('Product saved')
        ->status(Status::Success)
        ->body($isActive ? "{$name} is live in the store." : $name);
}
```

Return it from the `savedNotification` method, which receives the saved product. To show no notification at all, return `null`:

```php title="app/Admin/ProductResource.php"
use App\Enums\ProductStatus;
use Illuminate\Database\Eloquent\Model;

#[\Override]
public function savedNotification(Model $product, Notification $notification): Notification
{
    return self::saved($product->name, $product->status === ProductStatus::Active);
}
```

## Saving automatically

The `autosave` method saves the form when the user stops typing. In this example, Halogen waits five seconds after the last change:

```php title="app/Admin/ProductResource.php"
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\RichEditor;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    public function autosave(): int
    {
        return 5;
    }

    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required()->maxLength(255),
            RichEditor::make($product->description),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->searchable(),
        ]);
    }
}
```

An [automatic save](../forms/drafts-and-autosave.md) runs the same checks as a manual one, but shows no success notification. It only works on Edit. On Create, the user still submits the form.

## Handling conflicting edits

Suppose Olivia and Sam both open the same order. Olivia adds a delivery note and saves first. Sam's form still shows the order as it was before.

When Sam saves, Halogen doesn't overwrite Olivia's note. If they changed different fields, the form combines their changes. If they both changed the note, Sam chooses **Keep mine** or **Use theirs**. An automatic save can ask the same question, and so can the window that [edits the option of a select](../forms/relationship-select.md#editing-the-chosen-record).

The **Delete** button of the page checks this too. If Olivia saved in the meantime, the order stays and Sam is asked to reload it.

### Counting saves

To notice another save, Halogen compares the record's `updated_at` and a hash of the fields and links on the form.

This is enough for most resources. But two quick saves can share the same `updated_at`, and the hash misses changes to values that aren't on the form.

If you need to notice every save, add a counter that starts at zero:

```php title="database/migrations/2026_12_24_000000_add_lock_version_to_orders_table.php"
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::table('orders', function (Blueprint $table): void {
            $table->bigInteger('lock_version')->default(0);
        });
    }

    public function down(): void
    {
        Schema::dropColumns('orders', 'lock_version');
    }
};
```

Then return the column from the `version` method of your resource:

```php title="app/Admin/OrderResource.php"
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Textarea;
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
            Textarea::make($order->notes)->nullable()->rows(3),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->searchable(),
        ]);
    }

    public function version(Columns $order): Column
    {
        return $order->lock_version;
    }
}
```

Halogen adds one to the counter on each save. If other code changes the same record, it must do this too. Leave the counter out of the form. To show it to your team, add it to the infolist or the table.

### Checking a version in an action

An action can also depend on what the user saw. For example, someone who issues a refund should look at the order again if its total has changed. The `requiresVersion` method refuses the action if the record has changed since the page was loaded:

```php title="app/Admin/Actions/RefundOrder.php"
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

/** @extends Action<Order, NoInput> */
final class RefundOrder extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label('Refund')
            ->icon(Icon::Undo2)
            ->color(Color::Danger)
            ->requiresConfirmation()
            ->requiresVersion();
    }

    public function handle(Order $order): null
    {
        return null;
    }
}
```

### Saving from your own code

Halogen's forms and tables send the version for you. If a form of your own saves to the panel, send `record.$version` in the `If-Match` header, exactly as you received it:

```js
const form = useForm({ notes: record.notes });

form.patch(url, { headers: { 'If-Match': record.$version } });
```

A save without the header gets a `428` and writes nothing. To write over whatever is there, send `*`. [Routes](../shared/routes.md#versions) has the other requests that need a version, such as the run of an action.

### Allowing one save to overwrite another

:::warning
When `hasVersionCheck` returns `false`, an older form may overwrite another person's changes. Only use this setting if the last save should win.
:::

If you added a counter, remove it from the resource before you turn off the check:

```php title="app/Admin/CustomerResource.php"
public function hasVersionCheck(): bool
{
    return false;
}
```

### Testing a conflict

To test a conflict, submit two edits with the same version. Sam should see Olivia's note, and the database should still hold it:

```php title="tests/Feature/ConflictTest.php"
use App\Admin\OrderResource;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Illuminate\Support\Facades\Session;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('writes nothing when another save came first', function () {
    /** @var TestCase $this */
    $olivia = User::query()->where('role', Role::Admin)->firstOrFail();
    $sam = User::query()->where('role', Role::Staff)->firstOrFail();
    $order = Order::query()->firstOrFail();
    $orders = $this->panel()->resource(OrderResource::class);

    actingAs($sam);
    $page = $orders->edit($order);
    $opened = $page->prop('record');
    $version = $page->prop('record.$version');

    Session::flush();
    actingAs($olivia);
    $orders->update($order, [...$opened, 'notes' => 'Gift wrap'], $version)->assertSaved();

    Session::flush();
    actingAs($sam);
    $orders->update($order, [...$opened, 'notes' => 'Leave at the door'], $version)
        ->assertInertiaFlash('conflict.theirs.notes', 'Gift wrap');

    expect($order->refresh()->notes)->toBe('Gift wrap');
});
```

## Available methods

These methods control the Edit page and its saves.

| Option | Method | Does |
|---|---|---|
| Permission | `update` | Decide who may edit the record. |
| Header | `editHeaderActions` | Replace View and Delete. |
| Lock | `formLocked` | Explain why the form is read-only and refuse updates. |
| Section | `footerActions`, `SaveSectionAction` | Save one section on Edit. |
| Own buttons | `saveButtons` on a form | Save the record with some fields set. |
| Width | `maxWidth` | Set the form's width. |
| Destination | `editPageRedirect`, `resourceEditPageRedirect` | Choose a page for this resource or the panel. |
| Confirmation | `savedNotification` | Change or omit the notification. |
| Automatic saves | `autosave` | Save by itself, so many seconds after a change. |
| Conflicts | `version`, `hasVersionCheck` | Use a counter or turn off version checks. |
| Action | `requiresVersion` | Check the version the user saw. |
