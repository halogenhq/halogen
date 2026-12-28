# Toggle Buttons

Show each option as a button that your team can press, with its own color and icon.

## Introduction

Toggle buttons show each option as a button, so your team chooses one with a single press. You may pass an enum column to the `ToggleButtons::enum` method:

```php title="app/Admin/OrderResource.php" preview="Five Status buttons, Pending, Processing, Shipped, Delivered and Cancelled, with Shipped chosen."
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\ToggleButtons;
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
            ToggleButtons::enum($order->status),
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

The [enums page](../resources/enums.md) shows how to write the labels. If your column isn't an enum, use `ToggleButtons::make` and pass the labels by value to the `options` method, such as `['draft' => 'Draft', 'active' => 'Active']`.

Only the option's value is saved. When the form is submitted, the server checks that the value is one of the options.

If you call the `nullable` method, your team may press the chosen button again to clear the field. Otherwise, they can only change to another option.

Toggle buttons suit a few short labels. For longer ones, use a [radio](radio.md) or a [select](select.md).

Like every field, toggle buttons also have methods such as `label` and `required`. You may read about them on the [fields page](fields.md).

## Boolean options

For a boolean column, the `ToggleButtons::boolean` method offers "Yes" and "No":

```php title="app/Admin/OrderResource.php" preview="A Gift wrap field of joined Yes and No buttons, with Yes chosen."
use Halogen\Form\ToggleButtons;

ToggleButtons::boolean($order->gift_wrap)->grouped(),
```

## Selecting multiple options

If your column stores a list, your team may press more than one button. Call the `multiple` method to allow this:

```php title="app/Admin/CustomerResource.php" preview="Three Newsletters buttons with icons, New arrivals and Offers chosen and Back in stock not."
use App\Enums\Newsletter;
use Halogen\Form\ToggleButtons;

ToggleButtons::enum($customer->newsletters)->multiple()->nullable()->icons(Newsletter::icons()),
```

The column must be able to hold a list, such as a JSON column that your model casts with `AsEnumCollection`. To remove an option from the list, your team presses its button again.

## Setting a default option

You may choose an option in advance on the create page using the `default` method:

```php title="app/Admin/ProductResource.php" preview="Draft, Active and Archived buttons, with Draft chosen."
use App\Enums\ProductStatus;
use Halogen\Form\ToggleButtons;

ToggleButtons::enum($product->status)->default(ProductStatus::Draft),
```

If the default depends on who is creating the record, pass a function to `defaultUsing`. In this example, an admin's product starts as active:

```php title="app/Admin/ProductResource.php"
use Illuminate\Support\Facades\Auth;

ToggleButtons::enum($product->status)->defaultUsing(
    fn (): ProductStatus => Auth::user()?->isAdmin() ? ProductStatus::Active : ProductStatus::Draft,
),
```

A default never changes a record that already exists.

## Disabling options

Sometimes you want to show an option without letting anyone choose it. You may do this using the `disabledOptions` method. In this example, only the carrier marks an order as delivered:

```php title="app/Admin/OrderResource.php" preview="Five Status buttons with Shipped chosen and Delivered faded, since it is disabled."
use App\Enums\OrderStatus;
use Halogen\Form\ToggleButtons;

ToggleButtons::enum($order->status)->disabledOptions(OrderStatus::Delivered),
```

The server refuses a disabled option too.

If the answer depends on the user, pass a function to `disabledOptionsUsing` instead. It runs for each request and receives each value as text.

## Customizing the buttons

### Changing the colors

By default, the chosen button has your panel's primary color. You may give each option a color of its own using the `colors` method:

```php title="app/Admin/ProductResource.php" preview="Draft, Active and Archived buttons, with Active chosen in green."
use Halogen\Form\ToggleButtons;
use Halogen\Schema\Color;

ToggleButtons::enum($product->status)->colors([
    'draft' => Color::Gray,
    'active' => Color::Success,
    'archived' => Color::Warning,
]),
```

If your [enum has colors](../resources/enums.md#choosing-the-colors) or icons, the buttons show them without a call to `colors` or `icons`. To leave the icons out, call `withoutIcons`.

A button only shows its color while it is chosen.

### Adding icons

You may show an icon before each label using the `icons` method:

```php title="app/Admin/ProductResource.php" preview="Draft, Active and Archived buttons, each with an icon before its label."
use Halogen\Schema\Icon;

ToggleButtons::enum($product->status)->icons([
    'draft' => Icon::Pencil,
    'active' => Icon::CircleCheck,
    'archived' => Icon::Archive,
]),
```

### Showing only the icons

If space is tight, you may hide the labels using the `hiddenButtonLabels` method. Every option then needs an icon and a tooltip. You set the tooltips using the `tooltips` method:

```php title="app/Admin/CustomerResource.php" preview="Three Newsletters buttons that show icons alone, with the first two chosen."
use App\Enums\Newsletter;

ToggleButtons::enum($customer->newsletters)
    ->multiple()
    ->nullable()
    ->icons(Newsletter::icons())
    ->tooltips(Newsletter::descriptions())
    ->hiddenButtonLabels(),
```

The tooltip appears when someone points at a button. Screen readers still announce the label.

If an option has no icon or tooltip, the panel doesn't start.

You may also use tooltips on buttons that keep their labels.

### Changing the size

By default, the buttons are medium, like the other fields of a form. You may change this using the `size` method:

```php title="app/Admin/ProductResource.php" preview="Three large Status buttons with Active chosen."
use Halogen\Schema\ActionSize;

ToggleButtons::enum($product->status)->size(ActionSize::Lg),
```

## Arranging the buttons

### Joining the buttons

By default, there is a gap between the buttons. You may join them into one control using the `grouped` method:

```php title="app/Admin/ProductResource.php" preview="Draft, Active and Archived joined into one control, with Active chosen."
use Halogen\Form\ToggleButtons;

ToggleButtons::enum($product->status)->grouped(),
```

On a phone, the joined buttons fill the width of the field. If they don't fit in one row, they separate and continue on the next one. Buttons in [columns](#showing-the-buttons-in-columns) are never joined.

### Filling the width of the form

You may stretch the buttons across the field using the `fullWidth` method:

```php title="app/Admin/ProductResource.php" preview="Draft, Active and Archived sharing the full width of the field, with Active chosen."
ToggleButtons::enum($product->status)->fullWidth(),
```

### Showing the buttons in columns

For a longer list, you may line the buttons up in columns using the `columns` method:

```php title="app/Admin/OrderResource.php" preview="Five Status buttons in two columns that fill row by row, with Shipped chosen."
ToggleButtons::enum($order->status)->columns(2),
```

To change the number of columns with the width of the form, pass an array, as you may for a [checkbox list](checkbox-list.md#responsive-columns).

By default, the buttons fill each row before the next. You may fill the first column before the second using the `gridDirection` method:

```php title="app/Admin/OrderResource.php" preview="Five Status buttons in two columns that fill from top to bottom, with Shipped chosen."
use Halogen\Schema\GridDirection;

ToggleButtons::enum($order->status)->columns(2)->gridDirection(GridDirection::Column),
```

## Available methods

Toggle buttons also have the [methods that all fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Choices | `options`, `ToggleButtons::enum` | Supply value and label pairs or enum choices. |
| Yes and no | `ToggleButtons::boolean` | Offer both states of a boolean. |
| List column | `multiple` | Declare that several buttons can be chosen. |
| Starting option | `default`, `defaultUsing` | Choose an option in advance on the create page. |
| Unavailable choices | `disabledOptions`, `disabledOptionsUsing` | Show options that nobody can choose or save. |
| Appearance | `colors`, `icons`, `withoutIcons` | Give each option a color or an icon. |
| Icons alone | `tooltips`, `hiddenButtonLabels` | Explain each button and hide its label. |
| Size | `size`, `fullWidth` | Resize the buttons or stretch them across the field. |
| Joined buttons | `grouped` | Join the buttons into one control. |
| Columns | `columns` | Line the buttons up in columns. |
| Fill direction | `gridDirection` | Fill the columns across or down. |
