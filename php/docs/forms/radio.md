# Radio

Let your team choose one option from a short list that is always in view.

## Introduction

A radio shows every option at once and lets your team choose one. You may pass the options to the `options` method:

```php title="app/Admin/OrderResource.php" preview="A Shipping method radio offering Standard, free over $50, and Express, $12, which is chosen."
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Radio;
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
            Radio::make($order->shipping_method)->options([
                'standard' => 'Standard, free over $50',
                'express' => 'Express, $12',
            ]),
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

Each option has a value and a label. Your team sees the label, and only the value is saved. When the form is submitted, the server checks that the value is one of the options.

A radio suits a few options. If you have many, a [select](select.md) takes less space. If your column holds a list, use a [checkbox list](checkbox-list.md).

Once someone has chosen an option, they can change it to another one but can't clear it. If your team should be able to clear the field, use a select or [toggle buttons](toggle-buttons.md).

Like every field, a radio also has methods such as `label` and `required`. You may read about them on the [fields page](fields.md).

## Defining options

### Using an enum

If your column is an enum, you don't need to write the labels again. The `Radio::enum` method offers every case with its label:

```php title="app/Admin/OrderResource.php" preview="A Shipping method radio offering Standard, Express, which is chosen, and Pickup."
use Halogen\Form\Radio;

Radio::enum($order->shipping_method),
```

The options appear in the order of the cases in your enum. The [enums page](../resources/enums.md) shows how to write the labels.

### Boolean options

For a boolean column, the `Radio::boolean` method offers "Yes" and "No":

```php title="app/Admin/OrderResource.php" preview="A Gift wrap radio with Yes, which is chosen, and No in one row."
Radio::boolean($order->gift_wrap)->label('Gift wrap')->inline(),
```

## Setting a default option

You may choose an option in advance on the create page using the `default` method:

```php title="app/Admin/OrderResource.php" preview="A Shipping method radio with Standard chosen, above Express and Pickup."
use App\Enums\ShippingMethod;
use Halogen\Form\Radio;

Radio::enum($order->shipping_method)->default(ShippingMethod::Standard),
```

If the default depends on who is creating the record, pass a function to `defaultUsing`. In this example, staff start with Pickup and admins start with Standard:

```php title="app/Admin/OrderResource.php"
use Illuminate\Support\Facades\Auth;

Radio::enum($order->shipping_method)->defaultUsing(
    fn (): ShippingMethod => Auth::user()?->isAdmin() ? ShippingMethod::Standard : ShippingMethod::Pickup,
),
```

A default never changes a record that already exists.

## Adding descriptions

If a label isn't enough, you may show a line of text under each option using the `descriptions` method:

```php title="app/Admin/OrderResource.php" preview="A Shipping method radio with a description under each option, and Express chosen."
use Halogen\Form\Radio;

Radio::enum($order->shipping_method)->descriptions([
    'standard' => '3 to 5 business days.',
    'express' => 'The next business day, for orders placed by 2 pm.',
    'pickup' => "The customer collects it from the shop's counter.",
]),
```

You may leave out the options that need no explanation.

## Drawing the options as cards

If a choice matters, you may give each option a card of its own using the `cards` method. The `icons` method adds an icon to each card:

```php title="app/Admin/OrderResource.php" preview="Standard, Express and Pickup as cards, each with an icon and a description, and Express chosen."
use App\Enums\ShippingMethod;
use Halogen\Form\Radio;

Radio::enum($order->shipping_method)
    ->descriptions(ShippingMethod::descriptions())
    ->cards()
    ->icons(ShippingMethod::icons()),
```

A click anywhere on a card chooses its option. The cards are stacked, and you may put them in [columns](#showing-the-options-in-columns) too.

Each key is an option's value. The cards show the icons of an [enum that has them](../resources/enums.md#choosing-the-icons) without this call, and `withoutIcons` leaves them out. An icon needs `cards`, so the panel refuses to start if you leave it out.

## Disabling options

Sometimes you want to show an option without letting anyone choose it. You may do this using the `disabledOptions` method. In this example, nobody can collect an order while the counter is closed:

```php title="app/Admin/OrderResource.php" preview="A Shipping method radio with Express chosen and Pickup faded, since it is disabled."
use App\Enums\ShippingMethod;
use Halogen\Form\Radio;

Radio::enum($order->shipping_method)->disabledOptions(ShippingMethod::Pickup),
```

The server refuses a disabled option too.

If the answer depends on the user, pass a function to `disabledOptionsUsing` instead. It runs for each request and receives each value as text.

## Arranging the options

### Showing the options in a row

By default, the options are stacked. You may put them beside each other using the `inline` method:

```php title="app/Admin/OrderResource.php" preview="Standard, Express and Pickup beside each other, with Express chosen."
use Halogen\Form\Radio;

Radio::enum($order->shipping_method)->inline(),
```

### Showing the options in columns

For a longer list, you may split the options into columns using the `columns` method:

```php title="app/Admin/OrderResource.php" preview="Five statuses in two columns that fill row by row, with Shipped chosen."
Radio::enum($order->status)->columns(2),
```

If the form is too narrow, the radio shows fewer columns. To choose the number for each width yourself, pass an array, as you may for a [checkbox list](checkbox-list.md#responsive-columns). An inline radio ignores its columns.

### Filling the columns from top to bottom

By default, the options fill each row before the next. You may fill the first column before the second using the `gridDirection` method:

```php title="app/Admin/OrderResource.php" preview="Five statuses in two columns that fill from top to bottom, with Shipped chosen."
use Halogen\Schema\GridDirection;

Radio::enum($order->status)->columns(2)->gridDirection(GridDirection::Column),
```

## Available methods

A radio also has the [methods that all fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Choices | `options`, `Radio::enum` | Supply value and label pairs or enum choices. |
| Yes and no | `Radio::boolean` | Offer both states of a boolean. |
| Starting option | `default`, `defaultUsing` | Choose an option in advance on the create page. |
| Details | `descriptions` | Explain each option under its label. |
| Cards | `cards` | Draw each option as a card. |
| Icons | `icons`, `withoutIcons` | Show an icon on each card. |
| Unavailable choices | `disabledOptions`, `disabledOptionsUsing` | Show options that nobody can choose or save. |
| Row | `inline` | Put the options beside each other. |
| Columns | `columns` | Split the options into columns. |
| Fill direction | `gridDirection` | Fill the columns across or down. |
