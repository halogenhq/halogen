# Conditional Fields

Show, require or change a field as your team fills in another one.

## Introduction

Some fields only matter once another one has a certain value. You may show a field depending on the rest of the form using `visibleWhen`:

```php title="app/Admin/OrderResource.php" preview="A Shipped status above the Shipped at picker, which holds November 15, 2026."
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

use function Halogen\Form\field;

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
            Select::enum($order->status),
            DateTimePicker::make($order->shipped_at)
                ->visibleWhen(field($order->status)->isIn([OrderStatus::Shipped, OrderStatus::Delivered])),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number),
        ]);
    }
}
```

The picker appears as soon as someone selects "Shipped" or "Delivered", without a request to the server. When the form is saved, the server checks the same condition again. A hidden field isn't saved, so an edit keeps the value the record already has.

There are three tools on this page:

- A [condition](#writing-a-condition) looks at the values already in the form.
- A [live field](#live-fields) asks your server for something the browser doesn't know.
- A [function on the value](#transforming-values) changes it before or after the form.

## Writing a condition

A condition starts with `field` and a column of your model. Import the function with `use function Halogen\Form\field`. You then call a method that tests its value.

### Matching a value

The `eq` method matches one value. The `isIn` method matches any value of a list, as in the first example.

If the field itself holds several values, such as a select with several choices, `isIn` holds as soon as one of them is in your list. The `eq` method compares the whole list, in the same order.

For a toggle or a checkbox, use `isTrue`.

### Checking if a field is filled

You may check that a field has a value using `filled`. For example, a sale only needs an end date once it has a price:

```php title="app/Admin/ProductResource.php" preview="A Sale price of 199.00 above a Sale ends at picker holding December 1, 2026."
use Halogen\Form\DateTimePicker;
use Halogen\Form\TextInput;

use function Halogen\Form\field;

TextInput::make($product->sale_price)->nullable()->prefix('$'),
DateTimePicker::make($product->sale_ends_at)
    ->visibleWhen(field($product->sale_price)->filled()),
```

The `blank` method checks the opposite. Spaces alone count as blank, and so does an empty list. A zero counts as filled, and so does a switch that is off.

### Comparing numbers and dates

You may compare a field with a value or with another field. The methods are `gt`, `gte`, `lt` and `lte`, and each one takes either of them. For example, `field($product->sale_price)->lt(field($product->price))` holds while the sale price is lower than the price.

If either value is missing, the comparison doesn't hold.

### Checking text

You may check how a text begins using `startsWith`. Here only audio products, whose codes start with `AUD-`, have specifications:

```php title="app/Admin/ProductResource.php"
use Halogen\Form\KeyValue;

TextInput::make($product->sku)->label('SKU'),
KeyValue::make($product->specifications)->visibleWhen(field($product->sku)->startsWith('AUD-')),
```

To find the text anywhere in the value, use `contains`. Both methods tell capitals from small letters.

### Counting the items of a list

To check whether a list has more than one item, use `countGt(1)`, as in `field($customer->newsletters)->countGt(1)`.

### Combining conditions

Use `and` when two conditions must both hold. In this example, the home page only features active products that are in stock:

```php title="app/Admin/ProductResource.php" preview="An Active status and a Stock of 25 above the Featured switch, which is on."
use App\Enums\ProductStatus;
use Halogen\Form\Select;
use Halogen\Form\Toggle;

Select::enum($product->status),
TextInput::make($product->stock)->required()->minValue(0),
Toggle::make($product->featured)->visibleWhen(
    field($product->status)->eq(ProductStatus::Active)->and(field($product->stock)->gt(0)),
),
```

Use `or` when one of them is enough, and `not` to turn a condition around. Here the form asks for notes on a parcel that leaves the country, and on every gift:

```php title="app/Admin/OrderResource.php"
use Halogen\Form\Textarea;

TextInput::make($order->shipping_country),
Toggle::make($order->gift_wrap),
Textarea::make($order->notes)->nullable()->visibleWhen(
    field($order->shipping_country)->eq('United States')->not()->or(field($order->gift_wrap)->isTrue()),
),
```

### Reading the form around an item

In the items of a [repeater](repeater.md) or a [builder](builder.md), a condition reads the fields of the same item. To read a field of the form around the item, start the condition with `outerField` instead of `field`. In this example, a customer in the United States needs a postal code in each address:

```php title="app/Admin/CustomerResource.php"
use App\Admin\Items\Address;
use Halogen\Eloquent\Columns;
use Halogen\Form\Repeater;

use function Halogen\Form\outerField;

Select::make($customer->country)->options(['Canada' => 'Canada', 'United States' => 'United States']),
Repeater::make($customer->addresses, Address::class, fn (Columns $address): array => [
    TextInput::make($address->street)->required(),
    TextInput::make($address->postal_code)
        ->nullable()
        ->requiredWhen(outerField($customer->country)->eq('United States')),
]),
```

When someone changes the country, every address follows. A field of a [related record](sections.md#edit-one-related-record) may read the form around it in the same way.

Import the function with `use function Halogen\Form\outerField`. If the item is inside another item, `outerField` reads the form of the outer item. Call `outer` on it for each form further out, as in `outerField($customer->country)->outer()`.

The form around must have the field, or the panel doesn't start. The same happens if the condition reads the list that holds the item.

## Showing or hiding a field

The `visibleWhen` method shows a field while its condition holds. The `hiddenWhen` method hides it instead. In this example, the end of the sale is hidden until the sale has a price:

```php title="app/Admin/ProductResource.php"
use Halogen\Form\DateTimePicker;
use Halogen\Form\TextInput;

use function Halogen\Form\field;

TextInput::make($product->sale_price)->nullable()->prefix('$'),
DateTimePicker::make($product->sale_ends_at)
    ->hiddenWhen(field($product->sale_price)->blank()),
```

If you call one of these methods twice on a field, the last call replaces the first. To check several things, [combine the conditions](#combining-conditions) in one call.

:::warning
A condition can't show, hide or disable the field it reads. Two fields can't depend on each other either. In both cases, the panel doesn't start.
:::

### Showing several fields together

You don't need to repeat a condition on each field. Put the fields in a [group](layout.md#grouping-fields) and give the group the condition. A [callout](layout.md#showing-a-callout) and the other layouts take conditions too:

```php title="app/Admin/ProductResource.php" preview="An Active product with a Stock of 4 and Featured on, above a Running low warning."
use App\Enums\ProductStatus;
use Halogen\Form\Callout;
use Halogen\Form\Group;
use Halogen\Form\Select;
use Halogen\Form\Toggle;
use Halogen\Schema\Status;

Select::enum($product->status),
Group::make()
    ->visibleWhen(field($product->status)->eq(ProductStatus::Active))
    ->schema([
        TextInput::make($product->stock)->required()->minValue(0),
        Toggle::make($product->featured),
    ]),
Callout::make('Running low')
    ->description('Reorder before the last units are sold.')
    ->status(Status::Warning)
    ->visibleWhen(field($product->stock)->lt(10)),
```

While the group is hidden, its fields are neither validated nor saved, except those that [keep their value](#keeping-the-value-of-a-hidden-field).

### Combining a page and a condition

You may limit a field to certain pages and give it a condition as well. The field then appears only if both allow it. In this example, the shipping date never appears on the create page:

```php title="app/Admin/OrderResource.php"
use App\Enums\OrderStatus;
use Halogen\Schema\Operation;

Select::enum($order->status),
DateTimePicker::make($order->shipped_at)
    ->hiddenOn(Operation::Create)
    ->visibleWhen(field($order->status)->eq(OrderStatus::Shipped)),
```

For `hiddenOn` and `visibleOn`, see the [fields page](fields.md#showing-a-field-on-particular-pages).

### Keeping the value of a hidden field

By default, a hidden field isn't saved, and other conditions read it as empty. The same is true of a disabled field. To validate and save a hidden field anyway, use `dehydratedWhenHidden`:

```php title="app/Admin/ProductResource.php"
Select::enum($product->status),
Toggle::make($product->featured)
    ->visibleWhen(field($product->status)->eq(ProductStatus::Active))
    ->dehydratedWhenHidden(),
```

This only applies to a field that a condition hides. If the page or a policy hides the field, or if it's disabled, its value still isn't saved.

## Requiring or disabling a field

You may require a value while a condition holds using `requiredWhen`. In this example, your team must say why an order was cancelled:

```php title="app/Admin/OrderResource.php" preview="A Cancelled status above a required Notes textarea saying the customer ordered it twice."
use App\Enums\OrderStatus;
use Halogen\Form\Select;
use Halogen\Form\Textarea;

use function Halogen\Form\field;

Select::enum($order->status),
Textarea::make($order->notes)
    ->nullable()
    ->rows(3)
    ->requiredWhen(field($order->status)->eq(OrderStatus::Cancelled))
    ->helperText('Why the order was cancelled.'),
```

If the condition only compares one field with one value, `requiredIf` is shorter. You may read about it and similar rules on the [validation](validation.md#validation-rules) page.

If you use both on one field, call `requiredWhen` first. It replaces the conditions set before it, while the shorter methods add to them.

To keep a value as it is, use `disabledWhen`. Here the shipping method can't change once the parcel has left:

```php title="app/Admin/OrderResource.php" preview="A Shipped status above a disabled Shipping method holding Express."
Select::enum($order->status),
Select::enum($order->shipping_method)
    ->disabledWhen(field($order->status)->isIn([OrderStatus::Shipped, OrderStatus::Delivered])),
```

The server ignores a value sent for a disabled field, so the record keeps its own. On the create page, the column uses its default. If the column needs a value and has no default, set it in a [hook](../resources/lifecycle-hooks.md).

A condition follows the values in the form, so someone who may change the status can open the field again. To keep a field from some users, [decide who may change it](fields.md#deciding-who-may-see-or-change-a-field) instead.

### Locking the whole form

You may also call `disabledWhen` on the form. In this example, nobody can edit an order that was delivered or cancelled:

```php title="app/Admin/OrderResource.php"
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;

public function form(Columns $order): Form
{
    return Form::make([
        Select::enum($order->status),
        TextInput::make($order->number)->required(),
    ])->disabledWhen(field($order->status)->isIn([OrderStatus::Delivered, OrderStatus::Cancelled]));
}
```

This condition reads the saved record, not what someone types, and only on the edit page. While it holds, the page has no Save button and the server refuses an update. To tell your team why, [lock the form from the resource](../resources/editing-records.md#locking-the-form) instead.

## Options that depend on another field

A select may load its options from the value of another field, using `optionsUsing` as shown on the [select page](select.md#options-that-depend-on-another-field). If the options are records, your function may query them. This one returns the categories under another category:

```php title="app/Admin/CategoryResource.php"
use App\Models\Category;

/** @return array<int, string> */
public static function under(string $parent): array
{
    return Category::query()
        ->where('parent_id', $parent)
        ->orderBy('name')
        ->get()
        ->mapWithKeys(fn (Category $category): array => [$category->id => $category->name])
        ->all();
}
```

When the other field changes, Halogen loads the options again and clears a choice that isn't among them. While the other field is empty, your function isn't called and there are no options. When the form is saved, the server checks the choice again.

In an item of a repeater, the options may depend on a field of the [form around it](select.md#depending-on-the-form-around-an-item).

You may depend on several fields. Pass their columns after the function, which receives their values as strings in the same order.

## Asking the server for a value

A condition can't look something up in your database. For that, pass a function to `afterStateUpdated`. It runs on the server each time someone changes the field. In this example, choosing a customer fills in the country they live in:

```php title="app/Admin/OrderResource.php" preview="Ethan Carter chosen as the Customer, with United States filled in below as the Shipping country."
use App\Models\Customer;
use Halogen\Form\FormState;
use Halogen\Form\Select;
use Halogen\Form\TextInput;

TextInput::make($order->number)->prefix('#')->required()->maxLength(20),
Select::relationship($order->customer->name)
    ->label('Customer')
    ->searchable()
    ->required()
    ->afterStateUpdated(fn (FormState $state) => $state->set(
        $order->shipping_country,
        Customer::query()->find($state->get($order->customer_id))?->country,
    )),
TextInput::make($order->shipping_country)->required()->maxLength(100),
```

Your function receives the form as it is on the screen. Read a field with `get` and change one with `set`. Nothing is saved until someone submits the form, and they may still change what you filled in.

A function only runs when someone changes its own field. If your code sets a field that has a function too, that function doesn't run.

Your function can only read the fields that the user may see, and only change those they may edit. It may also fill in a `readOnly` field, which shows the value and isn't saved. If someone changes the field again before the answer arrives, Halogen ignores the first answer.

### Choosing when the request is sent

By default, the form sends a request at each change. For a text input, this means one for every character. You may wait until someone stops typing using `liveDebounced`:

```php title="app/Admin/OrderResource.php"
use Illuminate\Support\Str;

TextInput::make($order->number)
    ->required()
    ->liveDebounced(500)
    ->afterStateUpdated(fn (FormState $state) => $state->set(
        $order->number,
        Str::upper($state->get($order->number) ?? ''),
    )),
```

To send the request when they leave the field, use `liveOnBlur`, as in the next example.

### Changing how a field appears

Your function may also change other fields on the page. In this example, a parcel that leaves the country has fewer options:

```php title="app/Admin/OrderResource.php"
use Halogen\Form\Textarea;
use Halogen\Form\TimePicker;
use Halogen\Form\Toggle;

TextInput::make($order->shipping_country)
    ->required()
    ->liveOnBlur()
    ->afterStateUpdated(function (FormState $state) use ($order): void {
        $country = $state->get($order->shipping_country);
        $isAbroad = $country !== null && $country !== 'United States';
        $state->setOptions($order->shipping_method, $isAbroad
            ? ['standard' => 'Standard']
            : ['standard' => 'Standard', 'express' => 'Express', 'pickup' => 'Pickup']);
        $state->setHidden($order->deliver_after, $isAbroad);
        $state->setDisabled($order->gift_wrap, $isAbroad);
        $state->setRequired($order->notes, $isAbroad);
    }),
Select::enum($order->shipping_method),
TimePicker::make($order->deliver_after),
Toggle::make($order->gift_wrap),
Textarea::make($order->notes)->nullable(),
```

There are four methods for this:

- `setOptions` replaces the options that a select shows. Pass each label by its value.
- `setHidden` hides a field.
- `setDisabled` disables a field.
- `setRequired` adds the asterisk.

Pass `false` to the last three to undo an earlier call. A field's own conditions still apply, so you can't show a field that `visibleWhen` hides.

If the create and edit pages should behave differently, read `operation` to find out which one is open.

:::warning
These four methods only change the page. When the form is saved, Halogen checks the field's own options, rules and conditions. To refuse a value, also give the field a condition or a [rule](validation.md).
:::

### Filling a field in a repeater

Inside a [repeater](repeater.md), your function receives the item that changed. Here each line of an order starts at the price of its product:

```php title="app/Admin/OrderResource.php"
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Form\Repeater;

Repeater::hasMany($order->items, fn (Columns $item): array => [
    Select::relationship($item->product->name)
        ->required()
        // A line starts at its product's price, which the team can lower for a discount.
        ->afterStateUpdated(fn (FormState $state) => $state->set(
            $item->unit_price,
            Product::query()->find($state->get($item->product_id))?->price,
        )),
    TextInput::make($item->quantity)->required()->minValue(1),
    TextInput::make($item->unit_price)->prefix('$')->required(),
]),
```

Use the columns of the item, as the example does, to read and set the fields of that item.

### Adding up a repeater

You may give the repeater itself a function too. It runs when someone changes, adds or removes an item. Read the items with `items`, and set a field of the form:

```php title="app/Admin/OrderResource.php" preview="Two items, headphones for 249.00 and earbuds for 129.00, above a read-only Total of 378.00."
use App\Models\OrderItem;
use Halogen\Form\TableColumn;

Repeater::hasMany($order->items, fn (Columns $item): array => [
    Select::relationship($item->product->name)->required(),
    TextInput::make($item->quantity)->required()->minValue(1),
    TextInput::make($item->unit_price)->prefix('$')->required(),
])
    ->table([TableColumn::make('Product'), TableColumn::make('Quantity'), TableColumn::make('Unit price')])
    ->liveDebounced(500)
    ->afterStateUpdated(fn (FormState $state) => $state->set(
        $order->total,
        $state->items($order->items)
            ->sum(fn (OrderItem $item): float => $item->quantity * $item->unit_price),
    )),
TextInput::make($order->total)->prefix('$')->default(0)->readOnly(),
```

You receive a collection of `OrderItem` models, which aren't saved. An attribute that is still empty is `null`.

If a field of the item has a function of its own, that one runs first. The total then counts the price that it filled in.

The total isn't saved with the form, since the field is read-only. Add up the stored items in the `afterCreate` and `afterSave` [hooks](../resources/lifecycle-hooks.md) and save it there. If the column can't be empty, set it to zero in `mutateBeforeCreate`.

The `items` method reads the items of a [related-records repeater](repeater.md#editing-related-records). For a list in a JSON column, use `get` with the column.

### Filling the items of a repeater

A function may also change the items, using `eachItem` with the relationship, or `eachItemIn` with the column and the class of its items. It works in a function of the repeater and in one of any other field of the form. In this example, the country of a customer fills the addresses that don't have one yet:

```php title="app/Admin/CustomerResource.php"
use App\Admin\Items\Address;

TextInput::make($customer->country)->required()->afterStateUpdated(
    fn (FormState $state) => $state->eachItemIn(
        $customer->addresses,
        Address::class,
        fn (FormState $item, Columns $address) => $item->get($address->country)
            ?? $item->set($address->country, $state->get($customer->country)),
    ),
)->liveOnBlur(),
Repeater::make($customer->addresses, Address::class, Address::fields(...)),
```

Your closure runs once for each item. It receives the item, which has the methods of the form, and the item's columns.

Only the fields that you set change. Everything else that your team typed stays as it is, even in the same item. If the user can't see or change a field of the items, setting it has no effect.

Setting a field of an item runs neither the function of that field nor the one of the repeater. To replace the whole list of a JSON column, use `set` with the column.

### Adding and removing the items of a repeater

Sometimes a choice decides which items belong in the list. In this example, choosing a customer starts the order at the products of their last one. The blank lines go first, and an order that has a product already stays as it is:

```php title="app/Admin/OrderResource.php"
use App\Models\Order;

Select::relationship($order->customer->name)
    ->required()
    ->afterStateUpdated(function (FormState $state) use ($order): void {
        $last = Order::query()
            ->where('customer_id', $state->get($order->customer_id))
            ->latest('placed_at')
            ->first();
        if ($last === null) {
            return;
        }

        $state->removeItems(
            $order->items,
            fn (FormState $line, Columns $item): bool => $line->get($item->product_id) === null,
        );
        if ($state->items($order->items)->isNotEmpty()) {
            return;
        }
        foreach ($last->items as $sold) {
            $state->addItem(
                $order->items,
                fn (FormState $line, Columns $item) => $line
                    ->set($item->product_id, $sold->product_id)
                    ->set($item->unit_price, $sold->unit_price),
            );
        }
    }),
Repeater::hasMany($order->items, fn (Columns $item): array => [
    Select::relationship($item->product->name)->required(),
    TextInput::make($item->quantity)->required()->default(1),
    TextInput::make($item->unit_price)->prefix('$')->required(),
]),
```

The `addItem` method puts an item at the end of the list and passes it to your closure. It returns `false` if the list already has its `maxItems`. To remove items, pass `removeItems` a closure that returns `true` for the ones to drop. For a list in a JSON column, use `addItemIn` and `removeItemsIn`, which also take the class of the items.

An item that you add starts at the defaults of its fields, like one that the user adds. That is why each line here has a quantity of 1. The items that stay keep what your team typed in them and any file that is still uploading. The cursor stays where it was, and a screen reader says how many items came and went.

If someone edits the list before the answer arrives, Halogen leaves their list as it is. Nothing is saved until they submit the form. The save then checks the `minItems` of the repeater and whether the user may create and delete the related records.

You can add and remove items even if the repeater uses `withoutAdding` or `withoutDeleting`, which only remove the buttons. A repeater that the user can't change keeps its items.

### Filling a field in an action

Live fields also work in the form of an [action](../actions/modals.md). In this example, choosing UPS starts the tracking number with `1Z`:

```php title="app/Admin/Actions/ShipInput.php"
use Halogen\Action\Input;

final readonly class ShipInput implements Input
{
    public function __construct(
        public string $carrier,
        public string $tracking_number,
    ) {}
}
```

```php title="app/Admin/Actions/ShipWithCarrier.php"
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\FormState;
use Halogen\Form\Select;
use Halogen\Form\TextInput;

/** @extends Action<Order, ShipInput> */
final class ShipWithCarrier extends Action
{
    public function ability(): string
    {
        return 'ship';
    }

    public function definition(Definition $action): Definition
    {
        return $action->schema(ShipInput::class, fn (Columns $input): array => [
            Select::make($input->carrier)
                ->options(['ups' => 'UPS', 'fedex' => 'FedEx', 'dhl' => 'DHL'])
                ->required()
                ->afterStateUpdated(function (FormState $state) use ($input): void {
                    // UPS numbers start with "1Z", which the team then completes from the label.
                    if ($state->get($input->carrier) === 'ups') {
                        $state->set($input->tracking_number, '1Z');
                    }
                }),
            TextInput::make($input->tracking_number)->required()->maxLength(40),
        ]);
    }

    public function handle(Order $order): ActionResult
    {
        $order->forceFill(['status' => OrderStatus::Shipped, 'shipped_at' => now()])->save();

        return ActionResult::success("Order #{$order->number} shipped.");
    }
}
```

### Testing a live field

You may test the function without a browser. Set a value and check what the form fills in:

```php title="tests/Feature/OrderFormTest.php"
use App\Admin\OrderResource;
use App\Enums\Role;
use App\Models\Customer;
use App\Models\Order;
use App\Models\User;
use Halogen\Eloquent\Columns;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('fills the country from the customer', function () {
    /** @var TestCase $this */
    $customer = Customer::query()->firstOrFail();
    $order = new Columns(Order::class);
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());

    $this->panel()->resource(OrderResource::class)
        ->formState($order->customer_id, ['customer_id' => $customer->id])
        ->assertOk()
        ->assertJsonPath('state.shipping_country', $customer->country);
});
```

## Changing a value before or after the form

Sometimes the column should hold something else than what someone typed. For example, you may save an email address in lowercase or a weight in grams.

A few common changes have a method of their own. Halogen [trims text](text-input.md#cleaning-text-before-validation) by default, and a text input may also remove characters or [follow another field](text-input.md#filling-one-field-from-another). For anything else, use one of these methods.

### Before validation

Use `dehydrateStateUsing` when the rules should check the changed value. This example puts the email address in lowercase before it checks whether another customer uses it:

```php title="app/Admin/CustomerResource.php"
use Halogen\Form\TextInput;
use Illuminate\Support\Str;

TextInput::make($customer->email)
    ->email()
    ->required()
    ->unique()
    ->dehydrateStateUsing(fn (mixed $email): mixed => is_string($email) ? Str::lower($email) : $email),
```

The value isn't validated yet when your function receives it as `mixed`, so return anything you don't recognize as it is.

### After validation

Use `mutateDehydratedStateUsing` to change a valid value just before it's saved. Here a name keeps one space between its words:

```php title="app/Admin/CustomerResource.php"
TextInput::make($customer->name)
    ->required()
    ->maxLength(255)
    ->mutateDehydratedStateUsing(fn (string $name): string => Str::squish($name)),
```

### When the form opens

Use `formatStateUsing` to change the saved value before the page shows it. Your function receives the value as the form holds it, such as the text of a date:

```php title="app/Admin/ProductResource.php" preview="A SKU input displaying AUD-1001 in capitals."
TextInput::make($product->sku)
    ->label('SKU')
    ->formatStateUsing(fn (string $sku): string => Str::upper($sku)),
```

### Showing another unit

If the form shows a value in another unit, convert it both ways. The `formatStateUsing` method converts the saved value for the page, and `dehydrateStateUsing` converts it back. This form shows kilograms and saves grams:

```php title="app/Admin/ParcelResource.php"
TextInput::make($parcel->weight)
    ->required()
    ->suffix('kg')
    ->formatStateUsing(fn (float $grams): float => $grams / 1000)
    ->dehydrateStateUsing(fn (mixed $kilograms): mixed => is_numeric($kilograms) ? $kilograms * 1000 : $kilograms),
```

You may call each of these methods more than once, and the functions run in order.

## Available methods

These methods build a condition:

| Option | Method | Does |
|---|---|---|
| Field | `field` | Start a condition with a field. |
| Form around an item | `outerField`, `outer` | Start a condition in an item with a field of the form around it. |
| Value | `eq`, `isIn`, `isTrue` | Match a value, one of a list or a switch that is on. |
| Presence | `filled`, `blank` | Check that there is a value, or none. |
| Comparison | `gt`, `gte`, `lt`, `lte` | Compare with a value. |
| Two fields | The same, with `field` | Compare with another field. |
| Text | `startsWith`, `contains` | Find a text at the start or anywhere. |
| List | `countGt` | Check that a list has more items than a number. |
| Logic | `and`, `or`, `not` | Combine conditions or turn one around. |

These methods use a condition or change a value:

| Option | Method | Does |
|---|---|---|
| Visibility | `visibleWhen`, `hiddenWhen` | Show or hide a field or a layout. |
| Hidden value | `dehydratedWhenHidden` | Save a field that a condition hides. |
| Required | `requiredWhen` | Require a value. |
| Disabled | `disabledWhen` | Disable a field or the whole form. |
| Before validation | `dehydrateStateUsing` | Change what the rules check. |
| After validation | `mutateDehydratedStateUsing` | Change what is saved. |
| On opening | `formatStateUsing` | Change the saved value first. |
| Display | `formatStateUsing` | Convert the saved value for the page. |

These methods belong to a live field and the form its function receives:

| Option | Method | Does |
|---|---|---|
| Function | `afterStateUpdated` | Run on the server when the field changes. |
| Timing | `liveOnBlur`, `liveDebounced` | Send at each change, on leaving or after a pause. |
| Values | `get`, `set` | Read or change a field. |
| Items | `items`, `eachItem`, `eachItemIn` | Read or change the items of a repeater. |
| Number of items | `addItem`, `addItemIn`, `removeItems`, `removeItemsIn` | Add or remove items. |
| Appearance | `setOptions`, `setHidden`, `setDisabled`, `setRequired` | Change a field on the page. |
| Page | `operation` | Tell the create page from the edit page. |
