# Icon Entry

Show a status or a yes or no answer as an icon beside its meaning.

## Introduction

An icon entry shows an icon beside the meaning of a value. For example, an order that is on its way shows a truck. Pass the field to `IconEntry::make`, or to `IconEntry::enum` if the field is an enum, then give each value an icon, a color and a name:

```php title="app/Admin/OrderResource.php" preview="A truck in the primary color beside Shipped."
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\IconEntry;
use Halogen\Entries\Infolist;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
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
            TextInput::make($order->number)->required(),
        ]);
    }

    public function infolist(Columns $order): Infolist
    {
        return Infolist::make([
            IconEntry::enum($order->status)
                ->icons(OrderStatus::icons()),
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

The `icons`, `colors` and `labels` methods each take an array of what to show, with the values as keys. If the values are an enum's, as here, `IconEntry::enum` reads the labels, and the colors and icons that the enum has, from [the enum](../resources/enums.md).

You may use the built-in icons or [register your own](../panels/appearance.md#icon-sets). A value that you leave out shows the entry's [placeholder](entries.md#explaining-a-value), or a dash if there's none. If you give the same value two icons, Halogen uses the last one.

## Showing a yes or no answer

For a boolean value, use `IconEntry::boolean`. It shows a green check with Yes or a gray cross with No:

```php title="app/Admin/ProductResource.php" preview="A green check beside Yes for a featured product."
use Halogen\Entries\IconEntry;

IconEntry::boolean($product->featured),
```

You may say what each answer means using `labels`:

```php title="app/Admin/ProductResource.php" preview="A green check beside On the home page."
IconEntry::boolean($product->featured)
    ->labels([true => 'On the home page', false => 'Not featured']),
```

To replace the check or the cross, use `trueIcon` and `falseIcon`. Here, a star marks a featured product and a minus sign marks any other:

```php title="app/Admin/ProductResource.php" preview="A green star beside Yes for a featured product."
use Halogen\Schema\Icon;

IconEntry::boolean($product->featured)
    ->trueIcon(Icon::Star)
    ->falseIcon(Icon::Minus),
```

You may change the colors too. Use `trueColor` for the check:

```php title="app/Admin/ProductResource.php" preview="A blue check beside Yes for a featured product."
use Halogen\Schema\Color;

IconEntry::boolean($product->featured)->trueColor(Color::Info),
```

Use `falseColor` for the cross:

```php title="app/Admin/ProductResource.php" preview="A red cross beside No for a product off the home page."
IconEntry::boolean($product->featured)->falseColor(Color::Danger),
```

## Showing a stored icon

The record may store the name of an icon, for example one that your team chose with an [icon picker](../forms/icon-picker.md). If the field holds text and you don't call `icons`, the entry draws the icon with that name:

```php title="app/Admin/CategoryResource.php" preview="Headphones as the icon of a category."
use Halogen\Entries\IconEntry;

IconEntry::make($category->icon),
```

The name may be a [Lucide](https://lucide.dev/icons/) icon, such as `headphones`, or one of [your own](../panels/appearance.md#icon-sets), such as `custom:shop-icons-mark`. A screen reader reads the name in words. If no icon has that name, its place stays empty.

## Showing the icon alone

If the label above already says enough, you may hide the text beside the icon using `iconOnly`. The text still appears when someone hovers over the icon or focuses it:

```php title="app/Admin/ProductResource.php" preview="A green check without the word Yes beside it."
use Halogen\Entries\IconEntry;

IconEntry::boolean($product->featured)->iconOnly(),
```

## Changing the size

Icons are large by default, which is 20 pixels. You may choose another size using `size`, from 12 to 32 pixels:

```php title="app/Admin/ProductResource.php" preview="A slightly smaller green check beside Yes."
use Halogen\Entries\IconEntry;
use Halogen\Schema\IconSize;

IconEntry::boolean($product->featured)->size(IconSize::Md),
```

## Showing a list of values

If the field holds a list, the entry shows an icon for each item. An item without an icon shows a dash. If you don't call `icons`, each item names its own icon.

By default, the items stay on one line. You may let them continue on another using `wrap`:

```php title="app/Admin/CustomerResource.php" preview="A mail icon beside Email and a speech bubble beside SMS."
use Halogen\Entries\IconEntry;

IconEntry::enum($customer->contact_channels)
    ->wrap(),
```

## Available methods

An icon entry also has the [methods that entries share](entries.md).

| Option | Method | Does |
|---|---|---|
| Value | `IconEntry::make`, `IconEntry::enum` | Read a field from the record, or draw the icon it names. |
| Meanings | `icons`, `colors`, `labels` | Give each value an icon, a color and a name. |
| Yes or no | `IconEntry::boolean` | Show a check for true and a cross for false. |
| Answer icons | `trueIcon`, `falseIcon` | Replace the check or the cross. |
| Answer colors | `trueColor`, `falseColor` | Color the check or the cross. |
| Compact | `iconOnly` | Show the meaning on hover and focus only. |
| Size | `size` | Choose a size other than large. |
| Wrapping | `wrap` | Let the items of a list take more than one line. |
