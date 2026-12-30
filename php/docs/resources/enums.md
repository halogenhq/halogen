# Enums

Give each value of an enum a label, a color, an icon and a description, and show them across the panel.

## Introduction

Many columns hold one of a few values, such as the status of an order. If you write those values as an enum, each one may bring its own label, color and icon. You choose them once, and your forms, tables and charts show them alike:

```php title="app/Enums/OrderStatus.php"
use Halogen\HasColor;
use Halogen\HasIcon;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

enum OrderStatus: string implements HasColor, HasIcon
{
    case Pending = 'pending';
    case Processing = 'processing';
    case Shipped = 'shipped';
    case Delivered = 'delivered';
    case Cancelled = 'cancelled';

    public function color(): Color
    {
        return match ($this) {
            self::Pending => Color::Warning,
            self::Processing => Color::Info,
            self::Shipped => Color::Primary,
            self::Delivered => Color::Success,
            self::Cancelled => Color::Danger,
        };
    }

    public function icon(): Icon
    {
        return match ($this) {
            self::Pending => Icon::Clock,
            self::Processing => Icon::Package,
            self::Shipped => Icon::Truck,
            self::Delivered => Icon::PackageCheck,
            self::Cancelled => Icon::CircleX,
        };
    }
}
```

Both interfaces are optional. Your model has to [cast the column](https://laravel.com/docs/eloquent-mutators#enum-casting) to the enum.

A list may then show the status in a badge:

```php title="app/Admin/OrderResource.php" preview="A Status column of badges with the statuses’ labels and colors: Shipped in the primary color, Processing in blue and Pending in amber."
use Halogen\Table\TextColumn;

TextColumn::enum($order->status)
    ->badge(),
```

The badge also shows the icon of an enum that [implements `HasIcon`](#choosing-the-icons).

## Writing the labels

By default, each label is the name of the case in words, so `InReview` reads "In review". For other words, implement the `HasLabel` interface, which asks for a `label` method:

```php title="app/Enums/ContactChannel.php"
public function label(): string
{
    return match ($this) {
        self::Email => 'Email',
        self::Sms => 'SMS',
        self::Phone => 'Phone',
    };
}
```

The label is only what people read. The database, the form and the address of a filtered list hold the value, such as `sms`, so you may change a label at any time.

If your panel has several languages, return each label through Laravel's `__` function, as in `__('Phone')`. A label that comes from the name of the case needs nothing more than its translation in your [language files](../panels/languages.md#translating-your-own-texts).

## Choosing the colors

The `HasColor` interface asks for a `color` method, which returns a `Color` for each case. It may also return a `CustomColor` that you [added to the panel](../panels/appearance.md#adding-a-color).

A badge, a toggle button and the heading of a [board](../tables/board.md) show the color:

```php title="app/Admin/OrderResource.php" preview="Five columns with a colored dot before each heading, from amber for Pending to red for Cancelled."
use Halogen\Table\Board;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$colored = Table::make([
    TextColumn::make($order->number),
])->board(Board::enum($order->status));
```

Choose a color for what it means, such as red for a cancelled order. The [appearance page](../panels/appearance.md#colors) says what each of them is for.

## Choosing the icons

The `HasIcon` interface asks for an `icon` method, which returns an `Icon` for each case. It may also return a `CustomIcon` from [your own icon set](../panels/appearance.md#icon-sets).

Here, the page of a customer shows how they may be contacted:

```php title="app/Admin/CustomerResource.php" preview="A mail icon beside Email and a speech bubble beside SMS."
use Halogen\Entries\IconEntry;

IconEntry::enum($customer->contact_channels)
    ->wrap(),
```

An enum with `HasIcon` shows its icons in every place that [reads the enum](#what-reads-an-enum), such as a badge. To leave them out of one place, call `withoutIcons` there, as in `TextColumn::enum($order->status)->badge()->withoutIcons()`. An icon column and an icon entry always show them.

## Adding descriptions

If a label isn't enough, a [select](../forms/select.md#adding-descriptions), a [radio](../forms/radio.md#adding-descriptions) and a [checkbox list](../forms/checkbox-list.md) may show a line of text under each option. Keep the texts in the enum, by value:

```php title="app/Enums/Newsletter.php"
/** @return array<string, string> What each newsletter holds, by value. */
public static function descriptions(): array
{
    return [
        self::NewArrivals->value => 'The products added to the catalog each week.',
        self::Offers->value => 'Sales and coupons, a few times a month.',
        self::BackInStock->value => 'A product the customer looked at is in stock again.',
    ];
}
```

Pass them to the field using its `descriptions` method:

```php title="app/Admin/CustomerResource.php" preview="An open Newsletters select with a line of text under each newsletter."
use App\Enums\Newsletter;
use Halogen\Form\Select;

Select::enum($customer->newsletters)->nullable()->multiple()->descriptions(Newsletter::descriptions()),
```

## What reads an enum

One method reads all that your enum has. To change a color or an icon in one place, call `colors` or `icons` after it with the values you want to change.

| Where | In code | Shows |
|---|---|---|
| [Select](../forms/select.md) | `Select::enum` | Label, icon |
| [Radio](../forms/radio.md) | `Radio::enum` | Label, and the icon on cards |
| [Checkbox list](../forms/checkbox-list.md) | `CheckboxList::enum` | Label, and the icon on cards |
| [Toggle buttons](../forms/toggle-buttons.md) | `ToggleButtons::enum` | Label, color, icon |
| [Text column](../tables/text-column.md) | `TextColumn::enum` | Label, color, icon |
| [Icon column](../tables/icon-column.md) | `IconColumn::enum` | Label, color, icon |
| [Text entry](../infolists/text-entry.md) | `TextEntry::enum` | Label, color, icon |
| [Icon entry](../infolists/icon-entry.md) | `IconEntry::enum` | Label, color, icon |
| [Select column](../tables/editable-columns.md) | `SelectColumn::enum` | Label |
| [Select filter](../tables/filters.md#select-filter) | `SelectFilter::enum` | Label |
| [Query builder](../tables/query-builder.md) | `SelectConstraint::enum` | Label |
| [Grouping](../tables/grouping.md#naming-each-group) | `Group::enum` | Label |
| [Board](../tables/board.md) | `Board::enum` | Label, color, icon |
| [Partition chart](../widgets/charts.md) | `Partition::by` | Label |
