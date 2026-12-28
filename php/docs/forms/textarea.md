# Textarea

Let your team write several lines of text and choose how much room the field takes.

## Introduction

A textarea lets your team write several lines of plain text, such as the delivery instructions of an order:

```php title="app/Admin/OrderResource.php" preview="A Notes textarea with separate lines for leaving the parcel at the front desk and asking for the concierge."
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Textarea;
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
            Textarea::make($order->notes)->nullable(),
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

The line breaks are saved with the text. If your team needs headings, links or lists, use a [rich editor](rich-editor.md).

Like every field, a textarea has methods for its [label, help and required mark](fields.md).

## Changing the height

By default, a textarea is four lines tall. You may choose another height using the `rows` method:

```php title="app/Admin/OrderResource.php" preview="A five-line Notes textarea with instructions for the concierge."
use Halogen\Form\Textarea;

Textarea::make($order->notes)->nullable()->rows(5),
```

### Growing with the text

If the length of the text varies, use `autosize`. The textarea starts at the height you give to `rows` and grows as someone types:

```php title="app/Admin/OrderResource.php" preview="A Notes textarea that starts at two lines and grows to show four delivery instructions."
Textarea::make($order->notes)->nullable()->rows(2)->autosize(),
```

## Changing the width

By default, a textarea fills its column. You may set its width as a number of characters using `cols`:

```php title="app/Admin/OrderResource.php" preview="A Notes textarea about 40 characters wide, with space beside it."
use Halogen\Form\Textarea;

Textarea::make($order->notes)->nullable()->cols(40),
```

This doesn't limit the length of the text. For that, [set a maximum length](validation.md#limiting-the-length). You may also [show a character count](fields.md#counting-characters) below the textarea.

## Turning off Grammarly

You may ask the Grammarly browser extension to leave the text alone using `withoutGrammarly`:

```php title="app/Admin/OrderResource.php"
use Halogen\Form\Textarea;

Textarea::make($order->notes)->nullable()->rows(12)->withoutGrammarly(),
```

## Cleaning the text

By default, Halogen trims the spaces and line breaks from both ends of the text. You may keep them using `withoutTrim`:

```php title="app/Admin/OrderResource.php"
use Halogen\Form\Textarea;

Textarea::make($order->notes)->nullable()->withoutTrim(),
```

If you turned trimming off [for the whole panel](fields.md#setting-panel-defaults), you may trim this field alone using `trim`.

To remove a character wherever it appears, use `stripCharacters`. This example removes the invisible zero-width spaces that pasted text may hold:

```php title="app/Admin/OrderResource.php"
Textarea::make($order->notes)->nullable()->stripCharacters("\u{200B}"),
```

## Filling the textarea from another field

You may fill in a textarea as your team writes in another field, using `deriveFrom`. Here a search snippet copies the product's summary, without the spaces around it:

```php title="app/Admin/ListingResource.php" preview="A Summary indented by four spaces and a Search snippet with the same text and no indent."
use Halogen\Form\Textarea;
use Halogen\Schema\Derive;

Textarea::make($listing->summary),
Textarea::make($listing->search_snippet)->deriveFrom($listing->summary, Derive::Trim),
```

The snippet stops following the summary as soon as someone edits it. To combine several fields, use `deriveFromTemplate` as you would on a [text input](text-input.md#filling-one-field-from-another).

## Setting a default

You may start the create page with some text using `default`:

```php title="app/Admin/OrderResource.php" preview="A Notes textarea filled with Leave at the front desk."
use Halogen\Form\Textarea;

Textarea::make($order->notes)->nullable()->default('Leave at the front desk.'),
```

If the text depends on who opens the form, pass a function to `defaultUsing`. Here the notes name the person who takes the order:

```php title="app/Admin/OrderResource.php"
use Illuminate\Support\Facades\Auth;

Textarea::make($order->notes)
    ->nullable()
    ->defaultUsing(fn (): string => 'Taken by '.Auth::user()?->name.' by phone.'),
```

A [default](fields.md#setting-a-default) never changes a record that already exists.

## Choosing a column type

A textarea needs a column that holds text. For a number, use a [text input](text-input.md).

If you pass a column of another type, PHPStan reports it when you analyze your application, and the panel doesn't start.

## Available methods

A textarea also has the [methods fields share](fields.md) and the [validation rules for text](validation.md).

| Option | Method | Does |
|---|---|---|
| Field | `Textarea::make` | Edit several lines of text. |
| Height | `rows`, `autosize` | Set the initial height or grow with the text. |
| Width | `cols` | Choose a width in characters. |
| Writing assistance | `withoutGrammarly` | Ask Grammarly to skip the field. |
| Cleaning | `trim`, `withoutTrim`, `stripCharacters` | Keep whitespace or remove unwanted characters. |
| Derived text | `deriveFrom`, `deriveFromTemplate` | Fill from one or more fields. |
| Initial text | `default`, `defaultUsing` | Prefill the create page. |
