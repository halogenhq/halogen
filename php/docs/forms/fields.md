# Fields

Label a field, help your team fill it in and decide when the form accepts its value.

## Introduction

A field lets your team edit one value. For example, the shop uses a [text input](text-input.md) for the code on a product's shelf label:

```php title="app/Admin/ProductResource.php" preview="A required SKU input holding AUD-1001."
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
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
            TextInput::make($product->sku)->label('SKU')->required(),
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

This page covers the methods that fields share, such as labels, help and defaults. A field only has the methods that make sense for it.

## Changing the label

By default, Halogen makes the label from the column's name, so `shipping_country` becomes "Shipping country". You may choose another label using `label`:

```php title="app/Admin/OrderResource.php" preview="An input labelled Order number holding 10263."
use Halogen\Form\TextInput;

TextInput::make($order->number)->label('Order number'),
```

If the heading of a section already names the field, you may hide the label using `hiddenLabel`. Screen readers still announce it, so keep a label that makes sense on its own:

```php title="app/Admin/ProductResource.php" preview="A Product name section with Aria Wireless Headphones in the input and no repeated label."
use Halogen\Form\Section;

Section::make('Product name')->schema([
    TextInput::make($product->name)->hiddenLabel(),
]),
```

### Placing the label beside the input

By default, the label sits above the input. Use `inlineLabel` to put it beside the input. On a narrow form, the label moves back above:

```php title="app/Admin/CustomerResource.php" preview="A Phone label beside an input holding +1 415 555 0142."
TextInput::make($customer->phone)->tel()->nullable()->inlineLabel(),
```

## Helping your team fill in a field

You may show an example in an empty field using `placeholder`:

```php title="app/Admin/CustomerResource.php" preview="An empty Phone input suggesting +1 555 0100."
use Halogen\Form\TextInput;

TextInput::make($customer->phone)->tel()->nullable()->placeholder('+1 555 0100'),
```

A placeholder disappears as soon as someone types. For instructions that should stay in view, use `helperText`:

```php title="app/Admin/ProductResource.php" preview="A Stock input showing 25 with Reordered below 10 units underneath."
TextInput::make($product->stock)->helperText('Reordered below 10 units.')->required(),
```

### Adding a hint

To show a short note at the other end of the label's row, use `hint`:

```php title="app/Admin/OrderResource.php" preview="A Shipping country input with the hint Where the parcel goes."
TextInput::make($order->shipping_country)->hint('Where the parcel goes'),
```

You may add an icon to the hint using `hintIcon`:

```php title="app/Admin/OrderResource.php" preview="A lock beside the hint Set by the store above order number 10263."
use Halogen\Schema\Icon;

TextInput::make($order->number)->hint('Set by the store')->hintIcon(Icon::Lock),
```

To draw attention to the hint, give it a color using `hintColor`:

```php title="app/Admin/ProductResource.php" preview="A Price input with the amber hint Includes tax."
use Halogen\Schema\Color;

TextInput::make($product->price)->hint('Includes tax')->hintColor(Color::Warning)->required(),
```

If the icon is enough, you may leave out the text and explain the icon in a tooltip using `hintIconTooltip`:

```php title="app/Admin/OrderResource.php" preview="A lock opposite the Number label. Hover over it to read how the store numbers orders."
TextInput::make($order->number)
    ->hintIcon(Icon::Lock)
    ->hintIconTooltip('The store numbers orders as customers place them.'),
```

To put a button beside the hint, see [form actions](form-actions.md).

### Formatting help and hints

Help and hints may use Markdown. Pass `Markdown::make` to `helperText` or `hint` in place of plain text.

You may also put an icon right after the label. Pass `Slot::icon` to the `afterLabel` method:

```php title="app/Admin/ProductResource.php" preview="A store icon after SKU, a Warehouse hint and a reminder with shelf label in bold."
use Halogen\Form\Markdown;
use Halogen\Form\Slot;

TextInput::make($product->sku)
    ->label('SKU')
    ->afterLabel(Slot::icon(Icon::Store))
    ->hint('Warehouse')
    ->helperText(Markdown::make('Use the code on the **shelf label**.')),
```

For text in the same place, use `Slot::text`. You may put an icon before the text using `prefixIcon`, and color both using `color`:

```php title="app/Admin/ProductResource.php" preview="A gray globe and Public after the Name label."
TextInput::make($product->name)->afterLabel(Slot::text('Public')->prefixIcon(Icon::Globe)->color(Color::Gray)),
```

### Counting characters

You may count the characters as someone types. Pass `Slot::characterCount` to the `belowContent` method. If the field has a maximum length, the count shows it too:

```php title="app/Admin/ProductResource.php" preview="A product code of AUD-1001 with 8 / 32 below it."
TextInput::make($product->sku)->maxLength(32)->belowContent(Slot::characterCount()),
```

The `belowContent` method takes text and icons as well. A character count can't go after the label.

## Requiring a value

The `required` method adds an asterisk to the label, and the server refuses an empty value:

```php title="app/Admin/CustomerResource.php" preview="An asterisk beside Name above Ethan Carter."
use Halogen\Form\TextInput;

TextInput::make($customer->name)->required(),
```

To require the value on one page only, use `requiredOn`. Here your team enters the order number when creating an order, and `disabledOn` keeps it from changing on the edit page:

```php title="app/Admin/OrderResource.php" preview="A disabled Number input holding 10263 without a required mark on the edit page."
use Halogen\Schema\Operation;

TextInput::make($order->number)->requiredOn(Operation::Create)->disabledOn(Operation::Edit),
```

To require a value without showing the asterisk, use `withoutRequiredMark`:

```php title="app/Admin/CategoryResource.php" preview="A required Name field holding Headphones with no asterisk."
TextInput::make($category->name)->required()->withoutRequiredMark(),
```

A select with one choice, a radio, toggle buttons and an icon picker are required without calling the method. If the column may be null, call `nullable` on the field to let your team leave it empty.

A text field that is left empty saves an empty string. If you call `nullable`, it saves `null` instead. An empty number or date always saves `null`. If its column can't be null, call `required` or give the field a [default](#setting-a-default), or the panel's test and `php artisan halogen:doctor` report it.

### Checking a field before submission

By default, the server validates a field when the form is submitted. You may also check it as soon as someone changes it and moves on, using `liveValidation`. This check saves nothing.

For example, you may tell your team right away that an email address is taken:

```php title="app/Admin/CustomerResource.php" preview="An error below Email says the address is taken, with Phone still empty."
TextInput::make($customer->email)->email()->required()->unique()->liveValidation(),
TextInput::make($customer->phone)->tel()->nullable()->withoutLiveValidation(),
```

If the [whole panel](#setting-panel-defaults) checks fields early, you may make one field wait for the submission using `withoutLiveValidation`. For the rules you may add and the wording of errors, see [validation](validation.md).

## Setting a default

You may start the create page with a value using `default`. In this example, each product starts as a draft:

```php title="app/Admin/ProductResource.php" preview="An open Status select with Draft chosen and Active and Archived available."
use App\Enums\ProductStatus;
use Halogen\Form\Select;

Select::enum($product->status)->default(ProductStatus::Draft),
```

If the value depends on the moment or on the user, pass a function to `defaultUsing`. Here an order starts with the current date and time:

```php title="app/Admin/OrderResource.php"
use Halogen\Form\DateTimePicker;

DateTimePicker::make($order->placed_at)->defaultUsing(fn () => now()),
```

The function runs on the server, so it may also ask the database. Here a new category goes after the others:

```php title="app/Admin/CategoryResource.php"
use App\Models\Category;
use Halogen\Form\TextInput;

TextInput::make($category->position)->defaultUsing(fn (): int => Category::query()->count() + 1),
```

The function runs each time a page loads the form, so keep its query fast. If it throws an exception, the page shows that error.

The default also applies when a request creates a record without sending the field. It never changes a record that already exists.

## Showing a field on particular pages

You may hide a field on some pages using `hiddenOn`. In this example, the create page doesn't ask when the order shipped:

```php title="app/Admin/OrderResource.php"
use Halogen\Form\DateTimePicker;
use Halogen\Schema\Operation;

DateTimePicker::make($order->shipped_at)->hiddenOn(Operation::Create),
```

If it's shorter to list the pages that have the field, use `visibleOn`. Pass all the pages in one call. Here the order number appears when creating or viewing an order:

```php title="app/Admin/OrderResource.php"
use Halogen\Form\TextInput;

TextInput::make($order->number)->required()->visibleOn(Operation::Create, Operation::View),
```

A field that is hidden on a page is neither validated nor saved there. To send a value without showing an input, use a [hidden field](hidden.md).

### Depending on another field

You may hide a field while a [condition](conditional-fields.md) holds using `hiddenWhen`, and require it using `requiredWhen`. Here the gift message appears, and is required, once someone chooses gift wrapping:

```php title="app/Admin/OrderResource.php" preview="Gift wrap is on and the required Gift message reads Happy birthday, Maya!"
use Halogen\Form\Textarea;
use Halogen\Form\Toggle;

use function Halogen\Form\field;

Toggle::make($order->gift_wrap),
Textarea::make($order->notes)
    ->nullable()
    ->label('Gift message')
    ->hiddenWhen(field($order->gift_wrap)->eq(false))
    ->requiredWhen(field($order->gift_wrap)->isTrue()),
```

The `visibleWhen` method shows a field only while its condition holds. By default, a field that a condition hides isn't saved. If you want to save it anyway, use `dehydratedWhenHidden`:

```php title="app/Admin/ProductResource.php"
use App\Enums\ProductStatus;
use Halogen\Form\Select;

Select::enum($product->status),
Toggle::make($product->featured)
    ->visibleWhen(field($product->status)->eq(ProductStatus::Active))
    ->dehydratedWhenHidden(),
```

Here a change to Featured is saved even if someone then turns the product back into a draft. The method doesn't save a field that is hidden on the page, disabled or read-only.

## Preventing changes

If your team should see a value without changing it, use `disabled`:

```php title="app/Admin/ProductResource.php" preview="A disabled product code holding AUD-1001."
use Halogen\Form\TextInput;

TextInput::make($product->sku)->disabled(),
```

To disable it on one page only, use `disabledOn`. Here your team chooses the customer when taking the order, and can't change it later:

```php title="app/Admin/OrderResource.php" preview="A disabled Customer select showing Ethan Carter."
use Halogen\Form\Select;
use Halogen\Schema\Operation;

Select::relationship($order->customer->name)->label('Customer')->required()->disabledOn(Operation::Edit),
```

To disable it depending on the rest of the form, pass a [condition](conditional-fields.md) to `disabledWhen`. Here the shipping method can't change once the order has shipped:

```php title="app/Admin/OrderResource.php" preview="A Shipped status above a disabled Shipping method holding Express."
use App\Enums\OrderStatus;

use function Halogen\Form\field;

Select::enum($order->status),
Select::enum($order->shipping_method)
    ->disabledWhen(field($order->status)->isIn([OrderStatus::Shipped, OrderStatus::Delivered])),
```

For a value that your application calculates, such as a total, use `readOnly`:

```php title="app/Admin/OrderResource.php" preview="A read-only Total input with a dollar sign before 378.00."
TextInput::make($order->total)->prefix('$')->readOnly(),
```

The server ignores a value sent for any of these fields, so an edit keeps what the record holds.

A new record still needs a value for each column that can't be empty. Set it in the `mutateBeforeCreate` [hook](../resources/lifecycle-hooks.md).

### Deciding who may see or change a field

You may show a field only to some users by passing an ability to `visibleFor`. If the others may read the value but not change it, use `editableFor`:

```php title="app/Admin/ProductResource.php"
TextInput::make($product->cost)->nullable()->visibleFor('viewCost'),
TextInput::make($product->price)->editableFor('viewCost')->required(),
```

Here only admins see the cost. Staff see the price but can't change it. To define an ability, see [authorization](../users/authorization.md).

## Focusing a field

You may place the cursor in a field when the page opens using `autofocus`. If several fields ask for it, the first one gets it:

```php title="app/Admin/ProductResource.php" preview="An empty required Name input ready for typing."
use Halogen\Form\TextInput;

TextInput::make($product->name)->required()->autofocus(),
```

## Arranging fields in columns

By default, a field takes a full row of the form, or one column inside a [grid](layout.md). You may choose how many columns it takes using `columnSpan`:

```php title="app/Admin/OrderResource.php" preview="Number and Total share a row above Notes spanning two columns."
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;

TextInput::make($order->number)->columnSpan(1),
TextInput::make($order->total)->prefix('$')->required()->columnSpan(1),
Textarea::make($order->notes)->nullable()->rows(3)->columnSpan(2),
```

To fill the row whatever the number of columns, use `columnSpanFull`:

```php title="app/Admin/OrderResource.php" preview="Number and Shipping country share a row above a full-width Notes textarea."
TextInput::make($order->number)->columnSpan(1),
TextInput::make($order->shipping_country)->columnSpan(1),
Textarea::make($order->notes)->nullable()->rows(3)->columnSpanFull(),
```

You may also change the span with the width of the form. Pass an array of widths to `columnSpan`:

```php title="app/Admin/ProductResource.php" preview="A three-column grid holding the Name input, Aria Wireless Headphones, and the SKU input, AUD-1001."
use Halogen\Form\Grid;

Grid::make()->columns(3)->schema([
    TextInput::make($product->name)->columnSpan(['default' => 1, '2xl' => 2]),
    TextInput::make($product->sku),
]),
```

### Choosing a starting column and order

The `columnStart` method places a field in a certain column, counting from one. Here the total starts in the second column, and the first one stays empty:

```php title="app/Admin/OrderResource.php" preview="Number across a full row above Total in the second column, with the first column empty."
TextInput::make($order->number),
TextInput::make($order->total)->prefix('$')->required()->columnSpan(1)->columnStart(2),
```

You may change the order on the screen using `columnOrder`. A field with a negative number comes before the others, and one with a positive number comes after them:

```php title="app/Admin/OrderResource.php" preview="Total appears before Number, followed by Shipping country on the next row."
TextInput::make($order->number)->columnSpan(1),
TextInput::make($order->total)->prefix('$')->required()->columnSpan(1)->columnOrder(-1),
TextInput::make($order->shipping_country)->columnSpan(1),
```

See [layouts](layout.md) for grids, groups and container sizes.

## Setting panel defaults

You may set some defaults for every form of the panel. Pass `FormDefaults::make` to the panel's `formDefaults` method:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Form\FormDefaults;

->formDefaults(FormDefaults::make()->withoutTrim()->withoutSeconds()->liveValidation());
```

- By default, Halogen trims the spaces around text, except in a password. The `withoutTrim` method keeps them.
- By default, time pickers show seconds. The `withoutSeconds` method hides them.
- By default, the server validates a form when it's submitted. The `liveValidation` method also checks each field as your team leaves it.

A field's own setting wins over the panel's.

## Collecting a value without saving it

Suppose you want to ask whether to email the customer an order confirmation. Your application needs the answer once, after it creates the order, so it doesn't need a column.

Pass the field `$order->input('send_confirmation')` in place of a column. Once the order is saved, the resource's `onInputs` method receives the answer:

```php title="app/Admin/OrderResource.php"
use App\Mail\OrderConfirmation;
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Mail;
use SensitiveParameter;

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
            TextInput::make($order->number)->prefix('#')->required()->maxLength(20),
            Select::relationship($order->customer->name)->searchable()->required(),
            TextInput::make($order->total)->prefix('$')->required()->minValue(0),
            TextInput::make($order->shipping_country)->required()->maxLength(100),
            DateTimePicker::make($order->placed_at)->required(),
            Toggle::make($order->input('send_confirmation'))
                ->label('Email the customer a confirmation')
                ->default(true)
                ->visibleOn(Operation::Create),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->searchable(),
        ]);
    }

    #[\Override]
    public function onInputs(Model $order, #[SensitiveParameter] array $inputs): void
    {
        if ($order->wasRecentlyCreated && ($inputs['send_confirmation'] ?? false)) {
            Mail::to($order->customer)->queue((new OrderConfirmation($order))->afterCommit());
        }
    }
}
```

If a request leaves out the toggle, Halogen uses its default, so this example sends the email. To send it only when someone asks, start the toggle off.

To fill in an extra field on the edit page, set its value in `mutateBeforeFill`. If the answer decides something before the record is written, read it in the `beforeCreate` or `beforeSave` [hook](../resources/lifecycle-hooks.md).

An extra input also helps when someone must type an email address twice. The `confirmed` rule compares a field with the one that has the same name and `_confirmation` after it. Only the first is saved on the record:

```php title="app/Admin/CustomerResource.php"
TextInput::make($customer->name)->required()->maxLength(255),
TextInput::make($customer->email)->email()->required()->unique()->confirmed(),
TextInput::make($customer->input('email_confirmation'))->label('Confirm email')->email()->required(),
TextInput::make($customer->country)->required()->maxLength(100),
```

## Available methods

For what the endings of the names mean, such as `When` and `Using`, see [method names](../reference/method-names.md).

| Option | Method | Does |
|---|---|---|
| Label | `label`, `hiddenLabel`, `inlineLabel` | Change, hide or move the label. |
| Guidance | `placeholder`, `helperText` | Show an example or lasting instructions. |
| Hint | `hint`, `hintIcon`, `hintColor`, `hintIconTooltip` | Add a note or icon beside the label. |
| Formatting | `Markdown::make` | Use plain text or Markdown. |
| Placement | `afterLabel`, `belowContent` | Add content after the label or below the input. |
| Content | `Slot::text`, `Slot::icon`, `Slot::characterCount` | Show text, an icon or a count. |
| Decoration | `prefixIcon`, `color` | Add an icon or color to the text. |
| Required | `required`, `requiredOn`, `requiredWhen` | Require a value always, on a page or under a condition. |
| Blank value | `nullable` | Let a choice stay empty, or save `null` for empty text. |
| Asterisk | `withoutRequiredMark` | Hide the mark and keep the rule. |
| Timing | `liveValidation`, `withoutLiveValidation` | Check a changed field on blur or wait for submission. |
| Initial value | `default`, `defaultUsing` | Set the value on the create page. |
| Pages | `hiddenOn`, `visibleOn` | Exclude or include particular pages. |
| Conditions | `hiddenWhen`, `visibleWhen`, `dehydratedWhenHidden` | Control visibility and submission. |
| Disabled | `disabled`, `disabledOn`, `disabledWhen` | Disable a field always, on a page or under a condition. |
| Read only | `readOnly` | Display a value without accepting changes. |
| Access | `visibleFor`, `editableFor` | Check an ability to see or edit the value. |
| Focus | `autofocus` | Focus the field when the page opens. |
| Width | `columnSpan`, `columnSpanFull` | Take several columns or the full row. |
| Position | `columnStart`, `columnOrder` | Set a starting column or visual order. |
| Panel defaults | `formDefaults`, `FormDefaults::make` | Set defaults for all forms. |
| Panel options | `withoutTrim`, `withoutSeconds`, `liveValidation` | Keep spaces, omit seconds or check fields early. |
| Extra input | `input` on the columns, `onInputs` | Collect a value apart from the record. |
| Confirmation | `confirmed` | Check a second copy of a value. |
