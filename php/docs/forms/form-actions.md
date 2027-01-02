# Form Actions

Put a button beside a field or between fields to copy a value, fill an input or look up a record.

## Introduction

A form action is a button that works with the values in a form before anyone saves it. For example, you may put a button at the end of a product code that copies it to the clipboard.

Use `ClientAction::copy` to choose the value to copy, and `suffixAction` to place the button:

```php title="app/Admin/ProductResource.php" preview="A copy button at the end of the input holding AUD-1001."
use App\Models\Product;
use Halogen\Action\ClientAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Icon;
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
            TextInput::make($product->sku)->suffixAction(
                ClientAction::copy('Copy SKU', $product->sku)->icon(Icon::Copy),
            ),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name),
        ]);
    }
}
```

This action runs in the browser, without a request. If you need to look something up, [run the action on the server](#running-an-action-on-the-server).

## Filling a field from another field

Suppose your team should be able to fill in a product's slug from its name with one click. Pass the label, the field to fill, the field to read and the change to make to `ClientAction::set`.

The `link` method shows the action as a text link, and `hintAction` places it at the other end of the label's row:

```php title="app/Admin/ProductResource.php" preview="A Generate from name link beside the Slug label above aria-headphones, with Aria Wireless Headphones in the Name input."
use Halogen\Action\ClientAction;
use Halogen\Form\TextInput;
use Halogen\Schema\Derive;

TextInput::make($product->name)->required(),
TextInput::make($product->slug)->required()->hintAction(
    ClientAction::set('Generate from name', $product->slug, $product->name, Derive::Slug)->link(),
),
```

Your team may still edit the slug afterwards. Halogen checks it when the form is saved. To fill in the slug as someone types the name, use a [derived value](text-input.md#filling-one-field-from-another) instead.

### Placing an action inside the input

To show the same action at the end of the input, give it an icon using `icon` and pass it to `suffixAction`:

```php title="app/Admin/ProductResource.php" preview="A Name input holding Aria Wireless Headphones and a wand button at the end of the Slug input."
use Halogen\Schema\Icon;

TextInput::make($product->name)->required(),
TextInput::make($product->slug)->required()->suffixAction(
    ClientAction::set('Generate from name', $product->slug, $product->name, Derive::Slug)
        ->icon(Icon::WandSparkles),
),
```

To put an action before the value, use `prefixAction`:

```php title="app/Admin/ProductResource.php" preview="A Copy SKU button before the product code AUD-1001."
TextInput::make($product->sku)->prefixAction(ClientAction::copy('Copy SKU', $product->sku)),
```

## Running an action on the server

Suppose your team chooses a customer while taking an order. You may give them a button that looks up the customer and fills in the shipping country.

Extend `FormAction`, with the model that the form edits in its `@extends` line. The action has three parts:

- `definition` describes the button. Set its name using `label` and its icon using `icon`. The `iconButton` method shows the icon alone.
- `ability` is optional. By default, anyone who may save the form may run the action. To ask the policy too, return the name of one of its abilities, as the [next example](#asking-for-confirmation) does.
- `handle` does the work. Read a field using `get` and change one using `set`.



```php title="app/Admin/Actions/UseCustomerCountry.php"
use App\Models\Customer;
use App\Models\Order;
use Halogen\Action\Definition;
use Halogen\Action\FormAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\FormState;
use Halogen\Schema\Icon;

/** @extends FormAction<Order> */
final class UseCustomerCountry extends FormAction
{
    public function definition(Definition $action): Definition
    {
        return $action
            ->label("Use the customer's country")
            ->icon(Icon::MapPin)
            ->iconButton();
    }

    /** @param Columns<Order> $order */
    public function handle(FormState $state, Columns $order): null
    {
        $customer = Customer::query()->find($state->get($order->customer_id));
        abort_if($customer === null, 422, 'Choose the customer first.');

        $state->set($order->shipping_country, $customer->country);

        return null;
    }
}
```

If nobody chose a customer yet, the action asks your team to do so first. Otherwise the country appears in the form straight away. The order itself only changes when someone saves the form.

You may run server actions on the create and edit pages of a resource, and on a [page of your own](../panels/custom-pages.md) that submits a form.

### Adding the action to a field

Pass the class of the action to `suffixAction` to put its button at the end of an input:

```php title="app/Admin/OrderResource.php" preview="Ethan Carter in the Customer select and a map pin button at the end of an empty Shipping country input."
use App\Admin\Actions\UseCustomerCountry;
use Halogen\Form\TextInput;

TextInput::make($order->shipping_country)
    ->required()
    ->maxLength(100)
    ->suffixAction(UseCustomerCountry::class),
```

To put the button in the label's row instead, use `hintAction`:

```php title="app/Admin/OrderResource.php" preview="Ethan Carter in the Customer select and a map pin button beside the Shipping country label."
use Halogen\Form\Select;

Select::relationship($order->customer->name)->label('Customer')->required(),
TextInput::make($order->shipping_country)->hintAction(UseCustomerCountry::class),
```

Place each action once in a form. Halogen finds an action by its name, so the panel doesn't start if two of them have the same one.

## Asking for input

Some actions need an answer first. For example, your team may write a product code as a department and a number, which the shop puts together. Give the action fields using `schema`, as you would for a [record action](../actions/modals.md#collecting-input). A click opens them in a modal:

```php title="app/Admin/Actions/ComposeSku.php"
use App\Models\Product;
use Halogen\Action\Definition;
use Halogen\Action\FormAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\FormState;
use Halogen\Form\TextInput;
use Illuminate\Support\Str;

/** @extends FormAction<Product, ComposeSkuInput> */
final class ComposeSku extends FormAction
{
    public function ability(): string
    {
        return 'create';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label('Compose')
            ->button()
            ->modalHeading('Compose the SKU')
            ->modalSubmitActionLabel('Fill in the SKU')
            ->schema(ComposeSkuInput::class, fn (Columns $input): array => [
                TextInput::make($input->department)->required()->maxLength(3)->placeholder('AUD'),
                TextInput::make($input->number)->required()->minValue(1)->maxValue(9999),
            ]);
    }

    /** @param Columns<Product> $product */
    public function handle(FormState $state, Columns $product, ComposeSkuInput $input): null
    {
        $state->set($product->sku, sprintf('%s-%04d', Str::upper($input->department), $input->number));

        return null;
    }
}
```

```php title="app/Admin/Actions/ComposeSkuInput.php" preview="A Compose the SKU dialog over the form, with a Department and a Number input and a Fill in the SKU button."
use Halogen\Action\Input;

final readonly class ComposeSkuInput implements Input
{
    public function __construct(
        public string $department,
        public int $number,
    ) {}
}
```

The class is the second type in the action's `@extends` line, and `handle` receives it as the last argument. The server checks the values against the rules of the fields first. If one is wrong, its message shows in the modal. To refuse a value from `handle`, throw a `ValidationException` with a message for its field. Once the action has run, the modal closes and the form shows what changed.

The fields work in the browser alone. You may use layouts, [conditions](conditional-fields.md) and [validation rules](validation.md), and a select with options that you list. The panel doesn't start if a field needs more:

- A select that finds its options in the database or in another field, and an icon picker.
- A file upload, a rich editor, and a Markdown editor whose toolbar attaches files.
- A field with `afterStateUpdated`, or a wizard step with `afterValidation`.
- A field or a layout that a policy shows, using `visibleFor` or `editableFor`.

## Asking for confirmation

You may ask your team to confirm an action using `requiresConfirmation`. To explain what will happen, use `modalHeading` and `modalDescription`.

In this example, the shop asks before it puts a product code in capitals. The `button` method shows the action as a button, `tooltip` explains it, and `prefixAction` places it before the code:

```php title="app/Admin/Actions/NormalizeSku.php"
use App\Models\Product;
use Halogen\Action\Definition;
use Halogen\Action\FormAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\FormState;
use Illuminate\Cache\RateLimiting\Limit;
use Illuminate\Support\Str;

/** @extends FormAction<Product> */
final class NormalizeSku extends FormAction
{
    public function ability(): string
    {
        return 'create';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label('Capitalize')
            ->button()
            ->tooltip('Convert the SKU to uppercase')
            ->requiresConfirmation()
            ->modalHeading('Capitalize the SKU?')
            ->modalDescription('This replaces the letters in the SKU with capitals.')
            ->authorizationTooltip()
            ->rateLimit(Limit::perHour(30));
    }

    /** @param Columns<Product> $product */
    public function handle(FormState $state, Columns $product): null
    {
        $state->set($product->sku, Str::upper($state->get($product->sku) ?? ''));

        return null;
    }
}
```

```php title="app/Admin/ProductResource.php" preview="A confirmation asking Capitalize the SKU? above the product code aud-1001."
use App\Admin\Actions\NormalizeSku;
use Halogen\Form\TextInput;

TextInput::make($product->sku)->prefixAction(NormalizeSku::class),
```

The `rateLimit` method limits how often a user may run the action. Here they may run it 30 times an hour.

To make sure of who is at the keyboard, use `requiresPasswordConfirmation`. If the user hasn't [confirmed their password](../users/profile.md#password-confirmation) recently, a dialog over the form asks for it first:

```php title="app/Admin/Actions/NormalizeSku.php"
public function definition(Definition $action): Definition
{
    return $action
        ->label('Capitalize')
        ->requiresPasswordConfirmation();
}
```

A form action can't open in a slide-over, have a second action in its modal's footer or a keyboard shortcut, run on a queue, change a table row early or ask for a record's version. For any of these, use a [record action](../actions/modals.md).

## Explaining why an action is unavailable

By default, Halogen hides an action that the user may not run. You may keep the button in view and say why it's refused:

- `authorizationTooltip` shows the reason in a tooltip, as in the example that asks for confirmation.
- `authorizationNotification` shows it when someone clicks the button.

```php title="app/Admin/Actions/NormalizeSku.php"
use Halogen\Action\Definition;

public function definition(Definition $action): Definition
{
    return $action
        ->label('Capitalize')
        ->authorizationNotification()
        ->authorizationMessage('Only an admin changes the catalog.');
}
```

The reason is the message of your policy's denial. If the policy only answers no, set a message using `authorizationMessage`. Without either, the button stays hidden.

Check the record in the policy's method. The create page has no record, so an action whose method takes one is hidden there. A form action can't use `visibleUsing`, `disabledUsing`, `modalHeadingUsing` or `modalDescriptionUsing`, and the panel doesn't start if it does.

## Placing actions in a row

If an action belongs to several fields, you may give it a row of its own. Pass both kinds of action to `Halogen\Form\Actions::make`, in the order they should appear:

```php title="app/Admin/OrderResource.php" preview="Number, Customer and Shipping country above a row with the map pin button and a Copy order number button."
use App\Admin\Actions\UseCustomerCountry;
use Halogen\Action\ClientAction;
use Halogen\Form\Actions;
use Halogen\Form\Select;
use Halogen\Form\TextInput;

TextInput::make($order->number)->required(),
Select::relationship($order->customer->name)->label('Customer')->required(),
TextInput::make($order->shipping_country)->required(),
Actions::make([
    UseCustomerCountry::class,
    ClientAction::copy('Copy order number', $order->number),
]),
```

By default, the row spans every column of the form. You may change its place using `columnSpan`, `columnStart` and `columnOrder`, as you would [on a field](fields.md#arranging-fields-in-columns). Here a copy button sits in the second column, beside the order number:

```php title="app/Admin/OrderResource.php" preview="The Number input holding 10263 with Copy order number in the second column."
use Halogen\Form\Form;

return Form::make([
    TextInput::make($order->number)->columnSpan(1),
    Actions::make([ClientAction::copy('Copy order number', $order->number)])
        ->columnSpan(1)
        ->columnStart(2)
        ->columnOrder(1),
])->columns(2);
```

### Showing the row when it's useful

The country button can't do anything until your team chooses a customer. Give the row a [condition](conditional-fields.md) using `visibleWhen` to show it only then:

```php title="app/Admin/OrderResource.php"
use function Halogen\Form\field;

Actions::make([UseCustomerCountry::class])
    ->visibleWhen(field($order->customer_id)->filled()),
```

To hide the row while a condition holds, use `hiddenWhen`. To leave it out of a page, use `hiddenOn`.

## Available methods

For the other methods of a button, see [actions](../actions/index.md).

| Option | Method | Does |
|---|---|---|
| Server action | `FormAction` | Run an action on the current form values. |
| Definition | `definition`, `ability`, `handle` | Describe the action, check access and run it. |
| Values | `get`, `set` | Read and update the form. |
| Browser action | `ClientAction::copy`, `ClientAction::set` | Copy a value or fill a field without a request. |
| Label row | `hintAction` | Place an action beside the hint. |
| Start of input | `prefixAction` | Place an action before the value. |
| End of input | `suffixAction` | Place an action after the value. |
| Trigger | `label`, `icon`, `button`, `link`, `iconButton`, `tooltip` | Choose how the action appears. |

| Denial | `authorizationTooltip`, `authorizationNotification` | Explain a denial in a tooltip or notification. |
| Denial message | `authorizationMessage` | Explain a denial that has no message. |
| Input | `schema`, `Input` | Ask for values in a modal. |
| Confirmation | `requiresConfirmation`, `modalHeading`, `modalDescription` | Ask before making a change. |
| Identity | `requiresPasswordConfirmation` | Ask who is running the action. |
| Frequency | `rateLimit` | Limit repeated runs. |
| Row | `Actions::make` | Group actions between fields. |
| Row visibility | `hiddenOn`, `visibleWhen`, `hiddenWhen` | Hide the row on a page or under a condition. |
| Grid | `columnSpan`, `columnSpanFull`, `columnStart`, `columnOrder` | Place the row in a grid. |
