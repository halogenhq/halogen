# Results & Undo

Tell your team what an action did, send them somewhere, give them a file or a key, or let them take it back.

## Introduction

When an action finishes, your handler returns a result. The simplest one is a message, such as "Order #10265 cancelled." It appears as a toast in the corner of the page.

Return `ActionResult::success` with the text of a green toast. To add a body or choose the status, use `notify` with a `Notification`.

## Choosing the message

Not every run ends well. You may choose the message that fits:

- `danger` says that the action couldn't do its job. If the action has a window, it stays open with what the user typed, so they can correct it and try again, or cancel.
- `notify` lets you choose the status yourself.
- `none` says nothing.

```php title="app/Admin/Actions/CheckParcel.php"
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Notification;
use Halogen\Schema\Status;

/** @extends Action<Order> */
final class CheckParcel extends Action
{
    public function ability(): string
    {
        return 'view';
    }

    public function handle(Order $order): ActionResult
    {
        return match ($order->status) {
            OrderStatus::Pending => ActionResult::danger("The payment hasn't cleared yet."),
            OrderStatus::Shipped => ActionResult::notify(
                Notification::make('The parcel is already on its way.')->status(Status::Info),
            ),
            default => ActionResult::none(),
        };
    }
}
```

If you can't tell whether the work was done, such as when a payment provider doesn't answer, send a warning using `notify`. It closes the window, so nobody runs the action a second time by accident.

:::warning
A red toast doesn't undo what the handler already saved. To roll back, throw an exception.
:::

### Reporting work that's half done

Suppose the card was charged, but the carrier couldn't print a label. Neither "done" nor "failed" is true. You may list what worked and what didn't using `partial`. Each step is an `Action\Step` with the text to show:

```php title="app/Admin/Actions/ShipWithCarrier.php"
use Halogen\Action\Step;

return ActionResult::partial(
    completed: [Step::make('Charged the card')],
    incomplete: [Step::make('Printed the shipping label')->reason("The carrier's service is down")],
);
```

The toast is a warning titled "Done in part". You may explain why a step failed using `reason`. Save enough on the order to print the label later without charging the card again.

If your own code receives a result, `isPartial` tells you whether some steps are missing.

## Opening a page afterwards

You may send the user to another page using `redirect`. For an address outside the panel, use `redirectExternal`. To leave the panel open, add `openInNewTab`:

```php title="app/Admin/Actions/BookPickup.php"
use App\Models\Order;
use Halogen\Action\ActionResult;

public function handle(Order $order): ActionResult
{
    return ActionResult::success('Pickup booked.')
        ->redirectExternal("https://carrier.example/track/{$order->number}")
        ->openInNewTab();
}
```

Build addresses inside the panel with [resource links](../resources/labels-and-urls.md#linking). An external address must be a safe one, such as `https`. Any other scheme answers `500`.

## Downloading a file

If the action makes a file, call `downloads` in its definition and return `download`. This one writes a packing slip:

```php title="app/Admin/Actions/DownloadPackingSlip.php"
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Schema\Icon;

/** @extends Action<Order> */
final class DownloadPackingSlip extends Action
{
    public function ability(): string
    {
        return 'view';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Packing slip')->icon(Icon::Download)->downloads();
    }

    public function handle(Order $order): ActionResult
    {
        $items = $order->items()->with('product')->get();

        return ActionResult::download(response()->streamDownload(function () use ($order, $items): void {
            echo "Order,{$order->number}\nShip to,{$order->shipping_country}\n\nQuantity,SKU\n";
            foreach ($items as $item) {
                echo "{$item->quantity},{$item->product?->sku}\n";
            }
        }, "packing-slip-{$order->number}.csv", ['Content-Type' => 'text/csv']));
    }
}
```

The browser first gets a link that works once and only for five minutes. Your handler runs when the browser follows it, after another access check. No toast appears.

A PDF, an image or a ZIP file goes into the same response. If you make PDFs with a library, write its bytes in the function that `streamDownload` takes.

You may download from a record, a selection, and the header of a list, a page or a dashboard. It also works in a [relation manager](../resources/managing-relationships.md) and [on the queue](queued-actions.md#files), but not in the user menu or a form.

### Opening the file in the page

Your team may only want to read a file, such as an invoice. Call `openable` in place of `downloads`, and the file opens over the page:

```php title="app/Admin/Actions/OpenInvoice.php"
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Schema\Icon;
use Illuminate\Support\Facades\Storage;

/** @extends Action<Order> */
final class OpenInvoice extends Action
{
    public function ability(): string
    {
        return 'view';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Invoice')->icon(Icon::FileText)->openable();
    }

    public function handle(Order $order): ActionResult
    {
        $invoice = "invoices/{$order->number}.pdf";
        if (Storage::disk('local')->missing($invoice)) {
            return ActionResult::danger('This order has no invoice yet.');
        }

        return ActionResult::download(Storage::disk('local')->download($invoice, "invoice-{$order->number}.pdf"));
    }
}
```

It opens in the same viewer as the files of a record, where your team may also download it. The viewer shows [images, PDFs, audio and video](../infolists/file-entry.md#which-files-open). Any other type of file downloads instead.

### Where Halogen keeps the file

Halogen keeps the file of an action that opens it, runs in a relation manager or runs on the queue. Your handler then runs once, as soon as someone presses the button or the job starts, and not when the browser follows a link.

The file goes on the panel's [private disk](../production/queues-and-files.md#files). Only the person who ran the action gets a link to it, which works for about half an hour. The file stays there for a week, or for [the time you choose](../production/queues-and-files.md#keeping-exports-longer).

If that disk is a bucket, allow it in your [content security policy](../production/security.md#allowing-the-files-of-a-disk), so that images, audio and video open over the page.

### One file for a selection

To put several records in one file, use a [`BulkCollectionAction`](bulk-actions.md#handling-the-selection-in-one-call). This one lists what the warehouse needs to fetch for the selected orders:

```php title="app/Admin/Actions/DownloadPickingList.php"
use App\Models\Order;
use Halogen\Action\ActionResult;
use Halogen\Action\BulkCollectionAction;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Collection;

/** @extends BulkCollectionAction<Order, NoInput> */
final class DownloadPickingList extends BulkCollectionAction
{
    public function ability(): string
    {
        return 'view';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Picking list')->icon(Icon::Download)->downloads();
    }

    /** @param Collection<int, Order> $records */
    public function handle(Collection $records): ActionResult
    {
        $orders = $records->load('items.product');
        if ($orders->every(fn (Order $order): bool => $order->items->isEmpty())) {
            return ActionResult::danger('These orders have no items.');
        }

        return ActionResult::download(response()->streamDownload(function () use ($orders): void {
            echo "Order,SKU,Quantity\n";
            foreach ($orders as $order) {
                foreach ($order->items as $item) {
                    echo "{$order->number},{$item->product?->sku},{$item->quantity}\n";
                }
            }
        }, 'picking-list.csv', ['Content-Type' => 'text/csv']));
    }
}
```

The file leaves out the orders that this user may not take, and a toast says how many. If none are left, there's no file.

Halogen checks each order again when the browser follows the link. If one of them was deleted or refused since, there's no file, and the toast says which one.

When there's nothing to write, return a message as this handler does. The user sees it in place of an empty file.

### A file from a header

An action on [no record](index.md#running-an-action-without-a-record) downloads the same way. This one goes in the header of the product list:

```php title="app/Admin/Actions/DownloadStockList.php"
use App\Models\Product;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\ResourceAction;
use Halogen\Schema\Icon;

/** @extends ResourceAction<Product> */
final class DownloadStockList extends ResourceAction
{
    public function ability(): string
    {
        return 'viewAny';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Stock list')->icon(Icon::Download)->downloads();
    }

    public function handle(): ActionResult
    {
        return ActionResult::download(response()->streamDownload(function (): void {
            echo "SKU,Stock\n";
            foreach (Product::query()->orderBy('sku')->cursor() as $product) {
                echo "{$product->sku},{$product->stock}\n";
            }
        }, 'stock-list.csv', ['Content-Type' => 'text/csv']));
    }
}
```

To download the rows of a list as your team filtered them, use an [export](../resources/exporting.md).

## Showing a value once

Some actions make a value that nobody should be able to read later, such as an API key or a private link. Call `reveals` in the definition and return `reveal` with a title and each value under its label:

```php title="app/Admin/Actions/RotateApiKey.php"
use App\Models\Customer;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\RevealedValues;

/** @extends Action<Customer> */
final class RotateApiKey extends Action
{
    public function __construct(private readonly ApiKeys $keys) {}

    public function definition(Definition $action): Definition
    {
        return $action->label('Rotate API key')->requiresConfirmation()->reveals();
    }

    public function ability(): string
    {
        return 'update';
    }

    public function handle(Customer $customer): ActionResult
    {
        $key = $this->keys->rotate($customer);

        return ActionResult::reveal(
            RevealedValues::make('API key rotated')
                ->description('Copy the key now. The old one stopped working.')
                ->value('Key ID', $key->id)
                ->value('API key', $key->secret),
        );
    }
}
```

The values open in a dialog, each with a button that copies it. The dialog stays until the user presses **Done**, and no toast appears. Without a `description`, it says "Copy this now: it won't be shown again".

Halogen sends the values with the next page and keeps them nowhere else. The [activity log](../resources/activity-log.md) only says that the action ran. In your own database, store a hash of a key and not the key itself.

:::warning
Never put such a value in a toast, in [data](#returning-data) or in a [reported change](#reporting-changes-outside-the-record). Halogen may store those or send them to a script.
:::

Only the panel's pages run such an action, because nothing else can show the dialog. The [HTTP API](../ai-and-api/http-api.md), the [MCP server](../ai-and-api/mcp-server.md) and the assistant refuse it before your handler runs.

It works on a record, in the header of a list or a page, and on a selection that is [handled in one call](bulk-actions.md#handling-the-selection-in-one-call). It can't make a file or run [on the queue](queued-actions.md), and the panel's test refuses one that does.

## Running an action from a toast

A toast may offer the next step. For example, once a payment arrives, your team may want to ship the order. Get the action's address from the resource's `runUrl` and pass it to the button's `runUrl`:

```php
use App\Admin\Actions\MarkAsShipped;
use App\Admin\OrderResource;
use Halogen\Notification;
use Halogen\NotificationAction;
use Halogen\Schema\Status;

Notification::make("Order #{$order->number} is paid")
    ->status(Status::Success)
    ->actions([
        NotificationAction::make('Mark as shipped')
            ->button()
            ->runUrl(OrderResource::runUrl($order, MarkAsShipped::class))
            ->close(),
    ])
    ->send();
```

This works for actions without fields, which don't [require a version](#requiring-the-version-the-user-saw). Halogen checks access and the rate limit when someone presses the button, not when you send the toast. To close the toast at the same time, use `close`.

## Returning data

If a script or an AI assistant runs your action, it may need more than a message. You may add values to the answer using `data`:

```php title="app/Admin/Actions/BookPickup.php"
use App\Models\Order;
use Halogen\Action\ActionResult;

public function handle(Order $order): ActionResult
{
    return ActionResult::success('Pickup booked.')->data(['reference' => "PU-{$order->number}"]);
}
```

The [HTTP API](../ai-and-api/http-api.md) and the [MCP server](../ai-and-api/mcp-server.md) include these values in their answer. The panel never shows them. The values must be ones that can be written as JSON. Otherwise, the answer is `500`.

:::warning
Anyone who may run the action through the API can read these values, so leave out anything private.
:::

In your own code, read them back with the result's `data` property.

### Reporting changes outside the record

Halogen compares the record before and after a run, so clients and the [activity log](../resources/activity-log.md) can see what changed. It can't see a change you make somewhere else, such as in a warehouse system. You may report that using `changed`:

```php title="app/Admin/Actions/MoveProduct.php"
use App\Models\Product;
use Halogen\Action\ActionChange;

public function handle(Product $product, MoveInput $input): ActionResult
{
    $before = $this->shelves->move($product, $input->shelf);
    $this->changed(ActionChange::make('shelf', 'Shelf', $before, $input->shelf));

    return ActionResult::success('Product moved.');
}
```

Pass four values to `ActionChange::make`: a name for your code, a label for people, the value before and the value after. The values may be anything that can be written as JSON. To hide both values, add `secret` to the change.

This only works while an action runs on one record, and throws an exception anywhere else.

## Showing the change right away

By default, a row changes once the server answers. If you already know the outcome, you may show it at once using `optimistic`.

Start with `RowPatch::make` and call `set` for each column that changes. It takes the column and the value to show, and the two types must match:

```php title="app/Admin/Actions/MarkAsShipped.php"
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\RowPatch;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Icon;

/** @extends Action<Order> */
final class MarkAsShipped extends Action
{
    public function ability(): string
    {
        return 'ship';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::Truck)->optimistic(
            fn (Columns $order): RowPatch => RowPatch::make()->set($order->status, OrderStatus::Shipped),
        );
    }

    public function handle(Order $order): ActionResult
    {
        $order->forceFill(['status' => OrderStatus::Shipped, 'shipped_at' => now()])->save();

        return ActionResult::success("Order #{$order->number} shipped.");
    }
}
```

The row says **Shipped** as soon as someone presses the button. The server's answer then replaces it. If the action fails, the row goes back to what it was.

This works in lists, relation managers and table widgets. The action can't have fields or run on the queue. In a record's header there's no row to change. A column that shows Markdown or HTML waits for the server's answer.

Halogen doesn't check whether someone edited the record first. If that matters, add [a version check](#requiring-the-version-the-user-saw).

### Changing several rows

A bulk action works the same way. Only selected rows on the current page change, and only those the action may run on:

```php title="app/Admin/Actions/MarkSelectedAsShipped.php"
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\RowPatch;
use Halogen\Eloquent\Columns;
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
            ->deselectRecordsAfterCompletion()
            ->optimistic(fn (Columns $order): RowPatch => RowPatch::make()->set($order->status, OrderStatus::Shipped));
    }

    public function handle(Order $order): void
    {
        $order->forceFill(['status' => OrderStatus::Shipped, 'shipped_at' => now()])->save();
    }
}
```

If the server skips an order, its row shows the stored value again.

### Reading the current value

A switch such as "featured" depends on what the row shows. You may build the change from the record using `optimisticUsing`:

```php title="app/Admin/Actions/ToggleFeatured.php"
use App\Models\Product;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\RowPatch;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Icon;

/** @extends Action<Product> */
final class ToggleFeatured extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::Star)->optimisticUsing(
            fn (Product $product, Columns $columns): RowPatch => RowPatch::make()->set($columns->featured, ! $product->featured),
        );
    }

    public function handle(Product $product): ActionResult
    {
        $product->forceFill(['featured' => ! $product->featured])->save();

        return ActionResult::none();
    }
}
```

Halogen then also checks that nobody else changed the product in the meantime. If you call both methods, the last one counts.

### Requiring the version the user saw

Before a refund, the order should still be the one your team looked at. You may stop the action if someone changed it since using `requiresVersion`:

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

This example only shows the check. Its handler doesn't refund anything.

The user sees "The order has changed. Reload and try again." and may look again. A [bulk action](bulk-actions.md) skips orders that have changed and continues with the others.

The panel sends the version for you. A request from your own code must [send it too](../resources/editing-records.md#saving-from-your-own-code), or Halogen refuses it.

## Offering undo

If your action changes columns of the record, Halogen can put them back for you. Call `undoable` in the definition:

```php title="app/Admin/MarkSelectedAsShipped.php"
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\RowPatch;
use Halogen\Eloquent\Columns;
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
            ->deselectRecordsAfterCompletion()
            ->optimistic(fn (Columns $order): RowPatch => RowPatch::make()->set($order->status, OrderStatus::Shipped))
            ->undoable();
    }

    public function handle(Order $order): void
    {
        $order->forceFill(['status' => OrderStatus::Shipped, 'shipped_at' => now()])->save();
    }
}
```

The toast then has an **Undo** button. Here it brings back both the status and the shipping time.

Only the person who ran the action can undo it. The offer works once and lasts ten minutes, or until the toast closes. After that, the answer is `404`.

Before it restores anything, Halogen checks that the user may update the record and that nobody changed the record since. In a selection, it restores the records it can and counts the others.

The records are restored in one transaction. If something unexpected fails, none of them change, and the user may try again within the same ten minutes. A [resource without a database table](../resources/custom-data-sources.md) saves each record on its own, so some may already be restored.

Hidden values, such as a password, can't come back. Halogen never keeps their old value. This covers the password fields of the form and what your model lists in `$hidden`. If the action changed nothing else, the toast has no **Undo** button.

If you turn off version checks, undo may overwrite a change someone made after the action. You do this by returning `false` from `hasVersionCheck`.

Undo works for actions on a record or a selection. It isn't offered for an action [on the queue](queued-actions.md), or in a relation manager whose resource is nested under a parent.

### Writing your own undo

Halogen only restores the record's own columns. It can't take back an email, a file, a password or a change to another record.

If cancelling an order also puts its items back in stock, you may write a second action that does the opposite. Pass it to `undo` on the result:

```php title="app/Admin/CancelOrder.php"
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

/**
 * Calls off a pending order and puts its items back on the shelf.
 *
 * @extends Action<Order>
 */
final class CancelOrder extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::CircleX)
            ->color(Color::Danger)
            ->visibleUsing(fn (Order $order): bool => $order->status === OrderStatus::Pending);
    }

    public function handle(Order $order): ActionResult
    {
        foreach ($order->items()->orderBy('product_id')->get() as $item) {
            $item->product()->increment('stock', $item->quantity);
        }
        $order->forceFill(['status' => OrderStatus::Cancelled])->save();

        return ActionResult::success('Order cancelled.')->undo(ReopenOrder::class);
    }
}
```

```php title="app/Admin/ReopenOrder.php"
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Schema\Icon;

/**
 * Opens a cancelled order again and takes its items off the shelf.
 *
 * @extends Action<Order>
 */
final class ReopenOrder extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::RotateCcw)
            ->label('Reopen')
            ->visibleUsing(fn (Order $order): bool => $order->status === OrderStatus::Cancelled);
    }

    public function handle(Order $order): ActionResult
    {
        foreach ($order->items()->orderBy('product_id')->get() as $item) {
            $isTaken = $item->product()->where('stock', '>=', $item->quantity)->decrement('stock', $item->quantity) === 1;
            abort_unless($isTaken, 409, "There isn't enough stock to reopen this order.");
        }
        $order->forceFill(['status' => OrderStatus::Pending])->save();

        return ActionResult::success('Order reopened.');
    }
}
```

Add both actions to the resource, or to the relation manager whose rows offer the first. The second one must run on one record, without fields, a download or a [required version](#requiring-the-version-the-user-saw). Halogen checks its policy before showing the button and again when someone presses it.

If someone bought the items in the meantime, reopening stops with "There isn't enough stock to reopen this order." Each action runs in a transaction, so the stock and the status change together.

If the action is also `undoable`, the toast offers your own action. The automatic undo would only put the columns back and leave the stock as it is.

### Restoring a deleted record

If your resource [keeps deleted records](../resources/deleting-records.md), the toast after a delete offers to restore the record to anyone who may. After a bulk delete, it restores the records together. You don't need to add anything for this.

If your team should be able to restore a record later, list `RestoreAction` too. See [Deleting and restoring](built-in-actions.md#deleting-and-restoring).

## Available methods

These methods build an action's result, its instant change and its undo.

| Option | Method | Does |
|---|---|---|
| Message | `success`, `danger` | Show a green or red toast. |
| Notification | `notify` | Show a notification of your own. |
| No message | `none` | Finish without a toast. |
| Unfinished work | `partial`, `Step::make`, `reason` | List the steps that worked and those that didn't. |
| Reading a result | `isPartial` | Check for missing steps or read the data. |
| Next page | `redirect`, `redirectExternal` | Open a page in the panel or outside it. |
| Another tab | `openInNewTab` | Open that page in a tab of its own. |
| File | `downloads`, `download` | Send a file. |
| File in the page | `openable` | Open the file over the page. |
| Values to copy | `reveals`, `reveal`, `RevealedValues::make`, `description`, `value` | Show values once, with a button that copies each. |
| Button in a toast | `runUrl`, `close` | Run an action from a toast. |
| Data | `data` | Add values for scripts and assistants. |
| Outside changes | `changed`, `ActionChange::make`, `secret` | Report a change Halogen can't see. |
| Instant change | `optimistic`, `optimisticUsing` | Change the row before the server answers. |
| Columns to change | `RowPatch::make`, `set` | List the values the row shows. |
| Version check | `requiresVersion` | Stop if the record changed since the user saw it. |
| Automatic undo | `undoable` | Offer to restore the form's fields. |
| Your own undo | `undo` | Offer an action that does the opposite. |
