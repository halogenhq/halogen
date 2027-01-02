# Editable Columns

Let your team change a value in the list with a toggle, checkbox, select or text input.

## Introduction

Your team counts the stock and wants to type the numbers straight into the list. An editable column puts a control in each row, so nobody has to open the edit page:

```php title="app/Admin/ProductResource.php" preview="Products with a stock input, a status select and a Featured toggle in each row."
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Table\SelectColumn;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TextInputColumn;
use Halogen\Table\ToggleColumn;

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
            TextInput::make($product->name)->required(),
            TextInput::make($product->stock)->required()->minValue(0)->suffix('units'),
            Select::enum($product->status)->required(),
            Toggle::make($product->featured),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->searchable(),
            TextInputColumn::make($product->stock)->suffix('units')->width('8rem'),
            SelectColumn::enum($product->status),
            ToggleColumn::make($product->featured)->onIcon(Icon::Star)->onColor(Color::Warning),
        ]);
    }
}
```

There are four editable columns: a [toggle](#toggle-column), a [checkbox](#checkbox-column), a [select](#select-column) and a [text input](#text-input-column). The options on the [columns](columns.md) page work for them too.

## Saving a change

A change in a cell is saved like a change on the edit page. This means that:

- the form must save the same value when it edits a record, or the panel doesn't start
- the field's rules check the value
- the user needs the `update` ability for the record
- the callbacks that run around a save also run here

If someone else changed the record after the list loaded, Halogen keeps their change. The user sees a message, and the list shows the current value.

### Waiting for the server

By default, a cell shows the change at once. If the value breaks a rule, the old value returns with the error below it. To show the change only after it's saved, use `withoutOptimistic`:

```php title="app/Admin/ProductResource.php"
use Halogen\Table\SelectColumn;

SelectColumn::enum($product->status)->withoutOptimistic(),
```

### Disabling a cell

You may turn off the control for some of the records using `disabledUsing`. Here, the status of an order can't change once the order has shipped:

```php title="app/Admin/OrderResource.php" preview="A shipped order with its status as plain text, above two orders with status selects."
use App\Models\Order;

SelectColumn::enum($order->status)->disabledUsing(fn (Order $order): bool => $order->shipped_at !== null),
```

A select then shows its value as plain text. The other controls stay in place, but the user can't change them. The server checks your function again and answers a refused change with a `403`. It answers the same if the form hides or disables the field for that record.

The same happens if a user may not update a record. In a [read-only table](layout.md#making-a-table-read-only), nobody can change a cell.

### Testing a cell

You may write to a cell from a test. This one checks that staff can't feature a product:

```php title="tests/Feature/FeatureAProductTest.php"
use App\Admin\ProductResource;
use App\Enums\Role;
use App\Models\Product;
use App\Models\User;
use Halogen\Eloquent\Columns;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it("doesn't let the staff feature a product", function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $product = Product::query()->firstOrFail();

    $this->panel()->resource(ProductResource::class)
        ->updateColumn((new Columns(Product::class))->featured, true, $product)
        ->assertForbidden();
});
```

## Toggles

A toggle column turns a yes or no value on and off. This one decides which products appear on the store's home page:

```php title="app/Admin/ProductResource.php" preview="Products with an On the home page column of toggles, the first one switched on."
use Halogen\Table\TextColumn;
use Halogen\Table\ToggleColumn;

TextColumn::make($product->name)->searchable(),
ToggleColumn::make($product->featured)->label('On the home page'),
```

You may place an icon inside the switch for each state using `onIcon` and `offIcon`:

```php title="app/Admin/ProductResource.php" preview="A switch that is on with a star, above a switch that is off with a crossed-out eye."
use Halogen\Schema\Icon;

ToggleColumn::make($product->featured)->onIcon(Icon::Star)->offIcon(Icon::EyeOff),
```

By default, the switch has your panel's primary color when it's on and is gray when it's off. You may choose other colors using `onColor` and `offColor`:

```php title="app/Admin/ProductResource.php" preview="A green switch that is on, above a red switch that is off."
use Halogen\Schema\Color;

ToggleColumn::make($product->featured)->onColor(Color::Success)->offColor(Color::Danger),
```

## Checkboxes

A checkbox column does the same job as a toggle. It has no icons or colors of its own:

```php title="app/Admin/ProductResource.php" preview="Products with a Featured column of checkboxes, the first one checked."
use Halogen\Table\CheckboxColumn;
use Halogen\Table\TextColumn;

TextColumn::make($product->name)->searchable(),
CheckboxColumn::make($product->featured),
```

## Selects

A select column changes a value to one of a few choices. If your model casts the column to an enum, `SelectColumn::enum` offers its cases:

```php title="app/Admin/OrderResource.php" preview="Orders with a status select in each row, set to Shipped, Processing and Pending."
use Halogen\Table\SelectColumn;
use Halogen\Table\TextColumn;

TextColumn::make($order->number)->searchable(),
SelectColumn::enum($order->status)->width('10rem'),
```

If you want your own words, list the choices with the `options` method of `SelectColumn::make`:

```php title="app/Admin/OrderResource.php" preview="Three status selects with the words On its way, Packing and Waiting for payment."
SelectColumn::make($order->status)->options([
    'pending' => 'Waiting for payment',
    'processing' => 'Packing',
    'shipped' => 'On its way',
]),
```

### Showing a color beside the value

You may show a small square of color before the value of each row. Return the color from `colorUsing`:

```php title="app/Admin/OrderResource.php" preview="Orders with a status select in each row, with a dark square before Shipped, a blue one before Processing and an amber one before Pending."
use App\Models\Order;
use Halogen\Schema\Color;

SelectColumn::enum($order->status)
    ->colorUsing(fn (Order $order): Color => $order->status->color()),
```

Your function receives the record. If it returns `null`, the row has no square. On a card, the square takes the place of the column's label.

If the color comes from a related record, such as the category of a product, load that record in the resource's `query`.

### Disabling a choice

An order may have to ship through an action that also records the date. To show a choice that nobody can pick, use `disabledOptions`:

```php title="app/Admin/OrderResource.php" preview="An open status select with Shipped grayed out."
use App\Enums\OrderStatus;

// An order ships through Mark as shipped, which also records when it left.
SelectColumn::enum($order->status)->disabledOptions(OrderStatus::Shipped),
```

The server refuses the choice too.

If the disabled choices depend on the user, pass a closure to `disabledOptionsUsing`. It receives each value and returns `true` for the ones to disable.

### Searching the choices

If the list is long, you may add a search box to it using `searchableOptions`:

```php title="app/Admin/CustomerResource.php" preview="An open region select with a search box above a dash, California, New York and Texas."
SelectColumn::make($customer->region)
    ->options(['California' => 'California', 'New York' => 'New York', 'Texas' => 'Texas'])
    ->nullable()
    ->searchableOptions(),
```

### Leaving a value empty

If the value may be empty, add the `nullable` method. The first choice is then a dash that clears it. You may replace the dash with a `placeholder`:

```php title="app/Admin/CustomerResource.php" preview="Two region selects, one with California and one with No state."
SelectColumn::make($customer->region)
    ->options(['California' => 'California', 'New York' => 'New York', 'Texas' => 'Texas'])
    ->nullable()
    ->placeholder('No state'),
```

To stop your team from clearing a value once it's set, use `withoutSelectablePlaceholder`:

```php title="app/Admin/CustomerResource.php" preview="An open region select with only California, New York and Texas."
SelectColumn::make($customer->region)
    ->options(['California' => 'California', 'New York' => 'New York', 'Texas' => 'Texas'])
    ->nullable()
    ->withoutSelectablePlaceholder(),
```

### Choosing a related record

You may let your team move a product to another category from the list. Pass the category's name, as in `$product->category->name`, to `SelectColumn::relationship`:

```php title="app/Admin/ProductResource.php" preview="Two category selects, set to Headphones and Speakers."
SelectColumn::relationship($product->category->name)->label('Category'),
```

The select offers the records that the category resource lists. They load when the select opens, and a search asks the server. For this to work:

- the related resource must be in the same panel
- the user needs its `viewAny` ability
- the form needs a [relationship select](../forms/relationship-select.md) for the same value

You can't add choices of your own to this select or disable some of them. If only some categories fit, limit them on the form's select with `queryUsing`. The column then lists the same ones.

## Text inputs

A text input column changes text or a number. It saves when the user presses `Enter` or leaves the input. `Enter` also goes to the same column of the next row, and `Shift+Enter` to the one above. `Escape` brings back the old value:

```php title="app/Admin/ProductResource.php" preview="Products with a stock input in each row, followed by the word units."
use Halogen\Table\TextColumn;
use Halogen\Table\TextInputColumn;

TextColumn::make($product->name)->searchable(),
TextInputColumn::make($product->stock)->suffix('units')->width('8rem'),
```

### Choosing the kind of input

For email addresses, use the `email` method. Phones then show a keyboard with an @ sign:

```php title="app/Admin/CustomerResource.php"
TextInputColumn::make($customer->email)->email(),
```

The column doesn't check the address. Add the `email` rule to the [form's text input](../forms/text-input.md) as well.

You may ask for another keyboard using `inputMode`. The `placeholder` method shows a hint while the input is empty, and `nullable` stores an empty input as `null`:

```php title="app/Admin/CustomerResource.php" preview="A phone input with +1 415 555 0142, above an empty one that reads No phone."
use Halogen\Schema\InputMode;

TextInputColumn::make($customer->phone)
    ->nullable()
    ->inputMode(InputMode::Tel)
    ->placeholder('No phone'),
```

If your products come in boxes of ten, you may let the arrows of a number input count in tens. Pass the size to `step`:

```php title="app/Admin/ProductResource.php" preview="Two number inputs with 25 and 64."
TextInputColumn::make($product->stock)->step(10),
```

### Adding text and icons

You may show a currency or a unit inside the input using `prefix` and `suffix`. Halogen doesn't save this text:

```php title="app/Admin/ProductResource.php" preview="Two price inputs with 249.00 and 129.00 after a dollar sign."
TextInputColumn::make($product->price)->prefix('$')->width('9rem'),
```

For an icon at the start, use `prefixIcon`. You may color it using `prefixIconColor`:

```php title="app/Admin/CustomerResource.php" preview="Two phone inputs that start with a phone icon."
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

TextInputColumn::make($customer->phone)
    ->nullable()
    ->prefixIcon(Icon::Phone)
    ->prefixIconColor(Color::Primary),
```

For an icon at the end, use `suffixIcon` and `suffixIconColor`:

```php title="app/Admin/CustomerResource.php" preview="Two email inputs that end with a gray mail icon."
TextInputColumn::make($customer->email)
    ->email()
    ->suffixIcon(Icon::Mail)
    ->suffixIconColor(Color::Gray),
```

## Available methods

| Option | Method | Does |
|---|---|---|
| Column | `ToggleColumn`, `CheckboxColumn`, `SelectColumn`, `TextInputColumn` | Choose the control. |
| Save first | `withoutOptimistic` | Show a change after it's saved. |
| Disabled | `disabledUsing` | Turn off the control for some records. |

These methods work on a toggle:

| Option | Method | Does |
|---|---|---|
| Icons | `onIcon`, `offIcon` | Show an icon for each state. |
| Colors | `onColor`, `offColor` | Set the color of each state. |

These methods work on a select:

| Option | Method | Does |
|---|---|---|
| Choices | `SelectColumn::enum`, `options` | Set the choices. |
| Color | `colorUsing` | Show a color before the value. |
| Disabled choices | `disabledOptions`, `disabledOptionsUsing` | Show choices that nobody can pick. |
| Search | `searchableOptions` | Add a search box. |
| Empty choice | `placeholder` | Set the text for no value. |
| Nullable | `nullable` | Let the user clear the value. |
| Required | `withoutSelectablePlaceholder` | Remove the empty choice. |
| Related record | `SelectColumn::relationship` | Choose a related record. |

These methods work on a text input:

| Option | Method | Does |
|---|---|---|
| Email | `email` | Ask for an email address. |
| Keyboard | `inputMode` | Choose the keyboard on phones. |
| Nullable | `nullable` | Store an empty input as `null`. |
| Hint | `placeholder` | Show text while the input is empty. |
| Step | `step` | Set how far the arrows move a number. |
| Text | `prefix`, `suffix` | Show text inside the input. |
| Icons | `prefixIcon`, `suffixIcon` | Show an icon inside the input. |
| Icon colors | `prefixIconColor`, `suffixIconColor` | Color the icons. |
