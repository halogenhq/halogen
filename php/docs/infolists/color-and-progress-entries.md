# Color & Progress Entries

Show a swatch beside each color, or a bar that fills as a number nears its target.

## Introduction

A color entry shows a swatch beside a CSS color. A progress entry shows a number beside a bar. For example, a product's page may show the colors it comes in and how full its shelf is.

## Showing colors

Pass a field that holds one color or a list to `ColorEntry::make`:

```php title="app/Admin/ProductResource.php" preview="Three swatches, each beside its hex code."
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\ColorEntry;
use Halogen\Entries\Infolist;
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
            TextInput::make($product->name)->required(),
        ]);
    }

    public function infolist(Columns $product): Infolist
    {
        return Infolist::make([
            ColorEntry::make($product->colors),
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

Each color is text such as `#1d4ed8`. The entry shows this code beside the swatch, so your team can tell similar shades apart.

The panel doesn't start if the column holds something else, such as a stock count.

### Copying the colors

You may add a copy button using `copyable`. It copies every color, separated by a comma and a space.

By default, the swatches stay on one line. You may let them continue on another using `wrap`:

```php title="app/Admin/ProductResource.php" preview="Three swatches and their codes beside a copy button."
ColorEntry::make($product->colors)->copyable()->wrap(),
```

On a single color, `wrap` changes nothing.

## Showing progress

Suppose a shelf holds 100 units. Pass the stock to `ProgressEntry::make` and the capacity to `maxValue`:

```php title="app/Admin/ProductResource.php" preview="A quarter-full bar beside 25 of 100."
use Halogen\Entries\ProgressEntry;

ProgressEntry::make($product->stock)->maxValue(100),
```

Every progress entry needs a maximum, and a fixed one must be greater than zero. If the value goes past either end, the bar stops there and the text keeps the actual number.

### Using another field as the maximum

To compare two numbers of the same record, pass the second one to `max`. Here, the bar shows how much of the price goes to the supplier:

```php title="app/Admin/ProductResource.php" preview="A bar just under half full beside 118.5 of 249."
ProgressEntry::make($product->cost)->max($product->price)->visibleFor('viewCost'),
```

If the maximum is empty, zero or negative, the entry shows the number without a bar. The same happens if the user may not see the field that holds it.

### Calculating the maximum

If the maximum depends on the record in another way, use `maxUsing`. Here, the warehouse keeps a low and a high level for each product, and the function returns the high one:

```php title="app/Admin/ProductResource.php" preview="A bar a little under half full beside 25 of 60."
use App\Models\Product;

ProgressEntry::make($product->stock)
    ->maxUsing(fn (Product $product): ?int => $product->stock_levels[1] ?? null),
```

To show the number without a bar, return `null`.

:::warning
Everyone who sees the bar can read its maximum. If you calculate it from a private value, restrict the entry using `visibleFor`.
:::

### Changing the bar's color

By default, the bar uses the primary color and turns to the success color when it's full. You may set the starting color using `color` and change it at certain percentages using `thresholds`.

In this example, the bar starts red, turns amber at 20% and green at 50%:

```php title="app/Admin/ProductResource.php" preview="An amber bar, a quarter full, beside 25 of 100."
use Halogen\Schema\Color;

ProgressEntry::make($product->stock)
    ->maxValue(100)
    ->color(Color::Danger)
    ->thresholds([20 => Color::Warning, 50 => Color::Success]),
```

Halogen uses the highest threshold that the number reaches.

Sometimes a full bar is bad news, such as a cost that reaches the price. In that case, use `lowerIsBetter`. The bar shows a warning from 75% and the danger color from 100%:

```php title="app/Admin/ProductResource.php" preview="An amber bar, four fifths full, beside 199 of 249."
ProgressEntry::make($product->cost)
    ->max($product->price)
    ->lowerIsBetter()
    ->visibleFor('viewCost'),
```

### Measuring related records

You may measure how many related records there are using `ProgressEntry::count`. Here, the shop thanks a customer for their tenth order:

```php title="app/Admin/CustomerResource.php" preview="A Loyalty bar beside 7 of 10."
ProgressEntry::count($customer->orders)->label('Loyalty')->maxValue(10),
```

If the reward depends on what they spend, use `ProgressEntry::sum`. Pass the relationship and the field to add up:

```php title="app/Admin/CustomerResource.php" preview="A Spent bar beside 649 of 1,000."
ProgressEntry::sum($customer->orders->total)->label('Spent')->maxValue(1_000),
```

Both only work in an infolist, because a form doesn't load related records. If the panel has a resource for the related records, Halogen only counts those the user may list.

## Available methods

Both entries also have the [methods that entries share](entries.md).

| Option | Method | Does |
|---|---|---|
| Colors | `ColorEntry::make` | Show a swatch and the text of each color. |
| Copy | `copyable` | Copy all the colors. |
| Wrapping | `wrap` | Let the swatches take more than one line. |
| Progress | `ProgressEntry::make` | Show a number beside a bar. |
| Maximum | `maxValue`, `max`, `maxUsing` | Use a fixed number, a field or a function. |
| Bar color | `color`, `thresholds` | Choose the starting color and when it changes. |
| Warning | `lowerIsBetter` | Warn at 75% and show danger at 100%. |
| Related records | `ProgressEntry::count`, `ProgressEntry::sum` | Measure a count or a sum. |
