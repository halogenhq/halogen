# Modals

Ask your team to confirm an action, fill in a few fields or enter a password before it runs.

## Introduction

By default, an action runs as soon as someone presses it. You may open a modal first, to ask a question or to collect some values.

For example, your warehouse team receives products all day. This action asks how many arrived and adds them to the stock:

```php title="app/Admin/Actions/Restock.php"
use App\Models\Product;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Halogen\Schema\Icon;
use Halogen\Schema\Width;

/** @extends Action<Product, RestockInput> */
final class Restock extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::PackagePlus)
            ->schema(RestockInput::class, fn (Columns $input): array => [
                TextInput::make($input->quantity)
                    ->label('Units received')
                    ->required()
                    ->minValue(1)
                    ->maxValue(10_000)
                    ->suffix('units'),
            ])
            ->modalDescription('The units go on sale as soon as you add them.')
            ->modalSubmitActionLabel('Add to stock')
            ->modalWidth(Width::Md);
    }

    public function handle(Product $product, RestockInput $input): ActionResult
    {
        $product->increment('stock', $input->quantity);

        return ActionResult::success("{$product->name} now has {$product->stock} units.");
    }
}
```

```php title="app/Admin/Actions/RestockInput.php" preview="A Restock modal over the page of Pulse Sport Earbuds, with a Units received field measured in units and Add to stock and Cancel buttons."
use Halogen\Action\Input;

final readonly class RestockInput implements Input
{
    public function __construct(public int $quantity) {}
}
```

The modal opens because the action has a `schema`. If someone enters `0`, it stays open and shows the mistake beside the field.

## Asking for confirmation

To ask before an action runs, use `requiresConfirmation`. The modal shows the action's name and the record's title. Say what the action does using `modalDescription`, and name the button using `modalSubmitActionLabel`:

```php title="app/Admin/Actions/CancelOrder.php" preview="A Cancel order confirmation for order 10265 with a line on what cancelling does and a red Cancel the order button beside Cancel."
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

/** @extends Action<Order> */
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
            ->requiresConfirmation()
            ->modalDescription('The customer gets no parcel, and the order leaves the open tabs.')
            ->modalSubmitActionLabel('Cancel the order')
            ->visibleUsing(fn (Order $order): bool => $order->status->isOpen());
    }

    public function handle(Order $order): ActionResult
    {
        $order->forceFill(['status' => OrderStatus::Cancelled])->save();

        return ActionResult::success("Order #{$order->number} cancelled.");
    }
}
```

If the action has fields, you don't need this method, because your team already has to submit them.

The [built-in actions](built-in-actions.md) that delete records for good ask on their own. If someone selects every record that a list matches, they also have to type how many there are.

### Changing the heading

By default, the heading is the action's label and the record's title. You may write your own using `modalHeading`:

```php title="app/Admin/Actions/CancelOrder.php" preview="A Cancel this order confirmation with a cancellation description and a red Cancel the order button."
public function definition(Definition $action): Definition
{
    return $action->icon(Icon::CircleX)
        ->color(Color::Danger)
        ->requiresConfirmation()
        ->modalHeading('Cancel this order?')
        ->modalDescription('The customer gets no parcel; the order leaves the open tabs.')
        ->modalSubmitActionLabel('Cancel the order');
}
```

### Showing the record

If your team should check the record before they decide, you may show it in the modal using `content`. It takes the same [entries](../infolists/entries.md) as a View page:

```php title="app/Admin/Actions/CancelOrder.php"
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;

public function definition(Definition $action): Definition
{
    return $action->icon(Icon::CircleX)
        ->color(Color::Danger)
        ->modalHeading('Cancel this order?')
        ->content(fn (Columns $order): Infolist => Infolist::make([
            TextEntry::make($order->total)->money('USD'),
            TextEntry::make($order->shipping_country),
            TextEntry::make($order->notes),
        ]))
        ->modalSubmitActionLabel('Cancel the order');
}
```

The entries may only read the record's own columns. Relationships, counts and sums of related records and sections that load later don't work here. The action must run on one record.

### Marking an action as destructive

An AI assistant may run your actions through the [MCP server](../ai-and-api/mcp-server.md). You may tell it that an action is hard to take back using `destructive`:

```php title="app/Admin/Actions/CancelOrder.php"
public function definition(Definition $action): Definition
{
    return $action->color(Color::Danger)
        ->requiresConfirmation()
        ->destructive();
}
```

This changes nothing in the panel.

## Collecting input

An action's fields are the ones you know from [forms](../forms/index.md). Write a readonly class that implements `Input`, with a constructor parameter for each value. The first argument of `schema`'s closure names its fields. Your handler receives the values once they're valid.

You may use layouts, [conditions](../forms/conditional-fields.md) and [validation rules](../forms/validation.md) as in any form. A select may find its options [as someone searches](../forms/select.md#search-on-the-server) or [from another field](../forms/select.md#options-that-depend-on-another-field). The server checks every value again when the action runs, including whether the select really offered it.

A few things need a resource's own form:

- An input has no table, so `unique` can't know where to look. Name the column with `uniqueIn` instead.
- [Form actions](../forms/form-actions.md) don't work in a modal.
- A select can't choose from a table there, so leave out `tableSelect`. It may [create and edit its options](../forms/relationship-select.md#where-a-select-may-open-a-form) in the actions of a resource and of a relation manager.

### Filling in the current values

Suppose an order went to the wrong customer. The modal should start with the customer it has. You may fill the fields from the record using `fillUsing`. Your function receives the record and returns the whole input:

```php title="app/Admin/Actions/ChangeCustomer.php"
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\Select;
use Halogen\Schema\Icon;
use Halogen\Schema\Width;

/** @extends Action<Order, ChangeCustomerInput> */
final class ChangeCustomer extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::UserPen)
            ->schema(ChangeCustomerInput::class, fn (Columns $input, Columns $order): array => [
                Select::relationship($order->customer->name)->label('Customer')->searchable()->required(),
            ])
            ->fillUsing(fn (Order $order): ChangeCustomerInput => new ChangeCustomerInput($order->customer_id))
            ->modalHeadingUsing(fn (Order $order): string => "Move order #{$order->number}")
            ->modalDescriptionUsing(fn (Order $order): string => "Its total of \${$order->total} moves with it.")
            ->modalWidth(Width::Md);
    }

    public function handle(Order $order, ChangeCustomerInput $input): ActionResult
    {
        $order->forceFill(['customer_id' => $input->customer_id])->save();

        return ActionResult::success('Customer changed.');
    }
}
```

```php title="app/Admin/Actions/ChangeCustomerInput.php"
use Halogen\Action\Input;

final readonly class ChangeCustomerInput implements Input
{
    public function __construct(public int $customer_id) {}
}
```

The heading and the description read the order too, using `modalHeadingUsing` and `modalDescriptionUsing`. All three methods need an action that runs on one record.

### Choosing a related record

The previous example uses a [relationship select](../forms/relationship-select.md). It names the relationship on the order, which the closure of `schema` receives second. The input takes the order's foreign key. It offers the customers that this user can see in the customers resource, so you need a resource for that model. You may narrow the list using `queryUsing`. The settings of the select on your order form don't apply here.

If there are only a few choices, you may list them yourself:

```php title="app/Admin/Actions/ChangeCustomer.php" preview="A Move order modal with an empty required Customer select and Change customer and Cancel buttons."
public function definition(Definition $action): Definition
{
    return $action->icon(Icon::UserPen)
        ->schema(ChangeCustomerInput::class, fn (Columns $input): array => [
            Select::make($input->customer_id)
                ->label('Customer')
                ->options([2 => 'Ethan Carter', 3 => 'Poppy Turner', 9 => 'Hugo Fontaine'])
                ->required(),
        ])
        ->modalHeading('Move order')
        ->modalDescription('The order, its items and its total go to this customer.')
        ->modalWidth(Width::Md);
}
```

Halogen accepts any choice you list, so leave out those that the user shouldn't pick.

### Uploading files

You may use a [file upload](../forms/file-upload.md) in a modal. This action adds up to eight photos to a product at a time:

```php title="app/Admin/Actions/AddPhotosInput.php"
use Halogen\Action\Input;

final readonly class AddPhotosInput implements Input
{
    /** @param list<string> $photos */
    public function __construct(public array $photos) {}
}
```

```php title="app/Admin/Actions/AddPhotos.php" preview="An Add photos modal for Pulse Sport Earbuds with a drop zone that takes up to 8 files, and Add photos and Cancel buttons."
use App\Models\Product;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\FileUpload;
use Halogen\Schema\Icon;

/** @extends Action<Product, AddPhotosInput> */
final class AddPhotos extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::ImagePlus)->schema(AddPhotosInput::class, fn (Columns $input): array => [
            FileUpload::make($input->photos)
                ->image()
                ->disk('public')
                ->directory('products')
                ->required()
                ->maxFiles(8),
        ]);
    }

    public function handle(Product $product, AddPhotosInput $input): ActionResult
    {
        $product->forceFill(['images' => [...$product->images ?? [], ...$input->photos]])->save();

        return ActionResult::success('Photos added.');
    }
}
```

The limit applies to one submission. If the product has a limit of its own, check it in your handler.

Your own component may take files in a modal too. See [Uploading files in an action](../customization/custom-components.md#uploading-files-in-an-action).

Uploads don't work in bulk actions, queued actions, the user menu or the actions of a relation manager. An action that downloads a file can't take one either.

### Splitting the fields into steps

If there are many fields, you may ask for them a few at a time. Put a `Wizard` in `schema`:

```php title="app/Admin/Actions/PhoneOrderInput.php"
use Halogen\Action\Input;
use Illuminate\Support\Carbon;

final readonly class PhoneOrderInput implements Input
{
    public function __construct(
        public string $number,
        public string $total,
        public string $shipping_country,
        public Carbon $placed_at,
    ) {}
}
```

```php title="app/Admin/Actions/TakePhoneOrder.php" preview="The first of two steps of a Take phone order modal for Poppy Turner, with Number and Total fields and Cancel and Next buttons."
use App\Admin\OrderResource;
use App\Models\Customer;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Step;
use Halogen\Form\TextInput;
use Halogen\Form\Wizard;
use Halogen\Schema\Icon;

/** @extends Action<Customer, PhoneOrderInput> */
final class TakePhoneOrder extends Action
{
    public function ability(): string
    {
        return 'view';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::Phone)
            ->schema(PhoneOrderInput::class, fn (Columns $input): array => [
                Wizard::make([
                    Step::make('Order')->schema([
                        TextInput::make($input->number)->prefix('#')->required()->maxLength(20),
                        TextInput::make($input->total)->prefix('$')->numeric()->required()->minValue(0),
                    ]),
                    Step::make('Shipping')->schema([
                        TextInput::make($input->shipping_country)->required()->maxLength(100),
                        DateTimePicker::make($input->placed_at)->required(),
                    ]),
                ]),
            ])
            ->modalSubmitActionLabel('Place order');
    }

    public function handle(Customer $customer, PhoneOrderInput $input): ActionResult
    {
        $order = (new Order)->forceFill([
            'customer_id' => $customer->id,
            'number' => $input->number,
            'total' => $input->total,
            'shipping_country' => $input->shipping_country,
            'placed_at' => $input->placed_at,
        ]);
        $order->save();

        return ActionResult::success('Order placed.')->redirect(OrderResource::editUrl($order));
    }
}
```

**Next** checks the step before it opens the following one, and **Back** returns to the one before. After the last step, the server checks every step again and the handler runs once.

:::warning
This example lets everyone place an order. In your own action, ask your policy whether the user may create one.
:::

## Customizing the modal

A modal has no icon until you choose one using `modalIcon`. The icon has the action's color, unless you set another using `modalIconColor`. You may also change the width using `modalWidth`. This confirmation is small and centered, with a green parcel:

```php title="app/Admin/Actions/MarkAsShipped.php" preview="A small Is the parcel packed? confirmation with a green parcel icon."
use Halogen\Action\Definition;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\Width;

public function definition(Definition $action): Definition
{
    return $action->icon(Icon::Truck)
        ->requiresConfirmation()
        ->modalHeading('Is the parcel packed?')
        ->modalDescription('The carrier collects it this afternoon.')
        ->modalIcon(Icon::PackageCheck)
        ->modalIconColor(Color::Success)
        ->modalWidth(Width::Sm);
}
```

By default, the width depends on what the modal holds:

- A confirmation is `md`.
- A modal with fields, content or a [second button](#adding-another-button-to-the-modal) is wider, at `2xl`.
- A [side sheet](#sliding-in-from-the-side) is `md`, even with fields.

A `Width::Sm` modal is centered.

If the fields, the heading or the description come from the record, the modal shows gray placeholders until they arrive.

### Sliding in from the side

A side sheet leaves part of the page in view. You may open the modal as one using `slideOver`:

```php title="app/Admin/ProductResource.php" preview="A Restock sheet along the right side of the page with a Units received field, and Cancel and Add to stock buttons at its foot."
use App\Admin\Actions\Restock;

Restock::using(fn (Definition $action) => $action->slideOver()),
```

### Keeping a long form usable

When a form is taller than the modal, its fields scroll between the heading and the buttons.

By default, a click outside closes the modal. You may prevent that using `withoutClosingByClickingAway`:

```php title="app/Admin/CustomerResource.php"
use App\Admin\Actions\TakePhoneOrder;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

return Table::make([
    TextColumn::make($customer->name),
])->recordActions([
    TakePhoneOrder::using(fn (Definition $action) => $action->withoutClosingByClickingAway()),
]);
```

**Cancel**, the close button and `Escape` still close it. If the user has changed a field, Halogen asks before it closes the modal. See [Drafts & Autosave](../forms/drafts-and-autosave.md#warning-before-leaving-a-form) to turn the question off.

## Adding another button to the modal

Sometimes a form can end in two ways. Here your team may add the stock, or add it and put the product on sale. You may show a second action beside the first using `extraFooterAction`:

```php title="app/Admin/Actions/RestockAndActivate.php"
use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\FooterAction;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Product, RestockInput> */
final class RestockAndActivate extends Action implements FooterAction
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::CircleCheck)
            ->schema(RestockInput::class, fn (Columns $input): array => [
                TextInput::make($input->quantity)->required()->minValue(1),
            ])
            ->modalDescription('The product goes on sale with these units.');
    }

    public function fillFrom(Model $record, Input $parent): Input
    {
        return $parent;
    }

    public function handle(Product $product, RestockInput $input): ActionResult
    {
        $product->forceFill(['status' => ProductStatus::Active, 'stock' => $product->stock + $input->quantity])->save();

        return ActionResult::success("{$product->name} is on sale.");
    }
}
```

```php title="app/Admin/Actions/Restock.php"
use App\Models\Product;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Halogen\Schema\Icon;

/** @extends Action<Product, RestockInput> */
final class Restock extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::PackagePlus)
            ->schema(RestockInput::class, fn (Columns $input): array => [
                TextInput::make($input->quantity)
                    ->label('Units received')
                    ->required()
                    ->minValue(1)
                    ->maxValue(10_000)
                    ->suffix('units'),
            ])
            ->modalSubmitActionLabel('Add to stock')
            ->extraFooterAction(RestockAndActivate::class);
    }

    public function handle(Product $product, RestockInput $input): ActionResult
    {
        $product->increment('stock', $input->quantity);

        return ActionResult::success('Stock added.');
    }
}
```

```php title="app/Admin/Actions/RestockInput.php" preview="A Restock modal for Pulse Sport Earbuds with a required Units received field and Add to stock, Restock and activate and Cancel buttons."
use Halogen\Action\Input;

final readonly class RestockInput implements Input
{
    public function __construct(public int $quantity) {}
}
```

When someone presses the second button, Halogen checks the first form and passes its values to `fillFrom`. The second action implements `FooterAction`. It opens with those values and has its own fields, policy and handler. Both modals close once it has run. It can't have a footer action of its own.

The second action doesn't need a place in the row. It runs at the address of the first one, as `restock.restock-and-activate`.

## Asking for a password

Before a refund, you may want to be sure who is at the keyboard. You may make users confirm their identity using `requiresPasswordConfirmation`. They enter their [password](../users/profile.md#password-confirmation), or use their second factor if they have one:

```php title="app/Admin/Actions/RefundOrder.php" preview="A Refund confirmation for order 10265 with the line The customer gets back what they paid, and a red Refund button."
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

/** @extends Action<Order, NoInput> */
final class RefundOrder extends Action
{
    public function ability(): string
    {
        return 'refund';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Refund')
            ->icon(Icon::Undo2)
            ->color(Color::Danger)
            ->requiresConfirmation()
            ->modalDescription('The customer gets back what they paid.')
            ->requiresPasswordConfirmation()
            ->visibleUsing(fn (Order $order): bool => $order->status !== OrderStatus::Cancelled);
    }

    public function handle(Order $order): ActionResult
    {
        $order->forceFill(['status' => OrderStatus::Cancelled, 'notes' => "Refunded \${$order->total}."])->save();

        return ActionResult::success("Order #{$order->number} refunded.");
    }
}
```

This example doesn't contact a payment provider. It cancels the order and replaces the order's notes with the refunded amount.

When the user presses **Refund**, a dialog opens over the modal and asks who they are. A right answer runs the refund, with everything they typed in the modal. If they close the dialog, nothing runs and the modal stays as it was.

Halogen doesn't ask again for the next three hours. You may change that time using `passwordConfirmation` on the panel.

A JSON request from someone who hasn't confirmed gets the answer `423`. An MCP client gets `password_confirmation_required`.

## Available methods

An action also has the [methods for its button](index.md#available-methods).

| Option | Method | Does |
|---|---|---|
| Confirmation | `requiresConfirmation` | Ask before the action runs. |
| Password | `requiresPasswordConfirmation` | Ask users to confirm their identity. |
| Heading | `modalHeading`, `modalHeadingUsing` | Set the heading, or build it from the record. |
| Description | `modalDescription`, `modalDescriptionUsing` | Set the text, or build it from the record. |
| Submit button | `modalSubmitActionLabel` | Name the button that runs the action. |
| Fields | `schema` | Add fields to the modal. |
| Steps | `Wizard` | Split the fields into steps. |
| Starting values | `fillUsing` | Fill the fields from the record. |
| Record details | `content` | Show entries of the record. |
| Icon | `modalIcon`, `modalIconColor` | Choose the icon and its color. |
| Width | `modalWidth` | Choose the width. |
| Side sheet | `slideOver` | Open the modal from the side. |
| Clicks outside | `withoutClosingByClickingAway` | Keep the modal open. |
| Second button | `extraFooterAction`, `FooterAction` | Offer another action in the footer. |
| MCP warning | `destructive` | Tell an MCP client that the action is hard to take back. |
