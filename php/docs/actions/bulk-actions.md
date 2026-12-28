# Bulk Actions

Run an action on every record your team selects, and report which ones stayed behind.

## Introduction

A bulk action runs on the records that your team selects in a list. They can ship twenty orders at once instead of opening each one.

Extend `BulkAction`. For each selected order, Halogen asks the policy's method that `ability` names, then calls `handle` if the user may ship it:

```php title="app/Admin/Actions/MarkSelectedAsShipped.php"
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Schema\Icon;

/** @extends BulkAction<Order> */
final class MarkSelectedAsShipped extends BulkAction
{
    public function ability(): string
    {
        return 'ship';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Mark as shipped')
            ->icon(Icon::Truck)
            ->deselectRecordsAfterCompletion();
    }

    public function handle(Order $order): void
    {
        $order->forceFill(['status' => OrderStatus::Shipped, 'shipped_at' => now()])->save();
    }
}
```

Orders that the user may not ship are skipped, and the others go through. The `deselectRecordsAfterCompletion` method clears the checkboxes at the end.

The button, the modal and the fields work as they do in [any other action](index.md).

## Adding the action to the list

Pass the class to `toolbarActions` on the table. Your list replaces the default one, so add **Delete** again if you want to keep it:

```php title="app/Admin/OrderResource.php" preview="An orders list with one order selected, and a selection bar over the header offering Mark as shipped and Delete."
use App\Admin\Actions\MarkSelectedAsShipped;
use Halogen\Action\ActionGroup;
use Halogen\Action\DeleteBulkAction;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

return Table::make([
    TextColumn::make($order->number),
])->toolbarActions([
    MarkSelectedAsShipped::class,
    ActionGroup::make([DeleteBulkAction::make()]),
]);
```

When your team selects a record, a bar with the bulk actions covers the column names. Each action has a button of its own, even if you put it in a group. Red actions come last. If there isn't room for all of them, the rest go in a **More** menu. To clear the selection, the user presses the cross or Escape.

### Limiting the selection

A list shows checkboxes when it has a bulk action. If a [row action reads the selection](#reading-the-selection-from-a-row), you may show them without one using `selectable` on the table.

By default, your team may select up to 1,000 records. You may change this using `maxSelectableRecords`. A page can't hold more records than the limit. If yours is below 100, choose smaller pages too:

```php title="app/Admin/OrderResource.php"
return Table::make([
    TextColumn::make($order->number),
])->paginated([10, 25, 50])
    ->maxSelectableRecords(50);
```

### Selecting every match

When someone selects a whole page, the bar offers to select every record that matches the search and filters. They may still leave some out. The action then runs on the records that match at that moment, not on those that matched when the page loaded.

If you change the list's filters in your code while someone has the page open, their filter may be gone. The action would then run on more records than they saw, so Halogen runs it on none and asks them to check the filters. The same happens with a filter that the user isn't allowed to see.

You may remove the offer using `selectCurrentPageOnly` on the table. Your team may still select rows on several pages. See [Limiting bulk selection](../tables/sorting-and-pagination.md#limiting-bulk-selection) for an example.

## Checking each record

Halogen takes the records one by one, in the order they were selected. If every match is selected, it goes by their keys. It only runs the action on a record that the user can still see, and for which the action is visible, enabled and allowed.

Each record gets a transaction of its own, which locks it before access is checked.

If you use `requiresVersion`, a record that [changed since the user selected it](results-and-undo.md#requiring-the-version-the-user-saw) is skipped. This doesn't work when every match is selected.

:::warning
After 20 seconds, Halogen doesn't start on another record. It finishes the current one and leaves the rest as they were. If a run may take longer, [put it on the queue](queued-actions.md).

This limit doesn't apply when you [change all records or none](#changing-all-records-or-none) or [handle the selection in one call](#handling-the-selection-in-one-call).
:::

### Skipping a record

Your handler may find that a record needs nothing, or can't be changed. Throw `Skip` to leave it out, or `Fail` to report a problem. Both take the reason:

```php title="app/Admin/Actions/RefundSelected.php"
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Fail;
use Halogen\Action\Skip;

public function handle(Order $order): void
{
    if ($order->status === OrderStatus::Pending) {
        throw new Skip('waiting for payment');
    }
    if ((float) $order->total === 0.0) {
        throw new Fail('nothing to refund');
    }

    $order->forceFill(['status' => OrderStatus::Cancelled])->save();
}
```

The toast groups the records by reason. It shows up to three reasons, with up to three records for each, and counts the others.

`Skip` and `Fail` are exceptions in the `Halogen\Action` namespace. Any other exception also counts as a failure. If it's an HTTP exception with a status such as `409`, its message is the reason. If not, Laravel reports it and the toast gives no reason.

### Understanding the result

Each selected record ends in one of four outcomes. You'll see these names in [events](../reference/events.md) and [tests](../testing/actions-and-accounts.md):

| Outcome | What happened |
|---|---|
| `Outcome::Succeeded` | Your handler finished. |
| `Outcome::Rejected` | A check refused the record, or your handler skipped it. |
| `Outcome::Failed` | Your handler threw an exception. |
| `Outcome::NotAttempted` | The run stopped before this record, or its work was rolled back. |

### Changing the message

By default, the toast counts the records. You may set its title using `successNotificationTitle` for a run where every record went through, and `failureNotificationTitle` for one where some didn't:

```php title="app/Admin/Actions/MarkSelectedAsShipped.php"
use Halogen\Action\Definition;
use Halogen\Schema\Icon;

public function definition(Definition $action): Definition
{
    return $action->icon(Icon::Truck)
        ->successNotificationTitle('The carrier has every order')
        ->failureNotificationTitle('Some orders stayed behind');
}
```

The reasons still appear below the title. To change the default titles in the whole panel, [translate](../panels/languages.md) `bulk_actions.ran` and `bulk_actions.ran_and_skipped`.

## Changing all records or none

Sometimes a change should reach every record or none of them. For example, a sale should start for all its products at once. You may run the whole selection in one transaction using `atomic`:

```php title="app/Admin/Actions/Discount.php"
use Halogen\Action\Input;

final readonly class Discount implements Input
{
    public function __construct(public int $percent) {}
}
```

```php title="app/Admin/Actions/PutOnSale.php" preview="A Put on sale modal for one selected product with a required Discount field in percent."
use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\Fail;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Halogen\Schema\Icon;

/** @extends BulkAction<Product, Discount> */
final class PutOnSale extends BulkAction
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::Percent)
            ->schema(Discount::class, fn (Columns $input): array => [
                TextInput::make($input->percent)->label('Discount')->required()->minValue(5)->maxValue(70)->suffix('%'),
            ])
            ->atomic()
            ->failureNotificationTitle("The sale didn't start");
    }

    public function handle(Product $product, Discount $input): void
    {
        if ($product->status !== ProductStatus::Active) {
            throw new Fail("{$product->name} isn't in the store");
        }

        $product->forceFill(['sale_price' => round((float) $product->price * (100 - $input->percent) / 100, 2)])->save();
    }
}
```

If one product fails, Halogen takes back the discounts it already saved. A product that is only skipped or refused doesn't stop the others.

This only covers your database. It can't take back an email or a payment.

## Handling the selection in one call

If you need all the records together, for example to send one email to many customers, Extend `BulkCollectionAction` and list it like any bulk action. The handler receives a list and returns one [result](results-and-undo.md):

```php title="app/Admin/Actions/EmailCustomers.php"
use App\Mail\Announcement;
use App\Models\Customer;
use Halogen\Action\ActionResult;
use Halogen\Action\BulkCollectionAction;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Mail;

/** @extends BulkCollectionAction<Customer, Message> */
final class EmailCustomers extends BulkCollectionAction
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Email')->icon(Icon::Mail)->schema(Message::class, fn (Columns $input): array => [
            TextInput::make($input->subject)->required()->maxLength(150),
            Textarea::make($input->text)->required(),
        ]);
    }

    /** @param Collection<int, Customer> $records */
    public function handle(Collection $records, Message $input): ActionResult
    {
        Mail::to(Auth::user())
            ->bcc($records)
            ->queue(new Announcement($input->subject, $input->text));

        return ActionResult::success("Customers queued for delivery: {$records->count()}.");
    }
}
```

```php title="app/Admin/Actions/Message.php"
use Halogen\Action\Input;

final readonly class Message implements Input
{
    public function __construct(public string $subject, public string $text) {}
}
```

The list only holds the customers that this user may write to. All of them are in memory at once, so limit the selection if the records are large.

Your message is the whole toast, and it doesn't say how many records were left out. Without a message, the toast counts them as usual.

## Reading the selection from a row

An action on one record may also use the selection. For example, one product has the right category and your team wants to copy it to others. They select the others, then run the action on the product's own row.

You may put the selection in the action's input using `accessSelectedRecords`:

```php title="app/Admin/Actions/Selection.php"
use Halogen\Action\Input;

final readonly class Selection implements Input
{
    /** @param list<string> $products */
    public function __construct(public array $products = []) {}
}
```

```php title="app/Admin/Actions/CopyCategoryToSelected.php"
use App\Models\Product;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Icon;
use Illuminate\Support\Facades\Gate;

/** @extends Action<Product, Selection> */
final class CopyCategoryToSelected extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Copy category to selected')
            ->icon(Icon::FolderInput)
            ->requiresConfirmation()
            ->accessSelectedRecords(Selection::class, fn (Columns $input) => $input->products);
    }

    public function handle(Product $record, Selection $input): ActionResult
    {
        $copied = Product::query()
            ->whereIn('slug', $input->products)
            ->whereKeyNot($record->id)
            ->get()
            ->filter(fn (Product $product): bool => Gate::allows('update', $product))
            ->each(fn (Product $product) => $product->forceFill(['category_id' => $record->category_id])->save());

        return ActionResult::success("Products recategorized: {$copied->count()}.");
    }
}
```

:::warning
Halogen only checks access to the row's own product. Check each of the others yourself, as the example does.
:::

The input receives the keys used in the records' addresses, which are slugs here. In a page's header there's no list, so the selection is empty.

## Available methods

An action on a selection also has the [methods every action shares](index.md#available-methods) and the [methods for its modal](modals.md#available-methods).

| Option | Method | Does |
|---|---|---|
| Checkboxes | `selectable` | Show them on a table without a bulk action. |
| Limit | `maxSelectableRecords` | Change the limit of 1,000 records. |
| Current page | `selectCurrentPageOnly` | Remove the offer to select every matching record. |
| After the run | `deselectRecordsAfterCompletion` | Clear the selection. |
| One transaction | `atomic` | Change every record or none. |
| Version check | `requiresVersion` | Leave behind records that changed since they were selected. |
| Titles | `successNotificationTitle`, `failureNotificationTitle` | Change the toast's title. |
| Leaving out a record | `Skip`, `Fail` | Skip a record or report a problem, with a reason. |
| Selection in a row | `accessSelectedRecords` | Give a record action the selected keys. |
| Adding | `ActionGroup` | List bulk actions in the toolbar. |
