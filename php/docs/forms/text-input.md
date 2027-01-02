# Text Input

Collect one line of text, check a password or let your team enter a price or quantity.

## Introduction

A text input lets your team enter one line of text or a number. Pass the column to edit to `TextInput::make`:

```php title="app/Admin/CustomerResource.php" preview="A Name input holding Ethan Carter."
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
            TextInput::make($customer->name),
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name),
        ]);
    }
}
```

For several lines of text, use a [textarea](textarea.md). For a verification code, use a [one-time code input](one-time-code-input.md).

Like every field, a text input has methods for its [label, help and required mark](fields.md). You may also [limit its length or check its format](validation.md).

## Asking for an email address, phone number or URL

The `email` method shows a keyboard for email addresses on a phone, and the server checks the address. In this example, no other customer may have the same one:

```php title="app/Admin/CustomerResource.php"
use Halogen\Form\TextInput;

TextInput::make($customer->email)->email()->required()->unique(),
```

For a phone number, use `tel`:

```php title="app/Admin/CustomerResource.php"
TextInput::make($customer->phone)->tel()->nullable()->maxLength(32),
```

This shows a phone keypad and only checks which characters the number has. To choose the country, check the whole number and save it in one format, use a [phone input](phone-input.md) instead.

For a web address, use `url`. It accepts addresses that start with `http://` or `https://`:

```php title="app/Admin/SupplierResource.php"
TextInput::make($supplier->website)->url()->nullable()->maxLength(255),
```

## Entering numbers

If the column holds a number, the input takes a number without any other method. An integer column takes whole numbers. A decimal column keeps every digit as it was typed.

If the number column can't be null, call `required` or give the input a default. The panel's test and `php artisan halogen:doctor` report a number input that has neither.

If the column holds text, you may still ask for a number using `numeric`:

```php title="app/Admin/ShipmentResource.php"
use Halogen\Form\TextInput;

TextInput::make($shipment->weight_kg)->numeric(),
```

For whole numbers only, use `integer`. In this example, a postal code is kept as text, so it doesn't lose its leading zeros:

```php title="app/Admin/AddressResource.php"
TextInput::make($address->postal_code)->integer()->length(5),
```

### Setting a minimum and maximum

You may set the lowest number using `minValue`. Here the stock can't fall below zero:

```php title="app/Admin/ProductResource.php"
TextInput::make($product->stock)->minValue(0)->suffix('units')->required(),
```

To set the highest number, use `maxValue`. Both limits are included, so this price may be zero or exactly 10,000:

```php title="app/Admin/ProductResource.php"
TextInput::make($product->price)->prefix('$')->minValue(0)->maxValue(10_000)->required(),
```

On a text column, call `numeric` before you use `minValue`, `maxValue`, `step` or `multipleOf`, or the panel doesn't start. To limit the length of a name, use `minLength` and `maxLength`.

### Changing the step

On an integer column, the up and down arrows change the value by one. You may choose another amount using `step`. For example, stock may arrive in boxes of six:

```php title="app/Admin/ProductResource.php"
TextInput::make($product->stock)->step(6)->required(),
```

The step only affects the browser. To refuse a number that isn't a multiple of six, use `multipleOf`. The server checks the number, and the arrows move by the same amount unless you set another step:

```php title="app/Admin/ProductResource.php"
TextInput::make($product->stock)->minValue(0)->multipleOf(6)->required(),
```

### Comparing two numbers

You may compare a number with another field of the form using `gt`. Here the regular price must be higher than the sale price:

```php title="app/Admin/ProductResource.php"
TextInput::make($product->sale_price)->nullable(),
TextInput::make($product->price)->gt($product->sale_price)->required(),
```

The error appears on the field that has the method. To show it on the sale price instead, use `lt` there:

```php title="app/Admin/ProductResource.php"
TextInput::make($product->price)->required(),
TextInput::make($product->sale_price)->nullable()->lt($product->price),
```

If the two prices may be equal, use `gte` for "at least" or `lte` for "at most":

```php title="app/Admin/ProductResource.php"
TextInput::make($product->price)->gte($product->sale_price)->required(),
TextInput::make($product->sale_price)->nullable()->lte($product->price),
```

## Entering money

For an amount of money, pass a three-letter currency code (ISO 4217) to the `money` method:

```php title="app/Admin/ProductResource.php" preview="A Price input showing $249.00."
use Halogen\Form\TextInput;

TextInput::make($product->price)->money('USD')->minValue(0)->required(),
```

Your team types the amount in their own [number format](../panels/languages.md#write-numbers-in-the-readers-locale). When they leave the input, it groups the digits and shows the currency's symbol. The server receives the number alone. If the amount can't be read, the field shows an error.

### Saving amounts in cents

Payment providers often count amounts in cents, or in the smallest unit of another currency. If your column does too, add `minorUnits`. Here `1999` in the column is $19.99 in the input:

```php title="app/Admin/RefundResource.php" preview="An Amount input showing $19.99."
TextInput::make($refund->amount)->money('USD')->minorUnits()->minValue(50)->required(),
```

Halogen takes the units from ISO 4217, so `1999` is ¥1,999 in yen and 1.999 in Kuwaiti dinars. If someone types more decimals than the currency has, the amount is rounded.

Everything else counts cents, as the column does: the limits, the step, the default, your rules and hooks, and the values that the API and MCP tools read and write. The minimum above is 50 cents, and the message for a smaller amount says 0.50 USD. The arrow keys change the amount by one dollar unless you set `step`.

### Using fixed separators

If everyone should write amounts in the same way, use the `moneyMask` method. You choose the thousands separator, the decimal separator and the number of decimals. Here amounts have commas between the thousands and no decimals:

```php title="app/Admin/QuoteResource.php" preview="An Amount input showing 1,250,000 with VND after it."
TextInput::make($quote->amount)->required()->suffix('VND')->moneyMask(precision: 0),
```

The number of decimals only changes how the amount looks. In this example, the server refuses a fraction because the column holds an integer.

## Entering text in a fixed pattern

You may guide your team as they type a code using the `mask` method. Pass the pattern as text. In a pattern, `9` stands for a digit, `a` for an English letter and `*` for either:

```php title="app/Admin/ProductResource.php" preview="A SKU input showing AUD-1001 with a hyphen after the three letters."
use Halogen\Form\TextInput;

TextInput::make($product->sku)->label('SKU')->mask('aaa-9999'),
```

The input adds the other characters by itself, so typing `AUD1001` gives `AUD-1001`. The server checks the whole pattern, including the hyphen.

## Asking for a password

The `password` method hides the characters as someone types. On the edit page, the field starts empty, and leaving it blank keeps the saved password:

```php title="app/Admin/UserResource.php"
use Halogen\Form\TextInput;
use Halogen\Schema\Operation;

TextInput::make($user->password)
    ->password()
    ->requiredOn(Operation::Create)
    ->minLength(12),
```

Cast the column to `hashed` in your model, so Laravel hashes the password when it's saved. The panel doesn't start if the column would keep the password as someone typed it.

You may add a button that shows the password using `revealable`. Call it after `password`:

```php title="app/Admin/UserResource.php" preview="An empty Password input with a button to show the password."
TextInput::make($user->input('password'))->password()->revealable(),
```

### Checking the current password

Before a sensitive change, such as a new email address, you may ask for the signed-in user's own password. Call `currentPassword` after `password`. Add `required` too, or the user may leave the field blank:

```php title="app/Admin/UserResource.php"
TextInput::make($user->input('current_password'))->password()->currentPassword()->required(),
```

Someone without a password doesn't see the field, and [confirms it's them](../users/profile.md#what-counts-as-a-confirmation) before the form is saved.

## Keeping a secret

For a setting such as the key of a payment gateway, use the `password` method. The form never sends the saved key to the browser, and leaving the field blank keeps it:

```php title="app/Admin/SettingsPage.php" preview="An empty Payment gateway key input with a reminder that leaving it blank keeps the current key."
use Halogen\Form\TextInput;

TextInput::make($gateway->payment_gateway_key)
    ->password()
    ->nullable()
    ->helperText('Leave it blank to keep the current key.'),
```

Cast the column to `encrypted` in your model, so Laravel encrypts the key before it stores it. The panel doesn't start without this cast. List the column in `$hidden` too, to keep the key out of the model's JSON:

```php title="app/Models/GatewaySettings.php"
use Illuminate\Database\Eloquent\Model;

/**
 * @property string|null $payment_gateway_key
 */
final class GatewaySettings extends Model
{
    protected $hidden = ['payment_gateway_key'];

    protected function casts(): array
    {
        return ['payment_gateway_key' => 'encrypted'];
    }
}
```

When your own code reads the property, it gets the original text.

## Adding text or an icon beside the input

You may show text before the value using `prefix`. The text isn't saved. Here your team sees `#10263`, and the order number is `10263`:

```php title="app/Admin/OrderResource.php" preview="A Number input holding 10263 with a # before it."
use Halogen\Form\TextInput;

TextInput::make($order->number)->prefix('#'),
```

To show text after the value, such as a unit, use `suffix`:

```php title="app/Admin/ProductResource.php" preview="A Stock input holding 25 followed by units."
TextInput::make($product->stock)->suffix('units')->required(),
```

To show an icon before the value, use `prefixIcon`:

```php title="app/Admin/CustomerResource.php" preview="An envelope before ethan.carter@example.com in the Email input."
use Halogen\Schema\Icon;

TextInput::make($customer->email)->email()->prefixIcon(Icon::Mail),
```

To show it after the value, use `suffixIcon`:

```php title="app/Admin/CustomerResource.php" preview="A Country input with a globe after United States."
TextInput::make($customer->country)->suffixIcon(Icon::Globe),
```

## Copying the value

You may add a button that copies the value using `copyable`. The button only appears when the input has a value:

```php title="app/Admin/CustomerResource.php" preview="A Phone input holding +1 415 555 0142 with a copy button."
use Halogen\Form\TextInput;

TextInput::make($customer->phone)->tel()->nullable()->copyable(),
```

For a button that changes the value, see [form actions](form-actions.md).

## Inserting merge tags

A merge tag stands for a value that you fill in later, such as the first name of a customer in the subject of an email. Pass the names and labels to `mergeTags`:

```php title="app/Admin/NewsletterResource.php" preview="A Subject input with an open Insert a merge tag menu that offers First name and Country."
use Halogen\Form\TextInput;

TextInput::make($newsletter->subject)
    ->required()
    ->mergeTags(['first_name' => 'First name', 'country' => 'Country']),
```

The button in the input writes a tag where the cursor is, such as `{{ first_name }}`. Your team may also type it. If they write a tag that you didn't list, the form shows an error.

The text keeps its tags when it is saved. Fill them in when you use it, with `MergeTags::fill`. Your function receives the name of each tag and returns its text, or `null` if it has none:

```php title="app/Mail/NewsletterIssue.php"
use Halogen\RichContent\MergeTags;
use Illuminate\Mail\Mailables\Envelope;
use Illuminate\Support\Str;

public function envelope(): Envelope
{
    return new Envelope(subject: MergeTags::fill($this->text, fn (string $tag): ?string => match ($tag) {
        'first_name' => Str::before($this->customer->name, ' '),
        'country' => $this->customer->country,
        default => null,
    }));
}
```

The result is plain text. Escape it before you put it in HTML. For a message with formatting, use a [rich editor](rich-editor.md#inserting-merge-tags), which has merge tags too.

## Suggesting values

You may offer some common values using `datalist`. The browser suggests the ones that match as someone types:

```php title="app/Admin/CustomerResource.php" preview="An empty Country input with United States, Canada and Mexico available as browser suggestions."
use Halogen\Form\TextInput;

TextInput::make($customer->country)->datalist('United States', 'Canada', 'Mexico'),
```

Your team may still type another country. To accept only the values you offer, use a [select](select.md).

### Capitalization and autofill

You may ask the keyboard of a phone to capitalize the first letter of each word using `autocapitalize`:

```php title="app/Admin/CustomerResource.php"
use Halogen\Schema\Autocapitalize;

TextInput::make($customer->name)->autocapitalize(Autocapitalize::Words),
```

The `autocomplete` method tells the browser which saved value to offer. This input asks for the name of a country:

```php title="app/Admin/CustomerResource.php"
use Halogen\Schema\Autocomplete;

TextInput::make($customer->country)->autocomplete(Autocomplete::CountryName),
```

Browsers may ignore both settings, and neither changes what the server accepts.

## Cleaning text before validation

By default, Halogen trims the spaces from both ends of the text, except in a password. If you turned this off [for the whole panel](fields.md#setting-panel-defaults), you may trim one input using `trim`:

```php title="app/Admin/CustomerResource.php"
use Halogen\Form\TextInput;

TextInput::make($customer->name)->required()->trim(),
```

If the spaces matter, as they may on an engraving, keep them using `withoutTrim`:

```php title="app/Admin/GiftResource.php"
TextInput::make($gift->engraving)->withoutTrim(),
```

You may remove characters anywhere in the text using `stripCharacters`. Halogen removes them before it trims and validates the value:

```php title="app/Admin/CustomerResource.php"
TextInput::make($customer->phone)->tel()->nullable()->stripCharacters('(', ')', '-', ' '),
```

## Filling one field from another

You may fill in one field as your team types in another, using `deriveFrom`. Here a product's slug follows its name:

```php title="app/Admin/ProductResource.php" preview="A Name of Aria Wireless Headphones and the matching Slug aria-wireless-headphones."
use Halogen\Form\TextInput;
use Halogen\Schema\Derive;

TextInput::make($product->name),
TextInput::make($product->slug)->deriveFrom($product->name, Derive::Slug)->required()->unique(),
```

The slug stops following the name as soon as someone edits it. On the edit page, a saved slug that differs from the name's stays as it is. So does one that the edit page [disables](fields.md#preventing-changes). The server validates the slug like any other value.

To combine several fields, use `deriveFromTemplate`. Each `{}` takes the value of the next field, in order:

```php title="app/Admin/ListingResource.php" preview="Brand Aria and Name Wireless Headphones combined into the Title Aria Wireless Headphones."
TextInput::make($listing->brand),
TextInput::make($listing->name),
TextInput::make($listing->title)->deriveFromTemplate('{} {}', $listing->brand, $listing->name),
```

Use one `{}` for each field. A field without a value adds nothing. To write a brace in the result, use `{{` or `}}`.

## Setting a default value

You may fill in the create page using `default`:

```php title="app/Admin/CustomerResource.php" preview="A Country input filled with United States on the create page."
use Halogen\Form\TextInput;

TextInput::make($customer->country)->default('United States'),
```

If the value depends on who opens the form, pass a function to `defaultUsing`:

```php title="app/Admin/OrderResource.php"
use Illuminate\Support\Facades\Auth;

TextInput::make($order->notes)->nullable()->defaultUsing(fn (): string => 'Taken by '.Auth::user()?->name),
```

A [default](fields.md#setting-a-default) never changes a record that already exists.

## Available methods

A text input also has the [methods fields share](fields.md), [validation rules](validation.md) and [form actions](form-actions.md).

| Option | Method | Does |
|---|---|---|
| Input | `TextInput::make` | Edit a value on one line. |
| Contact details | `email`, `tel`, `url` | Check the format and suggest a keyboard. |
| Numbers | `numeric`, `integer` | Require a number or a whole number. |
| Bounds | `minValue`, `maxValue` | Set inclusive limits. |
| Increments | `step`, `multipleOf` | Choose the arrow step or check multiples on the server. |
| Comparisons | `gt`, `gte`, `lt`, `lte` | Compare two numbers. |
| Currency | `money` | Read and format a local amount. |
| Minor units | `minorUnits` | Edit an amount stored in cents. |
| Masks | `mask`, `moneyMask` | Use fixed separators or a text pattern. |
| Passwords | `password`, `revealable`, `currentPassword` | Mask, reveal or verify a password. |

| Text | `prefix`, `suffix` | Show text outside the value. |
| Icons | `prefixIcon`, `suffixIcon` | Show an icon inside either end. |
| Clipboard | `copyable` | Add a copy button. |
| Merge tags | `mergeTags`, `MergeTags::fill` | Insert values to fill in later. |
| Suggestions | `datalist` | Offer values without limiting the choices. |
| Keyboard | `autocapitalize`, `autocomplete` | Suggest capitalization or autofill. |
| Cleaning | `trim`, `withoutTrim`, `stripCharacters` | Remove characters or keep surrounding spaces. |
| Derived values | `deriveFrom`, `deriveFromTemplate` | Fill from one or more fields. |
| Initial value | `default`, `defaultUsing` | Prefill the create page. |
