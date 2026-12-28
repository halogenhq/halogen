# Forms

Build a resource form and follow a field from the moment the form opens until the record is saved.

## Defining a form

Your resource has one form, which creates records and edits them. In this example, the shop asks for a customer's name, email address, phone number and country.

```php title="app/Admin/CustomerResource.php" preview="A customer form showing Ethan Carter’s details, with an asterisk beside Name, Email and Country."
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Customer> */
final class CustomerResource extends Resource
{
    public function recordTitle(Columns $customer): Column
    {
        return $customer->name;
    }

    public function form(Columns $customer): Form
    {
        return Form::make([
            TextInput::make($customer->name)->required()->maxLength(255),
            TextInput::make($customer->email)->email()->required()->unique(),
            TextInput::make($customer->phone)->tel()->nullable()->maxLength(32),
            TextInput::make($customer->country)->required()->maxLength(100),
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name)->searchable(),
        ]);
    }
}
```

The phone number may stay blank, since its field isn't required. If another customer already uses the email address, an error appears under Email and nothing is saved.

## How a form gets its values

The create page starts with the [defaults you give its fields](fields.md#setting-a-default). The edit page starts with the values of the record.

You may change a value before the form shows it using `formatStateUsing`. For example, the shop shows a product code stored as `aud-1001` in capitals:

```php title="app/Admin/ProductResource.php" preview="A SKU input displaying AUD-1001 in capitals."
use Halogen\Form\TextInput;
use Illuminate\Support\Str;

TextInput::make($product->sku)
    ->label('SKU')
    ->formatStateUsing(fn (string $sku): string => Str::upper($sku)),
```

Opening the form doesn't change the record. If someone then saves the form, the code is saved in capitals.

## Responding to changes

Suppose an order needs its shipping date only once it's marked as shipped. You may give the field a [condition](conditional-fields.md), and the browser shows the field as soon as the status changes. The server checks the same condition again when someone saves the form.

If the answer is in your database, use a [live field](conditional-fields.md#live-fields), which asks the server each time the value changes. Or, let your team ask for it with a button using a [form action](form-actions.md).

## Locking the whole form

Once an order is delivered or cancelled, you may want to keep it as it is. Pass a [condition](conditional-fields.md) to the `disabledWhen` method of the form:

```php title="app/Admin/OrderResource.php"
use App\Enums\OrderStatus;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;

use function Halogen\Form\field;

public function form(Columns $order): Form
{
    return Form::make([
        Select::enum($order->status),
        TextInput::make($order->number)->required(),
    ])->disabledWhen(field($order->status)->isIn([OrderStatus::Delivered, OrderStatus::Cancelled]));
}
```

The condition reads the saved order. While it holds, your team may read the edit page but can't save it. The create page is never locked.

## Saving the form

When someone submits the form, Halogen leaves out the fields they may not change. It then trims the text, runs the functions you set to convert values, and [validates](validation.md) the result. This is why a rule such as `unique` checks a product code without the spaces around it.

You may also [change a value](conditional-fields.md#transforming-values) after it's validated, just before it's saved. You don't need this for an amount stored in cents: a [money input](text-input.md#saving-amounts-in-cents) converts it for you.

To change several fields together, use the [hooks](../resources/lifecycle-hooks.md) of the resource:

- `mutateBeforeFill` runs before the edit page shows the values.
- `mutateBeforeCreate` runs before a record is created.
- `mutateBeforeSave` runs before a record is updated.

Sometimes a form asks for something that isn't part of the record, such as whether to email the customer a confirmation. An [extra input](fields.md#extra-inputs) passes the answer to a hook, so you don't need a column for it.

## Choosing fields

Start from the value you want to save:

- For a name, a price or a quantity, use a [text input](text-input.md). For a phone number, use a [phone input](phone-input.md), and for notes, a [textarea](textarea.md).
- For one or more choices, use a [select](select.md), a [radio](radio.md), [toggle buttons](toggle-buttons.md) or a [checkbox list](checkbox-list.md). For related records, use a [relationship select](relationship-select.md).
- For yes or no, use a [checkbox](checkbox.md) or a [toggle](toggle.md).
- For a date, use a [date and time picker](date-time-picker.md) or a [date range picker](date-range-picker.md).
- For a rough number, use a [slider](slider.md). You may also offer a [color picker](color-picker.md) or an [icon picker](icon-picker.md).
- For files, use a [file upload](file-upload.md). For long content, use a [rich editor](rich-editor.md), a [Markdown editor](markdown-editor.md) or a [code editor](code-editor.md).
- For a list, use a [tags input](tags-input.md), a [key-value field](key-value.md), a [repeater](repeater.md) or a [builder](builder.md).

## Arranging the form

You may arrange fields in [columns and groups](layout.md), or split a long form into [sections, tabs or steps](sections.md). If your team may leave a form unfinished, see [drafts and autosave](drafts-and-autosave.md).

For labels, help and the other methods that fields share, see the [fields page](fields.md). You may also [translate a field](translatable-fields.md), [control who may edit it](../users/authorization.md) and [test your form](../testing/resources.md).
