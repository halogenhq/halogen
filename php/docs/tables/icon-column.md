# Icon Column

Show a status, a yes or no answer or a list of values as icons.

## Introduction

An icon column shows an icon in place of a value. For example, you may show a clock for an order awaiting payment and a truck for one that has shipped. Pass the field to `IconColumn::make`, then pass each value and its icon to `icons`:

```php title="app/Admin/OrderResource.php" preview="A Status column with a truck for Shipped, a package for Processing and a clock for Pending."
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\IconColumn;
use Halogen\Table\Table;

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
            TextInput::make($order->number)->required(),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            IconColumn::make($order->status)->icons([
                'pending' => Icon::Clock,
                'shipped' => Icon::Truck,
                'processing' => Icon::Package,
            ]),
        ]);
    }
}
```

If your [enum has icons](../resources/enums.md#choosing-the-icons), use `IconColumn::enum` and leave out `icons`, as in `IconColumn::enum($order->status)`. It also shows each case's label beside the icon, and its color if it has one. To keep only the icon, add `iconOnly`.

If a status has no icon, its cell shows a dash. If you give the same status two icons, Halogen uses the last one.

Like any [column](columns.md), an icon column may have a heading of its own and a link. To show a photo instead, use an [image column](image-column.md).

## Showing a yes or no answer

For a boolean value, use `IconColumn::boolean`. It shows a green check for true and a gray cross for false:

```php title="app/Admin/ProductResource.php" preview="A Featured column with a green check for the headphones and a gray cross for the earbuds."
use Halogen\Table\IconColumn;

IconColumn::boolean($product->featured),
```

You may replace the check using `trueIcon`. For example, a star can mark a featured product:

```php title="app/Admin/ProductResource.php" preview="A Featured column with a green star for the headphones and a gray cross for the earbuds."
use Halogen\Schema\Icon;

IconColumn::boolean($product->featured)->trueIcon(Icon::Star),
```

To change the cross to a minus sign, use `falseIcon`:

```php title="app/Admin/ProductResource.php" preview="A Featured column with a green check for the headphones and a gray minus for the earbuds."
IconColumn::boolean($product->featured)->falseIcon(Icon::Minus),
```

To draw the check in another color, use `trueColor`:

```php title="app/Admin/ProductResource.php" preview="A Featured column with an amber check for the headphones and a gray cross for the earbuds."
use Halogen\Schema\Color;

IconColumn::boolean($product->featured)->trueColor(Color::Warning),
```

To change the color of the cross, use `falseColor`:

```php title="app/Admin/ProductResource.php" preview="A Featured column with a green check and a red cross."
IconColumn::boolean($product->featured)->falseColor(Color::Danger),
```

## Showing a stored icon

The record may store the name of an icon, for example one that your team chose with an [icon picker](../forms/icon-picker.md). If the field holds text and you don't call `icons`, the column draws the icon with that name:

```php title="app/Admin/CategoryResource.php" preview="Headphones, a speaker and a watch, each beside the name of its category."
use Halogen\Table\IconColumn;
use Halogen\Table\TextColumn;

IconColumn::make($category->icon),
TextColumn::make($category->name),
```

The name may be a [Lucide](https://lucide.dev/icons/) icon, such as `headphones`, or one of [your own](../panels/appearance.md#icon-sets), such as `custom:shop-icons-mark`. A screen reader reads the name in words. If no icon has that name, its place stays empty.

## Naming the icons

Does a check mean a product is featured or in stock? You may say what each icon means using `labels`:

```php title="app/Admin/ProductResource.php" preview="A check beside Featured and a cross beside Standard."
use Halogen\Table\IconColumn;

IconColumn::boolean($product->featured)->labels([true => 'Featured', false => 'Standard']),
```

The label appears beside the icon, and a screen reader announces it. To save space, use `iconOnly`. The label still appears when someone hovers over the icon or focuses it:

```php title="app/Admin/ProductResource.php" preview="A check and a cross with the labels Featured and Standard available on hover or focus."
IconColumn::boolean($product->featured)
    ->labels([true => 'Featured', false => 'Standard'])
    ->iconOnly(),
```

## Choosing colors and sizes

You may give each status a color using `colors`:

```php title="app/Admin/OrderResource.php" preview="A Status column with a truck in the primary color, a blue package and an amber clock."
use App\Enums\OrderStatus;
use Halogen\Schema\Color;
use Halogen\Table\IconColumn;

IconColumn::make($order->status)
    ->icons(OrderStatus::icons())
    ->colors([
        'pending' => Color::Warning,
        'processing' => Color::Info,
        'shipped' => Color::Primary,
        'delivered' => Color::Success,
        'cancelled' => Color::Danger,
    ]),
```

You may also give just one status a color. Here, only the clock appears in amber:

```php title="app/Admin/OrderResource.php" preview="A Status column with an amber clock for Pending and a truck and package in the text color."
IconColumn::make($order->status)
    ->icons(OrderStatus::icons())
    ->colors(['pending' => Color::Warning]),
```

By default, icons are 20 pixels across. To show smaller icons, use `size`:

```php title="app/Admin/OrderResource.php" preview="A Status column of small icons in the text color: a truck, a package and a clock."
use Halogen\Schema\IconSize;

IconColumn::make($order->status)->icons(OrderStatus::icons())->size(IconSize::Sm),
```

## Using the whole record

Sometimes two orders with the same status need different icons. In that case, pass a function to `iconUsing`. It runs on the server for each order. Here, a speech bubble marks open orders with a note:

```php title="app/Admin/OrderResource.php" preview="Two processing orders, one with a speech bubble for a note and one with the usual package."
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Schema\Icon;
use Halogen\Table\IconColumn;

// An order that waits on a note from the customer shows a speech bubble.
IconColumn::make($order->status)
    ->icons(OrderStatus::icons())
    ->iconUsing(fn (Order $order): ?Icon => $order->status->isOpen() && $order->notes !== null ? Icon::MessageSquare : null),
```

If you want to [count each icon](summaries.md#counting-each-icon), give each value a fixed icon. Halogen rejects an icon count when a function chooses the icons.

You may choose the color in the same way using `colorUsing`. This one draws attention to an open order that's more than two days old:

```php title="app/Admin/OrderResource.php" preview="A red clock for an overdue order and a truck in the primary color for a shipped order."
use Halogen\Schema\Color;

// An open order placed more than two days ago turns red.
IconColumn::make($order->status)
    ->icons(OrderStatus::icons())
    ->colors([
        'pending' => Color::Warning,
        'processing' => Color::Info,
        'shipped' => Color::Primary,
        'delivered' => Color::Success,
        'cancelled' => Color::Danger,
    ])
    ->colorUsing(fn (Order $order): ?Color => $order->status->isOpen() && $order->placed_at < now()->subDays(2) ? Color::Danger : null),
```

To show more information on hover or focus, return it from `tooltipUsing`:

```php title="app/Admin/OrderResource.php"
IconColumn::make($order->status)
    ->icons(OrderStatus::icons())
    ->tooltipUsing(fn (Order $order): string => $order->status->name),
```

## Showing several icons

If a customer accepts messages by email and by text, you may show both icons in one cell. Pass a list of values to `IconColumn::make` and give each item an icon:

```php title="app/Admin/CustomerResource.php" preview="A Reach by column with a mail icon and a speech bubble in the first row and mail alone in the second."
use App\Enums\ContactChannel;
use Halogen\Schema\IconSize;
use Halogen\Table\IconColumn;

IconColumn::make($customer->contact_channels)
    ->label('Reach by')
    ->icons(ContactChannel::icons())
    ->size(IconSize::Sm),
```

By default, all the icons stay on one line. When space is short, `wrap` lets them continue on another:

```php title="app/Admin/CustomerResource.php" preview="Customer names beside a narrow Via column with Ethan Carter’s mail and speech bubble icons on separate lines and Poppy Turner’s mail icon."
use Halogen\Table\TextColumn;

TextColumn::make($customer->name),
IconColumn::make($customer->contact_channels)
    ->label('Via')
    ->icons(ContactChannel::icons())
    ->size(IconSize::TwoXl)
    ->width('1%')
    ->wrap(),
```

You can't sort by a list. The functions in [Using the whole record](#using-the-whole-record) have no effect on one either, since each item keeps its own icon.

## Checking for related records

You may show whether a customer has ever placed an order using `IconColumn::exists`. It shows a check if they have any orders and a cross otherwise:

```php title="app/Admin/CustomerResource.php" preview="A Has ordered column with a green check for Ethan Carter and a gray cross for Poppy Turner."
use Halogen\Table\IconColumn;

IconColumn::exists($customer->orders)->label('Has ordered'),
```

For other ways to show related values, including a flag on a join row, see [relationship columns](relationship-columns.md).

## Sorting by the value

You may let your team sort by the stored status behind each icon using `sortable`:

```php title="app/Admin/OrderResource.php" preview="A Status column with a sortable header above a truck, a package and a clock."
use App\Enums\OrderStatus;
use Halogen\Table\IconColumn;

IconColumn::make($order->status)->icons(OrderStatus::icons())->sortable(),
```

## Available methods

An icon column also has the [methods that columns share](columns.md).

| Option | Method | Does |
|---|---|---|
| Value | `IconColumn::make`, `IconColumn::enum` | Read a value from the record, or draw the icon it names. |
| Icons | `icons` | Choose an icon for each value. |
| Colors | `colors` | Choose a color for each value. |
| Names | `labels`, `iconOnly` | Name each icon and choose when to show the label. |
| Size | `size` | Change the size of the icons. |
| Boolean | `IconColumn::boolean` | Show a check or a cross. |
| Boolean icons | `trueIcon`, `falseIcon` | Replace either symbol. |
| Boolean colors | `trueColor`, `falseColor` | Change either color. |
| Record | `iconUsing`, `colorUsing`, `tooltipUsing` | Choose an icon, color or tooltip for each row. |
| List | `IconColumn::make`, `wrap` | Show an icon for each item and allow wrapping. |
| Relationship | `IconColumn::exists` | Show whether any related record exists. |
