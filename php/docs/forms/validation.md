# Validation

Check what your team enters, from simple text rules to checks against the database.

## Introduction

You add validation rules to the fields themselves. They apply when your team creates a record and when they edit one:

```php title="app/Admin/ProductResource.php" preview="A Price of -5.00 with an error below it saying it must be at least 0."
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
            TextInput::make($product->name)->required()->maxLength(255),
            TextInput::make($product->sku)->label('SKU')->required()->maxLength(32),
            TextInput::make($product->price)->prefix('$')->required()->minValue(0),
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

If a value breaks a rule, nothing is saved and the error appears under the field. The server checks every rule. The browser checks many of them too, so your team often sees a mistake before sending the form.

To require a value always, on one page or under a condition, see [requiring a value](fields.md#requiring-a-value). Some fields have rules of their own, such as the limits of a [number](text-input.md#setting-a-minimum-and-maximum) or a [date](date-time-picker.md#limiting-the-dates), the number of [choices](select.md#limiting-the-number-of-options) and the [size of a file](file-upload.md#limiting-what-your-team-may-upload).

## Requiring a value depending on another field

You may require a field while another one holds a certain value using `requiredIf`. In this example, a shipped order needs its shipping date:

```php title="app/Admin/OrderResource.php" preview="A Shipped status and an empty Shipped at picker with a required asterisk."
use App\Enums\OrderStatus;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Select;

Select::enum($order->status),
DateTimePicker::make($order->shipped_at)->requiredIf($order->status, OrderStatus::Shipped),
```

The asterisk appears as soon as someone selects "Shipped".

To require the field for every value except one, use `requiredUnless`. Here every product except a draft needs its cost:

```php title="app/Admin/ProductResource.php"
use App\Enums\ProductStatus;
use Halogen\Form\TextInput;

Select::enum($product->status),
TextInput::make($product->cost)
    ->nullable()
    ->prefix('$')
    ->requiredUnless($product->status, ProductStatus::Draft),
```

You may call these methods more than once. The field is then required as soon as one of them asks for it. For a condition on several fields, use `requiredWhen`, as shown under [conditional fields](conditional-fields.md#requiring-or-disabling-a-field).

### Requiring a value beside another

Sometimes it only matters whether another field is filled in. The `requiredWith` method requires a value when the other field has one. For example, a sale price needs the date the sale ends:

```php title="app/Admin/ProductResource.php" preview="A Sale price of 199.00 and an empty Sale ends at picker with a required asterisk."
TextInput::make($product->sale_price)->nullable()->prefix('$'),
DateTimePicker::make($product->sale_ends_at)->requiredWith($product->sale_price),
```

The `requiredWithout` method requires a value when the other field is empty. Here a product without a description needs keywords instead:

```php title="app/Admin/ProductResource.php"
use Halogen\Form\Textarea;

Textarea::make($product->description)->nullable(),
TextInput::make($product->keywords)->nullable()->requiredWithout($product->description),
```

### Requiring a value beside a switch

If the other field is a [toggle](toggle.md) or a [checkbox](checkbox.md), use `requiredIfAccepted`. It requires a value while the other field is on:

```php title="app/Admin/OrderResource.php" preview="Gift wrap is on, above an empty Gift message with a required asterisk."
use Halogen\Form\Toggle;

Toggle::make($order->gift_wrap),
Textarea::make($order->notes)
    ->nullable()
    ->label('Gift message')
    ->requiredIfAccepted($order->gift_wrap),
```

To require the switch itself to be on, use `accepted`. To require it to be off, use `declined`. The [toggle](toggle.md#requiring-the-switch-to-be-on) page shows both.

## Requiring an empty field

You may refuse a value that makes no sense yet using `prohibitedIf`. For example, a pending order can't have a shipping date:

```php title="app/Admin/OrderResource.php"
use App\Enums\OrderStatus;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Select;

Select::enum($order->status),
DateTimePicker::make($order->shipped_at)->prohibitedIf($order->status, OrderStatus::Pending),
```

To allow a value in one case only, use `prohibitedUnless`. Here only an active product may have a sale price:

```php title="app/Admin/ProductResource.php"
use App\Enums\ProductStatus;
use Halogen\Form\TextInput;

Select::enum($product->status),
TextInput::make($product->sale_price)
    ->nullable()
    ->prefix('$')
    ->prohibitedUnless($product->status, ProductStatus::Active),
```

To refuse every value, use `prohibited`. These rules show an error and leave the field on the page. If your team shouldn't see the field at all, [hide it](conditional-fields.md#showing-or-hiding-a-field) instead.

### Filling one field or the other

Sometimes your team may fill in either of two fields, but not both. The `prohibits` method requires the other field to be empty while this one has a value. In this example, a category has a color or an icon, but not both:

```php title="app/Admin/CategoryResource.php"
use Halogen\Form\ColorPicker;
use Halogen\Form\IconPicker;

ColorPicker::make($category->color)->nullable()->prohibits($category->icon),
IconPicker::make($category->icon)->nullable(),
```

## Comparing with another field

You may require two fields to differ using `different`. Here the keywords of a product can't be a copy of its name:

```php title="app/Admin/ProductResource.php"
use Halogen\Form\TextInput;

TextInput::make($product->name),
TextInput::make($product->keywords)->nullable()->different($product->name),
```

The `same` method requires both values to match. To ask someone to type an email address twice, use `confirmed`. It compares the field with the one that has the same name and `_confirmation` after it, as shown under [extra inputs](fields.md#extra-inputs).

You may also compare two [numbers](text-input.md#comparing-two-numbers) or two [dates](date-time-picker.md#comparing-with-another-picker).

To ask for a [different value in each item](repeater.md#requiring-different-values) of a repeater, use `distinct`. It ignores empty values. The panel doesn't start if you use it outside a repeater or a [builder](builder.md).

## Checking text

These rules belong to the [text input](text-input.md), the [textarea](textarea.md) and the [Markdown editor](markdown-editor.md).

### Limiting the length

You may set the shortest and longest text using `minLength` and `maxLength`. For an exact number of characters, use `length`:

```php title="app/Admin/CustomerResource.php"
use Halogen\Form\TextInput;

TextInput::make($customer->name)->minLength(2)->maxLength(255),
TextInput::make($customer->country)->length(2),
```

### Limiting the characters

The `alphaDash` method accepts letters, numbers, dashes and underscores. Here it keeps spaces and symbols out of a product code:

```php title="app/Admin/ProductResource.php" preview="An SKU input holding AUD-1001, which takes letters, numbers, dashes and underscores."
TextInput::make($product->sku)->label('SKU')->alphaDash(),
```

There are stricter methods too:

- `alphaNum` accepts letters and numbers.
- `alpha` accepts letters alone.
- `ascii` refuses accents and other scripts, for a system that can't read them.

### Matching a pattern

If your codes have a fixed shape, you may describe it with a regular expression using `regex`. This one accepts `AUD-1001`:

```php title="app/Admin/ProductResource.php"
TextInput::make($product->sku)->label('SKU')->regex('^[A-Z]{3}-\d{4}$'),
```

Write the pattern without PHP's delimiters. Start it with `^` and end it with `$`. Without them, the server accepts text that only contains a match, while the browser always checks the whole text. Inside brackets, write a dash as `\-`, or the browser may ignore the pattern. If a pattern isn't valid, the panel doesn't start.

To refuse a pattern, use `notRegex`. Only the server checks it.

If you [fill a slug from a name](text-input.md#filling-one-field-from-another), the slug may hold letters of any script, such as `tai-nghe-không-dây`. This pattern accepts them:

```php title="app/Admin/ProductResource.php"
use Halogen\Schema\Derive;

TextInput::make($product->name)->required(),
TextInput::make($product->slug)
    ->deriveFrom($product->name, Derive::Slug)
    ->required()
    ->regex('^[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+(?:-[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+)*$')
    ->unique(),
```

### Checking the start and the end

You may require a beginning using `startsWith`, and refuse an ending using `doesntEndWith`. Each one takes a list, and one match is enough:

```php title="app/Admin/ProductResource.php"
TextInput::make($product->sku)
    ->label('SKU')
    ->startsWith('AUD-', 'OUT-')
    ->doesntEndWith('-TEST'),
```

The `endsWith` and `doesntStartWith` methods work the same way.

### Allowing or refusing words

You may refuse certain words using `notOneOf`. In this example, the store already has pages at these addresses:

```php title="app/Admin/CategoryResource.php"
TextInput::make($category->slug)->required()->notOneOf('cart', 'checkout', 'search', 'admin'),
```

The `oneOf` method accepts the listed words alone. If your team should pick one of them, a [select](select.md) is easier to use.

### Checking a format

Some formats have a method of their own, which takes no argument:

- `uuid` and `ulid` check an identifier.
- `ip` checks an IP address, and `ipv4` and `ipv6` check one version of it.
- `macAddress` checks the address of a network device.
- `json` checks that the text is valid JSON.
- `hexColor` checks a color such as `#1d4ed8`.

For an email address, a phone number or a URL, see the [text input](text-input.md#asking-for-an-email-address-phone-number-or-url).

## Keeping a value unique

You may refuse a value that another record already has using `unique`:

```php title="app/Admin/ProductResource.php"
use Halogen\Form\TextInput;

TextInput::make($product->sku)->label('SKU')->required()->unique(),
```

When your team edits a product, it may keep its own code.

:::warning
Also add a unique index to the column. Two people may save the same value at the same moment, and only the database can refuse the second one. The form then shows the error under the field, as if the first save had come earlier.
:::

An index may also cover something that no field checks, such as two columns together. If it refuses a save, or the restore of a deleted record, nothing changes and the user reads that another record already has these values. In a panel with [tenants](../users/tenancy.md#checking-unique-values), the message only says that these values can't be saved, because the other record may belong to another tenant.

You may compare with some of the records only, using `uniqueWhere`. Here a category can't take the name of a top-level one:

```php title="app/Admin/CategoryResource.php" preview="A category named Audio with an error saying a top-level category has this name."
use Halogen\Form\RuleKind;
use Illuminate\Database\Query\Builder;

TextInput::make($category->name)
    ->required()
    ->maxLength(255)
    ->uniqueWhere(fn (Builder $query) => $query->whereNull('parent_id'))
    ->validationMessage(RuleKind::Unique, 'A top-level category has this :attribute.'),
```

### Values of deleted records

If your resource keeps a [trash](../resources/deleting-records.md), the records in it still count. A product in the trash keeps its SKU, so your team can restore it at any time. The error for a second product says that the SKU is taken. It doesn't mention the trash, since not everyone may see it.

To let your team use the SKU of a deleted product again, leave the trash out using `uniqueWhere`:

```php title="app/Admin/ProductResource.php"
TextInput::make($product->sku)
    ->label('SKU')
    ->required()
    ->uniqueWhere(fn (Builder $query) => $query->whereNull('deleted_at')),
```

A unique index on the column counts the trash too, so it has to leave out the same records. On PostgreSQL and SQLite, replace it with a partial index:

```sql
create unique index products_sku_unique on products (sku) where deleted_at is null
```

MySQL and MariaDB have no partial indexes, so let deleted records keep their values there. Once another product has taken the SKU of a deleted one, the database refuses to restore the deleted one.

### Checking another table

You may look for the value in another model using `uniqueIn`. In this example, a customer can't use the email address of a team member:

```php title="app/Admin/CustomerResource.php"
use App\Models\User;
use Halogen\Eloquent\Columns;

TextInput::make($customer->email)->email()->uniqueIn(new Columns(User::class)->email),
```

In a panel with [tenants](../users/tenancy.md), the rule only looks at the current tenant's records if the model's resource belongs to a tenant.

You may limit the check to some records of that model using `uniqueInWhere`. Here a category can't take the address of an active product:

```php title="app/Admin/CategoryResource.php"
use App\Enums\ProductStatus;
use App\Models\Product;

TextInput::make($category->slug)->uniqueInWhere(
    new Columns(Product::class)->slug,
    fn (Builder $query) => $query->where('status', ProductStatus::Active),
),
```

## Checking that a record exists

A [relationship select](relationship-select.md) already checks that the chosen record exists. If your team types a number instead, you may check it using `existsIn`:

```php title="app/Admin/OrderResource.php"
use App\Models\Customer;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;

TextInput::make($order->customer_id)
    ->label('Customer number')
    ->required()
    ->integer()
    ->existsIn(new Columns(Customer::class)->id),
```

To accept only some of the records, use `existsInWhere`. This form only takes customers in the United States:

```php title="app/Admin/OrderResource.php"
use Illuminate\Database\Query\Builder;

TextInput::make($order->customer_id)
    ->label('Customer number')
    ->required()
    ->integer()
    ->existsInWhere(
        new Columns(Customer::class)->id,
        fn (Builder $query) => $query->where('country', 'United States'),
    ),
```

## Using your own rules

You may add any Laravel rule to a field using `rules`. In this example, the text must be in capitals:

```php title="app/Admin/ProductResource.php"
use Halogen\Form\TextInput;

TextInput::make($product->sku)->rules(['uppercase']),
```

Only the server checks a rule that you add this way. If a method above does the same, use the method, since the browser may check it too.

### Depending on the user or the record

Some rules depend on who is saving. You may write one as a function, as you would for any Laravel form. In this example, only an admin may cancel an order:

```php title="app/Admin/OrderResource.php"
use App\Enums\OrderStatus;
use Closure;
use Halogen\Form\Select;
use Illuminate\Support\Facades\Auth;

Select::enum($order->status)->rules([function (string $attribute, mixed $value, Closure $fail): void {
    if ($value === OrderStatus::Cancelled->value && Auth::user()?->isAdmin() !== true) {
        $fail('Only an admin may cancel an order.');
    }
}]),
```

Your function runs on the server when someone saves the form, so it may read the user. If a rule depends on the saved record, check it in a [hook](../resources/lifecycle-hooks.md) instead.

## Changing the error message

You may replace the message of a rule using `validationMessage`. By default, a message calls the field by its label. You may choose another name for it using `validationAttribute`:

```php title="app/Admin/OrderResource.php" preview="A Shipped order with no date and the error A shipped order needs its ship date."
use App\Enums\OrderStatus;
use Halogen\Form\DateTimePicker;
use Halogen\Form\RuleKind;
use Halogen\Form\Select;

Select::enum($order->status),
DateTimePicker::make($order->shipped_at)
    ->requiredIf($order->status, OrderStatus::Shipped)
    ->validationAttribute('ship date')
    ->validationMessage(RuleKind::Required, 'A shipped order needs its :attribute.'),
```

Halogen writes the field's name in place of `:attribute`. A message for `RuleKind::Required` covers every way of requiring the field, such as `requiredOn` and `requiredIf`.

Other rules have placeholders of their own. For example, `:max` stands for the limit, so the message stays right when you change the limit:

```php title="app/Admin/ProductResource.php"
use Halogen\Form\TextInput;

TextInput::make($product->sku)
    ->maxLength(32)
    ->validationAttribute('stock code')
    ->validationMessage(RuleKind::Max, 'Keep the :attribute within :max characters.'),
```

A kind is named after its rule's method: `RuleKind::StartsWith` for `startsWith`, `RuleKind::Uuid` for `uuid`. These kinds cover more than one method:

| Kind | In code |
|---|---|
| Required | `RuleKind::Required` |
| `unique` and its variants | `RuleKind::Unique` |
| `existsIn` and its variants | `RuleKind::Exists` |
| A pattern or a phone number | `RuleKind::Regex` |
| Listed words and the options of a select | `RuleKind::OneOf` |

The largest length, the largest number and the largest number of items share the kind `RuleKind::Max`. The smallest ones share `RuleKind::Min`. If a field has two of them, your message replaces both.

A rule added with `rules` has no kind. Write its message in the rule itself.

## Checking a field as your team leaves it

By default, the server checks the form when it's submitted. The `liveValidation` method checks one field as soon as someone changes it and moves on. This is useful for a value that may already be taken:

```php title="app/Admin/ProductResource.php"
use Halogen\Form\TextInput;

TextInput::make($product->sku)->label('SKU')->required()->unique()->liveValidation(),
```

The check uses Laravel's Precognition, which runs the rules and saves nothing. You may [turn it on for the whole panel](fields.md#setting-panel-defaults), then turn it off for one field using `withoutLiveValidation`.

## Available methods

These methods work on any field, except the one for lists:

| Option | Method | Does |
|---|---|---|
| Required by value | `requiredIf`, `requiredUnless` | Require a value when another field holds a value, or unless it does. |
| Required by presence | `requiredWith`, `requiredWithout` | Require a value when another field is filled or blank. |
| Required by a switch | `requiredIfAccepted` | Require a value while a switch is on. |
| Empty | `prohibited`, `prohibitedIf`, `prohibitedUnless` | Refuse a value always, on a match or unless there is one. |
| One of two | `prohibits` | Require the other field to be empty. |
| Comparison | `same`, `different` | Match another field or differ from it. |
| Unique | `unique`, `uniqueWhere` | Refuse a value another record has. |
| Unique elsewhere | `uniqueIn`, `uniqueInWhere` | Refuse a value found in another model. |
| Existing | `existsIn`, `existsInWhere` | Require a value found in another model. |
| List | `distinct` | Require a different value in each item. Only for a field inside a repeater or a builder. |
| Laravel rules | `rules` | Add a rule of Laravel or your own. |
| Name | `validationAttribute` | Change what messages call the field. |
| Message | `validationMessage` | Replace the message of a kind of rule. |
| Timing | `liveValidation`, `withoutLiveValidation` | Check the field as someone leaves it, or on submission. |

These methods belong to the fields that hold text:

| Option | Method | Does |
|---|---|---|
| Length | `minLength`, `maxLength`, `length` | Set the shortest, longest or exact length. |
| Characters | `alpha`, `alphaNum`, `alphaDash`, `ascii` | Limit the characters. |
| Pattern | `regex`, `notRegex` | Require or refuse a pattern. |
| Start | `startsWith`, `doesntStartWith` | Require or refuse a prefix. |
| End | `endsWith`, `doesntEndWith` | Require or refuse an ending. |
| Words | `oneOf`, `notOneOf` | Accept or refuse listed words. |
| Identifiers | `uuid`, `ulid` | Check an identifier. |
| Network | `ip`, `ipv4`, `ipv6`, `macAddress` | Check an address. |
| Other formats | `json`, `hexColor` | Check JSON or a color. |

These belong to a switch, a text input or the resource:

| Option | Method | Does |
|---|---|---|
| Agreement | `accepted`, `declined` | Require a switch to be on or off. |
| Confirmation | `confirmed` | Match the field ending in `_confirmation`. |
